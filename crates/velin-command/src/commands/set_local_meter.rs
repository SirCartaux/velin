//! Eigene Taktart einzelner Zeilen in einzelnen Takten.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, ObjectId, TimeSignature};

/// Neue eigene Taktart einer Zeile in einem Takt, `None` für die gemeinsame.
pub type LocalMeter = (ObjectId, ObjectId, Option<TimeSignature>);

/// Setzt oder entfernt eigene Taktarten. Die Dauer der Takte bleibt.
pub struct SetLocalMeterCommand {
    score: ObjectId,
    list: Vec<LocalMeter>,
    applied: bool,
}
impl SetLocalMeterCommand {
    /// Nennt je Eintrag Zeile, Takt und Taktart.
    #[must_use]
    pub const fn new(score: ObjectId, list: Vec<LocalMeter>) -> Self {
        Self {
            score,
            list,
            applied: false,
        }
    }
    fn apply(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge bei eigenen Taktarten",
            ));
        }
        let score = doc.scores.iter_mut().find(|s| s.id() == self.score);
        let score = score.ok_or(CommandError::InvalidTarget(self.score))?;
        let mut places = Vec::with_capacity(self.list.len());
        for (staff, measure, _) in &self.list {
            let bar = score.measure_index(*measure);
            let bar = bar.ok_or(CommandError::InvalidTarget(*measure))?;
            let known = score.staves().any(|s| s.id() == *staff);
            if !known {
                return Err(CommandError::InvalidTarget(*staff));
            }
            places.push(bar);
        }
        for ((staff, _, own), bar) in self.list.iter_mut().zip(places) {
            let mut staves = score.instruments.iter_mut().flat_map(|p| &mut p.staves);
            if let Some(line) = staves.find(|s| s.id() == *staff) {
                std::mem::swap(own, &mut line.measures[bar].local);
            }
        }
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetLocalMeterCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "meter.local",
            name_german: "Eigene Taktart einer Zeile",
            name_english: "Local time signature",
            aliases_german: &["lokale Taktart"],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &["Taktart", "Zeile", "Polymetrik"],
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
