//! Atomic change of frames, movements and embedded files.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, Frame, ObjectId, Resource, Section};

/// Exchange the frames and movements of a score and the files of a document.
pub struct SetFramesCommand {
    score: ObjectId,
    frames: Vec<Frame>,
    sections: Vec<Section>,
    resources: Vec<Resource>,
    applied: bool,
}
impl SetFramesCommand {
    /// Construct a transaction from the new lists.
    #[must_use]
    pub const fn new(
        score: ObjectId,
        frames: Vec<Frame>,
        sections: Vec<Section>,
        resources: Vec<Resource>,
    ) -> Self {
        Self {
            score,
            frames,
            sections,
            resources,
            applied: false,
        }
    }
    fn apply(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        let score = doc.scores.iter_mut().find(|s| s.id() == self.score);
        let Some(score) = score.filter(|_| self.applied != apply) else {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Tausch der Rahmen",
            ));
        };
        std::mem::swap(&mut self.frames, &mut score.frames);
        std::mem::swap(&mut self.sections, &mut score.sections);
        std::mem::swap(&mut self.resources, &mut doc.resources);
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetFramesCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "score.set_frames",
            name_german: "Rahmen ändern",
            name_english: "Edit frames",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &["Rahmen", "Text", "Bild", "Satz"],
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
