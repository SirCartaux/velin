//! Several finished steps of the history as one.
use crate::{
    command::EditCommand,
    error::CommandError,
    history::HistoryEntry,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
    session::DocumentSession,
};
use velin_model::Document;

struct Joined {
    name: &'static str,
    steps: Vec<Box<dyn EditCommand>>,
}
impl EditCommand for Joined {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "document.joined",
            name_german: self.name,
            name_english: "Change selection",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &["Auswahl"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }
    fn execute(&mut self, _: &mut Document, _: &mut CommandContext) -> Result<(), CommandError> {
        Err(CommandError::internal(
            "Diese Schritte sind schon ausgeführt",
        ))
    }
    fn undo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.steps.iter_mut().rev().try_for_each(|s| s.undo(doc))
    }
    fn redo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.steps.iter_mut().try_for_each(|s| s.redo(doc))
    }
}
/// Point in the history from which the following steps belong together.
pub struct Start {
    len: usize,
    redo: Vec<HistoryEntry>,
}
impl DocumentSession {
    /// Everything executed from here on can become one step.
    #[must_use]
    pub fn begin(&mut self) -> Start {
        Start {
            len: self.undo.len(),
            redo: std::mem::take(&mut self.redo),
        }
    }
    /// Turns all steps since `start` into one named step.
    pub fn finish(&mut self, start: Start, name: &'static str) {
        let steps = self.undo.split_off(start.len.min(self.undo.len()));
        let (Some(first), Some(last)) = (steps.first(), steps.last()) else {
            self.redo = start.redo;
            return;
        };
        let selection_before = first.selection_before.clone();
        let cursor_before = first.cursor_before.clone();
        let selection_after = last.selection_after.clone();
        let cursor_after = last.cursor_after.clone();
        let steps = steps.into_iter().map(|s| s.command).collect();
        self.undo.push(HistoryEntry {
            command: Box::new(Joined { name, steps }),
            selection_before,
            cursor_before,
            selection_after,
            cursor_after,
        });
    }
    /// Takes back all steps since `start` as if they had never happened.
    ///
    /// # Errors
    ///
    /// Fails when a step cannot be taken back.
    pub fn cancel(&mut self, start: Start) -> Result<(), CommandError> {
        while self.undo.len() > start.len {
            self.undo()?;
        }
        self.redo = start.redo;
        Ok(())
    }
}
