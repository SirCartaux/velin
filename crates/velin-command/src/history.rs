//! Verlaufseinträge mit stabilen Gegenänderungsdaten.

use crate::command::EditCommand;
use crate::metadata::CommandMetadata;
use crate::selection::{Cursor, Selection};

/// Ein abgeschlossener, validierter Befehl im Verlauf.
pub(crate) struct HistoryEntry {
    pub(crate) command: Box<dyn EditCommand>,
    pub(crate) selection_before: Selection,
    pub(crate) cursor_before: Option<Cursor>,
    pub(crate) selection_after: Selection,
    pub(crate) cursor_after: Option<Cursor>,
}

impl HistoryEntry {
    pub(crate) fn metadata(&self) -> CommandMetadata {
        self.command.metadata()
    }
}
