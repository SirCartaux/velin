//! Atomic change of the mixer strips.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, MixerTrack};

/// Exchange all strips of the document, whose IDs instruments refer to.
pub struct SetMixerCommand {
    alternate: Vec<MixerTrack>,
    applied: bool,
}
impl SetMixerCommand {
    /// Construct a transaction from the new strips.
    #[must_use]
    pub fn new(alternate: Vec<MixerTrack>) -> Self {
        Self {
            alternate,
            applied: false,
        }
    }
    fn apply(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Mischertausch",
            ));
        }
        std::mem::swap(&mut self.alternate, &mut doc.mixer.tracks);
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetMixerCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "document.set_mixer",
            name_german: "Mischer ändern",
            name_english: "Edit mixer",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &["Pegel", "Panorama", "Solo", "Stumm", "Summe"],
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
