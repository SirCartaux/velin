//! Entfernt ein Ereignis und bewahrt es für Rückgängig und Wiederholen auf.

use velin_model::{Document, Event, ObjectId};

use super::common::{EventLocation, events_mut, find_event_location};
use crate::command::EditCommand;
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::{CommandContext, Cursor};

struct RemovedEvent {
    location: EventLocation,
    event: Event,
}

/// Entfernt ein Ereignis aus seiner Stimme.
///
/// Der Befehl entfernt nur das Ereignis selbst. Zeichen, die daran oder an
/// seinen Köpfen hängen, bleiben unangetastet; die Sitzung validiert das
/// Ergebnis und macht die Änderung rückgängig, wenn dadurch ungültige
/// Beziehungen entstehen. Eine spätere Bearbeitungsstufe erweitert das um die
/// kaskadierende Zeichenpflege.
pub struct DeleteEventCommand {
    event_id: ObjectId,
    removed: Option<RemovedEvent>,
}

impl DeleteEventCommand {
    /// Erzeugt einen Befehl für ein Ereignis.
    #[must_use]
    pub fn new(event_id: ObjectId) -> Self {
        Self {
            event_id,
            removed: None,
        }
    }

    /// Gibt die Identität des zu entfernenden Ereignisses zurück.
    #[must_use]
    pub const fn event_id(&self) -> ObjectId {
        self.event_id
    }
}

impl EditCommand for DeleteEventCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "event.delete",
            name_german: "Ereignis entfernen",
            name_english: "Delete event",
            aliases_german: &["Note löschen", "Akkord löschen", "Pause löschen"],
            aliases_english: &["delete note", "delete chord", "delete rest"],
            category: CommandCategory::Event,
            keywords: &["löschen", "entfernen", "note", "delete", "remove"],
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
                "Ereignis wurde bereits aus dieser Sitzung entfernt",
            ));
        }
        let location = find_event_location(document, self.event_id)
            .ok_or(CommandError::InvalidTarget(self.event_id))?;
        let events = events_mut(
            document,
            location.staff_id,
            location.measure_id,
            location.voice,
        )
        .ok_or(CommandError::InvalidTarget(location.staff_id))?;
        let event = events.remove(location.index);
        context
            .selection
            .object_ids
            .retain(|object_id| *object_id != self.event_id);
        context.cursor = Some(Cursor {
            staff_id: event.staff_id,
            measure_id: event.measure_id,
            offset: event.offset,
            voice: event.voice,
        });
        self.removed = Some(RemovedEvent { location, event });
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let removed = self
            .removed
            .as_ref()
            .ok_or_else(|| CommandError::internal("Ereignis wurde nicht entfernt"))?;
        if find_event_location(document, removed.event.id()).is_some() {
            return Err(CommandError::DuplicateIdentity(removed.event.id()));
        }
        let events = events_mut(
            document,
            removed.location.staff_id,
            removed.location.measure_id,
            removed.location.voice,
        )
        .ok_or(CommandError::InvalidTarget(removed.location.staff_id))?;
        if removed.location.index > events.len() {
            return Err(CommandError::internal(
                "Ursprüngliche Position liegt außerhalb der Stimme",
            ));
        }
        events.insert(removed.location.index, removed.event.clone());
        Ok(())
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let removed = self
            .removed
            .as_ref()
            .ok_or_else(|| CommandError::internal("Ereignis wurde nicht entfernt"))?;
        let events = events_mut(
            document,
            removed.location.staff_id,
            removed.location.measure_id,
            removed.location.voice,
        )
        .ok_or(CommandError::InvalidTarget(removed.location.staff_id))?;
        let event = events
            .get(removed.location.index)
            .ok_or_else(|| CommandError::internal("Gespeicherte Position ist nicht mehr gültig"))?;
        if event.id() != removed.event.id() {
            return Err(CommandError::internal(
                "An der gespeicherten Position steht ein anderes Ereignis",
            ));
        }
        events.remove(removed.location.index);
        Ok(())
    }
}
