//! Reversible title and author editing, independent of the file name.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::Document;

/// Exchange only the two edited fields. Preserve language, subtitle and rights.
pub struct SetCreditsCommand {
    title: String,
    author: String,
    applied: bool,
}
impl SetCreditsCommand {
    /// Single-line metadata for the title block.
    #[must_use]
    pub fn new(title: String, author: String) -> Self {
        Self {
            title,
            author,
            applied: false,
        }
    }
    fn exchange(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Titelwechsel",
            ));
        }
        std::mem::swap(&mut self.title, &mut doc.metadata.title);
        std::mem::swap(&mut self.author, &mut doc.metadata.author);
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetCreditsCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "document.credits",
            name_german: "Titel und Autor",
            name_english: "Title and author",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &["Titel", "Autor", "Komponist"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }
    fn execute(&mut self, doc: &mut Document, _: &mut CommandContext) -> Result<(), CommandError> {
        if self.title.trim().is_empty()
            || [&self.title, &self.author]
                .iter()
                .any(|t| t.chars().count() > 128 || t.chars().any(char::is_control))
        {
            return Err(CommandError::InvalidArgument(
                "Titel und Autor müssen einzeilig sein, der Titel darf nicht leer sein.".into(),
            ));
        }
        self.exchange(doc, true)
    }
    fn undo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.exchange(doc, false)
    }
    fn redo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.exchange(doc, true)
    }
}
