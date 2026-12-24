//! Atomic change of the mixer strips.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, Mixer, MixerTrack, Tuning};

/// Exchange all strips of the document, whose IDs instruments refer to.
pub struct SetMixerCommand {
    alternate: Change,
    applied: bool,
}
/// Part of the mixer a command replaces.
enum Change {
    Tracks(Vec<MixerTrack>),
    Tuning(Option<Tuning>),
}
impl Change {
    fn swap(&mut self, mixer: &mut Mixer) {
        match self {
            Self::Tracks(own) => std::mem::swap(own, &mut mixer.tracks),
            Self::Tuning(own) => std::mem::swap(own, &mut mixer.tuning),
        }
    }
}
impl SetMixerCommand {
    /// Replace only the tuning of the piece.
    #[must_use]
    pub const fn tuning(tuning: Option<Tuning>) -> Self {
        Self {
            alternate: Change::Tuning(tuning),
            applied: false,
        }
    }
    /// Construct a transaction from the new strips.
    #[must_use]
    pub const fn new(alternate: Vec<MixerTrack>) -> Self {
        Self {
            alternate: Change::Tracks(alternate),
            applied: false,
        }
    }
    fn apply(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Mischertausch",
            ));
        }
        self.alternate.swap(&mut doc.mixer);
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
