//! Tauscht Eigenschaften einzelner Takte: Dauer, Taktart, Auftakt, Striche.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, Measure, ObjectId};

/// Neue Fassung der genannten Takte. Ihr Inhalt bleibt, die Sitzung prüft,
/// ob er noch hineinpasst.
pub struct SetMeasuresCommand {
    score: ObjectId,
    measures: Vec<Measure>,
    applied: bool,
}
impl SetMeasuresCommand {
    /// Takte werden an ihrer Kennung erkannt.
    #[must_use]
    pub const fn new(score: ObjectId, measures: Vec<Measure>) -> Self {
        Self {
            score,
            measures,
            applied: false,
        }
    }
    fn apply(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Takttausch",
            ));
        }
        let score = doc.scores.iter_mut().find(|s| s.id() == self.score);
        let score = score.ok_or(CommandError::InvalidTarget(self.score))?;
        // Erst prüfen, dann tauschen, damit nie die Hälfte gilt.
        for own in &self.measures {
            if score.measure_index(own.id()).is_none() {
                return Err(CommandError::InvalidTarget(own.id()));
            }
        }
        for own in &mut self.measures {
            if let Some(i) = score.measure_index(own.id()) {
                std::mem::swap(own, &mut score.measures[i]);
            }
        }
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetMeasuresCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "measure.set",
            name_german: "Takt ändern",
            name_english: "Change measure",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &["Takt", "Auftakt", "Taktstrich"],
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
