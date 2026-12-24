//! Sample-accurate playback planning for the editor's piano subset.
//! The planner owns no GUI data and runs entirely outside the audio callback.
#![forbid(unsafe_code)]
mod chords;
pub mod form;
mod level;
mod realize;
pub mod swing;
pub mod tempo;
use std::collections::HashMap;
use velin_model::{
    Mark, MarkAnchor, MarkKind, MarkParameters, MarkScope, PlaybackMode, Score, TickGrid,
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
    /// Strength of the attack.
    pub velocity: u8,
    /// Strength shortly after the attack, lower only after fp.
    pub settle: u8,
    /// Index of the instrument, one more for chord symbols.
    pub channel: u16,
}
#[derive(Debug, Clone, Default)]
pub struct Timeline {
    /// Onset of every played tick in hearing order, then the end.
    pub frames: Vec<u64>,
    /// Index into `frames` and written position of each stretch.
    pub spans: Vec<(usize, usize)>,
    pub notes: Vec<Note>,
    pub end: u64,
    /// Metronome and count-in as frame and frequency.
    pub clicks: Vec<(u64, f64)>,
    /// Channel of the clicks, behind instruments and chord symbols.
    pub click_channel: u16,
    /// First frame of the music behind the count-in.
    pub lead: u64,
    /// Exact length of one round if the music repeats from `lead`.
    pub cycle: Option<f64>,
}
/// How to listen. None of this belongs to the piece.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Play every written bar once.
    pub linear: bool,
    /// Exclusive end of a selected stretch, played as written.
    pub stop: Option<usize>,
    pub cycle: bool,
    pub click: bool,
    /// Bars counted in before the start.
    pub count: u8,
}
#[derive(Clone, Copy, Debug)]
enum Tempo {
    Bpm(f64),
    Ramp(Option<f64>),
    Restore,
    /// Factor on the tempo so far.
    Scale(f64),
    /// Back to the tempo of the opening.
    Primo,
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
    /// The same before rounding.
    exact: Vec<(f64, f64)>,
    /// Frames per tick by tempo alone.
    rate: Vec<f64>,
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
        let mut exact = vec![(0., 0.); starts.len()];
        let mut rate = Vec::with_capacity(starts.len());
        let mut bar = 0;
        let mut total: f64 = 0.;
        let mut bpm: f64 = 120.;
        let mut prior = bpm;
        let mut opening = bpm;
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
                Some(Tempo::Scale(by)) => {
                    bpm = (bpm * by).clamp(1., 1000.);
                    slope = 0.;
                }
                Some(Tempo::Primo) => {
                    bpm = opening;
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
            if i == 0 {
                opening = bpm;
            }
            // Integral of 60 / tempo over one tick. Accumulate before
            // rounding so subdivisions do not introduce timing drift.
            let seconds = if slope.abs() < 1e-10 {
                TICK / bpm
            } else {
                TICK * (slope / bpm).ln_1p() / slope
            };
            rate.push(seconds * f64::from(RATE) / speed);
            total += seconds * self.stretch[i] * f64::from(RATE) / speed;
            if !total.is_finite() || total <= 0. {
                return Err("Ungültiger Zeitverlauf");
            }
            stops[i + 1] = total.round_ties_even() as u64;
            exact[i + 1].1 = total;
            total += self.pause[i + 1] * f64::from(RATE) / speed;
            starts[i + 1] = total.round_ties_even() as u64;
            exact[i + 1].0 = total;
            bpm += slope;
        }
        Ok(Clock {
            starts,
            stops,
            exact,
            rate,
        })
    }
    /// Neither tempo nor hold changes inside a stretch.
    fn steady(&self, from: usize, to: usize) -> bool {
        self.tempo[from + 1..to].iter().all(Option::is_none)
            && self.pause[from + 1..to].iter().all(|p| *p == 0.)
            && self.stretch[from..to]
                .iter()
                .all(|s| *s == self.stretch[from])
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
        MarkParameters::Text(t) if !t.starts_with("rit ") && !t.starts_with("accel ") => {
            let marking = tempo::parse(t).and_then(|m| m.change());
            Ok(match marking.ok_or("Unbekanntes Tempo")? {
                tempo::Change::Rate(rate) => Tempo::Bpm(rate),
                tempo::Change::Scale(by) => Tempo::Scale(by),
                tempo::Change::Primo => Tempo::Primo,
            })
        }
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

/// Everything heard in one written context. Marks inside skipped endings do
/// not count, so an omitted first ending never colours the second.
struct Context<'a> {
    skipped: Vec<(usize, usize)>,
    piece: realize::Piece<'a>,
    clock: Clock,
    heard: level::Heard,
    chords: Vec<(usize, &'a Mark)>,
    /// Channel and ticks of every held pedal.
    pedals: Vec<(u16, usize, usize)>,
}
impl<'a> Context<'a> {
    /// End of the last sound, held by a pedal or not.
    fn last(&self) -> usize {
        let last = self.piece.last();
        let held = self.pedals.iter().filter(|p| p.1 < last).map(|p| p.2);
        held.fold(last, usize::max)
    }
    /// Notes released while the pedal is down sound until it comes up or the
    /// same key is struck again.
    fn hold(&self, notes: &mut [Note], cut: Cut) {
        let origin = self.clock.starts[cut.from];
        let mut strikes: HashMap<(u16, u8), Vec<u64>> = HashMap::new();
        if !self.pedals.is_empty() {
            for note in notes.iter() {
                let own = strikes.entry((note.channel, note.midi)).or_default();
                own.push(note.start);
            }
        }
        for &(channel, from, to) in &self.pedals {
            if from >= cut.to || to <= cut.from {
                continue;
            }
            let down = self.clock.starts[from.max(cut.from)] - origin;
            let up = self.clock.stops[to.min(cut.to)] - origin;
            for note in notes.iter_mut().filter(|n| n.channel == channel) {
                if note.end > down && note.end < up {
                    let again = strikes[&(channel, note.midi)].iter().copied();
                    let next = again.filter(|s| *s >= note.end).min();
                    note.end = next.map_or(up, |n| n.min(up));
                }
            }
        }
    }
    fn read(
        score: &'a Score,
        grid: &TickGrid<'_>,
        speed: f64,
        skipped: Vec<(usize, usize)>,
    ) -> Result<Self> {
        let slots = grid.end();
        let mut piece = realize::Piece::read(score, grid)?;
        let mut timing = Timing::new(grid.bounds());
        let mut levels = level::Levels::new(score, slots);
        let mut chords = Vec::new();
        let mut swings = Vec::new();
        let mut pedals = Vec::new();
        let omitted = |i: usize| skipped.iter().any(|s| (s.0..s.1).contains(&i));
        for mark in &score.marks {
            if mark.playback == PlaybackMode::Off || mark.kind == MarkKind::Tie {
                continue;
            }
            let point = |time| grid.position(time);
            match mark.anchor {
                MarkAnchor::TimeSpan { start, end } if mark.kind == MarkKind::Hairpin => {
                    if !omitted(point(start)?) {
                        levels.ramp(mark, point(start)?, point(end)?)?;
                    }
                }
                MarkAnchor::TimeSpan { start, end } if mark.kind == MarkKind::Pedal => {
                    let MarkScope::Instrument { instrument_id } = mark.scope else {
                        return Err("Instrument fehlt");
                    };
                    let mut parts = score.instruments.iter();
                    let part = parts.position(|i| i.id() == instrument_id);
                    let part = channel(part.ok_or("Instrument fehlt")?);
                    if !omitted(point(start)?) {
                        pedals.push((part, point(start)?, point(end)?));
                    }
                }
                // Heads store what sounds, the line only moves their place.
                MarkAnchor::TimeSpan { .. } if mark.kind == MarkKind::OctaveLine => {}
                MarkAnchor::Position { time } => {
                    let i = point(time)?;
                    if omitted(i) {
                        continue;
                    }
                    match (mark.kind, &mark.parameters) {
                        (MarkKind::Dynamic, _) => levels.set(mark, i)?,
                        (
                            MarkKind::Text
                            | MarkKind::Expression
                            | MarkKind::RehearsalMark
                            | MarkKind::RestBreak,
                            _,
                        ) => {}
                        (MarkKind::ChordSymbol, _) => chords.push((i, mark)),
                        _ if i == slots => {}
                        (MarkKind::Tempo, p) => match p {
                            MarkParameters::Text(t) if swing::parse(t).is_some() => {
                                swings.push((i, swing::parse(t).flatten()));
                            }
                            _ => timing.tempo[i] = Some(tempo(p)?),
                        },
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
        chords.sort_by_key(|c| (c.0, c.1.creation_order));
        piece.settle();
        swing::apply(&mut piece, score, grid, &timing, &mut swings)?;
        Ok(Self {
            skipped,
            clock: timing.map(speed)?,
            heard: levels.heard(),
            piece,
            chords,
            pedals,
        })
    }
}
/// Ticks played without interruption.
#[derive(Clone, Copy)]
struct Cut {
    from: usize,
    to: usize,
    /// Reached by a jump: nothing written before it still sounds.
    fresh: bool,
    /// Another stretch follows, so everything ends at `to`.
    closed: bool,
}

impl Timeline {
    /// Build a frame map for the entire piece before slicing at the cursor.
    /// This preserves tempo, dynamic state and notes sustained across the cut.
    pub fn piano(score: &Score, start: usize, speed: f64, preview: Option<usize>) -> Result<Self> {
        let Some(staff) = preview else {
            return Self::play(score, start, speed, Options::default());
        };
        let grid = TickGrid::new(score)?;
        if staff >= score.staves().count() || start >= grid.end() {
            return Err("Unbekannte Besetzung");
        }
        let context = Context::read(score, &grid, speed, Vec::new())?;
        let notes = context.piece.sample(staff, start, &context.heard);
        if notes.is_empty() {
            return Err(SILENT);
        }
        Ok(Self {
            frames: vec![0, realize::SAMPLE],
            spans: vec![(0, start)],
            notes,
            end: realize::SAMPLE,
            ..Self::default()
        })
    }
    /// Plan the piece from `start`, following its form unless told otherwise.
    /// The given keys of one staff, struck once.
    pub fn strike(score: &Score, staff: usize, keys: &[u8]) -> Result<Self> {
        let mut first = 0;
        let own = score.instruments.iter().position(|part| {
            first += part.staves.len();
            staff < first
        });
        let own = channel(own.ok_or("Unbekannte Besetzung")?);
        let note = |&midi: &u8| Note {
            start: 0,
            end: realize::SAMPLE,
            midi,
            velocity: 80,
            settle: 80,
            channel: own,
        };
        Ok(Self {
            frames: vec![0, realize::SAMPLE],
            spans: vec![(0, 0)],
            notes: keys.iter().map(note).collect(),
            end: realize::SAMPLE,
            ..Self::default()
        })
    }
    pub fn play(score: &Score, start: usize, speed: f64, options: Options) -> Result<Self> {
        let grid = TickGrid::new(score)?;
        if score.measures.is_empty() || score.instruments.is_empty() || start >= grid.end() {
            return Err("Unbekannte Besetzung");
        }
        let bounds = grid.bounds();
        let bar = grid.locate(start)?.0;
        if options.stop.is_some_and(|b| b <= start || b > grid.end()) {
            return Err("Ungültiger Bereich");
        }
        let repeats = !options.linear && options.stop.is_none();
        let mut runs = if repeats && !score.form_links.is_empty() {
            let broken = "Die Form ist nicht eindeutig";
            let form = form::Form::read(score, &grid).map_err(|_| broken)?;
            let mut runs = form.runs(0).map_err(|_| broken)?;
            // Der erste Besuch des Starttakts zählt.
            match runs.iter().position(|r| (r.from..r.to).contains(&bar)) {
                Some(first) => runs.drain(..first).for_each(drop),
                None => runs = form.runs(bar).map_err(|_| broken)?,
            }
            runs
        } else {
            vec![form::Run {
                from: bar,
                to: score.measures.len(),
                skipped: Vec::new(),
            }]
        };
        let mut contexts: Vec<Context<'_>> = Vec::new();
        let mut order = Vec::with_capacity(runs.len());
        for run in &runs {
            let skipped = run.skipped.iter();
            let skipped: Vec<_> = skipped.map(|s| (bounds[s.0], bounds[s.1])).collect();
            let known = contexts.iter().position(|c| c.skipped == skipped);
            order.push(match known {
                Some(known) => known,
                None => {
                    contexts.push(Context::read(score, &grid, speed, skipped)?);
                    contexts.len() - 1
                }
            });
        }
        // Leere Takte am Schluss klingen nicht nach.
        let last = contexts[0].last();
        while runs.len() > 1 && runs.last().is_some_and(|r| bounds[r.from] >= last) {
            runs.pop();
        }
        let mut line = Self {
            click_channel: channel(score.instruments.len() + 1),
            ..Self::default()
        };
        let opening = &contexts[order[0]].clock;
        line.count_in(&grid, score, start, opening.rate[start], options.count)?;
        line.end = line.lead;
        let mut exact = 0.;
        for (k, run) in runs.iter().enumerate() {
            let context = &contexts[order[k]];
            let closed = k + 1 < runs.len();
            let stop = options.stop.filter(|_| !closed);
            let cut = Cut {
                from: if k == 0 { start } else { bounds[run.from] },
                to: stop.unwrap_or(bounds[run.to]),
                fresh: k > 0 || stop.is_some(),
                closed: closed || stop.is_some(),
            };
            let clock = &context.clock;
            let origin = clock.starts[cut.from];
            let base = line.end;
            line.spans.push((line.frames.len(), cut.from));
            let frames = clock.starts[cut.from..cut.to].iter();
            line.frames.extend(frames.map(|f| base + f - origin));
            let mut notes = context.piece.play(score, clock, &context.heard, cut)?;
            context.hold(&mut notes, cut);
            notes.extend(chords::play(score, context, cut, last)?);
            line.notes.extend(notes.into_iter().map(|n| Note {
                start: base + n.start,
                end: base + n.end,
                ..n
            }));
            if options.click {
                for (bar, &begin) in bounds.iter().enumerate().take(run.to).skip(run.from) {
                    let measure = &score.measures[bar];
                    let beats = TickGrid::beats_of(measure)?;
                    let beats = pulses(beats, begin, !measure.is_pickup());
                    let beats = beats
                        .into_iter()
                        .filter(|b| (cut.from..cut.to).contains(&b.0));
                    let clicks = beats.map(|(at, tone)| (base + clock.starts[at] - origin, tone));
                    line.clicks.extend(clicks);
                }
            }
            let (stop, precise) = if closed {
                (clock.starts[cut.to], clock.exact[cut.to].0)
            } else {
                // Eine Schleife schließt am Taktstrich, sonst endet der letzte Ton.
                let edge = bounds.iter().copied().find(|b| options.cycle && *b >= last);
                let to = stop.unwrap_or(edge.unwrap_or(last).min(cut.to));
                (clock.stops[to], clock.exact[to].1)
            };
            exact += precise - clock.exact[cut.from].0;
            line.end = base + stop.saturating_sub(origin);
            if line.end > DAY {
                return Err("Die Wiedergabe wäre länger als ein Tag.");
            }
        }
        line.frames.push(line.end);
        line.cycle = options.cycle.then_some(exact);
        line.notes.sort_by_key(|n| (n.start, n.midi));
        if line.notes.is_empty() {
            return Err(SILENT);
        }
        Ok(line)
    }
    /// Full bars in the opening tempo.
    fn count_in(
        &mut self,
        grid: &TickGrid<'_>,
        score: &Score,
        start: usize,
        rate: f64,
        bars: u8,
    ) -> Result<()> {
        let bar = grid.locate(start)?.0;
        let measure = &score.measures[bar];
        let length = TickGrid::ticks(measure.nominal().duration())?;
        // Before a pickup the rest of its bar is counted as well.
        let open = match measure.is_pickup() {
            true => length - (grid.bounds()[bar + 1] - grid.bounds()[bar]),
            false => 0,
        };
        let frame = |tick: usize| (tick as f64 * rate).round_ties_even() as u64;
        for k in 0..usize::from(bars.min(4)) {
            for (at, tone) in pulses(TickGrid::beats(measure.nominal())?, k * length, true) {
                self.clicks.push((frame(at), tone));
            }
            self.lead = frame((k + 1) * length);
        }
        if bars > 0 && open > 0 {
            let begin = usize::from(bars.min(4)) * length;
            let beats = pulses(TickGrid::beats(measure.nominal())?, begin, true);
            for (at, tone) in beats.into_iter().filter(|b| b.0 < begin + open) {
                self.clicks.push((frame(at), tone));
            }
            self.lead = frame(begin + open);
        }
        Ok(())
    }
    /// Exact written position at a frame and its speed in ticks per frame.
    pub fn place(&self, frame: u64) -> (f64, f64) {
        let index = self
            .frames
            .partition_point(|&f| f <= frame)
            .saturating_sub(1);
        let index = index.min(self.frames.len().saturating_sub(2));
        let (from, to) = (self.frames[index], self.frames[index + 1]);
        let length = to.saturating_sub(from).max(1) as f64;
        let part = (frame.saturating_sub(from) as f64 / length).min(1.);
        (self.slot(frame) as f64 + part, 1. / length)
    }
    /// Written position sounding at a frame.
    pub fn slot(&self, frame: u64) -> usize {
        let index = self.frames.partition_point(|&f| f <= frame);
        let index = index.saturating_sub(1);
        let index = index.min(self.frames.len().saturating_sub(2));
        let span = self.spans.partition_point(|s| s.0 <= index);
        let (first, slot) = self.spans[span.saturating_sub(1)];
        slot + index - first
    }
}
/// Beats of a bar from `start` on with the tone of their click.
fn pulses(beats: Vec<usize>, start: usize, full: bool) -> Vec<(usize, f64)> {
    let mut at = start;
    let pulse = beats.into_iter().map(|beat| {
        let tone = if at == start && full { 1760. } else { 1320. };
        let pulse = (at, tone);
        at += beat;
        pulse
    });
    pulse.collect()
}
fn channel(index: usize) -> u16 {
    u16::try_from(index).unwrap_or(u16::MAX)
}
const SILENT: &str = "Keine spielbaren Noten ab dieser Position";
/// Longest planned piece in frames.
const DAY: u64 = 86_400 * RATE as u64;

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
