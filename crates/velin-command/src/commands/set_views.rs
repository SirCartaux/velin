//! Atomic change of the views: paper, breaks and hand-placed parts.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, ScoreView, Style};

/// Exchange all views of the document.
pub struct SetViewsCommand {
    name: &'static str,
    alternate: Vec<ScoreView>,
    styles: Option<Vec<Style>>,
    applied: bool,
}
impl SetViewsCommand {
    /// Construct a transaction from the new views and its German name.
    #[must_use]
    pub fn new(name: &'static str, alternate: Vec<ScoreView>) -> Self {
        Self {
            name,
            alternate,
            styles: None,
            applied: false,
        }
    }
    /// Tauscht im selben Schritt auch die gemeinsamen Stile.
    #[must_use]
    pub fn with_styles(mut self, styles: Vec<Style>) -> Self {
        self.styles = Some(styles);
        self
    }
    fn apply(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Tausch der Ansichten",
            ));
        }
        std::mem::swap(&mut self.alternate, &mut doc.views);
        if let Some(styles) = &mut self.styles {
            std::mem::swap(styles, &mut doc.styles);
        }
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetViewsCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "document.set_views",
            name_german: self.name,
            name_english: "Edit layout",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &["Lage", "Umbruch", "Papier", "Notengröße"],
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
