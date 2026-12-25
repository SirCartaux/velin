//! Begleitung aus Akkordsymbolen nach N09. Ein Akkord gilt bis zum nächsten
//! Symbol desselben Instruments, „N.C.“ beendet ihn.
use crate::strum::Hand;
use crate::{Context, Cut, Note, Pick, Result};
use velin_model::{
    Mark, MarkAnchor, MarkKind, MarkParameters, MarkScope, PlaybackMode, Score, TickGrid,
};
use velin_notation::{ChordSymbol, Grip, key_at, key_fifths};
use velin_time::Rational64;

/// Vorzeichen der Tonart an einem Akkordsymbol, für Stufenzahlen.
pub(crate) fn fifths(score: &Score, mark: &Mark) -> i8 {
    let staff = score.instruments.first().and_then(|i| i.staves.first());
    let bar = match mark.anchor {
        MarkAnchor::Position { time } => time.measure_id(),
        _ => None,
    };
    let bar = bar.and_then(|id| score.measures.iter().position(|m| m.id() == id));
    let key = staff
        .zip(bar)
        .and_then(|(s, bar)| key_at(score, s, bar, Rational64::ZERO));
    let fifths = key.and_then(key_fifths);
    fifths.and_then(|f| i8::try_from(f).ok()).unwrap_or(0)
}
/// Töne eines Akkordsymbols mit ihrer Saite. Eine Gitarre greift sie, mit
/// einem Griffbild auch ein anderes Instrument.
fn keys(score: &Score, staff: usize, bar: usize, mark: &Mark) -> Option<Vec<(u8, Pick)>> {
    let MarkParameters::Text(text) = &mark.parameters else {
        return None;
    };
    let here = |m: &&Mark| {
        m.kind == MarkKind::Fretboard && m.scope == mark.scope && m.anchor == mark.anchor
    };
    let shape = score.marks.iter().find(here);
    let shape = shape.and_then(|m| match &m.parameters {
        MarkParameters::Text(text) => Grip::parse(text).ok(),
        _ => None,
    });
    let hand = Hand::of(score, staff, bar).filter(Hand::strums);
    let hand = hand.or_else(|| shape.as_ref().and_then(|_| Hand::guitar()))?;
    let chord = ChordSymbol::in_key(text, fifths(score, mark));
    let own = hand.keys(&chord, shape.as_ref())?;
    let pick = |(key, string): (u8, Option<u8>)| {
        let string = string.unwrap_or(0);
        let fret = hand.fret(key, string);
        (
            key,
            Pick {
                string,
                fret,
                dead: false,
            },
        )
    };
    Some(own.into_iter().map(pick).collect())
}
/// Alle Töne eines Symbols, so wie die Begleitung sie anschlägt.
fn tones(score: &Score, staff: usize, bar: usize, mark: &Mark) -> Result<Vec<(u8, Pick)>> {
    if let Some(keys) = keys(score, staff, bar, mark) {
        return Ok(keys);
    }
    let MarkParameters::Text(text) = &mark.parameters else {
        return Err("Akkord nicht spielbar");
    };
    let pitches = ChordSymbol::in_key(text, fifths(score, mark)).pitches();
    let mut keys = Vec::new();
    for pitch in pitches.map_err(|_| "Akkord nicht spielbar")? {
        let height = pitch.semitone().map_err(|_| "Akkord nicht spielbar")?;
        if let Ok(midi) = u8::try_from(height.numerator()) {
            keys.push(midi.min(127));
        }
    }
    // Gleiche Töne klingen nur einmal.
    keys.sort_unstable();
    keys.dedup();
    let open = |key| (key, Pick::default());
    Ok(keys.into_iter().map(open).collect())
}
/// Ein einzelnes Symbol zum Vorhören, in derselben Lage wie beim Abspielen,
/// aber mit dem Instrument seiner Zeile. Schlagzeug kann keine Akkorde
/// spielen, dort klingt die Akkordspur.
pub(crate) fn alone(score: &Score, mark: &Mark, end: u64) -> Result<Vec<Note>> {
    let MarkScope::Instrument { instrument_id } = mark.scope else {
        return Err("Instrument fehlt");
    };
    let MarkAnchor::Position { time } = mark.anchor else {
        return Err("Akkord nicht spielbar");
    };
    let mut parts = score.instruments.iter();
    let part = parts.position(|part| part.id() == instrument_id);
    let part = part.ok_or("Instrument fehlt")?;
    let before = score.instruments[..part].iter();
    let staff = before.map(|part| part.staves.len()).sum();
    let grid = TickGrid::new(score)?;
    let slot = grid.position(time)?;
    let own = tones(score, staff, grid.locate(slot)?.0, mark)?;
    let (channel, color) = if score.instruments[part].kit.is_some() {
        let track = crate::channel(score.instruments.len());
        (track, crate::Color::default())
    } else {
        let own = crate::channel(part);
        let colors = crate::color::Colors::read(score, &grid, |_| false)?;
        (own, colors.at(own, slot))
    };
    let note = |(midi, pick)| Note {
        start: 0,
        end,
        midi,
        velocity: 80,
        settle: 80,
        channel,
        staff: Note::APART,
        rings: false,
        glide: 0,
        bend: None,
        color,
        bow: crate::Bow::default(),
        pick,
    };
    Ok(own.into_iter().map(note).collect())
}
/// Ende der letzten klingenden Begleitung. Ohne Nachfolger füllt ein Akkord
/// seinen Takt.
pub(crate) fn end(chords: &[(usize, &Mark)], bounds: &[usize]) -> usize {
    let own = chords.iter().enumerate().filter(|(_, (_, mark))| {
        let silent = matches!(&mark.parameters, MarkParameters::Text(t) if t == "N.C.");
        mark.playback == PlaybackMode::On && !silent
    });
    let ends = own.map(|(i, (from, mark))| {
        let next = chords[i + 1..].iter().find(|c| c.1.scope == mark.scope);
        let bar = bounds.iter().find(|b| *b > from).copied();
        next.map_or(bar.unwrap_or(*from), |c| c.0)
    });
    ends.max().unwrap_or(0)
}
/// Akkorde eines Abschnitts, höchstens bis zum letzten Einsatz `last`.
pub(crate) fn play(
    score: &Score,
    context: &Context<'_>,
    cut: Cut,
    last: usize,
) -> Result<Vec<Note>> {
    let clock = &context.clock;
    let origin = clock.start(cut.from);
    let chords = &context.chords;
    let grid = TickGrid::new(score)?;
    let mut notes = Vec::new();
    for (i, &(from, mark)) in chords.iter().enumerate() {
        if !matches!(mark.parameters, MarkParameters::Text(_)) {
            continue;
        }
        let next = chords[i + 1..].iter().find(|c| c.1.scope == mark.scope);
        let to = next.map_or(last, |c| c.0).min(last).min(cut.to);
        if mark.playback != PlaybackMode::On || to <= cut.from.max(from) {
            continue;
        }
        let MarkScope::Instrument { instrument_id } = mark.scope else {
            return Err("Instrument fehlt");
        };
        let parts = score.instruments.iter();
        let before = parts.take_while(|part| part.id() != instrument_id);
        let staff = before.map(|part| part.staves.len()).sum();
        let bar = grid.locate(from)?.0;
        let keys = tones(score, staff, bar, mark)?;
        let (velocity, settle) = context.heard.at(staff, 0, from, 0);
        for (midi, pick) in keys {
            notes.push(Note {
                start: clock.start(from).saturating_sub(origin),
                end: clock.stop(to) - origin,
                midi,
                velocity,
                settle,
                channel: crate::channel(score.instruments.len()),
                staff: Note::APART,
                rings: false,
                glide: 0,
                bend: None,
                color: crate::Color::default(),
                bow: crate::Bow::default(),
                pick,
            });
        }
    }
    Ok(notes)
}
