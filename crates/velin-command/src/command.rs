//! Der gemeinsame Befehlsvertrag.

use velin_model::{Document, ObjectId};

use crate::CommandError;
use crate::metadata::CommandMetadata;
use crate::selection::CommandContext;

/// Eine nicht musikalische Vorschau eines Befehls.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandPreview {
    /// Kurze Beschreibung für die Oberfläche.
    pub summary: String,
    /// Ob vor der Ausführung eine Bestätigung nötig ist.
    pub confirmation_required: bool,
    /// Voraussichtlich betroffene Objekte.
    pub affected_objects: Vec<ObjectId>,
}

/// Ein rückgängig machbarer Befehl.
///
/// Die Sitzung ruft `execute` höchstens einmal je Befehl auf. Nach
/// erfolgreicher Validierung bewahrt der Verlauf den Befehl samt seinem
/// Gegenänderungszustand auf. `undo` und `redo` dürfen denselben Befehl
/// mehrfach abwechselnd ausführen; sie müssen daher die erzeugten
/// Identitäten und Erstellungsreihenfolgen bewahren.
pub trait EditCommand: Send {
    /// Stabile Kennzeichnung des Befehls.
    fn metadata(&self) -> CommandMetadata;

    /// Erzeugt eine Vorschau ohne Dokumentmutation.
    ///
    /// Befehle mit Konfliktprüfung überschreiben diese Voreinstellung.
    ///
    /// # Errors
    ///
    /// Liefert einen [`CommandError`], wenn die Vorschau nicht berechnet
    /// werden kann.
    fn preview(&self, _document: &Document) -> Result<CommandPreview, CommandError> {
        Ok(CommandPreview {
            summary: self.metadata().name_german.to_owned(),
            confirmation_required: false,
            affected_objects: Vec::new(),
        })
    }

    /// Prüft die Voraussetzungen und wendet den Befehl an.
    ///
    /// Bei einem Fehler muss das Dokument unverändert sein. Nach
    /// erfolgreicher Anwendung validiert die Sitzung das Dokument; schlägt
    /// das fehl, ruft sie `undo` auf und verwirft die Änderung.
    ///
    /// # Errors
    ///
    /// Liefert die fachliche Ursache der Ablehnung.
    fn execute(
        &mut self,
        document: &mut Document,
        context: &mut CommandContext,
    ) -> Result<(), CommandError>;

    /// Macht die Anwendung rückgängig.
    ///
    /// # Errors
    ///
    /// Liefert einen Fehler, wenn der gespeicherte Gegenänderungszustand
    /// nicht mehr zur Anwendung passt.
    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError>;

    /// Stellt die Anwendung nach `undo` wieder her.
    ///
    /// # Errors
    ///
    /// Liefert einen Fehler, wenn der gespeicherte Änderungszustand nicht
    /// mehr zur Anwendung passt.
    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError>;
}
