//! SoundFonts nach SF2 und SF3. Beim Öffnen entstehen nur die Verzeichnisse,
//! Aufnahmen kommen erst mit dem gewählten Klang in den Speicher.
use crate::bank::{Bank, Region, Shape, Sound, Wave};
use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Größte Verzeichnisse, die noch gelesen werden.
const TABLES: u64 = 64 << 20;
/// Längste Aufnahme in Byte.
const LONGEST: u64 = 256 << 20;
/// Kennzeichen einer Aufnahme, die mit Vorbis verdichtet ist.
const PACKED: u16 = 0x10;

mod part {
    pub const START: u16 = 0;
    pub const LOOP: u16 = 2;
    pub const LOOP_END: u16 = 3;
    pub const START_FAR: u16 = 4;
    pub const VIBRATO: u16 = 6;
    pub const CUTOFF: u16 = 8;
    pub const PEAK: u16 = 9;
    pub const PAN: u16 = 17;
    pub const DELAY: u16 = 23;
    pub const SPEED: u16 = 24;
    pub const WAIT: u16 = 33;
    pub const ATTACK: u16 = 34;
    pub const HOLD: u16 = 35;
    pub const DECAY: u16 = 36;
    pub const SUSTAIN: u16 = 37;
    pub const RELEASE: u16 = 38;
    pub const HOLD_KEY: u16 = 39;
    pub const DECAY_KEY: u16 = 40;
    pub const INSTRUMENT: u16 = 41;
    pub const KEYS: u16 = 43;
    pub const FORCES: u16 = 44;
    pub const LOOP_FAR: u16 = 45;
    pub const QUIETER: u16 = 48;
    pub const LOOP_END_FAR: u16 = 50;
    pub const COARSE: u16 = 51;
    pub const FINE: u16 = 52;
    pub const SAMPLE: u16 = 53;
    pub const LOOPS: u16 = 54;
    pub const SCALE: u16 = 56;
    pub const ROOT: u16 = 58;
}
type Zone = BTreeMap<u16, i16>;

/// Ein wählbarer Klang.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preset {
    pub bank: u16,
    pub program: u16,
    pub name: String,
    zones: (usize, usize),
}
#[derive(Clone, Copy, Debug)]
struct Header {
    start: u64,
    end: u64,
    cycle: (i64, i64),
    rate: u32,
    root: u8,
    fine: i8,
    kind: u16,
}
/// Verzeichnisse einer Datei.
#[derive(Debug)]
pub struct Font {
    path: PathBuf,
    /// Lage und Länge der Aufnahmen in der Datei.
    samples: (u64, u64),
    presets: Vec<Preset>,
    outer: Vec<Zone>,
    inner: Vec<Zone>,
    /// Zonen je Instrument.
    instruments: Vec<(usize, usize)>,
    headers: Vec<Header>,
}

fn short(own: &[u8], at: usize) -> u16 {
    own.get(at..at + 2)
        .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
}
fn long(own: &[u8], at: usize) -> u32 {
    u32::from(short(own, at)) | u32::from(short(own, at + 2)) << 16
}
fn title(own: &[u8]) -> String {
    let end = own.iter().position(|b| *b == 0).unwrap_or(own.len());
    // Ältere Dateien schreiben Umlaute in Latin-1.
    let text = match std::str::from_utf8(&own[..end]) {
        Ok(text) => text.to_owned(),
        Err(_) => own[..end].iter().map(|b| char::from(*b)).collect(),
    };
    text.chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_owned()
}
/// Zonen aus ihren Verweisen auf die Angaben.
fn zones(bags: &[u8], parts: &[u8]) -> Vec<Zone> {
    let count = (bags.len() / 4).saturating_sub(1);
    let zone = |i: usize| {
        let (from, to) = (short(bags, 4 * i), short(bags, 4 * i + 4));
        let own = (from..to.max(from)).map(usize::from);
        own.map(|p| (short(parts, 4 * p), short(parts, 4 * p + 2) as i16))
            .collect()
    };
    (0..count).map(zone).collect()
}
/// Bereich aus zwei Byte, ohne Angabe alles.
fn range(zone: &Zone, key: u16) -> (u16, u16) {
    zone.get(&key).map_or((0, 127), |v| {
        let [low, high] = v.to_le_bytes();
        (low.into(), high.into())
    })
}
fn both(a: (u16, u16), b: (u16, u16)) -> Option<(u16, u16)> {
    let own = (a.0.max(b.0), a.1.min(b.1));
    (own.0 <= own.1).then_some(own)
}
/// Zonen eines Verweises mit den gemeinsamen Angaben der ersten, die auf
/// nichts zeigt.
fn joined(all: &[Zone], (from, to): (usize, usize), target: u16) -> Vec<Zone> {
    let own = all.get(from..to).unwrap_or(&[]);
    let common = own.first().filter(|z| !z.contains_key(&target));
    let own = own.iter().filter(|z| z.contains_key(&target));
    own.map(|zone| {
        let mut full = common.cloned().unwrap_or_default();
        full.extend(zone);
        full
    })
    .collect()
}

impl Font {
    /// Öffnet eine Datei, bei fremdem Aufbau gibt es keine.
    #[must_use]
    pub fn open(path: &Path) -> Option<Self> {
        let mut file = std::fs::File::open(path).ok()?;
        let size = file.metadata().ok()?.len();
        let mut head = [0; 12];
        file.read_exact(&mut head).ok()?;
        if &head[..4] != b"RIFF" || &head[8..] != b"sfbk" {
            return None;
        }
        let mut samples = None;
        let mut tables: HashMap<[u8; 4], Vec<u8>> = HashMap::new();
        let mut at = 12;
        while at + 12 <= size {
            file.seek(SeekFrom::Start(at)).ok()?;
            let mut head = [0; 12];
            file.read_exact(&mut head).ok()?;
            let length = u64::from(long(&head, 4));
            let end = (at + 8 + length).min(size);
            let mut inside = at + 12;
            while &head[..4] == b"LIST" && inside + 8 <= end {
                file.seek(SeekFrom::Start(inside)).ok()?;
                let mut own = [0; 8];
                file.read_exact(&mut own).ok()?;
                let length = u64::from(long(&own, 4)).min(end - inside - 8);
                let name = [own[0], own[1], own[2], own[3]];
                match &head[8..] {
                    b"sdta" if &name == b"smpl" => samples = Some((inside + 8, length)),
                    b"pdta" if length <= TABLES => {
                        let mut body = vec![0; usize::try_from(length).ok()?];
                        file.read_exact(&mut body).ok()?;
                        tables.insert(name, body);
                    }
                    _ => {}
                }
                inside += 8 + length + length % 2;
            }
            at += 8 + length + length % 2;
        }
        let table = |name: &[u8; 4]| tables.get(name).map(Vec::as_slice);
        let heads = table(b"phdr")?;
        let mut presets: Vec<Preset> = heads
            .as_chunks::<38>()
            .0
            .windows(2)
            .map(|pair| Preset {
                bank: short(&pair[0], 22),
                program: short(&pair[0], 20),
                name: title(&pair[0][..20]),
                zones: (short(&pair[0], 24).into(), short(&pair[1], 24).into()),
            })
            .collect();
        presets.sort_by_key(|p| (p.bank, p.program));
        let instruments = table(b"inst")?.as_chunks::<22>().0;
        let instruments = instruments
            .windows(2)
            .map(|pair| (short(&pair[0], 20).into(), short(&pair[1], 20).into()));
        let headers = table(b"shdr")?
            .as_chunks::<46>()
            .0
            .iter()
            .map(|own| Header {
                start: long(own, 20).into(),
                end: long(own, 24).into(),
                cycle: (long(own, 28).into(), long(own, 32).into()),
                rate: long(own, 36),
                root: own[40],
                fine: own[41] as i8,
                kind: short(own, 44),
            });
        let font = Self {
            path: path.to_owned(),
            samples: samples?,
            presets,
            outer: zones(table(b"pbag")?, table(b"pgen")?),
            inner: zones(table(b"ibag")?, table(b"igen")?),
            instruments: instruments.collect(),
            headers: headers.collect(),
        };
        (!font.presets.is_empty()).then_some(font)
    }
    #[must_use]
    pub fn presets(&self) -> &[Preset] {
        &self.presets
    }
    /// Klang für eine Spieltechnik: im selben Satz, im ersten oder nach Namen.
    #[must_use]
    pub fn technique(&self, bank: u16, program: u8, name: &str) -> Option<&Preset> {
        let at = |bank: u16| {
            let mut all = self.presets.iter();
            all.find(|p| (p.bank, p.program) == (bank, program.into()))
        };
        let named = || {
            let mut all = self.presets.iter();
            all.find(|p| !name.is_empty() && p.name.to_lowercase().contains(name))
        };
        at(bank).or_else(|| at(0)).or_else(named)
    }
    /// Lädt Klänge, jeder unter der Programmnummer, mit der er gespielt wird.
    #[must_use]
    pub fn load(&self, wanted: &[(u8, (u16, u16))]) -> Option<Bank> {
        // Zuerst alle Bereiche, dann jede benutzte Aufnahme genau einmal.
        let mut plans = Vec::new();
        for &(key, place) in wanted {
            let mut all = self.presets.iter();
            let Some(preset) = all.find(|p| (p.bank, p.program) == place) else {
                continue;
            };
            for outer in joined(&self.outer, preset.zones, part::INSTRUMENT) {
                let own = usize::from(outer[&part::INSTRUMENT] as u16);
                let Some(&own) = self.instruments.get(own) else {
                    continue;
                };
                for inner in joined(&self.inner, own, part::SAMPLE) {
                    let index = usize::from(inner[&part::SAMPLE] as u16);
                    plans.push((key, outer.clone(), inner, index));
                }
            }
        }
        let mut used: Vec<usize> = plans.iter().map(|p| p.3).collect();
        used.sort_unstable();
        used.dedup();
        used.retain(|i| *i < self.headers.len());
        let mut bank = Bank {
            layered: true,
            ..Bank::default()
        };
        let mut known = HashMap::new();
        for (index, own) in used.iter().zip(self.waves(&used)?) {
            let Some(own) = own.filter(|w| !w.is_empty()) else {
                continue;
            };
            known.insert(*index, bank.waves.len());
            bank.waves.push(Wave {
                start: bank.data.len(),
                len: own.len(),
                rate: f64::from(self.headers[*index].rate.clamp(400, 192_000)),
            });
            bank.data.extend(own);
        }
        for (key, outer, inner, index) in plans {
            let Some(&wave) = known.get(&index) else {
                continue;
            };
            let len = bank.waves[wave].len as i64;
            let own = region(&outer, &inner, &self.headers[index], (wave, len));
            let sound: &mut Sound = bank.sounds.entry(key).or_default();
            sound.regions.extend(own);
        }
        bank.sounds.retain(|_, s| !s.regions.is_empty());
        (!bank.sounds.is_empty()).then_some(bank)
    }
    /// Liest Aufnahmen und entpackt sie auf allen Kernen.
    fn waves(&self, used: &[usize]) -> Option<Vec<Option<Vec<i16>>>> {
        let mut file = std::fs::File::open(&self.path).ok()?;
        let mut read = |own: &Header| -> Option<Vec<u8>> {
            // Verdichtete Aufnahmen zählen in Byte, die anderen in Abtastwerten.
            let unit = if own.kind & PACKED != 0 { 1 } else { 2 };
            let (from, to) = (own.start * unit, own.end * unit);
            if from >= to || to > self.samples.1 || to - from > LONGEST {
                return None;
            }
            file.seek(SeekFrom::Start(self.samples.0 + from)).ok()?;
            let mut bytes = vec![0; usize::try_from(to - from).ok()?];
            file.read_exact(&mut bytes).ok()?;
            Some(bytes)
        };
        let raw: Vec<_> = used
            .iter()
            .map(|i| (self.headers[*i].kind & PACKED != 0, read(&self.headers[*i])))
            .collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let done = std::sync::Mutex::new(vec![None; raw.len()]);
        let work = || {
            loop {
                let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((packed, bytes)) = raw.get(at) else {
                    return;
                };
                let own = bytes.as_deref().and_then(|b| match packed {
                    true => unpack(b),
                    false => {
                        let own = b.as_chunks().0.iter();
                        Some(own.map(|b| i16::from_le_bytes(*b)).collect())
                    }
                });
                if let Ok(mut done) = done.lock() {
                    done[at] = own;
                }
            }
        };
        let cores = std::thread::available_parallelism().map_or(2, usize::from);
        std::thread::scope(|scope| {
            for _ in 0..cores.min(raw.len()) {
                scope.spawn(work);
            }
        });
        done.into_inner().ok()
    }
}
/// Entpackt eine Aufnahme, bei mehreren Kanälen den ersten.
fn unpack(bytes: &[u8]) -> Option<Vec<i16>> {
    let mut out = Vec::new();
    let reader = std::io::Cursor::new(bytes);
    let mut stream = lewton::inside_ogg::OggStreamReader::new(reader).ok()?;
    while let Ok(Some(packet)) = stream.read_dec_packet() {
        out.extend_from_slice(packet.first()?);
    }
    Some(out)
}
/// Bereich aus der Zone des Instruments, die des Klangs kommt relativ dazu.
fn region(
    outer: &Zone,
    inner: &Zone,
    header: &Header,
    (wave, len): (usize, i64),
) -> Option<Region> {
    let raw = |key: u16, usual: i64| inner.get(&key).map_or(usual, |v| i64::from(*v));
    let value = |key: u16, usual: i64| {
        (raw(key, usual) + outer.get(&key).map_or(0, |v| i64::from(*v))) as f64
    };
    let keys = both(range(inner, part::KEYS), range(outer, part::KEYS))?;
    let forces = both(range(inner, part::FORCES), range(outer, part::FORCES))?;
    let far = |near: u16, far: u16| raw(near, 0) + 32768 * raw(far, 0);
    let base = match header.kind & PACKED {
        0 => header.start as i64,
        _ => 0,
    };
    let from = header.cycle.0 - base + far(part::LOOP, part::LOOP_FAR);
    let to = header.cycle.1 - base + far(part::LOOP_END, part::LOOP_END_FAR);
    let mode = raw(part::LOOPS, 0) & 3;
    let cycle = (mode & 1 == 1 && from >= 0 && to > from + 1 && to <= len)
        .then_some((from as u32, (to - from) as u32));
    let root = match raw(part::ROOT, -1) {
        own @ 0..=127 => own as f64,
        _ if header.root > 127 => 60.,
        _ => f64::from(header.root),
    };
    let hold_key = value(part::HOLD_KEY, 0);
    let decay_key = value(part::DECAY_KEY, 0);
    let cutoff = value(part::CUTOFF, 13_500);
    Some(Region {
        low: keys.0,
        high: keys.1,
        soft: forces.0 as u8,
        loud: forces.1 as u8,
        wave,
        root,
        scale: value(part::SCALE, 100) / 100.,
        shift: value(part::COARSE, 0) + (value(part::FINE, 0) + f64::from(header.fine)) / 100.,
        skip: far(part::START, part::START_FAR).clamp(0, len) as u32,
        // Übliche Abspieler dämpfen nur um vier Zehntel des Eintrags.
        gain: 10f64.powf(-0.4 * value(part::QUIETER, 0).max(0.) / 200.) as f32,
        pan: (value(part::PAN, 0) / 500.).clamp(-1., 1.) as f32,
        cycle,
        until: mode == 3,
        cutoff: (cutoff < 13_500.).then(|| {
            let hertz = 8.176 * 2f64.powf(cutoff.max(1500.) / 1200.);
            (hertz, value(part::PEAK, 0).clamp(0., 960.) / 10.)
        }),
        shape: Some(Shape {
            wait: value(part::WAIT, -12_000),
            attack: value(part::ATTACK, -12_000),
            // Die Angaben gelten bei Taste 60, die Bank rechnet ab null.
            stay: value(part::HOLD, -12_000) + 60. * hold_key,
            stay_key: -128. * hold_key,
            decay: value(part::DECAY, -12_000) + 60. * decay_key,
            decay_key: -128. * decay_key,
            sustain: 1. - value(part::SUSTAIN, 0).clamp(0., 960.) / 960.,
            release: value(part::RELEASE, -12_000),
            speed: 8.176 * 2f64.powf(value(part::SPEED, 0) / 1200.),
            delay: value(part::DELAY, -12_000),
            depth: value(part::VIBRATO, 0),
        }),
    })
}

/// Kleine Schriftprobe einer SF2-Datei für Tests: je Klang Satz, Programm,
/// Name und Bereiche aus Anschlagstärke, Tonhöhe und Lage im Raum.
#[cfg(test)]
pub(crate) mod sample {
    /// Zone mit leisester und lautester Taste, Verstimmung in Halbtönen und Pan.
    pub type Part = (u8, u8, i16, i16);
    fn chunk(name: &[u8], body: &[u8]) -> Vec<u8> {
        let mut own = name.to_vec();
        own.extend((body.len() as u32).to_le_bytes());
        own.extend(body);
        own.resize(own.len() + body.len() % 2, 0);
        own
    }
    fn named(text: &str) -> Vec<u8> {
        let mut own = text.as_bytes().to_vec();
        own.resize(20, 0);
        own
    }
    pub fn write(presets: &[(u16, u16, &str, &[Part])]) -> Vec<u8> {
        // Ein Rechteck mit 100 Werten je Schwingung bei 44100 Hz.
        let wave = (0..1000).map(|i| if i % 100 < 50 { 8000_i16 } else { -8000 });
        let wave: Vec<u8> = wave.chain([0; 46]).flat_map(i16::to_le_bytes).collect();
        let (mut phdr, mut pbag, mut pgen) = (Vec::new(), Vec::new(), Vec::new());
        let (mut inst, mut ibag, mut igen) = (Vec::new(), Vec::new(), Vec::new());
        let word = |out: &mut Vec<u8>, own: &[u16]| {
            out.extend(own.iter().flat_map(|v| v.to_le_bytes()));
        };
        let bags = |own: &Vec<u8>| (own.len() / 4) as u16;
        for (i, (bank, program, name, parts)) in presets.iter().enumerate() {
            phdr.extend(named(name));
            word(&mut phdr, &[*program, *bank, bags(&pbag), 0, 0, 0, 0, 0, 0]);
            let at = bags(&pgen);
            word(&mut pbag, &[at, 0]);
            word(&mut pgen, &[41, i as u16]);
            inst.extend(named(name));
            word(&mut inst, &[bags(&ibag)]);
            // Gemeinsame Angaben: Schleife und halbe Sekunde Ausklang.
            let at = bags(&igen);
            word(&mut ibag, &[at, 0]);
            word(&mut igen, &[54, 1, 38, (-1200_i16) as u16]);
            for (soft, loud, tune, pan) in *parts {
                let at = bags(&igen);
                word(&mut ibag, &[at, 0]);
                word(
                    &mut igen,
                    &[
                        44,
                        u16::from_le_bytes([*soft, *loud]),
                        51,
                        *tune as u16,
                        17,
                        *pan as u16,
                        53,
                        0,
                    ],
                );
            }
        }
        phdr.extend(named("EOP"));
        word(&mut phdr, &[0, 0, bags(&pbag), 0, 0, 0, 0, 0, 0]);
        let end = bags(&pgen);
        word(&mut pbag, &[end, 0]);
        word(&mut pgen, &[0, 0]);
        inst.extend(named("EOI"));
        word(&mut inst, &[bags(&ibag)]);
        let end = bags(&igen);
        word(&mut ibag, &[end, 0]);
        word(&mut igen, &[0, 0]);
        let mut shdr = named("Rechteck");
        for v in [0_u32, 1000, 100, 900, 44_100] {
            shdr.extend(v.to_le_bytes());
        }
        // 441 Hz liegen 3,9 Cent über A4.
        shdr.extend([69, (-4_i8) as u8, 0, 0, 1, 0]);
        shdr.extend(named("EOS"));
        shdr.resize(92, 0);
        let list = |name: &[u8], parts: &[Vec<u8>]| {
            let mut own = name.to_vec();
            own.extend(parts.concat());
            chunk(b"LIST", &own)
        };
        let mut body = b"sfbk".to_vec();
        body.extend(list(b"INFO", &[chunk(b"INAM", b"Probe\0")]));
        body.extend(list(b"sdta", &[chunk(b"smpl", &wave)]));
        let tables = [
            chunk(b"phdr", &phdr),
            chunk(b"pbag", &pbag),
            chunk(b"pmod", &[0; 10]),
            chunk(b"pgen", &pgen),
            chunk(b"inst", &inst),
            chunk(b"ibag", &ibag),
            chunk(b"imod", &[0; 10]),
            chunk(b"igen", &igen),
            chunk(b"shdr", &shdr),
        ];
        body.extend(list(b"pdta", &tables));
        chunk(b"RIFF", &body)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn tones(bank: &Bank, program: u8, key: u8, velocity: u8) -> Vec<(Vec<f32>, f32)> {
        let all = bank.tones(program, (key, 0.), velocity, 24_000);
        all.map(|mut tone| {
            let pan = tone.pan;
            (std::iter::from_fn(|| tone.next(bank)).collect(), pan)
        })
        .collect()
    }
    /// Die Probe der übrigen Tests stammt aus diesem Schreiber.
    #[test]
    fn the_shared_probe_is_current() {
        let plain: &[sample::Part] = &[(0, 127, 0, 0)];
        let high: &[sample::Part] = &[(0, 127, 12, 0)];
        let own = sample::write(&[
            (0, 48, "Streicher", plain),
            (0, 45, "Pizzicato", high),
            (5, 3, "Hoch", high),
        ]);
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/probe.sf2"
        );
        if std::env::var_os("VELIN_WRITE_PROBE").is_some() {
            std::fs::write(path, &own).unwrap();
        }
        assert!(std::fs::read(path).unwrap() == own);
    }
    /// Nulldurchgänge nach oben je Sekunde.
    fn hertz(own: &[f32]) -> f64 {
        let up = own.windows(2).filter(|w| w[0] <= 0. && w[1] > 0.).count();
        up as f64 * 48_000. / own.len() as f64
    }
    #[test]
    fn presets_layers_and_pitch() {
        let folder = std::env::temp_dir().join(format!("velin-font-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("probe.sf2");
        let both: &[sample::Part] = &[(0, 127, 0, -500), (0, 127, 0, 500)];
        let layers: &[sample::Part] = &[(0, 63, 0, 0), (64, 127, 12, 0)];
        std::fs::write(
            &path,
            sample::write(&[
                (0, 48, "Streicher", layers),
                (0, 45, "Pizzicato", both),
                (3, 7, "Dritte", both),
            ]),
        )
        .unwrap();
        let font = Font::open(&path).unwrap();
        let names: Vec<_> = font
            .presets()
            .iter()
            .map(|p| (p.bank, p.program, &*p.name))
            .collect();
        assert_eq!(
            names,
            [(0, 45, "Pizzicato"), (0, 48, "Streicher"), (3, 7, "Dritte")]
        );
        assert_eq!(font.technique(3, 45, "").unwrap().name, "Pizzicato");
        assert_eq!(font.technique(0, 99, "dritt").unwrap().bank, 3);
        let bank = font.load(&[(48, (0, 48)), (45, (0, 45))]).unwrap();
        // Leise und laut wählen verschiedene Aufnahmen.
        let soft = tones(&bank, 48, 69, 40);
        let loud = tones(&bank, 48, 69, 100);
        assert_eq!((soft.len(), loud.len()), (1, 1));
        assert!((hertz(&soft[0].0[4800..24_000]) - 440.).abs() < 3.);
        assert!((hertz(&loud[0].0[4800..24_000]) - 880.).abs() < 3.);
        // Zwei Seiten klingen zusammen, nach dem Loslassen wird es still.
        let pair = tones(&bank, 45, 57, 100);
        assert_eq!(pair.iter().map(|p| p.1).collect::<Vec<_>>(), [-1., 1.]);
        assert!((hertz(&pair[0].0[4800..24_000]) - 220.).abs() < 3.);
        assert!((24_000..60_000).contains(&pair[0].0.len()));
        assert!(font.load(&[(1, (9, 9))]).is_none());
        let bytes = std::fs::read(&path).unwrap();
        for cut in [0, 11, 40, 300, bytes.len() / 2, bytes.len() - 60] {
            std::fs::write(&path, &bytes[..cut]).unwrap();
            // Abgeschnittene Dateien liefern nichts und stürzen nicht ab.
            if let Some(font) = Font::open(&path) {
                let _ = font.load(&[(0, (0, 48))]);
            }
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
    /// Verdichtete Aufnahmen, nur wo eine solche Datei schon vorhanden ist.
    #[test]
    fn packed_samples_sound() {
        let path = "/Applications/MuseScore 4.app/Contents/Resources/sound/MS Basic.sf3";
        let Some(font) = Font::open(Path::new(path)) else {
            return;
        };
        assert!(font.presets().len() > 100);
        let began = std::time::Instant::now();
        let bank = font.load(&[(0, (0, 0)), (40, (0, 40))]).unwrap();
        println!(
            "{} ms, {} Werte",
            began.elapsed().as_millis(),
            bank.data.len()
        );
        for program in [0, 40] {
            let all = tones(&bank, program, 69, 90);
            assert!(!all.is_empty());
            let own = &all[0].0;
            let level = (own[..24_000].iter().map(|x| x * x).sum::<f32>() / 24_000.).sqrt();
            println!("{program}: {} Schichten, {level}", all.len());
            assert!(level > 0.002, "{program} {level}");
        }
    }
}
