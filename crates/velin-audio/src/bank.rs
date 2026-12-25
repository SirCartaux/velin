//! Klangbank im Format DLS 1. Gelesen wird vor der Wiedergabe, im
//! Audiothread liegen alle Abtastwerte fertig bereit.
use std::collections::BTreeMap;
use velin_playback::RATE;

/// Bereich einer Aufnahme mit Tonhöhe, Lautstärke und Schleife.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Region {
    pub low: u16,
    pub high: u16,
    /// Leisester und stärkster Anschlag.
    pub soft: u8,
    pub loud: u8,
    pub wave: usize,
    /// Tonhöhe der Aufnahme als MIDI-Zahl.
    pub root: f64,
    /// Halbtöne je Taste und feste Verstimmung.
    pub scale: f64,
    pub shift: f64,
    /// Übersprungene Abtastwerte am Anfang.
    pub skip: u32,
    pub gain: f32,
    /// Lage im Raum von −1 bis 1.
    pub pan: f32,
    /// Beginn und Länge der Schleife in Abtastwerten.
    pub cycle: Option<(u32, u32)>,
    /// Die Schleife endet mit dem Loslassen.
    pub until: bool,
    /// Grenze in Hertz und Überhöhung in Dezibel eines Tiefpasses.
    pub cutoff: Option<(f64, f64)>,
    /// Eigene Hüllkurve eines Schlags.
    pub shape: Option<Shape>,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wave {
    pub start: usize,
    pub len: usize,
    pub rate: f64,
}
/// Hüllkurve und Vibrato eines Klangs, Zeiten in Zeitcents.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shape {
    /// Stille vor dem Einsatz.
    pub wait: f64,
    pub attack: f64,
    /// Volle Lautstärke vor dem Abfall, dazu der Anteil je Taste.
    pub stay: f64,
    pub stay_key: f64,
    pub decay: f64,
    pub decay_key: f64,
    /// Haltepegel zwischen 0 und 1.
    pub sustain: f64,
    pub release: f64,
    pub speed: f64,
    pub delay: f64,
    /// Ausschlag des Vibratos in Cent.
    pub depth: f64,
}
#[derive(Debug, Default)]
pub(crate) struct Sound {
    pub regions: Vec<Region>,
    pub shape: Option<Shape>,
}
/// Programm des Schlagzeugs, hinter den 128 melodischen Klängen.
pub const DRUMS: u8 = 128;
/// Kennzeichen eines Schlagzeugsets in der Datei.
const DRUM_BANK: u32 = 0x8000_0000;
/// Alle Grundklänge einer Datei.
#[derive(Debug, Default)]
pub struct Bank {
    pub(crate) data: Vec<i16>,
    pub(crate) waves: Vec<Wave>,
    pub(crate) sounds: BTreeMap<u8, Sound>,
    /// Alle passenden Bereiche klingen zusammen, sonst nur der erste.
    pub(crate) layered: bool,
}
/// Höchstzahl gleichzeitiger Schichten einer Note.
pub(crate) const LAYERS: usize = 8;

#[derive(Clone, Copy)]
struct Bytes<'a>(&'a [u8]);
impl<'a> Bytes<'a> {
    fn long(self, at: usize) -> Option<u32> {
        let own = self.0.get(at..at + 4)?;
        Some(u32::from_le_bytes(own.try_into().ok()?))
    }
    fn short(self, at: usize) -> Option<u16> {
        let own = self.0.get(at..at + 2)?;
        Some(u16::from_le_bytes(own.try_into().ok()?))
    }
    /// Blöcke mit Kennung, Listen tragen die Kennung ihres Inhalts.
    fn blocks(self) -> impl Iterator<Item = (&'a [u8], Bytes<'a>)> {
        let mut rest = self.0;
        std::iter::from_fn(move || {
            let size = Bytes(rest).long(4)? as usize;
            let body = rest.get(8..8usize.checked_add(size)?)?;
            let name = &rest[..4];
            rest = rest.get(8 + size + size % 2..).unwrap_or(&[]);
            Some(match name {
                b"LIST" | b"RIFF" if size >= 4 => (&body[..4], Bytes(&body[4..])),
                _ => (name, Bytes(body)),
            })
        })
    }
    fn find(self, name: &[u8]) -> Option<Self> {
        self.blocks().find(|b| b.0 == name).map(|b| b.1)
    }
}
struct Pitch {
    root: f64,
    gain: f32,
    cycle: Option<(u32, u32)>,
}
fn pitch(own: Bytes<'_>) -> Option<Pitch> {
    let fine = f64::from(own.short(6)? as i16);
    let decibel = f64::from(own.long(8)? as i32) / 655_360.;
    let size = own.long(0)? as usize;
    Some(Pitch {
        root: f64::from(own.short(4)?) - fine / 100.,
        gain: 10f64.powf(decibel / 20.) as f32,
        cycle: match own.long(16)? {
            0 => None,
            _ => Some((own.long(size + 8)?, own.long(size + 12)?)).filter(|c| c.1 > 1),
        },
    })
}
fn shape(own: Bytes<'_>) -> Option<Shape> {
    let mut shape = Shape {
        wait: -32768.,
        stay: -32768.,
        stay_key: 0.,
        attack: -32768.,
        decay: -32768.,
        decay_key: 0.,
        sustain: 1.,
        release: -4000.,
        speed: 0.,
        delay: -32768.,
        depth: 0.,
    };
    for i in 0..own.long(4)? as usize {
        let at = own.long(0)? as usize + 12 * i;
        let raw = f64::from(own.long(at + 8)? as i32);
        let value = raw / 65536.;
        match (own.short(at)?, own.short(at + 2)?, own.short(at + 4)?) {
            (0, 0, 0x206) => shape.attack = value,
            (0, 0, 0x207) => shape.decay = value,
            (3, 0, 0x207) => shape.decay_key = value,
            (0, 0, 0x209) => shape.release = value,
            // Promille, in manchen Dateien ohne die übliche Skalierung.
            (0, 0, 0x20A) => {
                shape.sustain = if raw > 1000. { value } else { raw } / 1000.;
            }
            (0, 0, 0x104) => shape.speed = 440. * 2f64.powf((value - 6900.) / 1200.),
            (0, 0, 0x105) => shape.delay = value,
            (1, 0, 3) => shape.depth = value,
            _ => {}
        }
    }
    Some(shape)
}
fn seconds(cents: f64) -> f64 {
    2f64.powf(cents.min(6000.) / 1200.)
}
impl Bank {
    /// Ob es für eine Programmnummer einen Klang gibt.
    #[must_use]
    pub fn plays(&self, program: u8) -> bool {
        self.sounds.contains_key(&program)
    }
    /// Liest eine Klangbank, bei fremdem Aufbau gibt es keine.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let root = Bytes(bytes).find(b"DLS ")?;
        let mut bank = Self::default();
        let pool = root.find(b"wvpl")?;
        let mut found = Vec::new();
        for (_, wave) in pool.blocks().filter(|b| b.0 == b"wave") {
            let format = wave.find(b"fmt ")?;
            let data = wave.find(b"data")?.0;
            let start = bank.data.len();
            if format.short(2)? != 1 {
                return None;
            }
            match format.short(14)? {
                8 => {
                    let own = data.iter().map(|b| (i16::from(*b) - 128) << 8);
                    bank.data.extend(own);
                }
                16 => {
                    let own = data.as_chunks().0.iter();
                    let own = own.map(|b| i16::from_le_bytes(*b));
                    bank.data.extend(own);
                }
                _ => return None,
            }
            bank.waves.push(Wave {
                start,
                len: bank.data.len() - start,
                rate: f64::from(format.long(4)?),
            });
            // Lage im Block, darauf zeigt die Verweistabelle.
            let at = wave.0.as_ptr() as usize - pool.0.as_ptr() as usize - 12;
            found.push((at, wave.find(b"wsmp").and_then(pitch)));
        }
        let table = root.find(b"ptbl")?;
        let wave_of = |index: u32| {
            let at = table.long(table.long(0)? as usize + 4 * index as usize)? as usize;
            found.iter().position(|f| f.0 == at)
        };
        for (_, own) in root.find(b"lins")?.blocks().filter(|b| b.0 == b"ins ") {
            let head = own.find(b"insh")?;
            // Nur die Grundklänge und das erste Schlagzeug, keine Varianten.
            let program = match (head.long(4)?, head.long(8)?) {
                (0, program @ 0..=127) => program as u8,
                (DRUM_BANK, 0) => DRUMS,
                _ => continue,
            };
            let art = own.find(b"lart").and_then(|l| l.find(b"art1"));
            let mut sound = Sound {
                regions: Vec::new(),
                shape: art.and_then(shape),
            };
            for (_, region) in own.find(b"lrgn")?.blocks().filter(|b| b.0 == b"rgn ") {
                let head = region.find(b"rgnh")?;
                let wave = wave_of(region.find(b"wlnk")?.long(8)?)?;
                let art = region.find(b"lart").and_then(|l| l.find(b"art1"));
                let own = region.find(b"wsmp").and_then(pitch);
                let Some(own) = own.as_ref().or(found[wave].1.as_ref()) else {
                    continue;
                };
                let len = bank.waves[wave].len as u64;
                sound.regions.push(Region {
                    low: head.short(0)?,
                    high: head.short(2)?,
                    soft: 0,
                    loud: 127,
                    wave,
                    root: own.root,
                    scale: 1.,
                    shift: 0.,
                    skip: 0,
                    pan: 0.,
                    until: false,
                    cutoff: None,
                    gain: own.gain,
                    cycle: own.cycle.filter(|c| u64::from(c.0) + u64::from(c.1) <= len),
                    shape: art.and_then(shape),
                });
            }
            bank.sounds.insert(program, sound);
        }
        (!bank.sounds.is_empty()).then_some(bank)
    }
    /// Klänge für einen Ton, der `hold` Frames gehalten wird.
    /// `offset` verschiebt die Höhe um Bruchteile eines Halbtons.
    pub(crate) fn tones(
        &self,
        program: u8,
        (key, offset): (u8, f64),
        velocity: u8,
        hold: u64,
    ) -> impl Iterator<Item = Tone> {
        let sound = self.sounds.get(&program);
        let all = sound.into_iter().flat_map(|s| &s.regions);
        let own = all.filter(move |r| {
            (r.low..=r.high).contains(&u16::from(key)) && (r.soft..=r.loud).contains(&velocity)
        });
        let most = if self.layered { LAYERS } else { 1 };
        let shape = sound.and_then(|s| s.shape);
        own.take(most)
            .filter_map(move |r| self.tone(r, shape, (key, offset), velocity, hold))
    }
    fn tone(
        &self,
        region: &Region,
        shape: Option<Shape>,
        (key, offset): (u8, f64),
        velocity: u8,
        hold: u64,
    ) -> Option<Tone> {
        let wave = self.waves[region.wave];
        let shape = region.shape.or(shape)?;
        let rate = f64::from(RATE);
        // Ein Abfall von 96 dB in der angegebenen Zeit.
        let fall = |cents: f64| 10f64.powf(-96. / 20. / (seconds(cents) * rate).max(1.)) as f32;
        let force = f32::from(velocity) / 127.;
        let decay = shape.decay + shape.decay_key * f64::from(key) / 128.;
        let stay = shape.stay + shape.stay_key * f64::from(key) / 128.;
        let height = (f64::from(key) - region.root) * region.scale + region.shift + offset;
        let frames = |cents: f64| (seconds(cents) * rate) as u32;
        Some(Tone {
            start: wave.start,
            len: wave.len as f64,
            cycle: region.cycle.map(|c| (f64::from(c.0 + c.1), f64::from(c.1))),
            at: f64::from(region.skip),
            until: region.until,
            pan: region.pan,
            wait: frames(shape.wait),
            stay: frames(stay),
            filter: region.cutoff.and_then(|c| Filter::new(c, rate)),
            step: wave.rate / rate * 2f64.powf(height / 12.),
            bend: 1.,
            curve: None,
            pull: 1.,
            slope: 1.,
            gain: region.gain * force * force,
            level: 0.,
            rise: (1. / (seconds(shape.attack) * rate).max(48.)) as f32,
            decay: fall(decay),
            sustain: 10f64.powf(-96. / 20. * (1. - shape.sustain.clamp(0., 1.))) as f32,
            // Mindestens 5 ms, sonst knackt das Ende.
            release: fall(shape.release.max(-7000.)),
            state: State::Rise,
            hold,
            age: 0,
            quiet: (seconds(shape.delay) * rate) as u32,
            turn: std::f64::consts::TAU * shape.speed / rate,
            depth: shape.depth * std::f64::consts::LN_2 / 1200.,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Rise,
    Hold,
    Release,
}
/// Tiefpass zweiter Ordnung.
#[derive(Clone, Copy, Debug)]
struct Filter {
    feed: f32,
    back: (f32, f32),
    last: (f32, f32),
}
impl Filter {
    fn new((hertz, peak): (f64, f64), rate: f64) -> Option<Self> {
        if hertz > 0.45 * rate {
            return None;
        }
        let quality = 10f64.powf((peak - 3.01) / 20.);
        let (sine, cosine) = (std::f64::consts::TAU * hertz / rate).sin_cos();
        let width = sine / (2. * quality);
        let whole = 1. + width;
        Some(Self {
            feed: ((1. - cosine) / 2. / whole) as f32,
            back: ((-2. * cosine / whole) as f32, ((1. - width) / whole) as f32),
            last: (0., 0.),
        })
    }
    fn run(&mut self, value: f32) -> f32 {
        let own = value * self.feed;
        let out = own + self.last.0;
        self.last = (
            2. * own - self.back.0 * out + self.last.1,
            own - self.back.1 * out,
        );
        out
    }
}
/// Eine klingende Aufnahme.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tone {
    start: usize,
    len: f64,
    /// Ende und Länge der Schleife.
    cycle: Option<(f64, f64)>,
    until: bool,
    pub pan: f32,
    /// Frames bis zum Einsatz und bei voller Lautstärke.
    wait: u32,
    stay: u32,
    filter: Option<Filter>,
    at: f64,
    step: f64,
    bend: f64,
    /// Wachstum der Schrittweite je 32 Frames, solange der Ton klingt.
    slope: f64,
    /// Tonhöhenkurve, ihre Länge in Frames und der jetzige Faktor.
    curve: Option<(velin_playback::bend::Bend, f64)>,
    pull: f64,
    gain: f32,
    level: f32,
    rise: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    state: State,
    hold: u64,
    age: u32,
    quiet: u32,
    turn: f64,
    depth: f64,
}
impl Tone {
    /// Derselbe Ton mit gleitender Höhe.
    pub fn gliding(self, slope: f64) -> Self {
        Self { slope, ..self }
    }
    /// Derselbe Ton mit einer Kurve über seine Länge.
    pub fn curved(self, curve: Option<(velin_playback::bend::Bend, f64)>) -> Self {
        let pull = curve.map_or(1., |c| crate::factor(c.0, 0.));
        Self {
            curve,
            pull,
            ..self
        }
    }
    /// Lautstärke, sobald der Ton losgelassen ist.
    pub fn release(&mut self) {
        self.hold = 0;
    }
    pub fn released(&self) -> Option<f32> {
        (self.state == State::Release).then_some(self.level * self.gain)
    }
    /// Nächster Abtastwert, am Schluss des Tons keiner.
    pub fn next(&mut self, bank: &Bank) -> Option<f32> {
        if self.hold == 0 {
            self.state = State::Release;
            if self.until {
                self.cycle = None;
            }
        } else {
            self.hold -= 1;
            if self.wait > 0 {
                self.wait -= 1;
                return Some(0.);
            }
        }
        match self.state {
            State::Rise => {
                self.level += self.rise;
                if self.level >= 1. {
                    self.level = 1.;
                    self.state = State::Hold;
                }
            }
            State::Hold if self.stay > 0 => self.stay -= 1,
            State::Hold => self.level = (self.level * self.decay).max(self.sustain.min(self.level)),
            State::Release => self.level *= self.release,
        }
        if self.level < 2e-5 && self.state != State::Rise || self.at >= self.len {
            return None;
        }
        self.age = self.age.saturating_add(1);
        if self.age.is_multiple_of(32) && self.age > self.quiet && self.depth != 0. {
            let phase = f64::from(self.age - self.quiet) * self.turn;
            self.bend = 1. + self.depth * phase.sin();
        }
        if self.age.is_multiple_of(32) && self.hold > 0 {
            self.step *= self.slope;
        }
        if let Some((bend, length)) = self.curve
            && self.age.is_multiple_of(32)
        {
            self.pull = crate::factor(bend, f64::from(self.age) / length);
        }
        let whole = self.at as usize;
        let part = (self.at - whole as f64) as f32;
        let read = |i: usize| {
            let mut i = i as f64;
            if let Some((end, length)) = self.cycle
                && i >= end
            {
                i -= length;
            }
            if i < self.len {
                f32::from(bank.data[self.start + i as usize]) / 32768.
            } else {
                0.
            }
        };
        let before = if whole == 0 { 0. } else { read(whole - 1) };
        let (a, b, c) = (read(whole), read(whole + 1), read(whole + 2));
        // Kubische Kurve durch vier Werte.
        let slope = 0.5 * (b - before);
        let bow = before - 2.5 * a + 2. * b - 0.5 * c;
        let turn = 0.5 * (c - before) + 1.5 * (a - b);
        let value = ((turn * part + bow) * part + slope) * part + a;
        self.at += self.step * self.bend * self.pull;
        if let Some((end, length)) = self.cycle {
            while self.at >= end {
                self.at -= length;
            }
        }
        let value = match &mut self.filter {
            Some(filter) => filter.run(value),
            None => value,
        };
        Some(value * self.level * self.gain)
    }
}

/// Kleine Klangbank mit einem Rechteckton für Tests.
#[cfg(test)]
pub(crate) fn sample(sustain: i32) -> Vec<u8> {
    fn block(name: &[u8], body: &[u8]) -> Vec<u8> {
        let size = u32::try_from(body.len()).unwrap().to_le_bytes();
        let mut out = [name, &size, body].concat();
        out.resize(out.len().next_multiple_of(2), 0);
        out
    }
    let list = |name: &[u8], body: &[Vec<u8>]| block(b"LIST", &[name, &body.concat()].concat());
    let longs = |v: &[i32]| v.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>();
    let shorts = |v: &[u16]| v.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>();
    // 48 Werte je Schwingung bei 48 kHz sind 1000 Hz, notiert als Ton 60.
    let data: Vec<u8> = (0..480)
        .map(|i| if i % 48 < 24 { 192 } else { 64 })
        .collect();
    let wsmp = [
        longs(&[20]),
        shorts(&[60, 0]),
        longs(&[0, 0, 1, 16, 0, 0, 480]),
    ]
    .concat();
    let format = [shorts(&[1, 1]), longs(&[48000, 48000]), shorts(&[1, 8])].concat();
    let wave = [
        block(b"fmt ", &format),
        block(b"wsmp", &wsmp),
        block(b"data", &data),
    ];
    let link = |to: u16, scale: i32| [shorts(&[0, 0, to, 0]), longs(&[scale])].concat();
    let art = [
        longs(&[8, 3]),
        link(0x207, 0),
        link(0x20A, sustain),
        link(0x209, -1200 << 16),
    ]
    .concat();
    let region = [
        block(b"rgnh", &shorts(&[0, 127, 0, 127, 0, 0])),
        block(b"wlnk", &longs(&[0, 1, 0])),
    ];
    let ins = [
        block(b"insh", &longs(&[1, 0, 40])),
        list(b"lrgn", &[list(b"rgn ", &region)]),
        list(b"lart", &[block(b"art1", &art)]),
    ];
    let body = [
        b"DLS ".to_vec(),
        list(b"lins", &[list(b"ins ", &ins)]),
        block(b"ptbl", &longs(&[8, 1, 0])),
        list(b"wvpl", &[list(b"wave", &wave)]),
    ];
    block(b"RIFF", &body.concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(sustain: i32, key: u8, hold: u64) -> Vec<f32> {
        let bank = Bank::read(&sample(sustain)).unwrap();
        let mut tone = bank.tones(40, (key, 0.), 127, hold).next().unwrap();
        std::iter::from_fn(|| tone.next(&bank))
            .take(96_000)
            .collect()
    }
    fn crossings(samples: &[f32]) -> usize {
        samples
            .windows(2)
            .filter(|w| w[0] <= 0. && w[1] > 0.)
            .count()
    }
    #[test]
    fn pitch_envelope_and_release() {
        let plain = play(1000, 60, 48_000);
        assert!(crossings(&plain[..48_000]).abs_diff(1000) <= 1);
        let octave = play(1000, 72, 48_000);
        assert!(crossings(&octave[..48_000]).abs_diff(2000) <= 1);
        let peak = |s: &[f32]| s.iter().fold(0f32, |a, b| a.max(b.abs()));
        // Voller Haltepegel bleibt, sonst fallen 96 dB in einer Sekunde.
        assert!(peak(&plain[47_000..48_000]) > 0.45);
        let falling = play(0, 60, 48_000);
        let (early, late) = (peak(&falling[..4800]), peak(&falling[24_000..24_100]));
        assert!((20. * (late / early).log10() + 48.).abs() < 2.);
        // Nach dem Loslassen klingt der Ton aus und endet.
        assert!(
            plain.len() > 60_000 && plain.len() < 80_000,
            "{}",
            plain.len()
        );
    }
    #[test]
    fn damaged_banks_are_refused() {
        let good = sample(1000);
        for end in (0..good.len() - 1).step_by(7) {
            assert!(Bank::read(&good[..end]).is_none(), "{end}");
        }
        assert!(
            Bank::read(&sample(1000))
                .unwrap()
                .tones(41, (60, 0.), 80, 1)
                .next()
                .is_none()
        );
    }
}
