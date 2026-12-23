//! Gemeinsame Such- und Zugriffshelfer für Befehle.

use velin_model::{Document, Event, ObjectId, Score, Transposition, VoiceNumber};
use velin_time::Rational64;

pub(crate) const VOICES: [VoiceNumber; 4] = [
    VoiceNumber::ONE,
    VoiceNumber::TWO,
    VoiceNumber::THREE,
    VoiceNumber::FOUR,
];

/// Position eines Ereignisses in der Dokumentstruktur.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct EventLocation {
    pub(crate) staff_id: ObjectId,
    pub(crate) measure_id: ObjectId,
    pub(crate) voice: VoiceNumber,
    pub(crate) index: usize,
}

/// Sucht einen Satz anhand seiner stabilen ID.
pub(crate) fn score_mut(document: &mut Document, score_id: ObjectId) -> Option<&mut Score> {
    document
        .scores
        .iter_mut()
        .find(|score| score.id() == score_id)
}

/// Sucht ein Ereignis anhand seiner stabilen ID.
pub(crate) fn find_event_location(
    document: &Document,
    event_id: ObjectId,
) -> Option<EventLocation> {
    for score in &document.scores {
        for instrument in &score.instruments {
            for staff in &instrument.staves {
                for staff_measure in &staff.measures {
                    for (voice_index, events) in staff_measure.voices.voices.iter().enumerate() {
                        if let Some(index) = events.iter().position(|event| event.id() == event_id)
                        {
                            return Some(EventLocation {
                                staff_id: staff.id(),
                                measure_id: staff_measure.measure_id,
                                voice: VOICES[voice_index],
                                index,
                            });
                        }
                    }
                }
            }
        }
    }
    None
}

/// Gibt die Ereignisliste einer Zeile, eines Takts und einer Stimme zurück.
pub(crate) fn events_mut(
    document: &mut Document,
    staff_id: ObjectId,
    measure_id: ObjectId,
    voice: VoiceNumber,
) -> Option<&mut Vec<Event>> {
    for score in &mut document.scores {
        for instrument in &mut score.instruments {
            for staff in &mut instrument.staves {
                if staff.id() != staff_id {
                    continue;
                }
                for staff_measure in &mut staff.measures {
                    if staff_measure.measure_id == measure_id {
                        return Some(&mut staff_measure.voices.voices[voice.index()]);
                    }
                }
            }
        }
    }
    None
}

/// Sucht ein Ereignis und gibt eine veränderliche Referenz zurück.
pub(crate) fn event_mut(document: &mut Document, event_id: ObjectId) -> Option<&mut Event> {
    let location = find_event_location(document, event_id)?;
    let events = events_mut(
        document,
        location.staff_id,
        location.measure_id,
        location.voice,
    )?;
    events.get_mut(location.index)
}

/// Gibt die Transposition des Instruments der angegebenen Zeile zurück.
pub(crate) fn instrument_transposition(
    document: &Document,
    staff_id: ObjectId,
) -> Option<Transposition> {
    document
        .scores
        .iter()
        .flat_map(|score| score.instruments.iter())
        .find(|instrument| instrument.staves.iter().any(|staff| staff.id() == staff_id))
        .map(|instrument| instrument.transposition)
}

/// Bestimmt die Einfügeposition für einen Einsatz in einer sortierten Stimme.
pub(crate) fn insertion_index(events: &[Event], offset: Rational64) -> usize {
    events.partition_point(|event| event.offset <= offset)
}
