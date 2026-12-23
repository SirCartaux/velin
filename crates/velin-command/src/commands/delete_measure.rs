//! Entfernt einen Takt und bewahrt die Inhalte für Undo/Redo auf.

use velin_model::{Document, Event, Measure, ObjectId, StaffMeasure};

use super::common::score_mut;
use crate::command::EditCommand;
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::CommandContext;

#[derive(Eq, PartialEq)]
struct RemovedStaffMeasure {
    staff_id: ObjectId,
    measure: StaffMeasure,
}

#[derive(Eq, PartialEq)]
struct RemovedStaffVoices {
    staff_id: ObjectId,
    voices: [Vec<Event>; 4],
}

#[derive(Eq, PartialEq)]
enum Removal {
    Deleted {
        index: usize,
        measure: Measure,
        staff_measures: Vec<RemovedStaffMeasure>,
    },
    Cleared {
        index: usize,
        staff_voices: Vec<RemovedStaffVoices>,
    },
}

impl Removal {
    fn event_ids(&self) -> Vec<ObjectId> {
        let mut ids = Vec::new();
        match self {
            Self::Deleted { staff_measures, .. } => {
                for staff_measure in staff_measures {
                    collect_event_ids(&staff_measure.measure.voices.voices, &mut ids);
                }
            }
            Self::Cleared { staff_voices, .. } => {
                for staff_voices in staff_voices {
                    collect_event_ids(&staff_voices.voices, &mut ids);
                }
            }
        }
        ids
    }
}

fn collect_event_ids(voices: &[Vec<Event>; 4], ids: &mut Vec<ObjectId>) {
    for events in voices {
        ids.extend(events.iter().map(Event::id));
    }
}

/// Entfernt einen Takt aus einem Satz.
///
/// Bei mehr als einem Takt werden der globale Takt und die Taktspuren aller
/// Zeilen entfernt. Ist der Takt der letzte verbliebene, bleibt er als leerer
/// Takt gleicher Signatur erhalten; seine Ereignisse werden für Undo/Redo
/// bewahrt. Ereignisse werden aus Auswahl und Cursor entfernt. Die Sitzung
/// validiert das Ergebnis; hängen noch Zeichen, Teilungen oder andere
/// Beziehungen an den entfernten Inhalten, wird der Schritt vollständig
/// zurückgenommen.
pub struct DeleteMeasureCommand {
    score_id: ObjectId,
    measure_id: ObjectId,
    removed: Option<Removal>,
}

impl DeleteMeasureCommand {
    /// Erzeugt einen Befehl für einen Takt.
    #[must_use]
    pub const fn new(score_id: ObjectId, measure_id: ObjectId) -> Self {
        Self {
            score_id,
            measure_id,
            removed: None,
        }
    }

    /// Gibt die Identität des Satzes zurück.
    #[must_use]
    pub const fn score_id(&self) -> ObjectId {
        self.score_id
    }

    /// Gibt die Identität des Takts zurück.
    #[must_use]
    pub const fn measure_id(&self) -> ObjectId {
        self.measure_id
    }

    fn remove(&mut self, document: &mut Document) -> Result<Removal, CommandError> {
        let score =
            score_mut(document, self.score_id).ok_or(CommandError::InvalidTarget(self.score_id))?;
        let index = score
            .measures
            .iter()
            .position(|measure| measure.id() == self.measure_id)
            .ok_or(CommandError::InvalidTarget(self.measure_id))?;
        let expected_len = score.measures.len();
        if score
            .instruments
            .iter()
            .flat_map(|instrument| &instrument.staves)
            .any(|staff| staff.measures.len() != expected_len)
        {
            return Err(CommandError::internal(
                "Zeilentaktspuren passen nicht zur Taktliste des Satzes",
            ));
        }
        for instrument in &score.instruments {
            for staff in &instrument.staves {
                let Some(staff_measure) = staff.measures.get(index) else {
                    return Err(CommandError::internal(
                        "Zeilentaktspur enthält die Taktposition nicht",
                    ));
                };
                if staff_measure.measure_id != self.measure_id {
                    return Err(CommandError::internal(
                        "Zeilentaktspur ist gegenüber der Taktliste versetzt",
                    ));
                }
            }
        }

        if expected_len == 1 {
            let mut staff_voices = Vec::new();
            for instrument in &mut score.instruments {
                for staff in &mut instrument.staves {
                    let staff_measure = staff
                        .measures
                        .get_mut(index)
                        .ok_or_else(|| CommandError::internal("Taktspur fehlt"))?;
                    let voices = std::mem::take(&mut staff_measure.voices.voices);
                    staff_voices.push(RemovedStaffVoices {
                        staff_id: staff.id(),
                        voices,
                    });
                }
            }
            return Ok(Removal::Cleared {
                index,
                staff_voices,
            });
        }

        let measure = score
            .measures
            .get(index)
            .cloned()
            .ok_or(CommandError::InvalidTarget(self.measure_id))?;
        let mut staff_measures = Vec::new();
        for instrument in &mut score.instruments {
            for staff in &mut instrument.staves {
                let removed = staff.measures.remove(index);
                if removed.measure_id != self.measure_id {
                    return Err(CommandError::internal(
                        "Zeilentaktspur ist gegenüber der Taktliste versetzt",
                    ));
                }
                staff_measures.push(RemovedStaffMeasure {
                    staff_id: staff.id(),
                    measure: removed,
                });
            }
        }
        score.measures.remove(index);
        Ok(Removal::Deleted {
            index,
            measure,
            staff_measures,
        })
    }

    fn restore(&self, document: &mut Document) -> Result<(), CommandError> {
        let removal = self
            .removed
            .as_ref()
            .ok_or_else(|| CommandError::internal("Takt wurde nicht entfernt"))?;
        if matches!(removal, Removal::Deleted { .. })
            && document
                .scores
                .iter()
                .flat_map(|score| &score.measures)
                .any(|existing| existing.id() == self.measure_id)
        {
            return Err(CommandError::DuplicateIdentity(self.measure_id));
        }
        let score =
            score_mut(document, self.score_id).ok_or(CommandError::InvalidTarget(self.score_id))?;
        match removal {
            Removal::Deleted {
                index,
                measure,
                staff_measures,
            } => {
                if *index > score.measures.len() {
                    return Err(CommandError::internal(
                        "Ursprüngliche Taktposition liegt außerhalb des Satzes",
                    ));
                }
                let expected_len = score.measures.len();
                let mut stored = staff_measures.iter();
                for instrument in &score.instruments {
                    for staff in &instrument.staves {
                        let Some(entry) = stored.next() else {
                            return Err(CommandError::internal(
                                "Gespeicherte Zeilentaktspuren sind unvollständig",
                            ));
                        };
                        if entry.staff_id != staff.id() || staff.measures.len() != expected_len {
                            return Err(CommandError::internal(
                                "Zeilentaktspur hat sich gegenüber der Gegenänderung verändert",
                            ));
                        }
                    }
                }
                if stored.next().is_some() {
                    return Err(CommandError::internal(
                        "Gespeicherte Zeilentaktspuren passen nicht zu den Zeilen",
                    ));
                }
                score.measures.insert(*index, measure.clone());
                for instrument in &mut score.instruments {
                    for staff in &mut instrument.staves {
                        let Some(entry) = staff_measures
                            .iter()
                            .find(|entry| entry.staff_id == staff.id())
                        else {
                            return Err(CommandError::internal(
                                "Gespeicherte Zeilentaktspur fehlt",
                            ));
                        };
                        staff.measures.insert(*index, entry.measure.clone());
                    }
                }
                Ok(())
            }
            Removal::Cleared {
                index,
                staff_voices,
            } => {
                if score.measures.len() != 1 || *index != 0 {
                    return Err(CommandError::internal(
                        "Der geleerte Takt ist nicht mehr der letzte Takt",
                    ));
                }
                let mut stored = staff_voices.iter();
                for instrument in &score.instruments {
                    for staff in &instrument.staves {
                        let Some(entry) = stored.next() else {
                            return Err(CommandError::internal(
                                "Gespeicherte Stimmen sind unvollständig",
                            ));
                        };
                        let Some(staff_measure) = staff.measures.get(*index) else {
                            return Err(CommandError::internal("Taktspur fehlt"));
                        };
                        if entry.staff_id != staff.id()
                            || staff_measure.measure_id != self.measure_id
                            || staff_measure
                                .voices
                                .voices
                                .iter()
                                .any(|events| !events.is_empty())
                        {
                            return Err(CommandError::internal(
                                "Der geleerte Takt hat sich gegenüber der Gegenänderung verändert",
                            ));
                        }
                    }
                }
                if stored.next().is_some() {
                    return Err(CommandError::internal(
                        "Gespeicherte Stimmen passen nicht zu den Zeilen",
                    ));
                }
                for instrument in &mut score.instruments {
                    for staff in &mut instrument.staves {
                        let Some(entry) = staff_voices
                            .iter()
                            .find(|entry| entry.staff_id == staff.id())
                        else {
                            return Err(CommandError::internal("Gespeicherte Stimmen fehlen"));
                        };
                        let staff_measure = staff
                            .measures
                            .get_mut(*index)
                            .ok_or_else(|| CommandError::internal("Taktspur fehlt"))?;
                        staff_measure.voices.voices = entry.voices.clone();
                    }
                }
                Ok(())
            }
        }
    }
}

impl EditCommand for DeleteMeasureCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "measure.delete",
            name_german: "Takt löschen",
            name_english: "Delete measure",
            aliases_german: &["Takt entfernen", "Takt streichen"],
            aliases_english: &["delete measure", "remove measure"],
            category: CommandCategory::Structure,
            keywords: &["takt", "löschen", "entfernen", "measure", "delete"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }

    fn execute(
        &mut self,
        document: &mut Document,
        context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        if self.removed.is_some() {
            return Err(CommandError::internal(
                "Takt wurde bereits aus dieser Sitzung entfernt",
            ));
        }
        let removal = self.remove(document)?;
        let event_ids = removal.event_ids();
        context
            .selection
            .object_ids
            .retain(|object_id| !event_ids.contains(object_id));
        if matches!(&removal, Removal::Deleted { .. }) {
            context
                .selection
                .measure_ids
                .retain(|measure_id| *measure_id != self.measure_id);
            if let Some(range) = &context.selection.range {
                if range.start.measure_id() == Some(self.measure_id)
                    || range.end.measure_id() == Some(self.measure_id)
                {
                    context.selection.range = None;
                }
            }
            if context
                .cursor
                .as_ref()
                .is_some_and(|cursor| cursor.measure_id == self.measure_id)
            {
                context.cursor = None;
            }
        }
        self.removed = Some(removal);
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        self.restore(document)
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let removal = self.remove(document)?;
        let expected = self
            .removed
            .as_ref()
            .ok_or_else(|| CommandError::internal("Takt wurde nicht entfernt"))?;
        if &removal != expected {
            return Err(CommandError::internal(
                "Wiederholung würde einen anderen Taktinhalt entfernen",
            ));
        }
        Ok(())
    }
}
