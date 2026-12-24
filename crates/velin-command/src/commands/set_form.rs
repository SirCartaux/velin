//! Atomic editing of repeats, endings and jumps.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, FormLink, ObjectId};

/// Exchange all form links of one score. Swapping the ordered vector preserves IDs,
/// line endpoints and relative ordering across both history directions.
pub struct SetFormCommand {
    score: ObjectId,
    alternate: Vec<FormLink>,
    applied: bool,
}
impl SetFormCommand {
    /// Construct a transaction from the new ordered list.
    #[must_use]
    pub fn new(score: ObjectId, alternate: Vec<FormLink>) -> Self {
        Self {
            score,
            alternate,
            applied: false,
        }
    }
    fn apply(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Formtausch",
            ));
        }
        let score = doc
            .scores
            .iter_mut()
            .find(|s| s.id() == self.score)
            .ok_or(CommandError::InvalidTarget(self.score))?;
        std::mem::swap(&mut self.alternate, &mut score.form_links);
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetFormCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "score.set_form",
            name_german: "Form ändern",
            name_english: "Edit form",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &["Wiederholung", "Klammer", "Segno", "Coda", "Fine"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }
    fn execute(&mut self, doc: &mut Document, _: &mut CommandContext) -> Result<(), CommandError> {
        self.apply(doc, true)
    }
    fn undo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.apply(doc, false)
    }
    fn redo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.apply(doc, true)
    }
}
