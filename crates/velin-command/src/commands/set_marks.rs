//! Atomic editing of an ordered set of expression marks.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, Mark, ObjectId};

/// Exchange all marks of one score. Swapping the ordered vector preserves IDs,
/// line endpoints and relative ordering across both history directions.
pub struct SetMarksCommand {
    score: ObjectId,
    alternate: Vec<Mark>,
    applied: bool,
}
impl SetMarksCommand {
    /// Construct a transaction from the new ordered list.
    #[must_use]
    pub fn new(score: ObjectId, alternate: Vec<Mark>) -> Self {
        Self {
            score,
            alternate,
            applied: false,
        }
    }
    fn apply(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Zeichentausch",
            ));
        }
        let score = doc
            .scores
            .iter_mut()
            .find(|s| s.id() == self.score)
            .ok_or(CommandError::InvalidTarget(self.score))?;
        std::mem::swap(&mut self.alternate, &mut score.marks);
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetMarksCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "score.set_marks",
            name_german: "Ausdruck ändern",
            name_english: "Edit expression",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Event,
            keywords: &["Dynamik", "Fermate", "Tempo"],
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
