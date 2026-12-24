//! Tauscht die Schlüsselspuren einzelner Zeilen aus.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{ClefChange, Document, ObjectId};

/// Neue Schlüsselspur je Zeile. Die Noten behalten Höhe und Klang.
pub struct SetClefCommand {
    score: ObjectId,
    tracks: Vec<(ObjectId, Vec<ClefChange>)>,
    applied: bool,
}
impl SetClefCommand {
    /// Tauscht die genannten Spuren in einem Schritt.
    #[must_use]
    pub fn new(score: ObjectId, tracks: Vec<(ObjectId, Vec<ClefChange>)>) -> Self {
        Self {
            score,
            tracks,
            applied: false,
        }
    }
    fn apply(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Schlüsseltausch",
            ));
        }
        let score = doc.scores.iter_mut().find(|s| s.id() == self.score);
        let score = score.ok_or(CommandError::InvalidTarget(self.score))?;
        // Erst prüfen, dann tauschen, damit nie die Hälfte gilt.
        for (staff, _) in &self.tracks {
            if !score.staves().any(|s| s.id() == *staff) {
                return Err(CommandError::InvalidTarget(*staff));
            }
        }
        let staves = score.instruments.iter_mut().flat_map(|i| &mut i.staves);
        for staff in staves {
            if let Some(own) = self.tracks.iter_mut().find(|t| t.0 == staff.id()) {
                std::mem::swap(&mut staff.clef_track, &mut own.1);
            }
        }
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetClefCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "staff.set_clef",
            name_german: "Schlüssel ändern",
            name_english: "Change clef",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &[
                "Schlüssel",
                "Violinschlüssel",
                "Bassschlüssel",
                "Altschlüssel",
            ],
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
