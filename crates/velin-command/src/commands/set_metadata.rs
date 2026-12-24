//! Reversible work details: titles, names, rights and own fields.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, Metadata};

/// Exchanges all details of a work at once.
pub struct SetMetadataCommand {
    other: Metadata,
    applied: bool,
}
impl SetMetadataCommand {
    /// Builds the command from the wanted details.
    #[must_use]
    pub const fn new(wanted: Metadata) -> Self {
        Self {
            other: wanted,
            applied: false,
        }
    }
    fn exchange(&mut self, doc: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Tausch der Werkangaben",
            ));
        }
        std::mem::swap(&mut self.other, &mut doc.metadata);
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for SetMetadataCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "document.metadata",
            name_german: "Werkangaben",
            name_english: "Work details",
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Structure,
            keywords: &["Untertitel", "Textdichter", "Rechte", "Werkverzeichnis"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }
    fn execute(&mut self, doc: &mut Document, _: &mut CommandContext) -> Result<(), CommandError> {
        let new = &self.other;
        let short = [&new.title, &new.author, &new.lyricist];
        let long = [&new.rights].into_iter().chain(&new.subtitle);
        let long = long.chain(new.fields.iter().flat_map(|f| [&f.name, &f.value]));
        let bad = |text: &str, most: usize| {
            text.chars().count() > most || text.chars().any(char::is_control)
        };
        if new.title.trim().is_empty() {
            return Err(CommandError::InvalidArgument("Der Titel fehlt.".into()));
        }
        if short.iter().any(|t| bad(t, 128)) || long.into_iter().any(|t| bad(t, 256)) {
            return Err(CommandError::InvalidArgument(
                "Eine Angabe ist zu lang oder enthält einen Zeilenumbruch.".into(),
            ));
        }
        if new.fields.len() > 64 {
            return Err(CommandError::InvalidArgument(
                "Höchstens 64 eigene Felder sind möglich.".into(),
            ));
        }
        self.exchange(doc, true)
    }
    fn undo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.exchange(doc, false)
    }
    fn redo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.exchange(doc, true)
    }
}
