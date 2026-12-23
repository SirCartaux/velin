//! Wechsel zwischen Akkord und Pause bei unveränderter Zeit und Identität.
use super::common::event_mut;
use crate::command::EditCommand;
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::CommandContext;
use velin_model::{Document, EventKind, ObjectId};

/// Bewahrt auch beim Rückgängigmachen alle Kopf-IDs.
pub struct ReplaceKindCommand {
    target: ObjectId,
    alternate: EventKind,
    applied: bool,
}
impl ReplaceKindCommand {
    /// Legt den neuen Inhalt des Einsatzes fest.
    #[must_use]
    pub fn new(target: ObjectId, alternate: EventKind) -> Self {
        Self {
            target,
            alternate,
            applied: false,
        }
    }
    fn switch(&mut self, document: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Inhaltswechsel",
            ));
        }
        let event =
            event_mut(document, self.target).ok_or(CommandError::InvalidTarget(self.target))?;
        std::mem::swap(&mut event.kind, &mut self.alternate);
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for ReplaceKindCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "event.replace_kind",
            name_german: "Einsatz umwandeln",
            name_english: "Convert event",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Rhythm,
            keywords: &["Pause", "Akkord", "rest", "chord"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }
    fn execute(
        &mut self,
        document: &mut Document,
        context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        self.switch(document, true)?;
        context.selection.select_object(self.target);
        Ok(())
    }
    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        self.switch(document, false)
    }
    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        self.switch(document, true)
    }
}
