//! Änderung der Besetzung als ein Verlaufsschritt.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, Instrument, Mark, MixerTrack, ObjectId, Tuplet, ViewStaff};

/// Alles, was mit der Besetzung wechselt.
#[derive(Clone, Debug)]
pub struct Ensemble {
    /// Instrumente in Partiturreihenfolge samt ihrer Musik.
    pub instruments: Vec<Instrument>,
    /// Zeichen des Satzes.
    pub marks: Vec<Mark>,
    /// Teilungen des Satzes.
    pub tuplets: Vec<Tuplet>,
    /// Kanäle im Mixer.
    pub tracks: Vec<MixerTrack>,
    /// Zeilen der Partitursicht.
    pub staves: Vec<ViewStaff>,
}

/// Tauscht Instrumente, Zeichen, Kanäle und Partiturzeilen gemeinsam.
#[derive(Debug)]
pub struct SetEnsembleCommand {
    score: ObjectId,
    name: &'static str,
    alternate: Ensemble,
    applied: bool,
}
impl SetEnsembleCommand {
    /// Bereitet die neue Besetzung vor.
    #[must_use]
    pub const fn new(score: ObjectId, name: &'static str, alternate: Ensemble) -> Self {
        Self {
            score,
            name,
            alternate,
            applied: false,
        }
    }
    /// Besetzung des Dokuments als Ausgangspunkt einer Änderung.
    #[must_use]
    pub fn current(document: &Document, score: ObjectId) -> Option<Ensemble> {
        let found = document.scores.iter().find(|s| s.id() == score)?;
        let master = document.master_view?;
        let view = document.views.iter().find(|v| v.id() == master)?;
        let source = view.sources.iter().find(|s| s.score_id == score)?;
        Some(Ensemble {
            instruments: found.instruments.clone(),
            marks: found.marks.clone(),
            tuplets: found.tuplets.clone(),
            tracks: document.mixer.tracks.clone(),
            staves: source.staves.clone(),
        })
    }
    fn swap(&mut self, document: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge der Besetzung",
            ));
        }
        let missing = CommandError::InvalidTarget(self.score);
        let score = document.scores.iter_mut().find(|s| s.id() == self.score);
        let master = document.master_view;
        let view = document.views.iter_mut().find(|v| Some(v.id()) == master);
        let source = view.and_then(|v| v.sources.iter_mut().find(|s| s.score_id == self.score));
        let (Some(score), Some(source)) = (score, source) else {
            return Err(missing);
        };
        let new = &mut self.alternate;
        std::mem::swap(&mut score.instruments, &mut new.instruments);
        std::mem::swap(&mut score.marks, &mut new.marks);
        std::mem::swap(&mut score.tuplets, &mut new.tuplets);
        std::mem::swap(&mut document.mixer.tracks, &mut new.tracks);
        std::mem::swap(&mut source.staves, &mut new.staves);
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetEnsembleCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "score.set_ensemble",
            name_german: self.name,
            name_english: "Change ensemble",
            aliases_german: &["Besetzung", "Instrument"],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &["Instrument", "Besetzung", "Reihenfolge"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }
    fn execute(&mut self, doc: &mut Document, _: &mut CommandContext) -> Result<(), CommandError> {
        self.swap(doc, true)
    }
    fn undo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.swap(doc, false)
    }
    fn redo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.swap(doc, true)
    }
}
