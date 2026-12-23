//! Befehle zum Hinzufügen und Entfernen von Akkordköpfen.

use velin_model::{Document, EventKind, NoteHead, ObjectId};

use super::common::event_mut;
use crate::command::EditCommand;
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::CommandContext;

/// Fügt einem Akkord einen vorbereiteten Kopf hinzu.
pub struct AddChordHeadCommand {
    event_id: ObjectId,
    head: NoteHead,
    placed_index: Option<usize>,
}

impl AddChordHeadCommand {
    /// Erzeugt einen Befehl für einen Kopf mit passender Akkord-ID.
    #[must_use]
    pub fn new(event_id: ObjectId, head: NoteHead) -> Self {
        Self {
            event_id,
            head,
            placed_index: None,
        }
    }

    /// Gibt die Identität des Ereignisses zurück.
    #[must_use]
    pub const fn event_id(&self) -> ObjectId {
        self.event_id
    }
}

impl EditCommand for AddChordHeadCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "chord.add_head",
            name_german: "Akkordkopf hinzufügen",
            name_english: "Add chord head",
            aliases_german: &["Weitere Note zum Akkord", "Akkord erweitern"],
            aliases_english: &["add note to chord", "add chord note"],
            category: CommandCategory::Chord,
            keywords: &["akkord", "kopf", "note", "hinzufügen", "chord", "head"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }

    fn execute(
        &mut self,
        document: &mut Document,
        context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        if self.placed_index.is_some() {
            return Err(CommandError::internal(
                "Akkordkopf wurde in dieser Sitzung bereits hinzugefügt",
            ));
        }
        if self.head.chord_id != self.event_id {
            return Err(CommandError::InvalidArgument(
                "Der Kopf gehört nicht zum Zielakkord".to_owned(),
            ));
        }
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        let EventKind::Chord { heads } = &mut event.kind else {
            return Err(CommandError::InvalidArgument(
                "Akkordkopf kann nur an einen Akkord angefügt werden".to_owned(),
            ));
        };
        let index = heads.len();
        heads.push(self.head.clone());
        self.placed_index = Some(index);
        context.selection.select_object(self.event_id);
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let index = self
            .placed_index
            .ok_or_else(|| CommandError::internal("Akkordkopf wurde nicht hinzugefügt"))?;
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        let EventKind::Chord { heads } = &mut event.kind else {
            return Err(CommandError::internal("Ereignis ist kein Akkord mehr"));
        };
        let head = heads
            .get(index)
            .ok_or_else(|| CommandError::internal("Kopfposition ist nicht mehr gültig"))?;
        if head.id() != self.head.id() {
            return Err(CommandError::internal(
                "An der Kopfposition steht ein anderer Kopf",
            ));
        }
        heads.remove(index);
        Ok(())
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let index = self
            .placed_index
            .ok_or_else(|| CommandError::internal("Akkordkopf wurde nicht hinzugefügt"))?;
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        let EventKind::Chord { heads } = &mut event.kind else {
            return Err(CommandError::internal("Ereignis ist kein Akkord mehr"));
        };
        if index > heads.len() {
            return Err(CommandError::internal(
                "Kopfposition liegt außerhalb des Akkords",
            ));
        }
        heads.insert(index, self.head.clone());
        Ok(())
    }
}

/// Entfernt einen Kopf aus einem Akkord.
pub struct RemoveChordHeadCommand {
    event_id: ObjectId,
    head_id: ObjectId,
    removed: Option<(usize, NoteHead)>,
}

impl RemoveChordHeadCommand {
    /// Erzeugt einen Befehl für einen Kopf.
    #[must_use]
    pub fn new(event_id: ObjectId, head_id: ObjectId) -> Self {
        Self {
            event_id,
            head_id,
            removed: None,
        }
    }

    /// Gibt die Identität des Kopfes zurück.
    #[must_use]
    pub const fn head_id(&self) -> ObjectId {
        self.head_id
    }
}

impl EditCommand for RemoveChordHeadCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "chord.remove_head",
            name_german: "Akkordkopf entfernen",
            name_english: "Remove chord head",
            aliases_german: &["Note aus Akkord entfernen", "Akkord verkleinern"],
            aliases_english: &["remove note from chord", "remove chord note"],
            category: CommandCategory::Chord,
            keywords: &["akkord", "kopf", "note", "entfernen", "chord", "head"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }

    fn execute(
        &mut self,
        document: &mut Document,
        context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        if self.removed.is_some() {
            return Err(CommandError::internal(
                "Akkordkopf wurde in dieser Sitzung bereits entfernt",
            ));
        }
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        let EventKind::Chord { heads } = &mut event.kind else {
            return Err(CommandError::InvalidArgument(
                "Kopf kann nur aus einem Akkord entfernt werden".to_owned(),
            ));
        };
        if heads.len() <= 1 {
            return Err(CommandError::InvalidArgument(
                "Der letzte Kopf eines Akkords kann nicht entfernt werden".to_owned(),
            ));
        }
        let index = heads
            .iter()
            .position(|head| head.id() == self.head_id)
            .ok_or(CommandError::InvalidTarget(self.head_id))?;
        let head = heads.remove(index);
        self.removed = Some((index, head));
        context.selection.select_object(self.event_id);
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let (index, head) = self
            .removed
            .as_ref()
            .ok_or_else(|| CommandError::internal("Akkordkopf wurde nicht entfernt"))?;
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        let EventKind::Chord { heads } = &mut event.kind else {
            return Err(CommandError::internal("Ereignis ist kein Akkord mehr"));
        };
        if *index > heads.len() {
            return Err(CommandError::internal(
                "Kopfposition liegt außerhalb des Akkords",
            ));
        }
        heads.insert(*index, head.clone());
        Ok(())
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let (index, head) = self
            .removed
            .as_ref()
            .ok_or_else(|| CommandError::internal("Akkordkopf wurde nicht entfernt"))?;
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        let EventKind::Chord { heads } = &mut event.kind else {
            return Err(CommandError::internal("Ereignis ist kein Akkord mehr"));
        };
        let current = heads
            .get(*index)
            .ok_or_else(|| CommandError::internal("Kopfposition ist nicht mehr gültig"))?;
        if current.id() != head.id() {
            return Err(CommandError::internal(
                "An der Kopfposition steht ein anderer Kopf",
            ));
        }
        heads.remove(*index);
        Ok(())
    }
}
