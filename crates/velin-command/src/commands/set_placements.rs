//! Atomic change of the hand-placed parts of a view.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, ObjectId, Placement};

/// Exchange all hand-made offsets of one view.
pub struct SetPlacementsCommand {
    view: ObjectId,
    alternate: Vec<Placement>,
    applied: bool,
}
impl SetPlacementsCommand {
    /// Construct a transaction from the new offsets.
    #[must_use]
    pub fn new(view: ObjectId, alternate: Vec<Placement>) -> Self {
        Self {
            view,
            alternate,
            applied: false,
        }
    }
    fn apply(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Tausch der Lagen",
            ));
        }
        let mut views = doc.views.iter_mut();
        let view = views
            .find(|v| v.id() == self.view)
            .ok_or(CommandError::InvalidTarget(self.view))?;
        std::mem::swap(&mut self.alternate, &mut view.placements);
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetPlacementsCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "view.set_placements",
            name_german: "Element verschieben",
            name_english: "Move element",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &["Lage", "Versatz", "Titel", "Schlüssel"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC,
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
