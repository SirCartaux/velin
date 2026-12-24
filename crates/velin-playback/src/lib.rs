//! Sample-accurate playback planning for the editor's piano subset.
//! The planner owns no GUI data and runs entirely outside the audio callback.
#![forbid(unsafe_code)]
mod chords;
mod level;
mod realize;
use velin_model::{MarkAnchor, MarkKind, MarkParameters, MarkScope, PlaybackMode, Score, TickGrid};

pub const RATE: u32 = 48_000;
/// Seconds per tick at one quarter per minute.
const TICK: f64 = 240. / TickGrid::WHOLE as f64;

type Result<T> = std::result::Result<T, &'static str>;

#[derive(Debug, Clone)]
pub struct Note {
    pub start: u64,
    pub end: u64,
    pub midi: u8,
    /// Strength of the attack.
    pub velocity: u8,
    /// Strength shortly after the attack, lower only after fp.
    pub settle: u8,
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
    /// Silence for everyone in seconds, inserted before a tick.
    pause: Vec<f64>,
    boundaries: Vec<usize>,
}
/// Frame of every tick, once as an onset and once as a release. They differ
/// only where a common interruption lies between both.
struct Clock {
    starts: Vec<u64>,
    stops: Vec<u64>,
}
impl Timing {
    fn new(bounds: &[usize]) -> Self {
        let size = bounds.last().copied().unwrap_or(0);
        Self {
            tempo: vec![None; size],
            stretch: vec![1.; size],
            pause: vec![0.; size + 1],
            boundaries: bounds.to_vec(),
        }
    }
    fn hold(&mut self, from: usize, to: usize, factor: f64) {
        for f in &mut self.stretch[from..to] {
            *f = f.max(factor);
        }
    }
    fn map(&self, speed: f64) -> Result<Clock> {
        if !(0.25..=4.).contains(&speed) {
            return Err("Ungültiges Übetempo");
        }
        let mut starts = vec![0; self.tempo.len() + 1];
        let mut stops = starts.clone();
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
            stops[i + 1] = total.round_ties_even() as u64;
            total += self.pause[i + 1] * f64::from(RATE) / speed;
            starts[i + 1] = total.round_ties_even() as u64;
            bpm += slope;
        }
        Ok(Clock { starts, stops })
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
        if score.measures.is_empty()
            || score.instruments.is_empty()
            || start >= slots
            || preview.is_some_and(|p| p >= staves)
        {
            return Err("Unbekannte Besetzung");
        }
        let mut piece = realize::Piece::read(score, &grid)?;
        let mut timing = Timing::new(grid.bounds());
        let mut levels = level::Levels::new(score, slots);
        let mut chords = Vec::new();
        for mark in &score.marks {
            if mark.playback == PlaybackMode::Off || mark.kind == MarkKind::Tie {
                continue;
            }
            let point = |time| grid.position(time);
            match mark.anchor {
                MarkAnchor::TimeSpan { start, end } if mark.kind == MarkKind::Hairpin => {
                    levels.ramp(mark, point(start)?, point(end)?)?;
                }
                MarkAnchor::Position { time } => {
                    let i = point(time)?;
                    match (mark.kind, &mark.parameters) {
                        (MarkKind::Dynamic, _) => levels.set(mark, i)?,
                        (MarkKind::Text | MarkKind::Expression | MarkKind::RehearsalMark, _) => {}
                        (MarkKind::ChordSymbol, _) => chords.push((i, mark)),
                        _ if i == slots => {}
                        (MarkKind::Tempo, p) => timing.tempo[i] = Some(tempo(p)?),
                        (MarkKind::Fermata, MarkParameters::Numeric(n))
                            if (100..=1600).contains(n) =>
                        {
                            let MarkScope::Staff { staff_id } = mark.scope else {
                                return Err("Zeile fehlt");
                            };
                            let line = score.staves().position(|s| s.id() == staff_id);
                            let length = piece.longest(line.ok_or("Zeile fehlt")?, i);
                            timing.hold(i, i + length, *n as f64 / 100.);
                        }
                        _ => return Err("Noch nicht unterstütztes Zeichen"),
                    }
                }
                _ => piece.mark(mark, &mut timing)?,
            }
        }
        let clock = timing.map(speed)?;
        let origin = clock.starts[start];
        let frames = clock.starts.iter();
        let frames = frames.map(|f| f.saturating_sub(origin)).collect();
        let mut notes = match preview {
            Some(staff) => piece.sample(staff, start, &levels),
            None => {
                let mut notes = piece.play(score, &clock, &levels, start)?;
                notes.extend(chords::play(
                    score,
                    chords,
                    &clock,
                    &levels,
                    start,
                    piece.last(),
                )?);
                notes
            }
        };
        notes.sort_by_key(|n| (n.start, n.midi));
        if notes.is_empty() {
            return Err("Keine spielbaren Noten ab dieser Position");
        }
        let end = match preview {
            Some(_) => realize::SAMPLE,
            None => clock.stops[piece.last()].saturating_sub(origin),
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
        let frames = timing.map(1.).unwrap().starts;
        assert_eq!((frames[4 * E], frames[8 * E]), (51276, 110470));
        assert_eq!(timing.map(0.5).unwrap().starts[8 * E], 220940);
        timing.tempo[8 * E] = Some(Tempo::Restore);
        assert_eq!(timing.map(1.).unwrap().starts[16 * E], 206470);
    }
    #[test]
    fn w10_03_duplicate_fermata() {
        let mut timing = Timing::new(&[0, 8 * E, 16 * E]);
        timing.hold(2 * E, 4 * E, 1.5);
        timing.hold(2 * E, 4 * E, 1.5);
        let f = timing.map(1.).unwrap().starts;
        assert_eq!((f[4 * E], f[8 * E]), (60000, 108000));
    }
}
