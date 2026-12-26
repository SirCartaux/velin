//! Vélins eigene Klänge. Jeder Satz enthält gestimmte Aufnahmen in bis zu vier
//! Lautstärken. Gelesen wird vor der Wiedergabe, im Audiothread liegen alle
//! Abtastwerte fertig bereit.
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use velin_playback::bend::Bend;
use velin_playback::{Note, RATE, Roll};

mod keys;
mod picked;
pub(crate) use picked::{Stroke, strokes};

const MAGIC: &[u8; 8] = b"VELSTR01";
/// Abtastrate der Aufnahmen.
const OWN: f64 = 44_100.;
/// Abtastwerte eines verdichteten Blocks.
const BLOCK: usize = 4096;
/// Frames zwischen zwei Schritten von Lautstärke, Farbe und Tonhöhe.
const STRIDE: u32 = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Held,
    Plucked,
    Short,
    Tremolo,
    /// Ausklang eines gehaltenen Tons.
    Tail,
    /// Gehalten mit Dämpfer.
    Muted,
    /// Gedämpfter Anschlag einer Saite, ihre leere Tonhöhe steht dabei.
    Dead,
    /// Geräusch des Fingers beim Loslassen.
    Lift,
}
const KINDS: usize = Kind::Lift as usize + 1;
#[derive(Clone, Copy, Debug)]
struct Take {
    kind: Kind,
    /// Lautstärke der Aufnahme, 0 ist die leiseste.
    layer: u8,
    /// Ohne Vibrato aufgenommen.
    plain: bool,
    /// Tonhöhe als MIDI-Zahl.
    root: f32,
    /// Saite ab der höchsten, 0 ohne Angabe.
    string: u8,
    /// Kanäle, einer oder zwei.
    wide: u8,
    /// Lage der Abtastwerte im Satz.
    start: usize,
    len: u32,
    /// Hier ist der Ton voll da.
    body: u32,
    /// Beginn und Länge der Schleife.
    cycle: Option<(u32, u32)>,
}
/// Ein Instrument oder eine Stimmgruppe.
#[derive(Debug, Default)]
pub struct Set {
    data: Vec<i16>,
    /// Nach Art und Schicht geordnet.
    takes: Vec<Take>,
    /// Beginn und Ende jeder Schicht, je Art hintereinander.
    layers: [[(u32, u32); LAYERS as usize]; KINDS],
}
impl Set {
    fn new(data: Vec<i16>, mut takes: Vec<Take>) -> Self {
        // Gleichrangige behalten ihre Reihenfolge aus der Datei.
        takes.sort_by_key(|t| (t.kind as usize, t.layer));
        let mut layers = [[(0, 0); LAYERS as usize]; KINDS];
        for (i, take) in (0_u32..).zip(&takes) {
            let own = &mut layers[take.kind as usize][usize::from(take.layer)];
            *own = (if own.1 == 0 { i } else { own.0 }, i + 1);
        }
        Self {
            data,
            takes,
            layers,
        }
    }
    fn layer(&self, kind: Kind, layer: u8) -> &[Take] {
        let (from, to) = self.layers[kind as usize][usize::from(layer)];
        &self.takes[from as usize..to as usize]
    }
    fn has(&self, kind: Kind) -> bool {
        self.layers[kind as usize].iter().any(|l| l.1 > 0)
    }
}
/// Aufnahme mit Lage und Größe ihres Kodes in der Datei.
type Packed = (Take, u64, u32);
/// Datei mit allen Sätzen. Erst `load` liest Klänge.
pub struct Library {
    path: PathBuf,
    base: u64,
    sets: Vec<(String, Vec<Packed>)>,
}
struct Bytes<'a>(&'a [u8]);
impl Bytes<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (own, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*own)
    }
    fn long(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
}
impl Library {
    /// Liest das Verzeichnis, bei fremdem Aufbau gibt es keine.
    #[must_use]
    pub fn open(path: &Path) -> Option<Self> {
        let mut file = File::open(path).ok()?;
        let mut front = [0; 12];
        file.read_exact(&mut front).ok()?;
        if &front[..8] != MAGIC {
            return None;
        }
        let size = u32::from_le_bytes(front[8..].try_into().ok()?);
        // Ein Verzeichnis ist klein, alles andere ist beschädigt.
        if size > 1 << 20 {
            return None;
        }
        let mut head = vec![0; size as usize];
        file.read_exact(&mut head).ok()?;
        let mut head = Bytes(&head);
        let mut sets = Vec::new();
        for _ in 0..head.long()? {
            let [size] = head.take()?;
            let (name, rest) = head.0.split_at_checked(size.into())?;
            head.0 = rest;
            let name = String::from_utf8(name.to_vec()).ok()?;
            let mut takes = Vec::new();
            for _ in 0..head.long()? {
                let [kind, layer, plain, mono] = head.take()?;
                let root = f32::from_le_bytes(head.take()?);
                let (len, body) = (head.long()?, head.long()?);
                let cycle = (head.long()?, head.long()?);
                let at = u64::from_le_bytes(head.take()?);
                let size = head.long()?;
                let kind = match kind {
                    0 => Kind::Held,
                    1 => Kind::Plucked,
                    2 => Kind::Short,
                    3 => Kind::Tremolo,
                    4 => Kind::Tail,
                    5 => Kind::Muted,
                    6 => Kind::Dead,
                    7 => Kind::Lift,
                    _ => return None,
                };
                let whole = u64::from(cycle.0) + u64::from(cycle.1) <= u64::from(len);
                // Kein Ton dauert länger als eine Minute.
                if !whole
                    || layer >= LAYERS
                    || body > len
                    || len > 60 * 44_100
                    || !(0. ..=140.).contains(&root)
                {
                    return None;
                }
                let take = Take {
                    kind,
                    layer,
                    plain: plain > 0,
                    string: if kind == Kind::Plucked { plain } else { 0 },
                    wide: if mono > 0 { 1 } else { 2 },
                    root,
                    start: 0,
                    len,
                    body,
                    cycle: Some(cycle).filter(|c| c.1 > 1),
                };
                takes.push((take, at, size));
            }
            sets.push((name, takes));
        }
        Some(Self {
            path: path.to_owned(),
            base: 12 + u64::from(size),
            sets,
        })
    }
    /// Entpackt einen Satz auf mehreren Kernen.
    #[must_use]
    pub fn load(&self, name: &str) -> Option<Set> {
        let own = &self.sets.iter().find(|s| s.0 == name)?.1;
        let mut takes: Vec<Take> = own.iter().map(|t| t.0).collect();
        let mut whole = 0;
        for take in &mut takes {
            take.start = whole;
            whole += usize::from(take.wide) * take.len as usize;
        }
        let mut data = vec![0; whole];
        let mut parts = Vec::new();
        let mut rest = &mut data[..];
        for (take, at, size) in own {
            let wide = usize::from(take.wide);
            let (own, more) = rest.split_at_mut(wide * take.len as usize);
            rest = more;
            parts.push((own, *at, *size, wide));
        }
        let crew = std::thread::available_parallelism().map_or(2, |n| n.get().min(6));
        let mut piles: Vec<Vec<_>> = (0..crew).map(|_| Vec::new()).collect();
        for (i, part) in parts.into_iter().enumerate() {
            piles[i % crew].push(part);
        }
        let good = std::thread::scope(|scope| {
            let crew: Vec<_> = piles
                .into_iter()
                .map(|pile| {
                    scope.spawn(move || {
                        let mut file = File::open(&self.path).ok()?;
                        let mut code = Vec::new();
                        for (out, at, size, wide) in pile {
                            file.seek(SeekFrom::Start(self.base + at)).ok()?;
                            code.clear();
                            file.by_ref()
                                .take(size.into())
                                .read_to_end(&mut code)
                                .ok()?;
                            if wide == 1 {
                                single(&code, out)?;
                            } else {
                                unpack(&code, out)?;
                            }
                        }
                        Some(())
                    })
                })
                .collect();
            crew.into_iter().all(|c| matches!(c.join(), Ok(Some(()))))
        });
        good.then(|| Set::new(data, takes))
    }
    /// Ob es einen Satz gibt.
    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.sets.iter().any(|s| s.0 == name)
    }
}
/// Entpackt eine Aufnahme mit einem Kanal.
fn single(mut code: &[u8], out: &mut [i16]) -> Option<()> {
    let mut own = [0; BLOCK];
    for part in out.chunks_mut(BLOCK) {
        let own = &mut own[..part.len()];
        code = block(code, own)?;
        for (to, value) in part.iter_mut().zip(own) {
            *to = *value as i16;
        }
    }
    Some(())
}
/// Entpackt Mitte und Seite einer Aufnahme.
fn unpack(mut code: &[u8], out: &mut [i16]) -> Option<()> {
    let (mut mid, mut side) = ([0; BLOCK], [0; BLOCK]);
    for part in out.chunks_mut(2 * BLOCK) {
        let count = part.len() / 2;
        code = block(code, &mut mid[..count])?;
        code = block(code, &mut side[..count])?;
        for (pair, (m, s)) in part
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(mid.iter().zip(&side))
        {
            // Die Seite trägt das Bit, das der Mitte beim Halbieren fehlt.
            let right = m - (s >> 1);
            *pair = [(right + s) as i16, right as i16];
        }
    }
    Some(())
}
/// Ein Block: fester Prädiktor und Rice-Kode, dahinter folgt der Rest.
fn block<'a>(code: &'a [u8], out: &mut [i32]) -> Option<&'a [u8]> {
    let (head, rest) = code.split_first_chunk::<6>()?;
    let (order, low) = (head[0], u32::from(head[1]));
    let size = u32::from_le_bytes(head[2..].try_into().ok()?) as usize;
    let (own, rest) = rest.split_at_checked(size)?;
    if low > 24 {
        return None;
    }
    let (mut window, mut bits, mut at) = (0_u64, 0_u32, 0_usize);
    let mut fill = |window: &mut u64, bits: &mut u32| {
        while *bits <= 56 {
            let next = own.get(at).copied().unwrap_or(0);
            *window |= u64::from(next) << (56 - *bits);
            *bits += 8;
            at += 1;
        }
        at <= own.len() + 8
    };
    let (mut a, mut b, mut c) = (0_i32, 0_i32, 0_i32);
    for value in out {
        let mut high = 0_u32;
        loop {
            if !fill(&mut window, &mut bits) {
                return None;
            }
            let ones = window.leading_ones().min(bits);
            high = high.checked_add(ones)?;
            window = window.checked_shl(ones).unwrap_or(0);
            bits -= ones;
            if bits > 0 {
                break;
            }
        }
        window <<= 1;
        bits -= 1;
        if !fill(&mut window, &mut bits) || high > 1 << 20 {
            return None;
        }
        let tail = if low == 0 {
            0
        } else {
            (window >> (64 - low)) as u32
        };
        window <<= low;
        bits -= low;
        let whole = high << low | tail;
        let rest = (whole >> 1) as i32 ^ -((whole & 1) as i32);
        // Differenzen der Ordnung 0 bis 3 wieder aufsummieren.
        let next = match order {
            0 => rest,
            1 => rest.wrapping_add(a),
            2 => rest.wrapping_add(a.wrapping_mul(2)).wrapping_sub(b),
            3 => rest
                .wrapping_add(a.wrapping_mul(3))
                .wrapping_sub(b.wrapping_mul(3))
                .wrapping_add(c),
            _ => return None,
        };
        (a, b, c) = (next, a, b);
        *value = next;
    }
    Some(rest)
}

/// Höchstens so viele Lautstärken hat ein Ton.
const LAYERS: u8 = 4;
/// Der Anschlag bestimmt Auswahl, Verlauf und Ausklang einer Aufnahme.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Attack {
    Bow,
    Wind,
    Guitar,
    TwelveString,
    Piano,
    Harp,
    Marimba,
    Xylophone,
    Glockenspiel,
}
impl Attack {
    #[must_use]
    pub const fn guitar(self) -> bool {
        matches!(self, Self::Guitar | Self::TwelveString)
    }
}

/// Wie ein Zug seine Aufnahmen spielt.
#[derive(Clone, Debug)]
pub struct Seat {
    pub channel: u16,
    pub set: Arc<Set>,
    /// Pult hinter anderen mit demselben Satz. Es nimmt benachbarte
    /// Aufnahmen, damit gleiche Töne nicht aus derselben Quelle kommen.
    pub desk: u8,
    /// Eine Gruppe blendet zwischen den Schichten, ein Einzelner wechselt.
    pub group: bool,
    pub attack: Attack,
    /// Der wievielte von wie vielen Spielern, die zusammen eine Gruppe sind.
    pub place: (u8, u8),
    /// Eigener Pegel neben den anderen Instrumenten.
    pub gain: f32,
}
/// Zufall ohne Zustand, für kleine Unterschiede zwischen den Tönen.
fn chance(seed: u64) -> f64 {
    let mut x = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ x >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ x >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ x >> 31) >> 11) as f64 / (1_u64 << 53) as f64
}
fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
/// Eine klingende Aufnahme.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bowed {
    start: usize,
    wide: usize,
    len: f64,
    cycle: Option<(f64, f64)>,
    at: f64,
    base: f64,
    step: f64,
    age: u32,
    /// Frames bis zum Loslassen.
    hold: u64,
    whole: u64,
    rise: u32,
    /// Frames des Ausblendens und wie weit es ist.
    fall: u32,
    gone: u32,
    /// Lautstärke zu Beginn und an vier Stellen des Tons.
    course: [f32; 5],
    settle: Option<f32>,
    /// Welche von wie vielen Schichten das ist.
    layer: u8,
    layers: u8,
    /// Klingt allein, ohne Überblendung mit den anderen.
    alone: bool,
    group: bool,
    /// Vibrato: Schwingungen je Frame, Phase und größter Ausschlag.
    speed: f32,
    phase: f32,
    depth: f32,
    gain: f32,
    /// Anteil links und rechts.
    sides: [f32; 2],
    /// Jetziger Pegel, sein Zuwachs je Frame und der Anteil der Höhen.
    level: f32,
    grow: f32,
    shine: f32,
    /// Fester Anteil der Höhen neben dem der Lautstärke.
    tilt: f32,
    /// Mehr oder weniger Druck beim Ansetzen, klingt nach 110 ms ab.
    touch: f32,
    low: [f32; 2],
    /// Setzt einen Bogen fort, ohne neuen Strich.
    joined: bool,
    glide: f32,
    curve: Option<Bend>,
}
/// Schicht zu einer Lautstärke, dazwischen mischen sich zwei. Eine Gruppe
/// blendet weich, ein Einzelner wechselt fast.
fn mixed(force: f32, layers: u8, group: bool) -> f32 {
    let wide = if group { 0.42 } else { 0.14 };
    let step = |middle: f32| ease((force - middle) / wide + 0.5);
    match layers {
        0 | 1 => 0.,
        2 => step(0.59),
        3 => step(0.42) + step(0.72),
        _ => step(0.34) + step(0.55) + step(0.78),
    }
}
/// Lautstärke, bei der eine Schicht aufgenommen wurde.
fn natural(layer: u8, layers: u8) -> f32 {
    let part = f32::from(layer) / f32::from(layers.max(2) - 1);
    if layers < 2 { 0.6 } else { 0.32 + 0.5 * part }
}
impl Bowed {
    /// Lautstärke an der jetzigen Stelle zwischen 0 und 1.
    fn force(&self) -> f32 {
        if let Some(settle) = self.settle {
            let part = self.age as f32 / (0.12 * RATE as f32);
            return self.course[0] + (settle - self.course[0]) * ease(part);
        }
        if self.whole == u64::MAX || self.hold == 0 {
            return self.course[if self.hold == 0 { 4 } else { 0 }];
        }
        let part = 4. * (self.whole - self.hold) as f32 / self.whole.max(1) as f32;
        let i = (part as usize).min(3);
        let (a, b) = (self.course[i], self.course[i + 1]);
        a + (b - a) * (part - i as f32).min(1.)
    }
    /// Pegel und Glanz für eine Lautstärke.
    fn tint(&self, force: f32) -> (f32, f32) {
        let share = if self.alone {
            1.
        } else {
            let far = mixed(force, self.layers, self.group) - f32::from(self.layer);
            (far.abs().min(1.) * std::f32::consts::FRAC_PI_2).cos()
        };
        // Leiser gespielt klingt ein Streicher auch dunkler.
        let usual = natural(self.layer, self.layers);
        let shine = 10f32.powf((force - usual) * 14. / 20.).clamp(0.3, 1.35);
        (self.gain * share * force.powf(1.7), shine * self.tilt)
    }
    fn pitch(&self) -> f64 {
        let mut by = f64::from(self.glide);
        if by != 0. && self.whole < u64::MAX {
            by *= (self.whole - self.hold) as f64 / self.whole.max(1) as f64;
        }
        if let Some(bend) = self.curve
            && self.whole < u64::MAX
        {
            by += bend.at((self.whole - self.hold) as f64 / self.whole.max(1) as f64) / 100.;
        }
        by += f64::from(self.sway());
        2f64.powf(by / 12.)
    }
    /// Ausschlag des Vibratos in Halbtönen. Es beginnt erst im Ton, wächst
    /// mit der Lautstärke und schwankt wie eine Hand.
    fn sway(&self) -> f32 {
        if self.depth == 0. {
            return 0.;
        }
        let rate = RATE as f32;
        let age = self.age as f32;
        // Unter einem Bogen schwingt die Hand weiter.
        let late = if self.joined { 0.03 } else { 0.16 };
        let grown = ease((age / rate - late) / 0.45);
        // Tiefe und Geschwindigkeit schwanken unabhängig. Modulation der
        // Phase hält den Verlauf auch bei langen Halteketten stetig.
        let drift = 1. + 0.16 * (age * 4.1 / rate + self.phase).sin();
        let phase = self.phase + 0.34 * (age * 5.3 / rate + self.phase).sin();
        let turn = std::f32::consts::TAU * self.speed * age + phase;
        self.depth * grown * drift * (0.55 + 0.6 * self.force()) * turn.sin()
    }
    pub fn release(&mut self) {
        self.course[4] = self.force();
        self.hold = 0;
    }
    /// Pegel, sobald der Ton losgelassen ist.
    pub fn released(&self) -> Option<f32> {
        (self.hold == 0).then_some(self.level)
    }
    /// Nächstes Frame, am Schluss des Tons keines.
    pub fn next(&mut self, set: &Set) -> Option<[f32; 2]> {
        if self.at >= self.len || self.gone >= self.fall {
            return None;
        }
        if self.age.is_multiple_of(STRIDE) {
            let (mut level, mut shine) = self.tint(self.force());
            const CONTACT: u32 = RATE * 110 / 1000;
            if self.touch != 0. && self.age < CONTACT {
                let pressure = self.touch * ease(1. - self.age as f32 / CONTACT as f32);
                level *= 1. + 0.4 * pressure;
                shine *= 1. + pressure;
            }
            // Ziel ist der Pegel am Ende dieses Schritts.
            let ahead = self.age + STRIDE;
            if ahead < self.rise {
                // Weich beginnen und weich ankommen, nie mit einem Ruck.
                level *= ease(ahead as f32 / self.rise as f32);
            }
            if self.hold == 0 {
                let part = (self.gone + STRIDE).min(self.fall) as f32 / self.fall as f32;
                level *= (part * std::f32::consts::FRAC_PI_2).cos();
            }
            if self.age == 0 && self.rise == 0 {
                self.level = level;
            }
            self.grow = (level - self.level) / STRIDE as f32;
            self.shine = shine;
            self.step = self.base * self.pitch();
        }
        self.age += 1;
        self.level += self.grow;
        if self.hold == 0 {
            self.gone += 1;
        } else {
            self.hold -= 1;
        }
        let whole = self.at as usize;
        let part = (self.at - whole as f64) as f32;
        // Hinter dem Schleifenende stehen die ersten Werte der Schleife.
        let read = |i: usize| -> [f32; 2] {
            let at = self.start + self.wide * i.min(self.len as usize - 1);
            [
                f32::from(set.data[at]),
                f32::from(set.data[at + self.wide - 1]),
            ]
        };
        let near = [
            read(whole.saturating_sub(1)),
            read(whole),
            read(whole + 1),
            read(whole + 2),
        ];
        self.at += self.step;
        if let Some((end, length)) = self.cycle {
            while self.at >= end {
                self.at -= length;
            }
        }
        let gain = self.level / 32768.;
        Some(std::array::from_fn(|side| {
            let [before, a, b, c] = near.map(|v| v[side]);
            let slope = 0.5 * (b - before);
            let bow = before - 2.5 * a + 2. * b - 0.5 * c;
            let turn = 0.5 * (c - before) + 1.5 * (a - b);
            let value = ((turn * part + bow) * part + slope) * part + a;
            let low = &mut self.low[side];
            *low += (value - *low) * 0.25;
            (*low + (value - *low) * self.shine) * gain * self.sides[side]
        }))
    }
}
/// Ein Ton, sein Beginn und wohin er im Satz gehört.
pub(crate) struct Part {
    pub start: u64,
    pub tone: Bowed,
}
/// Spiel mit Dämpfer, bei der Trompete ist er ein eigenes Programm.
pub(crate) fn damped(note: &Note) -> bool {
    note.color.muted || note.color.program == Some(59)
}
impl Seat {
    /// Ob es eigene Aufnahmen mit Dämpfer gibt.
    pub(crate) fn mutes(&self) -> bool {
        self.set.has(Kind::Muted)
    }
    /// Aufnahme für einen Ton. `turn` wechselt zwischen den Fassungen.
    fn pick(&self, kind: Kind, layer: u8, key: f64, turn: usize) -> Option<&Take> {
        let far = |t: &Take| (f64::from(t.root) - key).abs();
        let own = |layer: u8| self.set.layer(kind, layer).iter();
        // Manche Lagen gibt es nicht in jeder Schicht, dann zählt der Weg.
        let nearest = |layer| own(layer).map(far).min_by(f64::total_cmp);
        let cost = |l: u8| Some(nearest(l)? + 4. * f64::from(l.abs_diff(layer)));
        let found = (0..LAYERS).filter_map(|l| Some((l, cost(l)?)));
        let (layer, _) = found.min_by(|a, b| a.1.total_cmp(&b.1))?;
        let first = nearest(layer)?;
        // Ein Ausklang gehört zu seinem Ton, dort zählt nur die Nähe.
        let desk = match kind {
            Kind::Tail => 0,
            Kind::Muted => usize::from(self.desk.min(1)),
            _ => usize::from(self.desk),
        };
        if matches!(kind, Kind::Plucked | Kind::Short) {
            // Kurze Töne wechseln auch zur Nachbarstufe.
            let near = |t: &&Take| far(t) <= first.max(2.2);
            let count = own(layer).filter(near).count();
            return own(layer).filter(near).nth((turn + desk) % count.max(1));
        }
        let mut best = own(layer).min_by(|a, b| far(a).total_cmp(&far(b)))?;
        for _ in 0..desk {
            // Die nächstfernere Stufe, solange sie noch natürlich klingt.
            let next = own(layer)
                .filter(|t| far(t) > far(best) && far(t) < 4.6 && (t.root - best.root).abs() > 0.6);
            match next.min_by(|a, b| far(a).total_cmp(&far(b))) {
                Some(next) => best = next,
                None => break,
            }
        }
        Some(best)
    }
    /// Stimmen eines Tons. `lead` begrenzt, wie früh der Bogen ansetzt.
    pub(crate) fn parts(
        &self,
        note: &Note,
        offset: f64,
        lead: u64,
        turn: usize,
        emit: &mut dyn FnMut(Part),
    ) {
        if self.attack.guitar() {
            let stroke = Stroke {
                turn,
                ..Stroke::default()
            };
            return self.pluck(note, offset, stroke, emit);
        }
        let rate = f64::from(RATE);
        let blown = self.attack == Attack::Wind;
        if !blown && self.attack != Attack::Bow {
            return self.strike(note, offset, turn, emit);
        }
        let bow = note.bow;
        let key = f64::from(note.midi) + offset;
        let has = |kind| self.set.has(kind);
        // Ohne eigenes Tremolo erklingt jeder Anschlag für sich.
        let rolls = has(Kind::Tremolo);
        let end = match bow.roll {
            Roll::Rest if rolls => return,
            Roll::First(length) if rolls => note.start + length,
            _ => note.end,
        };
        let hold = if end == u64::MAX {
            end
        } else {
            end.saturating_sub(note.start).max(1)
        };
        let long = hold as f64 / rate;
        let force = |v: u8| f32::from(v) / 127.;
        let mut course = [force(note.velocity); 5];
        for (own, v) in course[1..].iter_mut().zip(bow.course) {
            if v > 0 {
                *own = force(v);
            }
        }
        let kind = match note.color.program {
            _ if damped(note) && self.mutes() => Kind::Muted,
            Some(45) if has(Kind::Plucked) => Kind::Plucked,
            Some(44) if has(Kind::Tremolo) => Kind::Tremolo,
            _ if matches!(bow.roll, Roll::First(_)) && has(Kind::Tremolo) => Kind::Tremolo,
            _ if has(Kind::Short)
                && note.glide == 0
                && note.bend.is_none()
                && !bow.from
                && !bow.to
                // Bläser stoßen schnelle Töne nur an, kurz spielen sie auf Wunsch.
                && (bow.short && long < 0.4 || long < 0.13 && !blown) =>
            {
                Kind::Short
            }
            _ => Kind::Held,
        };
        let (place, mates) = self.place;
        let who = u64::from(self.desk) << 50 ^ u64::from(place) << 56;
        let seed = note.start ^ u64::from(note.midi) << 40 ^ who;
        let wide = if mates > 1 { 0.14 } else { 0.06 };
        let detune = (chance(seed) - 0.5) * if self.group { 0.04 } else { wide };
        // Mitspieler sitzen nebeneinander und setzen nie ganz zugleich ein.
        let side = if mates > 1 {
            0.7 * f32::from(place) / f32::from(mates - 1) - 0.35
        } else {
            0.
        };
        let late = if place > 0 {
            (chance(seed ^ 11) * 0.022 * rate) as u64
        } else {
            0
        };
        let share = self.gain / f32::from(mates.max(1)).powf(0.55);
        let layers = |kind: Kind| {
            let mut own = self.set.layers[kind as usize].iter();
            own.rposition(|l| l.1 > 0).map_or(1, |l| l as u8 + 1)
        };
        let count = layers(kind);
        let plain = |take: &Take, gain: f32| Bowed {
            start: take.start,
            wide: take.wide.into(),
            len: f64::from(take.len),
            cycle: take.cycle.map(|c| (f64::from(c.0 + c.1), f64::from(c.1))),
            at: 0.,
            base: OWN / rate * 2f64.powf((key + detune - f64::from(take.root)) / 12.),
            step: 0.,
            age: 0,
            hold,
            whole: hold,
            rise: 0,
            fall: (0.09 * rate) as u32,
            gone: 0,
            course,
            settle: (note.settle < note.velocity).then(|| force(note.settle)),
            layer: take.layer,
            layers: count,
            alone: true,
            group: self.group,
            speed: ((5.2 + 0.9 * chance(seed ^ 3)) / rate) as f32,
            phase: (chance(seed ^ 5) * std::f64::consts::TAU) as f32,
            depth: if take.plain && kind == Kind::Held && note.bend.is_none() {
                // Tiefe Saiten schwingen weniger aus, kurze Töne kaum.
                let deep = ((key - 28.) / 40.).clamp(0.35, 1.);
                let deep = if blown { 0.5 } else { deep };
                (0.2 * deep * ((long - 0.15) / 0.5).clamp(0., 1.)) as f32
            } else {
                0.
            },
            gain: gain * share,
            sides: [1. - side, 1. + side],
            level: 0.,
            grow: 0.,
            shine: 1.,
            tilt: 1.,
            touch: 0.,
            low: [0.; 2],
            joined: false,
            glide: f32::from(note.glide),
            curve: note.bend,
        };
        let top = course.iter().copied().fold(0., f32::max);
        let floor = course
            .iter()
            .copied()
            .chain([force(note.settle)])
            .fold(1., f32::min);
        let firm =
            bow.accent || note.velocity > bow.course[0].saturating_add(14) && bow.course[0] > 0;
        // Strichwechsel bzw. Zungenstoß. Gleicher Notentext erhält bei
        // jedem Durchlauf dieselbe Folge von Ansätzen. Kein Zeitversatz
        // im Notenplan, kein neuer Ansatz unter einem Bindebogen.
        let alternate = if turn.is_multiple_of(2) { -1. } else { 1. };
        let contact = if bow.from || firm {
            0.
        } else {
            0.085 * alternate + 0.12 * (chance(seed ^ 13) - 0.5)
        };
        let main = |count: u8, force: f32| mixed(force, count, self.group).round() as u8;
        if matches!(kind, Kind::Plucked | Kind::Short) {
            let Some(take) = self.pick(kind, main(count, course[0]), key, turn) else {
                return;
            };
            // Gezupftes trägt durch seinen harten Beginn von selbst.
            let gain = if kind == Kind::Plucked { 0.6 } else { 0.9 };
            let mut tone = plain(take, gain);
            tone.course = [course[0]; 5];
            tone.touch = contact as f32;
            // Ein kurzer Strich klingt frei aus, Gezupftes dämpft erst spät.
            tone.fall = (rate
                * if kind == Kind::Plucked {
                    0.45
                } else {
                    (0.65 * long).clamp(0.055, 0.16)
                }) as u32;
            if kind == Kind::Short {
                let least = if blown { 0.05 } else { 0.1 };
                tone.hold = hold.max((least * rate) as u64);
                tone.whole = tone.hold;
                if blown {
                    // Die Luft endet mit der Zunge, und kein Punkt verlangt Schärfe.
                    tone.fall = (0.08 * rate) as u32;
                    tone.gain *= 0.85;
                    tone.tilt = 0.45;
                }
            }
            emit(Part {
                start: note.start + late,
                tone,
            });
            return;
        }
        // Ein Bogen verbindet Töne verschiedener Höhe ohne neuen Strich.
        let span = [floor, top].map(|f| mixed(f, count, self.group));
        let (least, most) = (span[0].floor() as u8, span[1].ceil() as u8);
        // Fehlt eine Schicht in dieser Lage, klingt die nächste allein.
        let whole = (least..=most).all(|l| {
            let own = self.pick(kind, l, key, turn);
            own.is_some_and(|t| t.layer == l)
        });
        let (least, most) = if whole {
            (least, most)
        } else {
            let one = main(count, course[0].max(course[2]));
            (one, one)
        };
        for layer in least..=most {
            let Some(take) = self.pick(kind, layer, key, turn) else {
                continue;
            };
            let mut tone = plain(take, 1.);
            tone.alone = !whole;
            tone.touch = contact as f32;
            let mut start = note.start + late;
            let body = f64::from(take.body);
            let mut swell = 0;
            if bow.from {
                // Mitten im klingenden Ton beginnen, nie an derselben Stelle.
                let room = f64::from(take.cycle.map_or(take.len, |c| c.0)) - body;
                let skip = body + chance(seed ^ 7) * room.clamp(0., 0.5 * OWN);
                tone.at = skip.min(tone.len - 8.).max(0.);
                // Die Höhe springt, doch der neue Ton blüht erst auf. In einer
                // Gruppe greifen nie alle im selben Moment.
                let time: f64 = match (blown, self.group) {
                    // Klappen und Ventile wechseln schneller als ein Finger.
                    (true, _) => 0.055,
                    (_, true) => 0.14,
                    _ => 0.085,
                };
                tone.rise = (time.min(0.4 * long) * rate) as u32;
                tone.joined = true;
            } else if blown {
                // Der aufgenommene Ansatz trägt den Ton, schnelle Töne
                // beginnen näher an seinem Ende.
                let own = body / OWN;
                let limit = (0.4 * long).clamp(0.04, 0.15);
                let time = own.min(limit) * if firm { 1. } else { 0.92 - 0.55 * contact };
                tone.at = (body - time * OWN).max(0.);
                // Beim Kürzen mitten im Ansatz weich einblenden. Bei
                // Akzenten die aufgenommene Zunge deutlich stehen lassen.
                let rise = if firm {
                    0.008_f64.min(time)
                } else if limit < own {
                    0.7 * time
                } else {
                    0.04_f64.min(time)
                };
                tone.rise = (rise * rate) as u32;
                swell = (time * rate) as u32;
            } else {
                // Der Bogen setzt weich an, leise langsamer als laut. Nur ein
                // Akzent zeigt den harten Beginn der Aufnahme.
                let slowest = if self.group { 0.24 } else { 0.17 };
                let strong = f64::from(course[0]);
                let time = (0.35 * long).clamp(0.05, slowest) * (1.25 - 0.5 * strong);
                let time = if firm {
                    0.3 * time
                } else {
                    time * (1. - contact)
                };
                tone.at = (body - time * OWN).max(0.);
                tone.rise = (time * rate) as u32;
            }
            // Das Ohr hört den Einsatz erst mitten im Anstieg.
            let early = u64::from(tone.rise.max(swell)) * 2 / 5;
            let early = early.min(start.saturating_sub(lead));
            start -= early;
            if hold < u64::MAX {
                tone.hold += early;
                tone.whole += early;
            }
            let tongued = blown && !bow.to && hold < u64::MAX;
            let close = 0.07_f64.min(0.4 * long);
            // Auf einem kurzen, abgesetzten Strich nimmt die Hand
            // vor dem Strichwechsel den Druck von der Saite.
            let separate = !blown && !bow.to && kind == Kind::Held && long < 0.65;
            let detach = f64::from(ease(((0.65 - long) / 0.35) as f32));
            let lift = (0.31 * long).clamp(0.035, 0.11);
            let shut = if tongued {
                (0.6 * close * rate) as u64
            } else if separate {
                (detach * 0.58 * lift * rate) as u64
            } else {
                0
            };
            tone.hold = tone.hold.saturating_sub(shut).max(1);
            tone.whole = tone.hold;
            // Den Raum einer Gruppe füllt der erste Spieler für alle.
            let ends = hold < u64::MAX && kind == Kind::Held && note.glide == 0 && place == 0;
            let tail = self.pick(Kind::Tail, take.layer, f64::from(take.root), 0);
            tone.fall = (rate
                * match (bow.to, &tail) {
                    // Unter dem Bogen löst der nächste Ton diesen ab.
                    (true, _) if blown => 0.055_f64.min(0.4 * long),
                    (true, _) => if self.group { 0.13_f64 } else { 0.08 }.min(0.4 * long),
                    // Die Zunge schließt den Ton, bevor der nächste anspricht.
                    (false, _) if tongued => close,
                    (false, _) if separate => {
                        let free = if ends && tail.is_some() { 0.11 } else { 0.2 };
                        lift * detach + free * (1. - detach)
                    }
                    // Der aufgenommene Ausklang löst den gehaltenen Ton ab.
                    (false, Some(_)) if ends => 0.11,
                    _ => 0.2,
                }) as u32;
            if let Some(tail) = tail.filter(|_| ends) {
                // Auch unter dem Bogen klingt der alte Ton leise im Raum nach.
                let gain = if bow.to {
                    0.25 * (long / 0.3).min(1.) as f32
                } else if blown {
                    // Ein kurzer Ton füllt den Raum kaum, sonst häufen sich Läufe.
                    0.4 * (long / 0.7).min(1.) as f32
                } else {
                    0.8 * ease((long / 0.65) as f32)
                } * f32::from(mates.max(1)).sqrt();
                let mut last = plain(tail, gain);
                last.alone = !whole;
                last.course = [tone.settle.unwrap_or(course[4]); 5];
                last.settle = None;
                last.hold = u64::MAX;
                last.whole = u64::MAX;
                last.rise = (0.05 * rate) as u32;
                emit(Part {
                    start: end - shut.min(end),
                    tone: last,
                });
            }
            emit(Part { start, tone });
        }
        // Ein kräftiger oder schneller Strich braucht ein deutliches Kratzen.
        let bite = if firm {
            0.6
        } else if long < 0.3 && kind == Kind::Held {
            0.2
        } else {
            0.
        };
        if bite > 0.
            && !blown
            && !bow.from
            && let Some(take) =
                self.pick(Kind::Short, main(layers(Kind::Short), course[0]), key, turn)
        {
            let mut tone = plain(take, bite);
            tone.layers = layers(Kind::Short);
            tone.course = [course[0]; 5];
            tone.settle = None;
            tone.rise = if firm { 0 } else { (0.02 * rate) as u32 };
            // Das kurze Anstrichgeräusch soll keinen zweiten Ton tragen.
            tone.hold = tone.hold.min((0.055 * rate) as u64);
            tone.fall = (0.075 * rate) as u32;
            tone.touch = contact as f32;
            emit(Part {
                start: note.start,
                tone,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Desk, Player, Sounds};
    use velin_playback::{Bow, Timeline};

    /// Reine Töne, mit `scripts/strings/probe.py` gepackt.
    fn probe() -> Library {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/probe-strings.bank"
        );
        Library::open(Path::new(path)).unwrap()
    }
    fn seat(desk: u8) -> Seat {
        Seat {
            channel: 0,
            set: Arc::new(probe().load("probe").unwrap()),
            desk,
            group: false,
            attack: Attack::Bow,
            place: (0, 1),
            gain: 1.,
        }
    }
    fn note(start: u64, end: u64, midi: u8, bow: Bow) -> Note {
        Note {
            start,
            end,
            midi,
            velocity: 100,
            settle: 100,
            channel: 0,
            staff: 0,
            rings: false,
            glide: 0,
            bend: None,
            color: velin_playback::Color::default(),
            bow,
            pick: velin_playback::Pick::default(),
        }
    }
    fn play(notes: Vec<Note>, block: usize) -> Vec<f32> {
        let end = notes.iter().map(|n| n.end).max().unwrap();
        let line = Timeline {
            notes,
            end,
            ..Timeline::default()
        };
        let sounds = Sounds {
            seats: vec![seat(0)],
            programs: vec![40],
            ..Sounds::default()
        };
        let mut player = Player::with(line, Arc::new(Desk::new(&[[1.; 2]; 3])), sounds);
        let mut sound = vec![0.; 2 * (end as usize + 24_000)];
        for part in sound.chunks_mut(2 * block) {
            player.render(part);
        }
        sound
    }
    fn level(sound: &[f32], from: usize, to: usize) -> f32 {
        let part = &sound[2 * from..2 * to];
        (part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32).sqrt()
    }
    /// Schwingungen je Sekunde im linken Kanal.
    fn hertz(sound: &[f32], from: usize, to: usize) -> f64 {
        let left: Vec<f32> = sound[2 * from..2 * to].iter().step_by(2).copied().collect();
        let up = left.windows(2).filter(|w| w[0] <= 0. && w[1] > 0.).count();
        up as f64 * 48_000. / left.len() as f64
    }
    fn calm(sound: &[f32]) -> f32 {
        let far = sound.windows(3).map(|w| (w[2] - w[0]).abs());
        far.fold(0., f32::max)
    }
    #[test]
    fn a_slur_joins_two_notes_without_a_gap() {
        let bow = |from, to| Bow {
            from,
            to,
            ..Bow::default()
        };
        let tied = play(
            vec![
                note(0, 48_000, 60, bow(false, true)),
                note(48_000, 96_000, 64, bow(true, false)),
            ],
            512,
        );
        let apart = play(
            vec![
                note(0, 36_000, 60, Bow::default()),
                note(48_000, 96_000, 64, Bow::default()),
            ],
            512,
        );
        let lowest = |sound: &[f32]| {
            let steps = (40_000..52_000).step_by(480);
            let all = steps.map(|at| level(sound, at, at + 960));
            all.fold(f32::MAX, f32::min) / level(sound, 24_000, 36_000)
        };
        assert!(lowest(&tied) > 0.5, "{}", lowest(&tied));
        assert!(lowest(&apart) < 0.4, "{}", lowest(&apart));
        // Beide Tonhöhen stimmen, dazwischen liegt kein Knacken.
        assert!((hertz(&tied, 20_000, 44_000) - 261.6).abs() < 3.);
        assert!((hertz(&tied, 60_000, 84_000) - 329.6).abs() < 3.);
        // Die Höhe springt sofort, nichts gleitet herüber.
        assert!((hertz(&tied, 50_400, 54_000) - 329.6).abs() < 14.);
        assert!((hertz(&tied, 44_300, 47_900) - 261.6).abs() < 14.);
        assert!(calm(&tied) < 0.1, "{}", calm(&tied));
    }
    /// Zwei Bläser einer Gruppe treffen denselben Ton, aber nie gleich.
    #[test]
    fn players_of_a_section_differ() {
        let play = |place: u8| {
            let mut own = seat(0);
            own.attack = Attack::Wind;
            own.place = (place, 2);
            let mut parts = Vec::new();
            own.parts(
                &note(24_000, 96_000, 60, Bow::default()),
                0.,
                0,
                1,
                &mut |p| {
                    parts.push(p);
                },
            );
            let held = parts.into_iter().find(|p| p.tone.cycle.is_some()).unwrap();
            let set = own.set.clone();
            let mut tone = held.tone;
            let sound: Vec<_> = (0..40_000).filter_map(|_| tone.next(&set)).collect();
            (held.start, sound)
        };
        let (one, two) = (play(0), play(1));
        assert_ne!(one.0, two.0);
        assert!(one.0.abs_diff(two.0) < 2_400);
        for (_, sound) in [&one, &two] {
            let flat: Vec<f32> = sound.iter().flatten().copied().collect();
            assert!((hertz(&flat, 10_000, 34_000) - 261.6).abs() < 3.);
        }
        // Der eine sitzt links, der andere rechts.
        let side = |s: &[[f32; 2]]| s.iter().map(|x| x[1].abs() - x[0].abs()).sum::<f32>();
        assert!(side(&one.1) < 0. && side(&two.1) > 0.);
    }
    /// Ohne Akzent setzt kein Ton mit einem Ruck ein.
    #[test]
    fn notes_begin_softly_unless_accented() {
        // Millisekunden von einem Zehntel bis vier Fünfteln des Pegels.
        let rise = |bow: Bow| {
            let sound = play(vec![note(24_000, 96_000, 60, bow)], 512);
            let full = level(&sound, 48_000, 72_000);
            let steps = (18_000..48_000).step_by(48);
            let first = |share: f32| {
                let mut all = steps.clone();
                all.position(|at| level(&sound, at, at + 192) > share * full)
            };
            first(0.8).unwrap() - first(0.1).unwrap()
        };
        let accent = Bow {
            accent: true,
            ..Bow::default()
        };
        let (soft, firm) = (rise(Bow::default()), rise(accent));
        assert!((40..200).contains(&soft), "{soft}");
        assert!(firm < soft / 2, "{firm} {soft}");
    }
    #[test]
    fn a_held_note_follows_its_dynamics() {
        let swell = Bow {
            course: [60, 80, 100, 120],
            ..Bow::default()
        };
        let mut own = note(0, 240_000, 60, swell);
        (own.velocity, own.settle) = (40, 40);
        let sound = play(vec![own], 512);
        let steps = [30_000, 80_000, 130_000, 180_000, 225_000];
        let steps = steps.map(|at| level(&sound, at, at + 9_600));
        assert!(steps.windows(2).all(|w| w[1] > 1.15 * w[0]), "{steps:?}");
    }
    #[test]
    fn long_notes_loop_and_blocks_do_not_matter() {
        // Die Aufnahme dauert keine halbe Sekunde.
        let own = || vec![note(960, 480_000, 62, Bow::default())];
        let (whole, small) = (play(own(), 512), play(own(), 77));
        assert_eq!(whole, small);
        let (a, b) = (
            level(&whole, 48_000, 96_000),
            level(&whole, 400_000, 448_000),
        );
        assert!(a > 0.01 && (a / b - 1.).abs() < 0.05, "{a} {b}");
        assert!(level(&whole, 500_000, 503_000) < 0.02 * a);
        assert!((hertz(&whole, 96_000, 144_000) - 293.7).abs() < 3.);
    }
    /// Schnelle gestoßene Töne eines Bläsers enden, bevor der nächste klingt.
    #[test]
    fn fast_winds_do_not_run_into_each_other() {
        let wind = Seat {
            attack: Attack::Wind,
            ..seat(0)
        };
        let parts = |length: u64, short: bool| {
            let mut all = Vec::new();
            let bow = Bow {
                short,
                ..Bow::default()
            };
            wind.parts(
                &note(48_000, 48_000 + length, 60, bow),
                0.,
                0,
                0,
                &mut |p| {
                    all.push(p);
                },
            );
            all
        };
        let held = |all: &[Part]| {
            let own = all.iter().find(|p| p.tone.hold < u64::MAX).unwrap();
            (
                own.start + own.tone.hold + u64::from(own.tone.fall),
                own.tone.start,
            )
        };
        let long = parts(48_000, false);
        for length in [3_000, 5_500, 12_000, 48_000] {
            let own = parts(length, false);
            let (end, take) = held(&own);
            assert!(end <= 48_000 + length + 1_500, "{length}: {end}");
            // Ohne Punkt klingt dieselbe Aufnahme wie bei langen Tönen.
            assert_eq!(take, held(&long).1, "{length}");
        }
        let (end, take) = held(&parts(3_000, true));
        assert!(end <= 48_000 + 7_000 && take != held(&long).1, "{end}");
        let room = |all: &[Part]| {
            let own = all.iter().find(|p| p.tone.hold == u64::MAX);
            own.map_or(0., |p| p.tone.gain)
        };
        assert!(room(&parts(5_500, false)) <= 0.3 * room(&long));
    }
    #[test]
    fn a_tremolo_is_one_sound_and_desks_differ() {
        let roll = |roll| Bow {
            roll,
            ..Bow::default()
        };
        let mut found = Vec::new();
        let own = note(0, 6_000, 60, roll(Roll::First(48_000)));
        seat(0).parts(&own, 0., 0, 0, &mut |p| found.push(p.tone.whole));
        assert!(found.iter().all(|w| *w >= 48_000) && !found.is_empty());
        let own = note(6_000, 12_000, 60, roll(Roll::Rest));
        seat(0).parts(&own, 0., 0, 0, &mut |_| panic!("doppelt"));
        // Das zweite Pult greift zur Nachbaraufnahme, die Höhe bleibt.
        let start = |desk| {
            let mut all = Vec::new();
            let own = note(0, 48_000, 60, Bow::default());
            seat(desk).parts(&own, 0., 0, 0, &mut |p| all.push(p.tone.start));
            all[0]
        };
        assert_ne!(start(0), start(1));
        assert_eq!(start(0), start(0));
    }
    #[test]
    fn short_bow_changes_leave_room_for_the_next_stroke() {
        let own = seat(0);
        let parts = |to| {
            let bow = Bow {
                to,
                ..Bow::default()
            };
            let mut all = Vec::new();
            own.parts(&note(24_000, 33_600, 60, bow), 0., 0, 0, &mut |p| {
                all.push(p)
            });
            all
        };
        let single = parts(false);
        let joined = parts(true);
        let end = |all: &[Part]| {
            all.iter()
                .filter(|p| p.tone.cycle.is_some())
                .map(|p| p.start + p.tone.hold + u64::from(p.tone.fall))
                .max()
                .unwrap()
        };
        assert!(end(&single) < 33_600 + 1_500);
        assert!(end(&joined) >= 33_600 + 3_800);
        assert!(
            single
                .iter()
                .filter(|p| p.tone.hold == u64::MAX)
                .all(|p| p.tone.gain < 0.25)
        );
    }

    #[test]
    fn repeated_wind_attacks_vary_without_moving_the_beat() {
        let wind = Seat {
            attack: Attack::Wind,
            ..seat(0)
        };
        let play = |turn| {
            let mut all = Vec::new();
            wind.parts(
                &note(0, 12_000, 60, Bow::default()),
                0.,
                0,
                turn,
                &mut |p| all.push(p),
            );
            let part = all.iter_mut().find(|p| p.tone.cycle.is_some()).unwrap();
            assert_eq!(part.start, 0);
            let mut tone = part.tone;
            (0..4096)
                .map(|_| tone.next(&wind.set).unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(play(1), play(1));
        assert_ne!(play(1), play(2));
        let rise = |accent| {
            let bow = Bow {
                accent,
                ..Bow::default()
            };
            let mut rise = None;
            wind.parts(&note(0, 48_000, 60, bow), 0., 0, 1, &mut |p| {
                if p.tone.cycle.is_some() {
                    rise = Some(p.tone.rise);
                }
            });
            rise.unwrap()
        };
        assert!(rise(true) * 2 < rise(false));
    }

    #[test]
    fn struck_keys_keep_the_attack_and_respect_the_damper() {
        let mut own = seat(0);
        let mut event = note(
            930,
            5730,
            60,
            Bow {
                from: true,
                course: [120; 4],
                ..Bow::default()
            },
        );
        let strike = |seat: &Seat, n: &Note| {
            let mut all = Vec::new();
            seat.parts(n, 0., 0, 1, &mut |p| all.push(p));
            assert_eq!(all.len(), 1);
            assert_eq!(all[0].start, n.start);
            let t = all[0].tone;
            assert_eq!((t.at, t.depth, t.cycle), (0., 0., None));
            assert_eq!(t.course, [f32::from(n.velocity) / 127.; 5]);
            t
        };
        own.attack = Attack::Piano;
        let loud = strike(&own, &event);
        event.velocity = 35;
        let soft = strike(&own, &event);
        assert_ne!(soft.start, loud.start);
        assert_eq!(soft.hold, 4_800);
        event.end = u64::MAX;
        let mut live = strike(&own, &event);
        assert_eq!(live.hold, u64::MAX);
        live.release();
        assert_eq!(live.hold, 0);
        own.attack = Attack::Glockenspiel;
        assert!(strike(&own, &event).fall > 8 * soft.fall);
    }

    #[test]
    #[ignore = "benötigt die gebauten Aufnahmen in VELIN_STRINGS"]
    fn check_concert_guitar_and_keys() {
        let path = PathBuf::from(std::env::var_os("VELIN_STRINGS").unwrap());
        let keys = Library::open(&path.join("velin-keys.bank")).unwrap();
        for (name, attack, low, high, takes) in [
            ("piano", Attack::Piano, 21, 108, 79),
            ("harp", Attack::Harp, 23, 104, 23),
            ("marimba", Attack::Marimba, 36, 96, 10),
            ("xylophone", Attack::Xylophone, 65, 108, 8),
            ("glockenspiel", Attack::Glockenspiel, 77, 112, 6),
        ] {
            let set = Arc::new(keys.load(name).unwrap());
            assert_eq!(set.takes.len(), takes);
            let player = Seat {
                set,
                attack,
                ..seat(0)
            };
            for midi in low..=high {
                for (turn, velocity) in [(0, 32), (1, 80), (2, 112), (3, 127)] {
                    let mut n = note(0, 9_600, midi, Bow::default());
                    (n.velocity, n.settle) = (velocity, velocity);
                    let mut tones = Vec::new();
                    player.parts(&n, 0., 0, turn, &mut |p| tones.push(p.tone));
                    assert_eq!(tones.len(), 1);
                    let mut t = tones[0];
                    let peak = (0..9_600)
                        .filter_map(|_| t.next(&player.set))
                        .flatten()
                        .map(|v| v.abs() * crate::STRINGS)
                        .fold(0_f32, f32::max);
                    assert!(
                        (0.001..1.).contains(&peak),
                        "{name} {midi} {velocity}: {peak}"
                    );
                }
            }
        }
        let guitars = Library::open(&path.join("velin-guitars.bank")).unwrap();
        let player = Seat {
            attack: Attack::Guitar,
            set: Arc::new(guitars.load("guitar-nylon").unwrap()),
            ..seat(0)
        };
        // E3 auf der D-Saite. Ein irrtümlich mitgeschnittener Ausklang
        // brachte hier Es3. Die ersten drei Teiltöne zusammen prüfen.
        let mut n = note(0, 24_000, 52, Bow::default());
        (n.velocity, n.settle) = (83, 83);
        (n.pick.string, n.pick.fret) = (4, 2);
        let mut parts = Vec::new();
        player.parts(&n, 0., 0, 0, &mut |p| parts.push(p));
        let tone = &mut parts[0].tone;
        let signal: Vec<_> = (0..12_000)
            .map(|_| tone.next(&player.set).unwrap()[0])
            .collect();
        let power = |key: f64| {
            let step =
                std::f64::consts::TAU * 440. * 2f64.powf((key - 69.) / 12.) / f64::from(RATE);
            (1..=3)
                .map(|h| {
                    let mut sum = [0.; 2];
                    for (i, &v) in signal.iter().enumerate() {
                        let (a, b) = (step * f64::from(h) * i as f64).sin_cos();
                        sum[0] += a * f64::from(v);
                        sum[1] += b * f64::from(v);
                    }
                    sum[0].hypot(sum[1])
                })
                .sum::<f64>()
        };
        assert!(power(52.) > 4. * power(51.));
    }

    #[test]
    fn damaged_files_are_refused() {
        let folder = std::env::temp_dir().join(format!("velin-strings-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/probe-strings.bank"
        );
        let good = std::fs::read(path).unwrap();
        let own = folder.join("a.bank");
        for cut in [0, 7, 11, 40, 200] {
            std::fs::write(&own, &good[..cut]).unwrap();
            assert!(Library::open(&own).is_none(), "{cut}");
        }
        // Fehlt nur Klang, bricht das Laden ab, statt Rauschen zu liefern.
        std::fs::write(&own, &good[..good.len() / 2]).unwrap();
        assert!(Library::open(&own).unwrap().load("probe").is_none());
        for i in (0..good.len()).step_by(997) {
            let mut bad = good.clone();
            bad[i] ^= 0x55;
            std::fs::write(&own, &bad).unwrap();
            let _ = Library::open(&own).map(|l| l.load("probe").is_some());
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
}
