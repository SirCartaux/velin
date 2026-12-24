//! Ändert die geschriebene Tonhöhe eines Kopfes.

use velin_model::{Document, EventKind, ObjectId, SoundingPitch, WrittenPitch};

use super::common::{event_mut, find_event_location, instrument_transposition};
use crate::command::EditCommand;
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::CommandContext;

struct PitchChange {
    head_index: usize,
    old_written: WrittenPitch,
    old_sounding: SoundingPitch,
    new_sounding: SoundingPitch,
}

/// Ändert die geschriebene Tonhöhe eines Kopfes und berechnet die klingende
/// Höhe aus der Instrumententransposition neu.
///
/// Die Feinstimmung des Kopfes bleibt erhalten. Die Sitzung prüft die
/// gesamte Musikvalidierung, insbesondere Halteketten; eine Änderung, die
/// eine Bindungsregel verletzt, wird zurückgenommen.
pub struct SetHeadPitchCommand {
    event_id: ObjectId,
    head_id: ObjectId,
    written: WrittenPitch,
    change: Option<PitchChange>,
}

impl SetHeadPitchCommand {
    /// Erzeugt einen Befehl für einen Kopf.
    #[must_use]
    pub fn new(event_id: ObjectId, head_id: ObjectId, written: WrittenPitch) -> Self {
        Self {
            event_id,
            head_id,
            written,
            change: None,
        }
    }

    /// Gibt die Identität des Kopfes zurück.
    #[must_use]
    pub const fn head_id(&self) -> ObjectId {
        self.head_id
    }
}

impl EditCommand for SetHeadPitchCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "head.set_pitch",
            name_german: "Tonhöhe setzen",
            name_english: "Set pitch",
            aliases_german: &["Note transponieren", "Tonhöhe ändern", "Kopfhöhe setzen"],
            aliases_english: &["transpose note", "set pitch", "change pitch"],
            category: CommandCategory::Event,
            keywords: &["tonhöhe", "pitch", "note", "transponieren"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }

    fn execute(
        &mut self,
        document: &mut Document,
        context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        if self.change.is_some() {
            return Err(CommandError::internal(
                "Tonhöhe wurde in dieser Sitzung bereits geändert",
            ));
        }
        let location = find_event_location(document, self.event_id)
            .ok_or(CommandError::InvalidTarget(self.event_id))?;
        let transposition =
            instrument_transposition(document, location.staff_id, location.measure_id)
                .ok_or(CommandError::InvalidTarget(location.staff_id))?;
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        let EventKind::Chord { heads } = &mut event.kind else {
            return Err(CommandError::InvalidArgument(
                "Tonhöhenänderung ist nur für Akkorde zulässig".to_owned(),
            ));
        };
        let head_index = heads
            .iter()
            .position(|head| head.id() == self.head_id)
            .ok_or(CommandError::InvalidTarget(self.head_id))?;
        let head = &heads[head_index];
        let new_sounding = transposition
            .sound(self.written, head.sounding.fine_millicents())
            .map_err(|_| {
                CommandError::InvalidArgument("Tonhöhe ist nicht darstellbar".to_owned())
            })?;
        let old_written = head.written;
        let old_sounding = head.sounding;
        heads[head_index].written = self.written;
        heads[head_index].sounding = new_sounding;
        self.change = Some(PitchChange {
            head_index,
            old_written,
            old_sounding,
            new_sounding,
        });
        context.selection.select_object(self.event_id);
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let change = self
            .change
            .as_ref()
            .ok_or_else(|| CommandError::internal("Tonhöhe wurde nicht geändert"))?;
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        let EventKind::Chord { heads } = &mut event.kind else {
            return Err(CommandError::Internal(
                "Ereignis ist kein Akkord mehr".to_owned(),
            ));
        };
        let head = heads
            .get_mut(change.head_index)
            .ok_or_else(|| CommandError::internal("Kopfposition ist nicht mehr gültig"))?;
        if head.id() != self.head_id {
            return Err(CommandError::internal(
                "An der Kopfposition steht ein anderer Kopf",
            ));
        }
        head.written = change.old_written;
        head.sounding = change.old_sounding;
        Ok(())
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let change = self
            .change
            .as_ref()
            .ok_or_else(|| CommandError::internal("Tonhöhe wurde nicht geändert"))?;
        let event =
            event_mut(document, self.event_id).ok_or(CommandError::InvalidTarget(self.event_id))?;
        let EventKind::Chord { heads } = &mut event.kind else {
            return Err(CommandError::Internal(
                "Ereignis ist kein Akkord mehr".to_owned(),
            ));
        };
        let head = heads
            .get_mut(change.head_index)
            .ok_or_else(|| CommandError::internal("Kopfposition ist nicht mehr gültig"))?;
        if head.id() != self.head_id {
            return Err(CommandError::internal(
                "An der Kopfposition steht ein anderer Kopf",
            ));
        }
        head.written = self.written;
        head.sounding = change.new_sounding;
        Ok(())
    }
}
