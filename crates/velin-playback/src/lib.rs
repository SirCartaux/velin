//! Sample-accurate playback planning for the editor's piano subset.
//! The planner owns no GUI data and runs entirely outside the audio callback.
#![forbid(unsafe_code)]
use velin_model::{
    EventKind, MarkAnchor, MarkKind, MarkParameters, MarkScope, PlaybackMode, Score, TimeAnchor,
};
use velin_time::Rational64;

pub const RATE: u32 = 48_000;
pub const SLOTS: usize = 128;
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Debug, Clone)]
pub struct Note {
    pub start: u64,
    pub end: u64,
    pub midi: u8,
    pub velocity: u8,
}
#[derive(Debug, Clone)]
pub struct Timeline {
    pub frames: [u64; SLOTS + 1],
    pub notes: Vec<Note>,
    pub end: u64,
}
#[derive(Clone, Copy, Debug)]
enum Tempo {
    Bpm(f64),
    Ramp(Option<f64>),
    Restore,
}

struct Timing {
    tempo: [Option<Tempo>; SLOTS],
    stretch: [f64; SLOTS],
}
impl Default for Timing {
    fn default() -> Self {
        Self {
            tempo: [None; SLOTS],
            stretch: [1.; SLOTS],
        }
    }
}
impl Timing {
    fn hold(&mut self, from: usize, to: usize, factor: f64) {
        for f in &mut self.stretch[from..to] {
            *f = f.max(factor);
        }
    }
    fn map(&self, speed: f64) -> Result<[u64; SLOTS + 1]> {
        if !(0.25..=4.).contains(&speed) {
            return Err("Ungültiges Übetempo");
        }
        let mut frames = [0; SLOTS + 1];
        let mut total: f64 = 0.;
        let mut bpm: f64 = 120.;
        let mut prior = bpm;
        let mut slope = 0.;
        for i in 0..SLOTS {
            if i % 8 == 0 {
                slope = 0.;
            }
            match self.tempo[i] {
                Some(Tempo::Bpm(n)) => {
                    bpm = n;
                    slope = 0.;
                }
                Some(Tempo::Restore) => {
                    bpm = prior;
                    slope = 0.;
                }
                Some(Tempo::Ramp(n)) => {
                    prior = bpm;
                    let remaining = 8 - i % 8;
                    let target = match self.tempo.get(i + remaining) {
                        Some(Some(Tempo::Bpm(n))) => *n,
                        _ => n.unwrap_or(bpm * 0.75).max(1.),
                    };
                    slope = (target - bpm) / remaining as f64;
                }
                None => {}
            }
            // Integral of 60 / tempo over half a quarter. Accumulate before
            // rounding so subdivisions do not introduce timing drift.
            let seconds = if slope.abs() < 1e-10 {
                30. / bpm
            } else {
                30. * (slope / bpm).ln_1p() / slope
            };
            total += seconds * self.stretch[i] * f64::from(RATE) / speed;
            if !total.is_finite() || total <= 0. {
                return Err("Ungültiger Zeitverlauf");
            }
            frames[i + 1] = total.round_ties_even() as u64;
            bpm += slope;
        }
        Ok(frames)
    }
}
fn tick(value: Rational64) -> Result<usize> {
    let n = value
        .checked_mul(Rational64::new(8, 1).map_err(|_| "Raster")?)
        .map_err(|_| "Zeitüberlauf")?;
    if n.denominator() != 1 || !(0..8).contains(&n.numerator()) {
        return Err("Zeit liegt außerhalb des Achtelrasters");
    }
    Ok(n.numerator() as usize)
}
fn position(score: &Score, time: TimeAnchor) -> Result<usize> {
    let measure = score
        .measures
        .iter()
        .position(|m| Some(m.id()) == time.measure_id())
        .ok_or("Takt fehlt")?;
    Ok(8 * measure + tick(time.offset().ok_or("Zeitpunkt fehlt")?)?)
}
fn dynamic(text: &str) -> Result<u8> {
    Ok(match text {
        "ppp" => 16,
        "pp" => 32,
        "p" => 48,
        "mp" => 64,
        "mf" => 80,
        "f" => 96,
        "ff" => 112,
        "fff" => 120,
        _ => return Err("Unbekannte Dynamik"),
    })
}
fn tempo(p: &MarkParameters) -> Result<Tempo> {
    match p {
        MarkParameters::Numeric(n) if (1..=1000).contains(n) => Ok(Tempo::Bpm(*n as f64)),
        MarkParameters::Text(t) if t == "a tempo" => Ok(Tempo::Restore),
        MarkParameters::Text(t) if t == "rit" => Ok(Tempo::Ramp(None)),
        MarkParameters::Text(t) => {
            let (kind, target) = t.split_once(' ').ok_or("Tempoziel fehlt")?;
            let n = target.parse::<u16>().map_err(|_| "Ungültiges Tempoziel")?;
            if !matches!(kind, "rit" | "accel") || !(1..=1000).contains(&n) {
                return Err("Ungültiges Tempoziel");
            }
            Ok(Tempo::Ramp(Some(f64::from(n))))
        }
        _ => Err("Unbekanntes Tempo"),
    }
}

impl Timeline {
    /// Build a frame map for the entire piece before slicing at the cursor.
    /// This preserves tempo, dynamic state and notes sustained across the cut.
    pub fn piano(score: &Score, start: usize, speed: f64, preview: Option<usize>) -> Result<Self> {
        if score.measures.len() != 16
            || score.instruments.len() != 1
            || score.instruments[0].staves.len() != 2
            || start >= SLOTS
            || preview.is_some_and(|p| p > 1)
        {
            return Err("Unbekannte Klavierbesetzung");
        }
        let mut timing = Timing::default();
        let mut dynamics = [None; SLOTS + 1];
        let mut ramps = Vec::new();
        let mut accents = [false; SLOTS];
        let mut durations = [[0usize; SLOTS]; 2];
        let mut raw = Vec::new();
        let mut last = 0;
        for (staff, line) in score.instruments[0].staves.iter().enumerate() {
            if line.measures.len() != 16 {
                return Err("Unvollständige Taktfolge");
            }
            for (bar, m) in line.measures.iter().enumerate() {
                for e in &m.voices.voices[0] {
                    let i = 8 * bar + tick(e.offset)?;
                    let exp = e.base_value.exponent();
                    if !(-3..=0).contains(&exp) {
                        return Err("Unbekannte Dauer");
                    }
                    let len = 8usize >> (-exp);
                    if i % 8 + len > 8 {
                        return Err("Überhang");
                    }
                    durations[staff][i] = len;
                    last = last.max(i + len);
                    if e.playback == PlaybackMode::Off
                        || preview.is_some_and(|s| s != staff || i != start)
                    {
                        continue;
                    }
                    if let EventKind::Chord { heads } = &e.kind {
                        for head in heads {
                            let pitch = head.sounding.semitones();
                            if pitch.denominator() != 1 || !(0..=127).contains(&pitch.numerator()) {
                                return Err("Ungültiger Klavierton");
                            }
                            raw.push((i, i + len, pitch.numerator() as u8));
                        }
                    }
                }
            }
        }
        for mark in &score.marks {
            if mark.playback == PlaybackMode::Off {
                continue;
            }
            let point = |time| {
                if time == TimeAnchor::score_end(score.id()) {
                    Ok(SLOTS)
                } else {
                    position(score, time)
                }
            };
            if let MarkAnchor::TimeSpan { start, end } = mark.anchor
                && mark.kind == MarkKind::Hairpin
            {
                let (from, to) = (point(start)?, point(end)?);
                if from >= to {
                    return Err("Ungültige Gabel");
                }
                ramps.push((
                    from,
                    to,
                    mark.parameters == MarkParameters::Text("<".into()),
                ));
                continue;
            }
            let MarkAnchor::Position { time } = mark.anchor else {
                return Err("Unbekannter Zeitanker");
            };
            let i = point(time)?;
            if i == SLOTS {
                if let (MarkKind::Dynamic, MarkParameters::Text(t)) = (mark.kind, &mark.parameters)
                {
                    dynamics[i] = Some(dynamic(t)?);
                }
                continue;
            }
            match (mark.kind, &mark.parameters) {
                (MarkKind::Tempo, p) => timing.tempo[i] = Some(tempo(p)?),
                (MarkKind::Dynamic, MarkParameters::Text(t)) if t == "sfz" => accents[i] = true,
                (MarkKind::Dynamic, MarkParameters::Text(t)) => dynamics[i] = Some(dynamic(t)?),
                (MarkKind::Fermata, MarkParameters::Numeric(n)) if (100..=1600).contains(n) => {
                    let MarkScope::Staff { staff_id } = mark.scope else {
                        return Err("Zeile fehlt");
                    };
                    let line = score.instruments[0]
                        .staves
                        .iter()
                        .position(|s| s.id() == staff_id)
                        .ok_or("Zeile fehlt")?;
                    timing.hold(i, i + durations[line][i], *n as f64 / 100.);
                }
                _ => return Err("Noch nicht unterstütztes Zeichen"),
            }
        }
        let mut frames = timing.map(speed)?;
        let origin = frames[start];
        for frame in &mut frames {
            *frame = frame.saturating_sub(origin);
        }
        ramps.sort_unstable();
        for (from, to, up) in ramps {
            let initial = dynamics[..=from]
                .iter()
                .rev()
                .flatten()
                .copied()
                .next()
                .unwrap_or(80);
            let target = dynamics[to].unwrap_or_else(|| {
                if up {
                    initial.saturating_add(16).min(127)
                } else {
                    initial.saturating_sub(16)
                }
            });
            for (i, item) in dynamics.iter_mut().enumerate().take(to + 1).skip(from + 1) {
                if item.is_some() {
                    break;
                }
                let ratio = (i - from) as f64 / (to - from) as f64;
                *item = Some(
                    (f64::from(initial) + (f64::from(target) - f64::from(initial)) * ratio)
                        .round_ties_even() as u8,
                );
            }
        }
        let mut velocity = 80;
        let mut velocities = [0; SLOTS];
        for i in 0..SLOTS {
            velocity = dynamics[i].unwrap_or(velocity);
            velocities[i] = if accents[i] {
                (velocity + 20).min(127)
            } else {
                velocity
            };
        }
        let mut notes = Vec::new();
        for (i, j, midi) in raw {
            if j <= start {
                continue;
            }
            notes.push(Note {
                start: frames[i],
                end: if preview.is_some() { 8640 } else { frames[j] },
                midi,
                velocity: velocities[i],
            });
        }
        notes.sort_by_key(|n| (n.start, n.midi));
        if notes.is_empty() {
            return Err("Keine spielbaren Noten ab dieser Position");
        }
        let end = if preview.is_some() {
            8640
        } else {
            frames[last]
        };
        Ok(Self { frames, notes, end })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn w10_01_and_02_linear_ritardando() {
        let mut timing = Timing::default();
        timing.tempo[0] = Some(Tempo::Ramp(Some(90.)));
        let frames = timing.map(1.).unwrap();
        assert_eq!((frames[4], frames[8]), (51276, 110470));
        assert_eq!(timing.map(0.5).unwrap()[8], 220940);
        timing.tempo[8] = Some(Tempo::Restore);
        assert_eq!(timing.map(1.).unwrap()[16], 206470);
    }
    #[test]
    fn w10_03_duplicate_fermata() {
        let mut timing = Timing::default();
        timing.hold(2, 4, 1.5);
        timing.hold(2, 4, 1.5);
        let f = timing.map(1.).unwrap();
        assert_eq!((f[4], f[8]), (60000, 108000));
    }
}
