//! Eigene Effekte der Kanalzüge. Speicher entsteht vor dem ersten Ton, neue
//! Reglerwerte gleiten in kurzen Schritten.
mod limiter;
use super::RATE;
use std::f64::consts::TAU;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};

/// Höchstzahl der Regler eines Effekts.
pub const KNOBS: usize = 4;
/// Frames zwischen zwei Schritten eines gleitenden Reglers.
const STEP: usize = 16;
/// Frames, über die ein Effekt ein- und ausblendet: 5 ms.
const GLIDE: f32 = 240.;
/// Längstes Echo in Millisekunden.
const LONGEST: i32 = 1000;

/// Ein Regler. Pegel stehen in Zehntel Dezibel, Verhältnisse in Zehnteln.
#[derive(Clone, Copy, Debug)]
pub struct Knob {
    pub name: &'static str,
    /// `dB`, `Hz`, `ms`, `%` oder `:1`.
    pub unit: &'static str,
    pub least: i32,
    pub most: i32,
    pub home: i32,
}
const fn knob(name: &'static str, unit: &'static str, least: i32, most: i32, home: i32) -> Knob {
    Knob {
        name,
        unit,
        least,
        most,
        home,
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Equalizer,
    Compressor,
    Echo,
    Limiter,
    /// Ein fremder Effekt ohne eigene Regler.
    Foreign,
}
impl Kind {
    pub const OWN: [Self; 4] = [Self::Equalizer, Self::Compressor, Self::Echo, Self::Limiter];
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Equalizer => "equalizer",
            Self::Compressor => "compressor",
            Self::Echo => "echo",
            Self::Limiter => "limiter",
            Self::Foreign => "plugin",
        }
    }
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Equalizer => "Equalizer",
            Self::Compressor => "Kompressor",
            Self::Echo => "Echo",
            Self::Limiter => "Limiter",
            Self::Foreign => "Audio Unit",
        }
    }
    #[must_use]
    pub fn knobs(self) -> &'static [Knob] {
        const EQUALIZER: [Knob; 4] = [
            knob("Tiefen", "dB", -120, 120, 0),
            knob("Mitten", "dB", -120, 120, 0),
            knob("Mittenlage", "Hz", 200, 6000, 1000),
            knob("Höhen", "dB", -120, 120, 0),
        ];
        const COMPRESSOR: [Knob; 4] = [
            knob("Schwelle", "dB", -600, 0, -180),
            knob("Verhältnis", ":1", 10, 200, 30),
            knob("Rücklauf", "ms", 20, 1000, 150),
            knob("Aufholen", "dB", 0, 240, 0),
        ];
        const LIMITER: [Knob; 3] = [
            knob("Schwelle", "dB", -300, 0, 0),
            knob("Obergrenze", "dB", -300, 0, -10),
            knob("Rücklauf", "%", 10, 1000, 100),
        ];
        const ECHO: [Knob; 3] = [
            knob("Abstand", "ms", 20, LONGEST, 375),
            knob("Wiederholung", "%", 0, 90, 35),
            knob("Anteil", "%", 0, 100, 25),
        ];
        match self {
            Self::Equalizer => &EQUALIZER,
            Self::Compressor => &COMPRESSOR,
            Self::Echo => &ECHO,
            Self::Limiter => &LIMITER,
            Self::Foreign => &[],
        }
    }
}

/// Ein Platz der Effektkette, wie ihn Oberfläche und Audiothread teilen.
#[derive(Debug)]
pub struct Slot {
    pub kind: Kind,
    on: AtomicBool,
    values: [AtomicI32; KNOBS],
    reduction: AtomicI32,
}
impl Slot {
    /// Fehlende Werte stehen auf ihrer Vorgabe, zu große am Anschlag.
    #[must_use]
    pub fn new(kind: Kind, on: bool, values: &[i32]) -> Self {
        let slot = Self {
            kind,
            on: AtomicBool::new(on),
            values: Default::default(),
            reduction: AtomicI32::new(0),
        };
        slot.set(on, values);
        slot
    }
    pub fn set(&self, on: bool, values: &[i32]) {
        self.on.store(on, Relaxed);
        for (i, knob) in self.kind.knobs().iter().enumerate() {
            let value = values.get(i).copied().unwrap_or(knob.home);
            self.values[i].store(value.clamp(knob.least, knob.most), Relaxed);
        }
    }
    pub(crate) fn delay(&self) -> u64 {
        if self.kind == Kind::Limiter && self.on.load(Relaxed) {
            limiter::DELAY as u64
        } else {
            0
        }
    }
    pub(crate) fn reduction(&self) -> i32 {
        self.reduction.swap(0, Relaxed)
    }
    fn read(&self) -> [f32; KNOBS] {
        [0, 1, 2, 3].map(|i| self.values[i].load(Relaxed) as f32)
    }
    /// Frames, bis der Nachklang 60 dB leiser ist.
    pub(crate) fn tail(&self) -> u64 {
        if !self.on.load(Relaxed) {
            return 0;
        }
        match self.kind {
            Kind::Echo => {
                let [gap, again, ..] = self.read();
                let rounds = if again < 1. {
                    1.
                } else {
                    (-3. / (again / 100.).log10()).ceil() + 1.
                };
                (u64::from(RATE) * 10).min((gap * rounds) as u64 * u64::from(RATE) / 1000)
            }
            Kind::Foreign => u64::from(RATE) * 2,
            _ => 0,
        }
    }
}
/// Ein fremder Effekt, der einen Block an Ort und Stelle verändert. Er läuft
/// im Audiothread.
pub trait Effect: Send {
    fn render(&mut self, sound: &mut [[f32; 2]]);
}

/// Filter zweiter Ordnung für beide Seiten.
#[derive(Clone, Copy, Default)]
pub(crate) struct Band {
    b: [f64; 3],
    a: [f64; 2],
    past: [[f64; 2]; 2],
}
pub(crate) enum Shape {
    Low,
    Peak,
    High,
}
impl Band {
    pub fn tune(&mut self, shape: &Shape, cutoff: f32, tenths: f32) {
        let a = 10_f64.powf(f64::from(tenths) / 400.);
        let (sin, cos) = (TAU * f64::from(cutoff) / f64::from(RATE)).sin_cos();
        let (b, d) = match shape {
            Shape::Peak => {
                // Güte 0,9 für breite, unauffällige Eingriffe.
                let w = sin / 1.8;
                (
                    [1. + w * a, -2. * cos, 1. - w * a],
                    [1. + w / a, -2. * cos, 1. - w / a],
                )
            }
            Shape::Low | Shape::High => {
                // Die Höhen spiegeln die Tiefen am Vorzeichen des Cosinus.
                let side = if matches!(shape, Shape::Low) { 1. } else { -1. };
                let c = side * cos;
                let w = 2. * a.sqrt() * sin * std::f64::consts::FRAC_1_SQRT_2;
                let (more, less) = (a + 1., a - 1.);
                (
                    [
                        a * (more - less * c + w),
                        2. * a * side * (less - more * c),
                        a * (more - less * c - w),
                    ],
                    [
                        more + less * c + w,
                        -2. * side * (less + more * c),
                        more + less * c - w,
                    ],
                )
            }
        };
        self.b = b.map(|v| v / d[0]);
        self.a = [d[1] / d[0], d[2] / d[0]];
    }
    pub fn step(&mut self, side: usize, x: f64) -> f64 {
        let past = &mut self.past[side];
        let y = self.b[0] * x + past[0];
        past[0] = self.b[1] * x - self.a[0] * y + past[1];
        past[1] = self.b[2] * x - self.a[1] * y;
        // Winzige Reste würden den Rechner bremsen.
        for v in past {
            if v.abs() < 1e-18 {
                *v = 0.;
            }
        }
        y
    }
}
enum Work {
    Equalizer([Band; 3]),
    /// Aktuelle Absenkung in Dezibel.
    Compressor(f32),
    Limiter(limiter::Limiter),
    Echo {
        data: Box<[[f32; 2]]>,
        at: usize,
        /// Abstand in Frames, er gleitet wie ein Band.
        gap: f32,
    },
    Foreign(Option<Box<dyn Effect>>),
}
fn frames(ms: f32) -> f32 {
    ms * RATE as f32 / 1000.
}
/// Ein Effekt im Audiothread.
pub(crate) struct Unit {
    work: Work,
    now: [f32; KNOBS],
    goal: [f32; KNOBS],
    on: bool,
    /// Anteil des bearbeiteten Klangs.
    share: f32,
}
impl Unit {
    pub fn new(slot: &Slot, guest: Option<Box<dyn Effect>>) -> Self {
        let work = match slot.kind {
            Kind::Equalizer => Work::Equalizer([Band::default(); 3]),
            Kind::Compressor => Work::Compressor(0.),
            Kind::Limiter => Work::Limiter(Default::default()),
            Kind::Echo => Work::Echo {
                data: vec![[0.; 2]; LONGEST as usize * RATE as usize / 1000 + 2].into(),
                at: 0,
                gap: frames(slot.read()[0]),
            },
            Kind::Foreign => Work::Foreign(guest),
        };
        let on = slot.on.load(Relaxed);
        let mut unit = Self {
            work,
            now: slot.read(),
            goal: slot.read(),
            on,
            share: f32::from(u8::from(on)),
        };
        unit.tune();
        unit
    }
    pub fn load(&mut self, slot: &Slot) {
        self.goal = slot.read();
        self.on = slot.on.load(Relaxed);
    }
    pub(crate) fn active(&self) -> bool {
        self.on || self.share > 0.
    }
    pub(crate) fn limiting(&self) -> bool {
        self.on && matches!(self.work, Work::Limiter(_))
    }
    pub(crate) fn report(&mut self, slot: &Slot) {
        if let Work::Limiter(unit) = &mut self.work {
            let peak = std::mem::take(&mut unit.reduction);
            if self.on && peak > 1. {
                slot.reduction
                    .fetch_max((200. * peak.log10()).round() as i32, Relaxed);
            }
        }
    }
    fn tune(&mut self) {
        if let Work::Equalizer(bands) = &mut self.work {
            let [low, middle, place, high] = self.now;
            bands[0].tune(&Shape::Low, 120., low);
            bands[1].tune(&Shape::Peak, place, middle);
            bands[2].tune(&Shape::High, 6000., high);
        }
    }
    /// Nach einer Umgehung beginnt der Effekt ohne alten Klang.
    fn clear(&mut self) {
        match &mut self.work {
            Work::Equalizer(bands) => bands.iter_mut().for_each(|b| b.past = [[0.; 2]; 2]),
            Work::Compressor(cut) => *cut = 0.,
            Work::Limiter(unit) => *unit = Default::default(),
            Work::Echo { data, gap, .. } => {
                data.fill([0.; 2]);
                *gap = frames(self.goal[0]);
            }
            Work::Foreign(_) => {}
        }
        self.now = self.goal;
        self.tune();
    }
    /// Bearbeitet einen Block, `room` ist mindestens so lang.
    pub fn render(&mut self, sound: &mut [[f32; 2]], room: &mut [[f32; 2]]) {
        let dry = &mut room[..sound.len()];
        dry.copy_from_slice(sound);
        if let Work::Foreign(guest) = &mut self.work {
            // Auch umgangen läuft er mit, damit seine Zeit nicht stehen bleibt.
            match guest {
                Some(guest) => guest.render(sound),
                None => return,
            }
        } else if self.share == 0. && !self.on {
            return;
        } else {
            if self.share == 0. {
                self.clear();
            }
            for part in sound.chunks_mut(STEP) {
                self.glide();
                self.work(part);
            }
        }
        let goal = f32::from(u8::from(self.on));
        if self.share == 1. && self.on {
            return;
        }
        for (wet, dry) in sound.iter_mut().zip(dry) {
            self.share += (goal - self.share).clamp(-1. / GLIDE, 1. / GLIDE);
            for (wet, dry) in wet.iter_mut().zip(dry) {
                *wet = *dry + (*wet - *dry) * self.share;
            }
        }
    }
    fn glide(&mut self) {
        if self.now == self.goal {
            return;
        }
        for (now, goal) in self.now.iter_mut().zip(self.goal) {
            *now += (goal - *now) * 0.2;
            if (goal - *now).abs() < 0.05 {
                *now = goal;
            }
        }
        self.tune();
    }
    fn work(&mut self, sound: &mut [[f32; 2]]) {
        match &mut self.work {
            Work::Equalizer(bands) => {
                for frame in sound {
                    for (side, x) in frame.iter_mut().enumerate() {
                        let y = bands.iter_mut().fold(f64::from(*x), |x, b| b.step(side, x));
                        *x = y as f32;
                    }
                }
            }
            Work::Limiter(unit) => unit.render(sound, self.now),
            Work::Compressor(cut) => {
                let [threshold, ratio, back, more] = self.now;
                let pace = |ms: f32| 1. - (-1000. / (ms * RATE as f32)).exp();
                let (attack, release) = (pace(5.), pace(back));
                for frame in sound {
                    let peak = frame[0].abs().max(frame[1].abs()).max(1e-6);
                    let over = (20. * peak.log10() - threshold / 10.).max(0.);
                    let goal = over * (1. - 10. / ratio);
                    *cut += (goal - *cut) * if goal > *cut { attack } else { release };
                    let gain = 10_f32.powf((more / 10. - *cut) / 20.);
                    *frame = frame.map(|x| x * gain);
                }
            }
            Work::Echo { data, at, gap } => {
                let [_, again, share, _] = self.now;
                let goal = frames(self.goal[0]);
                for frame in sound {
                    *gap += (goal - *gap).clamp(-0.5, 0.5);
                    let (whole, part) = (*gap as usize, gap.fract());
                    let past = |n: usize| data[(*at + data.len() - n) % data.len()];
                    let (near, far) = (past(whole), past(whole + 1));
                    let mut next = *frame;
                    for side in 0..2 {
                        let old = near[side] + (far[side] - near[side]) * part;
                        next[side] += old * again / 100.;
                        if next[side].abs() < 1e-12 {
                            next[side] = 0.;
                        }
                        frame[side] += old * share / 100.;
                    }
                    data[*at] = next;
                    *at = (*at + 1) % data.len();
                }
            }
            Work::Foreign(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(slot: &Slot, sound: &mut [[f32; 2]]) -> Unit {
        let mut unit = Unit::new(slot, None);
        through(&mut unit, sound);
        unit
    }
    fn through(unit: &mut Unit, sound: &mut [[f32; 2]]) {
        let mut room = [[0.; 2]; 512];
        for part in sound.chunks_mut(334) {
            unit.render(part, &mut room);
        }
    }
    fn tone(frequency: f64, level: f32) -> Vec<[f32; 2]> {
        let at = |i: u32| (TAU * frequency * f64::from(i) / f64::from(RATE)).sin() as f32;
        (0..RATE).map(|i| [level * at(i); 2]).collect()
    }
    /// Pegel der zweiten Hälfte in Dezibel.
    fn level(sound: &[[f32; 2]]) -> f32 {
        let half = &sound[sound.len() / 2..];
        let peak = half.iter().fold(0_f32, |p, f| p.max(f[0].abs()));
        20. * peak.log10()
    }
    /// Jedes Band wirkt mit seinem Wert dort, wo es hingehört.
    #[test]
    fn the_equalizer_lifts_only_its_own_band() {
        for (values, wanted) in [
            ([60, 0, 1000, 0], [6., 0., 0.]),
            ([0, -90, 1000, 0], [0., -9., 0.]),
            ([0, 0, 1000, 120], [0., 0., 12.]),
            ([0, 0, 1000, 0], [0., 0., 0.]),
        ] {
            let slot = Slot::new(Kind::Equalizer, true, &values);
            for (frequency, goal) in [20., 1000., 18_000.].into_iter().zip(wanted) {
                let mut sound = tone(frequency, 0.1);
                run(&slot, &mut sound);
                let gained = level(&sound) + 20.;
                assert!((gained - goal).abs() < 0.6, "{frequency}: {gained}");
            }
        }
    }
    /// 12 dB über der Schwelle bleiben bei 4:1 noch 3 dB übrig.
    #[test]
    fn the_compressor_keeps_its_ratio() {
        let slot = Slot::new(Kind::Compressor, true, &[-200, 40, 1000, 0]);
        // Gleicher Betrag in jedem Frame, damit nur das Verhältnis zählt.
        let peak = 10_f32.powf(-8. / 20.);
        let mut sound = vec![[peak, -peak]; RATE as usize];
        run(&slot, &mut sound);
        assert!((level(&sound) + 17.).abs() < 0.05);
        let mut quiet = vec![[0.05; 2]; 4800];
        run(&slot, &mut quiet);
        assert!(quiet.iter().all(|f| (f[0] - 0.05).abs() < 1e-6));
    }
    #[test]
    fn the_echo_returns_on_time_and_fades() {
        let slot = Slot::new(Kind::Echo, true, &[100, 50, 40]);
        let mut sound = vec![[0.; 2]; 16_000];
        sound[0] = [1., 0.5];
        run(&slot, &mut sound);
        let heard: Vec<_> = (0..sound.len()).filter(|i| sound[*i][0] != 0.).collect();
        assert_eq!(heard, [0, 4800, 9600, 14_400]);
        assert!((sound[4800][0] - 0.4).abs() < 1e-6);
        assert!((sound[9600][1] - 0.1).abs() < 1e-6);
        assert!(slot.tail() >= 9 * 4800);
    }
    /// Umgangen bleibt der Klang bitgleich, Umschalten und Drehen knacken nicht.
    #[test]
    fn bypass_is_exact_and_changes_are_smooth() {
        for kind in Kind::OWN {
            let slot = Slot::new(kind, false, &[]);
            let mut sound = tone(200., 0.3);
            let mut unit = run(&slot, &mut sound);
            assert_eq!(sound, tone(200., 0.3), "{kind:?}");
            let most: Vec<_> = kind.knobs().iter().map(|k| k.most / 2).collect();
            for (on, values) in [(true, &[][..]), (true, &most), (false, &most)] {
                slot.set(on, values);
                unit.load(&slot);
                let mut sound = tone(200., 0.3);
                through(&mut unit, &mut sound);
                let jump = sound.windows(2).map(|w| (w[1][0] - w[0][0]).abs());
                assert!(jump.fold(0., f32::max) < 0.12, "{kind:?} {on}");
                assert!(sound.iter().flatten().all(|x| x.is_finite()));
            }
            let mut sound = tone(200., 0.3);
            through(&mut unit, &mut sound);
            assert_eq!(sound, tone(200., 0.3), "{kind:?}");
        }
    }
}
