//! Ändert Notenwert und Punktierung eines Ereignisses.

use velin_model::{Document, Dots, NoteValue, ObjectId};

use super::common::event_mut;
use crate::command::EditCommand;
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::CommandContext;

/// Ändert den notierten Basiswert und die Punktierung ohne die
/// Erstellungs- oder Teilungsbindung zu ändern.
pub struct SetEventValueCommand {
    event_id: ObjectId,
    base_value: NoteValue,
    dots: Dots,
    original: Option<(NoteValue, Dots)>,
}

impl SetEventValueCommand {
    /// Erzeugt einen Befehl für ein Ereignis.
    #[must_use]
    pub fn new(event_id: ObjectId, base_value: NoteValue, dots: Dots) -> Self {
        Self {
            event_id,
            base_value,
            dots,
            original: None,
        }
    }

    /// Gibt die Identität des geänderten Ereignisses zurück.
    #[must_use]
    pub const fn event_id(&self) -> ObjectId {
        self.event_id
    }
}

impl EditCommand for SetEventValueCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "event.set_value",
            name_german: "Notenwert ändern",
            name_english: "Change note value",
            aliases_german: &["Dauer ändern", "Notenwert setzen", "Punktierung ändern"],
            aliases_english: &["change duration", "set note value", "change dots"],
            category: CommandCategory::Rhythm,
            keywords: &["notenwert", "dauer", "punktierung", "rhythmus", "duration"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }

    fn execute(
        &mut self,
        document: &mut Document,
        context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        if self.original.is_some() {
            return Err(CommandError::internal(
                "Notenwert wurde in dieser Sitzung bereits geändert",
            ));
        }
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        self.original = Some((event.base_value, event.dots));
        event.base_value = self.base_value;
        event.dots = self.dots;
        context.selection.select_object(self.event_id);
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let (base_value, dots) = self
            .original
            .ok_or_else(|| CommandError::internal("Notenwert wurde nicht geändert"))?;
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        event.base_value = base_value;
        event.dots = dots;
        Ok(())
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if self.original.is_none() {
            return Err(CommandError::internal("Notenwert wurde nicht geändert"));
        }
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        event.base_value = self.base_value;
        event.dots = self.dots;
        Ok(())
    }
}
