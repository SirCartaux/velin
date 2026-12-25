//! Begleitung aus Akkordsymbolen nach N09. Ein Akkord gilt bis zum nächsten
//! Symbol desselben Instruments, „N.C.“ beendet ihn.
use crate::{Context, Cut, Note, Result};
use velin_model::{Mark, MarkAnchor, MarkParameters, MarkScope, PlaybackMode, Score};
use velin_notation::{ChordSymbol, key_at, key_fifths};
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
    let mut notes = Vec::new();
    for (i, &(from, mark)) in chords.iter().enumerate() {
        let MarkParameters::Text(text) = &mark.parameters else {
            continue;
        };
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
        let (velocity, settle) = context.heard.at(staff, 0, from, 0);
        for midi in keys {
            notes.push(Note {
                start: clock.start(from).saturating_sub(origin),
                end: clock.stop(to) - origin,
                midi,
                velocity,
                settle,
                channel: crate::channel(score.instruments.len()),
                rings: false,
                glide: 0,
                bend: None,
                color: crate::Color::default(),
                bow: crate::Bow::default(),
            });
        }
    }
    Ok(notes)
}
