//! Sample-accurate playback planning for the editor's piano subset.
//! The planner owns no GUI data and runs entirely outside the audio callback.
#![forbid(unsafe_code)]
use std::collections::HashMap;
use velin_model::{
    EventKind, MarkAnchor, MarkKind, MarkParameters, MarkScope, PlaybackMode, Score, TickGrid,
};

pub const RATE: u32 = 48_000;
/// Seconds per tick at one quarter per minute.
const TICK: f64 = 240. / TickGrid::WHOLE as f64;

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
    pub frames: Vec<u64>,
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
    tempo: Vec<Option<Tempo>>,
    stretch: Vec<f64>,
    boundaries: Vec<usize>,
}
impl Timing {
    fn new(bounds: &[usize]) -> Self {
        let size = bounds.last().copied().unwrap_or(0);
        Self {
            tempo: vec![None; size],
            stretch: vec![1.; size],
            boundaries: bounds.to_vec(),
        }
    }
    fn hold(&mut self, from: usize, to: usize, factor: f64) {
        for f in &mut self.stretch[from..to] {
            *f = f.max(factor);
        }
    }
    fn map(&self, speed: f64) -> Result<Vec<u64>> {
        if !(0.25..=4.).contains(&speed) {
            return Err("Ungültiges Übetempo");
        }
        let mut frames = vec![0; self.tempo.len() + 1];
        let mut bar = 0;
        let mut total: f64 = 0.;
        let mut bpm: f64 = 120.;
        let mut prior = bpm;
        let mut slope = 0.;
        for i in 0..self.tempo.len() {
            if i == self.boundaries[bar + 1] {
                bar += 1;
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
                    let remaining = self.boundaries[bar + 1] - i;
                    let target = match self.tempo.get(i + remaining) {
                        Some(Some(Tempo::Bpm(n))) => *n,
                        _ => n.unwrap_or(bpm * 0.75).max(1.),
                    };
                    slope = (target - bpm) / remaining as f64;
                }
                None => {}
            }
            // Integral of 60 / tempo over one tick. Accumulate before
            // rounding so subdivisions do not introduce timing drift.
            let seconds = if slope.abs() < 1e-10 {
                TICK / bpm
            } else {
                TICK * (slope / bpm).ln_1p() / slope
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
        let grid = TickGrid::new(score)?;
        let slots = grid.end();
        let staves = score.staves().count();
        // Zu jeder Zeile ihr Instrument. Dynamik gilt je Instrument.
        let owners: Vec<_> = score
            .instruments
            .iter()
            .enumerate()
            .flat_map(|(i, part)| part.staves.iter().map(move |_| i))
            .collect();
        let parts = score.instruments.len();
        if score.measures.is_empty()
            || score.instruments.is_empty()
            || start >= slots
            || preview.is_some_and(|p| p >= staves)
        {
            return Err("Unbekannte Besetzung");
        }
        let mut timing = Timing::new(grid.bounds());
        let mut dynamics = vec![vec![None; slots + 1]; parts];
        let mut ramps = Vec::new();
        let mut accents = vec![vec![false; slots]; parts];
        let mut durations = vec![vec![0usize; slots]; staves];
        let mut raw = Vec::new();
        let mut last = 0;
        for (staff, line) in score.staves().enumerate() {
            if line.measures.len() != score.measures.len() {
                return Err("Unvollständige Taktfolge");
            }
            for (bar, m) in line.measures.iter().enumerate() {
                for e in m.voices.voices.iter().flatten() {
                    let i = grid.bounds()[bar] + TickGrid::ticks(e.offset)?;
                    let len = grid.duration(e)?;
                    if i.saturating_add(len) > grid.bounds()[bar + 1] {
                        return Err("Überhang");
                    }
                    durations[staff][i] = len.max(durations[staff][i]);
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
                            raw.push((
                                i,
                                i + len,
                                pitch.numerator() as u8,
                                head.id(),
                                owners[staff],
                            ));
                        }
                    }
                }
            }
        }
        // Gebundene Köpfe erklingen als ein Anschlag bis zum Ende der Kette.
        let ties: HashMap<_, _> = score
            .marks
            .iter()
            .filter(|m| m.kind == MarkKind::Tie && m.playback != PlaybackMode::Off)
            .filter_map(|m| match m.anchor {
                MarkAnchor::TwoHeads { first, second } => Some((first, second)),
                _ => None,
            })
            .collect();
        if !ties.is_empty() && preview.is_none() {
            let ends: HashMap<_, _> = raw.iter().map(|n| (n.3, n.1)).collect();
            let held: std::collections::HashSet<_> = ties.values().copied().collect();
            raw.retain(|n| !held.contains(&n.3));
            for note in &mut raw {
                let mut head = note.3;
                while let Some(end) = ties.get(&head).and_then(|next| ends.get(next)) {
                    note.1 = *end;
                    head = ties[&head];
                }
            }
        }
        for mark in &score.marks {
            if mark.playback == PlaybackMode::Off || mark.kind == MarkKind::Tie {
                continue;
            }
            let point = |time| grid.position(time);
            let part = match mark.scope {
                MarkScope::Instrument { instrument_id } => score
                    .instruments
                    .iter()
                    .position(|i| i.id() == instrument_id)
                    .ok_or("Instrument fehlt")?,
                _ => 0,
            };
            if let MarkAnchor::TimeSpan { start, end } = mark.anchor
                && mark.kind == MarkKind::Hairpin
            {
                let (from, to) = (point(start)?, point(end)?);
                if from >= to {
                    return Err("Ungültige Gabel");
                }
                ramps.push((
                    part,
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
            if i == slots {
                if let (MarkKind::Dynamic, MarkParameters::Text(t)) = (mark.kind, &mark.parameters)
                {
                    dynamics[part][i] = Some(dynamic(t)?);
                }
                continue;
            }
            match (mark.kind, &mark.parameters) {
                (MarkKind::Tempo, p) => timing.tempo[i] = Some(tempo(p)?),
                (MarkKind::Dynamic, MarkParameters::Text(t)) if t == "sfz" => {
                    accents[part][i] = true
                }
                (MarkKind::Dynamic, MarkParameters::Text(t)) => {
                    dynamics[part][i] = Some(dynamic(t)?);
                }
                (MarkKind::Fermata, MarkParameters::Numeric(n)) if (100..=1600).contains(n) => {
                    let MarkScope::Staff { staff_id } = mark.scope else {
                        return Err("Zeile fehlt");
                    };
                    let line = score
                        .staves()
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
        for (part, from, to, up) in ramps {
            let dynamics = &mut dynamics[part];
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
        let mut velocities = vec![vec![0; slots]; parts];
        for part in 0..parts {
            let mut velocity = 80;
            for i in 0..slots {
                velocity = dynamics[part][i].unwrap_or(velocity);
                velocities[part][i] = if accents[part][i] {
                    (velocity + 20).min(127)
                } else {
                    velocity
                };
            }
        }
        let mut notes = Vec::new();
        for (i, j, midi, _, part) in raw {
            if j <= start {
                continue;
            }
            notes.push(Note {
                start: frames[i],
                end: if preview.is_some() { 8640 } else { frames[j] },
                midi,
                velocity: velocities[part][i],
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
    const E: usize = TickGrid::EIGHTH;
    #[test]
    fn w10_01_and_02_linear_ritardando() {
        let mut timing = Timing::new(&[0, 8 * E, 16 * E]);
        timing.tempo[0] = Some(Tempo::Ramp(Some(90.)));
        let frames = timing.map(1.).unwrap();
        assert_eq!((frames[4 * E], frames[8 * E]), (51276, 110470));
        assert_eq!(timing.map(0.5).unwrap()[8 * E], 220940);
        timing.tempo[8 * E] = Some(Tempo::Restore);
        assert_eq!(timing.map(1.).unwrap()[16 * E], 206470);
    }
    #[test]
    fn w10_03_duplicate_fermata() {
        let mut timing = Timing::new(&[0, 8 * E, 16 * E]);
        timing.hold(2 * E, 4 * E, 1.5);
        timing.hold(2 * E, 4 * E, 1.5);
        let f = timing.map(1.).unwrap();
        assert_eq!((f[4 * E], f[8 * E]), (60000, 108000));
    }
}
