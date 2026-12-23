//! Fügt ein vollständig vorbereitetes Ereignis in eine Stimme ein.

use velin_model::{Document, Event, ObjectId};

use super::common::{events_mut, find_event_location, insertion_index};
use crate::command::EditCommand;
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::{CommandContext, Cursor};

/// Fügt ein Ereignis an seiner Einsatzposition in eine sortierte Stimme ein.
///
/// Der Befehl prüft das Ziel und fügt höchstens ein Ereignis ein. Ob Einsatz,
/// Dauer, Teilerbindungen oder Zeichen die Musikinvarianten erfüllen, prüft
/// die Sitzung unmittelbar nach der Anwendung; bei einem Fehler wird die
/// Einfügung zurückgenommen.
pub struct InsertEventCommand {
    event: Event,
    placed_index: Option<usize>,
}

impl InsertEventCommand {
    /// Erzeugt einen Befehl für ein vorbereitetes Ereignis.
    ///
    /// Die Identitäten und die Erstellungsreihenfolge des Ereignisses und
    /// seiner Köpfe müssen vorher feststehen. Der Befehl erzeugt keine neuen
    /// Identitäten.
    #[must_use]
    pub fn new(event: Event) -> Self {
        Self {
            event,
            placed_index: None,
        }
    }

    /// Gibt die Identität des einzufügenden Ereignisses zurück.
    #[must_use]
    pub fn event_id(&self) -> ObjectId {
        self.event.id()
    }

    /// Gibt die aktuelle Einfügeposition zurück, sofern der Befehl bereits
    /// angewendet wurde.
    #[must_use]
    pub const fn placed_index(&self) -> Option<usize> {
        self.placed_index
    }
}

impl EditCommand for InsertEventCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "event.insert",
            name_german: "Ereignis einsetzen",
            name_english: "Insert event",
            aliases_german: &["Note einsetzen", "Akkord einsetzen", "Pause einsetzen"],
            aliases_english: &["insert note", "insert chord", "insert rest"],
            category: CommandCategory::Event,
            keywords: &["einfügen", "note", "akkord", "pause", "insert"],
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
                "Ereignis wurde bereits in diese Sitzung eingesetzt",
            ));
        }
        if find_event_location(document, self.event.id()).is_some() {
            return Err(CommandError::DuplicateIdentity(self.event.id()));
        }
        let events = events_mut(
            document,
            self.event.staff_id,
            self.event.measure_id,
            self.event.voice,
        )
        .ok_or(CommandError::InvalidTarget(self.event.staff_id))?;
        let index = insertion_index(events, self.event.offset);
        events.insert(index, self.event.clone());
        self.placed_index = Some(index);

        context.selection.select_object(self.event.id());
        context.cursor = Some(Cursor {
            staff_id: self.event.staff_id,
            measure_id: self.event.measure_id,
            offset: self.event.offset,
            voice: self.event.voice,
        });
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let index = self
            .placed_index
            .ok_or_else(|| CommandError::internal("Ereignis wurde nicht eingesetzt"))?;
        let events = events_mut(
            document,
            self.event.staff_id,
            self.event.measure_id,
            self.event.voice,
        )
        .ok_or(CommandError::InvalidTarget(self.event.staff_id))?;
        let inserted = events
            .get(index)
            .ok_or_else(|| CommandError::internal("Einfügeposition ist nicht mehr gültig"))?;
        if inserted.id() != self.event.id() {
            return Err(CommandError::internal(
                "An der Einfügeposition steht ein anderes Ereignis",
            ));
        }
        events.remove(index);
        Ok(())
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let index = self
            .placed_index
            .ok_or_else(|| CommandError::internal("Ereignis wurde nicht eingesetzt"))?;
        if find_event_location(document, self.event.id()).is_some() {
            return Err(CommandError::DuplicateIdentity(self.event.id()));
        }
        let events = events_mut(
            document,
            self.event.staff_id,
            self.event.measure_id,
            self.event.voice,
        )
        .ok_or(CommandError::InvalidTarget(self.event.staff_id))?;
        if index > events.len() {
            return Err(CommandError::internal(
                "Einfügeposition liegt außerhalb der Stimme",
            ));
        }
        events.insert(index, self.event.clone());
        Ok(())
    }
}
