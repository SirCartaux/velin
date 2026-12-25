//! Schrägstriche greifen den Akkord, dessen Symbol gerade gilt. Vor der
//! Planung werden sie zu gewöhnlichen Akkorden, damit Haltebögen, Dynamik,
//! Artikulation und Zeitmaß wie bei Noten wirken.
use crate::{Result, chords};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};
use velin_instruments::Family;
use velin_model::{
    EventKind, Mark, MarkAnchor, MarkKind, MarkParameters, MarkScope, NoteHead, ObjectId,
    PlaybackMode, Score, SlashLook, SoundingPitch, StringFret, TickGrid,
};
use velin_notation::{ChordSymbol, Grip, grips};
use velin_time::Rational64;
use velin_tuning::Board;

/// Mehr Saiten greift ein Vorschlag nicht, tiefere bleiben stumm.
const REACH: usize = 6;

/// Ein Akkordsymbol oder Griffbild mit seinem Beginn.
type Placed<'a> = (usize, &'a Mark);
/// Töne eines Schlags, von unten nach oben, mit ihrer Saite ab 1.
type Keys = Vec<(u8, Option<u8>)>;

/// Wie ein Instrument einen Akkord spielt.
pub(crate) enum Hand {
    /// Als Griff über mehrere Saiten.
    Strings(Board),
    /// Nur den Basston.
    Bass(Board),
    /// In enger Lage.
    Keys,
}
impl Hand {
    /// Eine Gitarre in üblicher Stimmung, für Griffbilder ohne eigene.
    pub fn guitar() -> Option<Self> {
        let own = velin_tuning::usual("guitar-nylon")?;
        Some(Self::Strings(Board::new(&own)))
    }
    /// Ob Griffe über mehrere Saiten gehen.
    pub const fn strums(&self) -> bool {
        matches!(self, Self::Strings(_))
    }
    /// Bund eines Tons auf einer Saite ab 1.
    pub fn fret(&self, key: u8, string: u8) -> u8 {
        let (Self::Strings(board) | Self::Bass(board)) = self else {
            return 0;
        };
        let open = usize::from(string)
            .checked_sub(1)
            .and_then(|s| board.open.get(s));
        open.map_or(0, |open| key.saturating_sub(*open))
    }
    pub fn of(score: &Score, line: usize, bar: usize) -> Option<Self> {
        let part = score.instrument_at(line).filter(|p| p.kit.is_none())?;
        let change = score.change_at(part, bar);
        let id = change.map_or(&part.profile_id, |c| &c.profile_id);
        let family = velin_instruments::profile(id)?.family;
        match (family, Board::at(score, line, bar)) {
            (Family::Plucked, Some(board)) => {
                let deep = board.open.iter().min().is_some_and(|o| *o < 30);
                let high = board.open.iter().max().is_some_and(|o| *o > 50);
                Some(match deep && !high {
                    true => Self::Bass(board),
                    false => Self::Strings(board),
                })
            }
            (Family::Plucked | Family::Keyboard, _) => Some(Self::Keys),
            _ => None,
        }
    }
    /// Töne des Akkords, ein eigenes Griffbild geht vor.
    pub fn keys(&self, chord: &ChordSymbol, shape: Option<&Grip>) -> Option<Keys> {
        match self {
            Self::Strings(board) => {
                let count = board.open.len();
                let own = shape.filter(|s| s.strings.len() == count);
                let frets = match own {
                    Some(own) => own.strings.clone(),
                    None => usual(board, chord)?,
                };
                // Griffe zählen ab der tiefsten Saite, das Griffbrett ab der ersten.
                let open = board.open.iter().rev().zip(frets).enumerate();
                let own = open.filter_map(|(i, (open, fret))| {
                    let key = open + fret?.max(board.covered);
                    Some((key, u8::try_from(count - i).ok()))
                });
                Some(own.collect())
            }
            Self::Bass(board) => {
                let bass = chord.classes()?.1;
                let lowest = board.open.iter().min()? + board.covered;
                Some(vec![(lowest + (bass + 12 - lowest % 12) % 12, None)])
            }
            Self::Keys => {
                let own = chord.pitches().ok()?;
                let own = own.iter().filter_map(|p| p.semitone().ok());
                let own = own.filter_map(|s| u8::try_from(s.numerator()).ok());
                let mut own: Vec<_> = own.filter(|k| *k < 128).map(|k| (k, None)).collect();
                own.sort_unstable();
                own.dedup();
                Some(own)
            }
        }
    }
}
/// Der üblichste Griff eines Akkords, je Saite von der tiefsten an.
fn usual(board: &Board, chord: &ChordSymbol) -> Option<Vec<Option<u8>>> {
    type Asked = (Vec<u8>, u8, Vec<(u8, bool)>, u8);
    type Known = HashMap<Asked, Option<Vec<Option<u8>>>>;
    static KNOWN: LazyLock<Mutex<Known>> = LazyLock::new(Mutex::default);
    let (tones, bass) = chord.classes()?;
    let open: Vec<_> = board.open.iter().rev().map(|o| o + board.covered).collect();
    let spare = open.len().saturating_sub(REACH);
    let frets = board.frets.saturating_sub(board.covered);
    let asked = (open[spare..].to_vec(), frets, tones, bass);
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let found = known.entry(asked).or_insert_with_key(|asked| {
        let own = grips(&asked.0, asked.1, &asked.2, asked.3);
        own.into_iter().next().map(|g| g.strings)
    });
    let covered = |fret: &Option<u8>| fret.map(|f| f + board.covered);
    let found = found.as_ref()?.iter().map(covered);
    Some(std::iter::repeat_n(None, spare).chain(found).collect())
}
/// Der Satz mit gegriffenen Schrägstrichen, ohne sie unverändert.
pub(crate) fn strummed<'a>(score: &'a Score, grid: &TickGrid<'_>) -> Result<Cow<'a, Score>> {
    let voices = score.staves().flat_map(|s| &s.measures);
    let mut events = voices.flat_map(|m| m.voices.voices.iter().flatten());
    if !events.any(|e| e.look.slash != SlashLook::None) {
        return Ok(Cow::Borrowed(score));
    }
    let mut symbols: HashMap<ObjectId, Vec<Placed<'_>>> = HashMap::new();
    let mut shapes = HashMap::new();
    for mark in &score.marks {
        if let (MarkScope::Instrument { instrument_id }, MarkAnchor::Position { time }) =
            (mark.scope, mark.anchor)
        {
            let at = grid.position(time)?;
            match mark.kind {
                MarkKind::ChordSymbol => symbols.entry(instrument_id).or_default().push((at, mark)),
                MarkKind::Fretboard => drop(shapes.insert((instrument_id, at), mark)),
                _ => {}
            }
        }
    }
    if symbols.is_empty() {
        return Ok(Cow::Borrowed(score));
    }
    for own in symbols.values_mut() {
        own.sort_by_key(|c| (c.0, c.1.creation_order));
    }
    let mut own = score.clone();
    let mut struck: HashMap<ObjectId, Vec<(ObjectId, u8)>> = HashMap::new();
    let mut line = 0;
    let mut above = None;
    for (part, copy) in score.instruments.iter().zip(&mut own.instruments) {
        // Ohne eigene Symbole gelten die der nächsten Stimme darüber.
        let named = symbols.get(&part.id()).or(above);
        above = named;
        for staff in &mut copy.staves {
            let here = line;
            line += 1;
            let Some(named) = named else { continue };
            for (bar, measure) in staff.measures.iter_mut().enumerate() {
                let mut hand = None;
                for event in measure.voices.voices.iter_mut().flatten() {
                    if event.look.slash == SlashLook::None || event.look.silent {
                        continue;
                    }
                    let at = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                    let id = event.id();
                    let EventKind::Chord { heads } = &mut event.kind else {
                        continue;
                    };
                    let next = named.partition_point(|c| c.0 <= at);
                    let Some(&(from, mark)) = next.checked_sub(1).and_then(|i| named.get(i)) else {
                        continue;
                    };
                    let MarkParameters::Text(text) = &mark.parameters else {
                        continue;
                    };
                    let chord = ChordSymbol::in_key(text, chords::fifths(score, mark));
                    let shape = shapes.get(&(part.id(), from));
                    let shape = shape.and_then(|m| match &m.parameters {
                        MarkParameters::Text(text) => Grip::parse(text).ok(),
                        _ => None,
                    });
                    let hand = hand.get_or_insert_with(|| Hand::of(score, here, bar));
                    let keys = hand.as_ref().and_then(|h| h.keys(&chord, shape.as_ref()));
                    let Some(keys) = keys.filter(|k| !k.is_empty()) else {
                        continue;
                    };
                    let first = heads[0].clone();
                    let mut new = Vec::with_capacity(keys.len());
                    for (k, (key, string)) in keys.into_iter().enumerate() {
                        let name = related(first.id(), k)?;
                        let pitch = Rational64::new(key.into(), 1).map_err(|_| "Akkord")?;
                        let mut head = NoteHead::new(
                            name,
                            id,
                            first.written,
                            SoundingPitch::new(pitch, 0),
                            first.creation_order,
                        );
                        head.string_fret = string.map(|string| StringFret { string, fret: 0 });
                        head.look.shape = first.look.shape;
                        new.push(head);
                    }
                    let all = new.iter().map(|h| (h.id(), key_of(h))).collect();
                    struck.insert(first.id(), all);
                    *heads = new;
                    event.playback = PlaybackMode::Auto;
                }
            }
        }
    }
    let mut more = Vec::new();
    for mark in own.marks.iter_mut().filter(|m| m.kind == MarkKind::Tie) {
        let MarkAnchor::TwoHeads { first, second } = mark.anchor else {
            continue;
        };
        let (Some(a), Some(b)) = (struck.get(&first), struck.get(&second)) else {
            continue;
        };
        if !a.iter().map(|k| k.1).eq(b.iter().map(|k| k.1)) {
            // Unter einem neuen Symbol schlägt die Hand neu an.
            mark.playback = PlaybackMode::Off;
            continue;
        }
        for (k, (first, second)) in a.iter().zip(b).enumerate().skip(1) {
            let anchor = MarkAnchor::TwoHeads {
                first: first.0,
                second: second.0,
            };
            let id = related(mark.id(), k)?;
            let tie = Mark::new(id, MarkKind::Tie, anchor, mark.creation_order);
            more.push(tie.map_err(|_| "Haltebogen")?);
        }
    }
    own.marks.extend(more);
    Ok(Cow::Owned(own))
}
fn key_of(head: &NoteHead) -> u8 {
    u8::try_from(head.sounding.semitones().numerator()).unwrap_or(0)
}
/// Kennung eines weiteren Tons, nur für die Planung.
fn related(id: ObjectId, k: usize) -> Result<ObjectId> {
    let mut bytes = *id.as_bytes();
    bytes[15] ^= u8::try_from(k).unwrap_or(0);
    ObjectId::from_v4_bytes(bytes).map_err(|_| "Kennung")
}
