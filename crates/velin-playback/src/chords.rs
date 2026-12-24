//! Begleitung aus Akkordsymbolen nach N09. Ein Akkord gilt bis zum nächsten
//! Symbol desselben Instruments, „N.C.“ beendet ihn.
use crate::level::Levels;
use crate::{Clock, Note, Result};
use velin_model::{Mark, MarkParameters, MarkScope, PlaybackMode, Score};
use velin_notation::ChordSymbol;

pub(crate) fn play(
    score: &Score,
    mut chords: Vec<(usize, &Mark)>,
    clock: &Clock,
    levels: &Levels,
    start: usize,
    last: usize,
) -> Result<Vec<Note>> {
    chords.sort_by_key(|c| (c.0, c.1.creation_order));
    let heard = levels.heard();
    let origin = clock.starts[start];
    let mut notes = Vec::new();
    for (i, &(from, mark)) in chords.iter().enumerate() {
        let MarkParameters::Text(text) = &mark.parameters else {
            continue;
        };
        let next = chords[i + 1..].iter().find(|c| c.1.scope == mark.scope);
        let to = next.map_or(last, |c| c.0).min(last);
        if mark.playback != PlaybackMode::On || to <= start.max(from) {
            continue;
        }
        let MarkScope::Instrument { instrument_id } = mark.scope else {
            return Err("Instrument fehlt");
        };
        let mut staff = 0;
        for part in &score.instruments {
            if part.id() == instrument_id {
                break;
            }
            staff += part.staves.len();
        }
        let pitches = ChordSymbol::parse(text).pitches();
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
        let (velocity, settle) = heard.at(staff, 0, from, 0);
        for midi in keys {
            notes.push(Note {
                start: clock.starts[from].saturating_sub(origin),
                end: clock.stops[to] - origin,
                midi,
                velocity,
                settle,
            });
        }
    }
    Ok(notes)
}
