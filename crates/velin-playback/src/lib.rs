//! Sample-accurate playback planning for the editor's piano subset.
//! The planner owns no GUI data and runs entirely outside the audio callback.
#![forbid(unsafe_code)]
pub mod bend;
mod chords;
mod clock;
pub mod color;
pub mod form;
mod level;
mod realize;
mod strum;
pub mod swing;
pub mod tempo;
mod tremolo;
pub mod wedge;
pub use clock::Point;
use clock::{Clock, Tempo, Timing};
pub use color::Color;
use std::collections::{BTreeMap, HashMap};
use velin_model::{
    Mark, MarkAnchor, MarkKind, MarkParameters, MarkScope, PlaybackMode, Score, TickGrid,
};

pub const RATE: u32 = 48_000;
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
    /// Staff from the top, `Note::APART` without one.
    pub staff: u16,
    /// A stroke that rings out by itself, whatever its written length.
    pub rings: bool,
    /// Semitones the pitch slides until the end.
    pub glide: i8,
    /// Curve of the pitch over the length of the note.
    pub bend: Option<bend::Bend>,
    /// Sound differing from the usual one of its channel.
    pub color: Color,
    /// How a bowed string plays it, other sounds ignore this.
    pub bow: Bow,
    /// Where a fretted string sounds, other sounds ignore this.
    pub pick: Pick,
}
/// Place of a note on a fretted instrument.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub struct Pick {
    /// String counted from the highest, 0 while unknown.
    pub string: u8,
    pub fret: u8,
    /// Struck while the hand mutes the string, without a pitch.
    pub dead: bool,
}
/// Strokes of a tremolo that recorded strings play as one sound.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub enum Roll {
    #[default]
    None,
    /// The whole tremolo starts here and takes this many frames.
    First(u64),
    /// Contained in the first one.
    Rest,
}
/// Bowing of a note.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub struct Bow {
    /// Continues the bow of the last note.
    pub from: bool,
    /// The next note continues this bow.
    pub to: bool,
    /// Played off the string.
    pub short: bool,
    pub accent: bool,
    /// Strength at each quarter of the length, 0 where unknown.
    pub course: [u8; 4],
    pub roll: Roll,
}
impl Note {
    /// Staff of an accompaniment that belongs to none.
    pub const APART: u16 = u16::MAX;
    pub(crate) fn line(staff: usize) -> u16 {
        u16::try_from(staff).unwrap_or(Self::APART)
    }
    /// The chromatic steps of a slide, for sounds without gliding pitch.
    #[must_use]
    pub fn steps(&self) -> Vec<Self> {
        let count = u64::from(self.glide.unsigned_abs());
        if count == 0 {
            return vec![self.clone()];
        }
        let length = self.end.saturating_sub(self.start).max(count);
        let at = |k: u64| self.start + length * k / count;
        let way = i16::from(self.glide.signum());
        (0..count)
            .map(|k| Self {
                start: at(k),
                end: at(k + 1),
                midi: (i16::from(self.midi) + way * k as i16).clamp(0, 127) as u8,
                glide: 0,
                ..self.clone()
            })
            .collect()
    }
}
#[derive(Debug, Clone, Default)]
pub struct Timeline {
    /// Stützpunkte in der Reihenfolge des Hörens, zuletzt das Ende.
    pub points: Vec<Point>,
    pub notes: Vec<Note>,
    /// Channel and frames of every held pedal, in playing order.
    pub pedals: Vec<(u16, u64, u64)>,
    pub end: u64,
    /// Metronome and count-in as frame and frequency.
    pub clicks: Vec<(u64, f64)>,
    /// Channel of the clicks, behind instruments and chord symbols.
    pub click_channel: u16,
    pub click: Click,
    /// Factor of the practice tempo, 0 without one.
    pub speed: f64,
    /// First frame of the music behind the count-in.
    pub lead: u64,
    /// Exact length of one round if the music repeats from `lead`.
    pub cycle: Option<f64>,
}
/// Sound of the metronome.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Click {
    #[default]
    Beep,
    Clockwork,
    Woodblock,
    Claves,
    Sticks,
    Rim,
    Cowbell,
    Hat,
}
impl Click {
    pub const ALL: [Self; 8] = [
        Self::Beep,
        Self::Clockwork,
        Self::Woodblock,
        Self::Claves,
        Self::Sticks,
        Self::Rim,
        Self::Cowbell,
        Self::Hat,
    ];
    pub const fn id(self) -> &'static str {
        match self {
            Self::Beep => "beep",
            Self::Clockwork => "clockwork",
            Self::Woodblock => "woodblock",
            Self::Claves => "claves",
            Self::Sticks => "sticks",
            Self::Rim => "rim",
            Self::Cowbell => "cowbell",
            Self::Hat => "hat",
        }
    }
    /// Unknown names keep the usual sound.
    pub fn named(id: &str) -> Self {
        let own = Self::ALL.into_iter().find(|c| c.id() == id);
        own.unwrap_or_default()
    }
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
    /// Keep the written release of notes under a pedal, for formats that
    /// carry the pedal itself.
    pub keys: bool,
    /// Run up to `stop` even if nothing sounds, for recording.
    pub blank: bool,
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
        MarkParameters::Text(t) => {
            let marking = tempo::parse(t).and_then(|m| m.change());
            Ok(match marking.ok_or("Unbekanntes Tempo")? {
                tempo::Change::Rate(rate) => Tempo::Bpm(rate),
                tempo::Change::Scale(by) => Tempo::Scale(by),
                tempo::Change::Primo => Tempo::Primo,
            })
        }
        _ => Err("Unbekanntes Tempo"),
    }
}
/// Trägt eine Tempoangabe an ihrer Stelle ein. Mit `end` ist sie ein Verlauf,
/// ältere Verläufe ohne Ende reichen bis zum Taktstrich.
fn pace(timing: &mut Timing, p: &MarkParameters, at: usize, end: Option<usize>) -> Result<()> {
    let old = |t: &str| t == "rit" || t.starts_with("rit ") || t.starts_with("accel ");
    match p {
        MarkParameters::Text(t) if end.is_some() || old(t) => {
            let own = tempo::gradual(t).ok_or("Ungültiges Tempoziel")?;
            let ramp = clock::Ramp {
                goal: own.goal.map(f64::from),
                factor: own.factor(),
                fixed: own.share.is_some(),
                end,
            };
            timing.ramps.insert(at, ramp);
        }
        _ => {
            timing.tempo.insert(at, tempo(p)?);
        }
    }
    Ok(())
}
/// Tempo am Beginn und am Ende jedes Verlaufs, nach seinem Beginn geordnet.
///
/// # Errors
/// Wenn eine Tempoangabe nicht lesbar ist.
pub fn paces(score: &Score, grid: &TickGrid<'_>) -> Result<BTreeMap<usize, (f64, f64)>> {
    let mut timing = Timing::new(grid.bounds());
    for mark in score
        .marks
        .iter()
        .filter(|m| m.playback != PlaybackMode::Off)
    {
        match (mark.kind, mark.anchor) {
            (MarkKind::Tempo, MarkAnchor::Position { time }) => {
                let swings = matches!(&mark.parameters, MarkParameters::Text(t) if swing::parse(t).is_some());
                let at = grid.position(time)?;
                if !swings && at < grid.end() {
                    pace(&mut timing, &mark.parameters, at, None)?;
                }
            }
            (MarkKind::TempoLine, MarkAnchor::TimeSpan { start, end }) => {
                let (from, to) = (grid.position(start)?, grid.position(end)?);
                pace(&mut timing, &mark.parameters, from, Some(to))?;
            }
            _ => {}
        }
    }
    let clock = timing.map(1.)?;
    let next = |at: usize| grid.bounds().iter().find(|b| **b > at).copied();
    let own = timing.ramps.iter();
    Ok(own
        .map(|(&at, ramp)| {
            let end = ramp.end.or_else(|| next(at)).unwrap_or(grid.end());
            (at, clock.pace(at, end))
        })
        .collect())
}

/// Everything heard in one written context. Marks inside skipped endings do
/// not count, so an omitted first ending never colours the second.
struct Context<'a> {
    skipped: Vec<(usize, usize)>,
    piece: realize::Piece<'a>,
    clock: Clock,
    heard: level::Heard,
    chords: Vec<(usize, &'a Mark)>,
    /// End of the last sounding chord symbol.
    chords_end: usize,
    /// Channel and ticks of every held pedal.
    pedals: Vec<(u16, usize, usize)>,
}
impl<'a> Context<'a> {
    /// End of the last sound, held by a pedal or not.
    fn last(&self) -> usize {
        let last = self.piece.last().max(self.chords_end);
        let held = self.pedals.iter().filter(|p| p.1 < last).map(|p| p.2);
        held.fold(last, usize::max)
    }
    /// Notes released while the pedal is down sound until it comes up or the
    /// same key is struck again.
    /// Returns the pedals of this stretch as channel, first and last frame.
    fn hold(&self, notes: &mut [Note], cut: Cut, keys: bool) -> Vec<(u16, u64, u64)> {
        let mut held = Vec::new();
        let origin = self.clock.start(cut.from);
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
            let down = self.clock.start(from.max(cut.from)) - origin;
            let up = self.clock.stop(to.min(cut.to)) - origin;
            held.push((channel, down, up));
            for note in notes.iter_mut().filter(|n| n.channel == channel && !keys) {
                if note.end > down && note.end < up {
                    let again = strikes[&(channel, note.midi)].iter().copied();
                    let next = again.filter(|s| *s >= note.end).min();
                    note.end = next.map_or(up, |n| n.min(up));
                }
            }
        }
        held
    }
    fn read(
        score: &'a Score,
        grid: &TickGrid<'_>,
        speed: f64,
        skipped: Vec<(usize, usize)>,
    ) -> Result<Self> {
        let slots = grid.end();
        let mut piece = realize::Piece::read(score, grid)?;
        piece.strum()?;
        piece.finger(score)?;
        let mut timing = Timing::new(grid.bounds());
        for section in &score.sections {
            let bar = score.measure_index(section.start_measure);
            let pause = section.pause_before_seconds;
            if let (Some(bar), Some(pause)) = (bar, pause) {
                let seconds = pause.numerator() as f64 / pause.denominator() as f64;
                timing.pause(grid.bounds()[bar], seconds.clamp(0., 60.));
            }
        }
        let mut levels = level::Levels::new(score);
        let mut chords = Vec::new();
        let mut swings = Vec::new();
        let mut pedals = Vec::new();
        let omitted = |i: usize| skipped.iter().any(|s| (s.0..s.1).contains(&i));
        for mark in &score.marks {
            let tie = matches!(mark.kind, MarkKind::Tie | MarkKind::TieIn);
            if mark.playback == PlaybackMode::Off || tie {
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
                MarkAnchor::TimeSpan { start, end } if mark.kind == MarkKind::TempoLine => {
                    if !omitted(point(start)?) {
                        let to = Some(point(end)?);
                        pace(&mut timing, &mark.parameters, point(start)?, to)?;
                    }
                }
                // Heads store what sounds, the line only moves their place.
                MarkAnchor::TimeSpan { .. }
                    if matches!(mark.kind, MarkKind::OctaveLine | MarkKind::TechniqueLine) => {}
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
                            | MarkKind::RestBreak
                            | MarkKind::BarRepeat
                            | MarkKind::HarpPedal
                            | MarkKind::Fretboard
                            | MarkKind::Analysis
                            | MarkKind::Figures,
                            _,
                        ) => {}
                        (MarkKind::ChordSymbol, _) => chords.push((i, mark)),
                        _ if i == slots => {}
                        (MarkKind::Tempo, p) => match p {
                            MarkParameters::Text(t) if swing::parse(t).is_some() => {
                                swings.push((i, swing::parse(t).flatten()));
                            }
                            _ => {
                                pace(&mut timing, p, i, None)?;
                            }
                        },
                        (MarkKind::Fermata, MarkParameters::Numeric(n))
                            if (100..=1600).contains(n) =>
                        {
                            let MarkScope::Staff { staff_id } = mark.scope else {
                                return Err("Zeile fehlt");
                            };
                            let line = score.staves().position(|s| s.id() == staff_id);
                            // Über einer Ganztaktpause hält sie den ganzen Takt.
                            let length = match piece.longest(line.ok_or("Zeile fehlt")?, i) {
                                0 => {
                                    let next = grid.bounds().iter().find(|b| **b > i);
                                    next.map_or(0, |b| b - i)
                                }
                                own => own,
                            };
                            timing.hold(i, i + length, *n as f64 / 100.);
                        }
                        _ => return Err("Noch nicht unterstütztes Zeichen"),
                    }
                }
                _ => piece.mark(mark, &mut timing)?,
            }
        }
        chords.sort_by_key(|c| (c.0, c.1.creation_order));
        let chords_end = chords::end(&chords, grid.bounds());
        piece.colors = Some(color::Colors::read(score, grid, omitted)?);
        piece.settle();
        swing::apply(&mut piece, score, grid, &timing, &mut swings)?;
        Ok(Self {
            skipped,
            clock: timing.map(speed)?,
            heard: levels.heard(),
            piece,
            chords,
            chords_end,
            pedals,
        })
    }
}
/// Köpfe, in die ein Haltebogen aus dem Stammteil führt.
#[must_use]
pub fn entering(score: &Score) -> std::collections::HashSet<velin_model::ObjectId> {
    let marks = score.marks.iter().filter(|m| m.kind == MarkKind::TieIn);
    let heads = marks.filter_map(|m| match m.anchor {
        MarkAnchor::Head { head_id } => Some(head_id),
        _ => None,
    });
    heads.collect()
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
        let score = &*strum::strummed(score, &grid)?;
        if staff >= score.staves().count() || start >= grid.end() {
            return Err("Unbekannte Besetzung");
        }
        let context = Context::read(score, &grid, speed, Vec::new())?;
        let mut notes = context.piece.sample(staff, start, &context.heard);
        if notes.is_empty() {
            return Err(SILENT);
        }
        drums(score, &mut notes);
        Ok(Self {
            points: still(start),
            notes,
            end: realize::SAMPLE,
            ..Self::default()
        })
    }
    /// One chord symbol, struck by the instrument it stands above.
    pub fn chord(score: &Score, mark: velin_model::ObjectId) -> Result<Self> {
        const RING: u64 = 43_200;
        let own = score.marks.iter().find(|m| m.id() == mark);
        let notes = chords::alone(score, own.ok_or("Akkord fehlt")?, RING)?;
        if notes.is_empty() {
            return Err(SILENT);
        }
        Ok(Self {
            points: still(0),
            notes,
            end: RING,
            ..Self::default()
        })
    }
    /// One bar of four beats to choose a sound for the metronome by.
    pub fn sample_click(score: &Score, click: Click) -> Self {
        const BEAT: u64 = 21_600;
        Self {
            points: still(0),
            clicks: (0..4)
                .map(|k| (k * BEAT, if k == 0 { ACCENT } else { BEATS }))
                .collect(),
            click_channel: channel(score.instruments.len() + 1),
            click,
            end: 4 * BEAT,
            ..Self::default()
        }
    }
    /// The given keys of one staff with their strings, struck once.
    pub fn strike(score: &Score, staff: usize, slot: usize, keys: &[(u8, u8)]) -> Result<Self> {
        let mut first = 0;
        let own = score.instruments.iter().position(|part| {
            first += part.staves.len();
            staff < first
        });
        let own = channel(own.ok_or("Unbekannte Besetzung")?);
        let grid = TickGrid::new(score)?;
        let color = color::Colors::read(score, &grid, |_| false)?.at(own, slot);
        let note = |&(midi, string): &(u8, u8)| Note {
            start: 0,
            end: realize::SAMPLE,
            midi,
            velocity: 80,
            settle: 80,
            channel: own,
            staff: Note::line(staff),
            rings: false,
            glide: 0,
            bend: None,
            color,
            bow: Bow::default(),
            pick: Pick {
                string,
                ..Pick::default()
            },
        };
        let mut notes: Vec<_> = keys.iter().map(note).collect();
        drums(score, &mut notes);
        Ok(Self {
            points: still(0),
            notes,
            end: realize::SAMPLE,
            ..Self::default()
        })
    }
    /// Plan the piece from `start`, following its form unless told otherwise.
    pub fn play(score: &Score, start: usize, speed: f64, options: Options) -> Result<Self> {
        let grid = TickGrid::new(score)?;
        let score = &*strum::strummed(score, &grid)?;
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
        let entering = entering(score);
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
            speed,
            ..Self::default()
        };
        let opening = &contexts[order[0]].clock;
        line.count_in(&grid, score, start, opening.rate(start), options.count)?;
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
            let origin = clock.start(cut.from);
            let base = line.end;
            let played = line.points.last().map_or(0, |p| p.tick);
            let points = clock.points(cut.from, cut.to).into_iter();
            line.points.extend(points.map(|(frame, slot)| Point {
                frame: base as f64 + frame - origin as f64,
                tick: played + slot - cut.from,
                slot,
            }));
            let mut notes = context.piece.play(score, clock, &context.heard, cut)?;
            let held = context.hold(&mut notes, cut, options.keys).into_iter();
            line.pedals
                .extend(held.map(|p| (p.0, base + p.1, base + p.2)));
            drums(score, &mut notes);
            notes.extend(chords::play(score, context, cut, last)?);
            // In eine Klammer gebundene Töne klingen weiter statt neu.
            if k > 0 && !entering.is_empty() {
                let before = &contexts[order[k - 1]].piece;
                let left = before.edge(|s| s.1 == bounds[runs[k - 1].to], None);
                let into = context.piece.edge(|s| s.0 == cut.from, Some(&entering));
                for key in into.iter().filter(|key| left.contains(key)) {
                    let own = |n: &Note| (n.channel, n.midi) == *key;
                    let new = notes.iter().position(|n| own(n) && n.start == 0);
                    let old = line
                        .notes
                        .iter_mut()
                        .filter(|n| own(n))
                        .max_by_key(|n| n.start);
                    if let (Some(new), Some(old)) = (new, old) {
                        old.end = base + notes.remove(new).end;
                    }
                }
            }
            line.notes.extend(notes.into_iter().map(|n| Note {
                start: base + n.start,
                end: base + n.end,
                ..n
            }));
            if options.click {
                for (bar, &begin) in bounds.iter().enumerate().take(run.to).skip(run.from) {
                    let measure = &score.measures[bar];
                    let beats = TickGrid::beats_of(score, bar)?;
                    let beats = pulses(beats, begin, !measure.is_pickup());
                    let beats = beats
                        .into_iter()
                        .filter(|b| (cut.from..cut.to).contains(&b.0));
                    let clicks = beats.map(|(at, tone)| (base + clock.start(at) - origin, tone));
                    line.clicks.extend(clicks);
                }
            }
            let (stop, precise) = if closed {
                (clock.start(cut.to), clock.onset(cut.to))
            } else {
                // Eine Schleife schließt am Taktstrich, sonst endet der letzte Ton.
                let edge = bounds.iter().copied().find(|b| options.cycle && *b >= last);
                let to = stop.unwrap_or(edge.unwrap_or(last).min(cut.to));
                (clock.stop(to), clock.release(to))
            };
            exact += precise - clock.onset(cut.from);
            line.end = base + stop.saturating_sub(origin);
            if line.end > DAY {
                return Err("Die Wiedergabe wäre länger als ein Tag.");
            }
        }
        line.close();
        line.cycle = options.cycle.then_some(exact);
        line.notes.sort_by_key(|n| (n.start, n.midi));
        if line.notes.is_empty() && !options.blank {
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
    /// Nach dem letzten Klang läuft keine Position mehr.
    fn close(&mut self) {
        let end = self.end as f64;
        let keep = self.points.partition_point(|p| p.frame < end).max(1);
        let (tick, slot) = match self.points.get(keep) {
            Some(next) => {
                let last = self.points[keep - 1];
                let part = (end - last.frame) / (next.frame - last.frame);
                let ticks = (part * (next.tick - last.tick) as f64).round() as usize;
                (last.tick + ticks, last.slot + ticks)
            }
            None => (self.points[keep - 1].tick, self.points[keep - 1].slot),
        };
        self.points.truncate(keep);
        self.points.push(Point {
            frame: end,
            tick,
            slot,
        });
    }
    /// Stretch around a frame.
    fn around(&self, frame: f64) -> (Point, Point) {
        let index = self.points.partition_point(|p| p.frame <= frame).max(1) - 1;
        let index = index.min(self.points.len().saturating_sub(2));
        (self.points[index], self.points[index + 1])
    }
    /// Exact written position at a frame and its speed in ticks per frame.
    pub fn place(&self, frame: u64) -> (f64, f64) {
        let (a, b) = self.around(frame as f64);
        let length = (b.frame - a.frame).max(1.);
        let part = ((frame as f64 - a.frame) / length).clamp(0., 1.);
        let ticks = (b.tick - a.tick) as f64;
        (a.slot as f64 + part * ticks, ticks / length)
    }
    /// Frame at which a written position sounds, of several the one closest to
    /// `near`.
    pub fn find(&self, place: f64, near: f64) -> Option<u64> {
        let frames = self.points.windows(2).filter_map(|w| {
            let ticks = (w[1].tick - w[0].tick) as f64;
            let part = (place - w[0].slot as f64) / ticks.max(1e-9);
            let inside = ticks > 0. && (0. ..1.).contains(&part);
            inside.then(|| w[0].frame + part * (w[1].frame - w[0].frame))
        });
        let best = frames.min_by(|a, b| (a - near).abs().total_cmp(&(b - near).abs()));
        best.map(|frame| frame.round_ties_even().max(0.) as u64)
    }
    /// Written position sounding at a frame.
    pub fn slot(&self, frame: u64) -> usize {
        // Onsets are rounded to whole frames.
        let frame = frame as f64 + 0.5;
        let (a, b) = self.around(frame);
        let part = ((frame - a.frame) / (b.frame - a.frame).max(1.)).clamp(0., 1.);
        let ticks = b.tick - a.tick;
        a.slot + ((part * ticks as f64) as usize).min(ticks.saturating_sub(1))
    }
    /// Ticks played since the beginning at a frame.
    pub fn tick(&self, frame: u64) -> f64 {
        let (a, b) = self.around(frame as f64);
        let part = ((frame as f64 - a.frame) / (b.frame - a.frame).max(1.)).clamp(0., 1.);
        a.tick as f64 + part * (b.tick - a.tick) as f64
    }
    /// Ununterbrochen gespielte Strecken als gespielte und geschriebene
    /// Position des Beginns und Länge.
    pub fn runs(&self) -> Vec<(usize, usize, usize)> {
        let mut runs: Vec<(usize, usize, usize)> = Vec::new();
        for p in &self.points {
            match runs.last_mut() {
                Some(run) if run.1 + p.tick == run.0 + p.slot => run.2 = p.tick - run.0,
                _ => runs.push((p.tick, p.slot, 0)),
            }
        }
        runs
    }
}
/// Ein Hörbeispiel bleibt an seiner Stelle.
fn still(slot: usize) -> Vec<Point> {
    let point = |frame: u64| Point {
        frame: frame as f64,
        tick: 0,
        slot,
    };
    vec![point(0), point(realize::SAMPLE)]
}
/// Tones of the first and of the other beats of a bar.
const ACCENT: f64 = 1760.;
const BEATS: f64 = 1320.;
/// Every higher click begins a bar.
pub const ACCENTED: f64 = 1500.;
/// Beats of a bar from `start` on with the tone of their click.
fn pulses(beats: Vec<usize>, start: usize, full: bool) -> Vec<(usize, f64)> {
    let mut at = start;
    let pulse = beats.into_iter().map(|beat| {
        let tone = if at == start && full { ACCENT } else { BEATS };
        let pulse = (at, tone);
        at += beat;
        pulse
    });
    pulse.collect()
}
/// Schläge klingen frei aus, bis ein anderer derselben Gruppe sie dämpft.
fn drums(score: &Score, notes: &mut [Note]) {
    for (i, part) in score.instruments.iter().enumerate() {
        let Some(kit) = &part.kit else { continue };
        let own = channel(i);
        let group = |midi: u8| {
            let stroke = kit.strokes.iter().find(|s| s.key == midi);
            stroke.map_or(0, |s| s.damping)
        };
        let mut strikes: Vec<(u8, u64)> = notes
            .iter()
            .filter(|n| n.channel == own)
            .map(|n| (group(n.midi), n.start))
            .filter(|s| s.0 > 0)
            .collect();
        strikes.sort_unstable();
        for note in notes.iter_mut().filter(|n| n.channel == own) {
            let wanted = (group(note.midi), note.start);
            let next = strikes.partition_point(|s| *s <= wanted);
            let next = strikes
                .get(next)
                .filter(|s| wanted.0 > 0 && s.0 == wanted.0);
            note.rings = next.is_none();
            if let Some(next) = next {
                note.end = next.1;
            }
        }
    }
}
fn channel(index: usize) -> u16 {
    u16::try_from(index).unwrap_or(u16::MAX)
}
const SILENT: &str = "Keine spielbaren Noten ab dieser Position";
/// Longest planned piece in frames.
const DAY: u64 = 86_400 * RATE as u64;
