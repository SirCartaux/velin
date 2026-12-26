//! Die single-writer-Sitzung mit atomaren Transaktionen und Verlauf.

use std::sync::Arc;

use velin_document::{DocumentSnapshot, Revision};
use velin_model::Document;

use crate::command::{CommandPreview, EditCommand};
use crate::error::CommandError;
use crate::history::HistoryEntry;
use crate::metadata::DirtyAreas;
use crate::selection::{CommandContext, Cursor, Selection};

/// Ergebnis einer erfolgreichen Veröffentlichung.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandResult {
    /// Neue Revision.
    pub revision: Revision,
    /// Bereiche, die neu berechnet werden müssen.
    pub dirty: DirtyAreas,
    /// Auswahl nach der Operation.
    pub selection: Selection,
    /// Cursor nach der Operation.
    pub cursor: Option<Cursor>,
    /// Ob danach ein weiterer Schritt rückgängig gemacht werden kann.
    pub can_undo: bool,
    /// Ob danach ein Schritt wiederholt werden kann.
    pub can_redo: bool,
}

/// Eine Dokument-Sitzung mit genau einem Schreiber.
///
/// Die Sitzung hält den aktuellen Stand als `Arc<Document>`. Gibt es keinen
/// externen Leser, ändert sie ihn direkt; hält ein Hintergrundleser einen
/// Snapshot, wird vor der Änderung automatisch eine getrennte Kopie
/// erzeugt. Jede erfolgreiche Operation veröffentlicht eine neue Revision.
///
/// Der Verlauf bewahrt den normalisierten Gegenänderungszustand der
/// Befehle, nicht eine zweite Dokumentkopie. Der letzte gespeicherte Stand
/// dient ausschließlich der Ungespeichert-Anzeige.
pub struct DocumentSession {
    document: Arc<Document>,
    revision: Revision,
    pub(crate) undo: Vec<HistoryEntry>,
    pub(crate) redo: Vec<HistoryEntry>,
    selection: Selection,
    cursor: Option<Cursor>,
    saved_document: Option<Arc<Document>>,
    poisoned: bool,
    /// Flüchtige Kopie, die erst am Ende geprüft wird.
    draft: bool,
}

impl DocumentSession {
    /// Eröffnet eine Sitzung mit einem gültigen Dokument.
    ///
    /// Ein neu erzeugtes Dokument gilt als ungespeichert.
    ///
    /// # Errors
    ///
    /// Liefert [`CommandError::Validation`], wenn das Dokument die
    /// Modellinvarianten verletzt.
    pub fn new(document: Document) -> Result<Self, CommandError> {
        document.validate()?;
        Ok(Self {
            document: Arc::new(document),
            revision: Revision::INITIAL,
            undo: Vec::new(),
            redo: Vec::new(),
            selection: Selection::default(),
            cursor: None,
            saved_document: None,
            poisoned: false,
            draft: false,
        })
    }

    /// Eröffnet eine flüchtige Sitzung auf einem geprüften Dokument. Ihre
    /// Schritte prüfen die Invarianten nicht, das tut am Ende der Aufrufer.
    #[must_use]
    pub fn draft(document: Document) -> Self {
        Self {
            document: Arc::new(document),
            revision: Revision::INITIAL,
            undo: Vec::new(),
            redo: Vec::new(),
            selection: Selection::default(),
            cursor: None,
            saved_document: None,
            poisoned: false,
            draft: true,
        }
    }

    /// Ob die Schritte dieser Sitzung ungeprüft bleiben.
    #[must_use]
    pub const fn is_draft(&self) -> bool {
        self.draft
    }

    /// Eröffnet eine Sitzung aus einer geladenen Datei.
    ///
    /// Der übergebene Stand gilt als letzte erfolgreiche Speicherung. Die
    /// Revisionsnummer stammt aus dem Formatmanifest und bleibt erhalten.
    ///
    /// # Errors
    ///
    /// Liefert [`CommandError::Validation`], wenn das Dokument die
    /// Modellinvarianten verletzt.
    pub fn from_saved(document: Document, revision: Revision) -> Result<Self, CommandError> {
        document.validate()?;
        let document = Arc::new(document);
        Ok(Self {
            saved_document: Some(Arc::clone(&document)),
            document,
            revision,
            undo: Vec::new(),
            redo: Vec::new(),
            selection: Selection::default(),
            cursor: None,
            poisoned: false,
            draft: false,
        })
    }

    /// Eröffnet eine Sitzung aus einem wiederhergestellten Journalstand.
    ///
    /// Der Stand wird als ungespeichert behandelt, weil er typischerweise
    /// nicht mit der zuletzt gespeicherten Datei übereinstimmt. Die
    /// Revisionsnummer aus dem Journal bleibt erhalten.
    ///
    /// # Errors
    ///
    /// Liefert [`CommandError::Validation`], wenn das wiederhergestellte
    /// Dokument die Modellinvarianten verletzt.
    pub fn from_recovered(document: Document, revision: Revision) -> Result<Self, CommandError> {
        document.validate()?;
        Ok(Self {
            document: Arc::new(document),
            revision,
            undo: Vec::new(),
            redo: Vec::new(),
            selection: Selection::default(),
            cursor: None,
            saved_document: None,
            poisoned: false,
            draft: false,
        })
    }

    /// Gibt den aktuellen Dokumentstand nur lesbar zurück.
    #[must_use]
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// Gibt die aktuelle Revision zurück.
    #[must_use]
    pub const fn revision(&self) -> Revision {
        self.revision
    }

    /// Erzeugt einen unveränderlichen Snapshot des aktuellen Stands.
    #[must_use]
    pub fn snapshot(&self) -> DocumentSnapshot {
        DocumentSnapshot::new(self.revision, Arc::clone(&self.document))
    }

    /// Gibt die aktuelle Auswahl zurück.
    #[must_use]
    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Gibt den aktuellen Cursor zurück.
    #[must_use]
    pub fn cursor(&self) -> Option<&Cursor> {
        self.cursor.as_ref()
    }

    /// Setzt die Auswahl ohne musikalisches Ereignis.
    pub fn set_selection(&mut self, selection: Selection) {
        self.selection = selection;
    }

    /// Setzt den Cursor ohne musikalisches Ereignis.
    pub fn set_cursor(&mut self, cursor: Option<Cursor>) {
        self.cursor = cursor;
    }

    /// Gibt zurück, ob ein Schritt rückgängig gemacht werden kann.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Gibt zurück, ob ein Schritt wiederholt werden kann.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Gibt die Zahl der rückgängig machbaren Schritte zurück.
    #[must_use]
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Gibt die Zahl der wiederholbaren Schritte zurück.
    #[must_use]
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// Gibt zurück, ob die Sitzung nach einem internen Fehler gesperrt ist.
    #[must_use]
    pub const fn is_poisoned(&self) -> bool {
        self.poisoned
    }

    /// Gibt zurück, ob der Inhalt vom letzten erfolgreichen Speicherstand
    /// abweicht.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        match &self.saved_document {
            Some(saved) => !Arc::ptr_eq(saved, &self.document) && *saved != self.document,
            None => true,
        }
    }

    /// Markiert den aktuellen Stand als erfolgreich gespeichert.
    pub fn mark_saved(&mut self) {
        self.saved_document = Some(Arc::clone(&self.document));
    }

    /// Markiert einen früheren Stand als gespeichert. Seitdem Geändertes gilt
    /// weiter als ungesichert.
    pub fn mark_stored(&mut self, state: &DocumentSnapshot) {
        self.saved_document = Some(state.shared_document());
    }

    /// Berechnet eine Vorschau ohne Mutation.
    ///
    /// # Errors
    ///
    /// Liefert den Fehler des Befehls oder [`CommandError::SessionPoisoned`].
    pub fn preview(&self, command: &dyn EditCommand) -> Result<CommandPreview, CommandError> {
        if self.poisoned {
            return Err(CommandError::SessionPoisoned);
        }
        command.preview(&self.document)
    }

    /// Probiert einen Befehl an einer Kopie samt Musikprüfung. Anders als
    /// [`Self::preview`] findet das auch Hindernisse in Befehlsgruppen.
    ///
    /// # Errors
    ///
    /// Liefert denselben Fehler wie das Ausführen.
    pub fn rehearse(&self, mut command: Box<dyn EditCommand>) -> Result<(), CommandError> {
        if self.poisoned {
            return Err(CommandError::SessionPoisoned);
        }
        let mut document = Document::clone(&self.document);
        let mut context = CommandContext {
            selection: self.selection.clone(),
            cursor: self.cursor.clone(),
        };
        command.execute(&mut document, &mut context)?;
        document.validate().map_err(CommandError::Validation)
    }

    /// Führt einen Befehl gegen die aktuelle Revision aus.
    ///
    /// Die Operation prüft den Befehl, die Musikvalidierung und die
    /// Revisionsfolge. Bei einem Fehler bleiben Revision und sichtbarer
    /// Dokumentstand unverändert. Der Redo-Zweig wird nur bei Erfolg
    /// verworfen.
    ///
    /// # Errors
    ///
    /// Liefert die fachliche Ursache oder bei einer veralteten Erwartung
    /// [`CommandError::RevisionMismatch`].
    pub fn execute(
        &mut self,
        mut command: Box<dyn EditCommand>,
    ) -> Result<CommandResult, CommandError> {
        if self.poisoned {
            return Err(CommandError::SessionPoisoned);
        }
        let next_revision = self
            .revision
            .next()
            .ok_or_else(|| CommandError::internal("Revisionszähler ist erschöpft"))?;
        let selection_before = self.selection.clone();
        let cursor_before = self.cursor.clone();
        let mut context = CommandContext {
            selection: self.selection.clone(),
            cursor: self.cursor.clone(),
        };
        let outcome = {
            let document = Arc::make_mut(&mut self.document);
            if let Err(error) = command.execute(document, &mut context) {
                Err((error, false))
            } else if self.draft {
                Ok(())
            } else if let Err(error) = document.validate() {
                match command.undo(document) {
                    Ok(()) => Err((CommandError::Validation(error), false)),
                    Err(undo_error) => Err((
                        CommandError::internal(format!(
                            "Rücknahme nach Validierungsfehler fehlgeschlagen: {undo_error}"
                        )),
                        true,
                    )),
                }
            } else {
                Ok(())
            }
        };
        if let Err((error, poison)) = outcome {
            if poison {
                self.poisoned = true;
            }
            return Err(error);
        }

        let metadata = command.metadata();
        self.selection = context.selection.clone();
        self.cursor = context.cursor.clone();
        self.revision = next_revision;
        self.undo.push(HistoryEntry {
            command,
            selection_before,
            cursor_before,
            selection_after: context.selection,
            cursor_after: context.cursor,
        });
        self.redo.clear();
        Ok(self.result(metadata.dirty))
    }

    /// Führt einen Befehl nur aus, wenn die erwartete Revision aktuell ist.
    ///
    /// # Errors
    ///
    /// Liefert [`CommandError::RevisionMismatch`], wenn der Stand
    /// fortgeschritten ist, oder einen Fehler aus [`Self::execute`].
    pub fn execute_at(
        &mut self,
        expected: Revision,
        command: Box<dyn EditCommand>,
    ) -> Result<CommandResult, CommandError> {
        if expected != self.revision {
            return Err(CommandError::RevisionMismatch {
                expected,
                actual: self.revision,
            });
        }
        self.execute(command)
    }

    /// Macht den letzten erfolgreichen Befehl rückgängig.
    ///
    /// # Errors
    ///
    /// Liefert einen Fehler, wenn die gespeicherte Gegenänderung nicht mehr
    /// anwendbar ist oder das Ergebnis die Modellvalidierung verletzt.
    pub fn undo(&mut self) -> Result<Option<CommandResult>, CommandError> {
        if self.poisoned {
            return Err(CommandError::SessionPoisoned);
        }
        let Some(mut entry) = self.undo.pop() else {
            return Ok(None);
        };
        let Some(next_revision) = self.revision.next() else {
            self.undo.push(entry);
            return Err(CommandError::internal("Revisionszähler ist erschöpft"));
        };
        let outcome = {
            let document = Arc::make_mut(&mut self.document);
            if let Err(error) = entry.command.undo(document) {
                Err((error, true))
            } else if let Err(error) = document.validate() {
                match entry.command.redo(document) {
                    Ok(()) => Err((CommandError::Validation(error), false)),
                    Err(redo_error) => Err((
                        CommandError::internal(format!(
                            "Wiederherstellung nach ungültigem Rückgängig fehlgeschlagen: {redo_error}"
                        )),
                        true,
                    )),
                }
            } else {
                Ok(())
            }
        };
        if let Err((error, poison)) = outcome {
            if poison {
                self.poisoned = true;
            } else {
                self.undo.push(entry);
            }
            return Err(error);
        }

        let metadata = entry.metadata();
        self.selection = entry.selection_before.clone();
        self.cursor = entry.cursor_before.clone();
        self.revision = next_revision;
        self.redo.push(entry);
        Ok(Some(self.result(metadata.dirty)))
    }

    /// Wiederholt den zuletzt rückgängig gemachten Befehl.
    ///
    /// # Errors
    ///
    /// Liefert einen Fehler, wenn der gespeicherte Änderungszustand nicht
    /// mehr anwendbar ist oder das Ergebnis die Modellvalidierung verletzt.
    pub fn redo(&mut self) -> Result<Option<CommandResult>, CommandError> {
        if self.poisoned {
            return Err(CommandError::SessionPoisoned);
        }
        let Some(mut entry) = self.redo.pop() else {
            return Ok(None);
        };
        let Some(next_revision) = self.revision.next() else {
            self.redo.push(entry);
            return Err(CommandError::internal("Revisionszähler ist erschöpft"));
        };
        let outcome = {
            let document = Arc::make_mut(&mut self.document);
            if let Err(error) = entry.command.redo(document) {
                Err((error, true))
            } else if let Err(error) = document.validate() {
                match entry.command.undo(document) {
                    Ok(()) => Err((CommandError::Validation(error), false)),
                    Err(undo_error) => Err((
                        CommandError::internal(format!(
                            "Rücknahme nach ungültigem Wiederholen fehlgeschlagen: {undo_error}"
                        )),
                        true,
                    )),
                }
            } else {
                Ok(())
            }
        };
        if let Err((error, poison)) = outcome {
            if poison {
                self.poisoned = true;
            } else {
                self.redo.push(entry);
            }
            return Err(error);
        }

        let metadata = entry.metadata();
        self.selection = entry.selection_after.clone();
        self.cursor = entry.cursor_after.clone();
        self.revision = next_revision;
        self.undo.push(entry);
        Ok(Some(self.result(metadata.dirty)))
    }

    fn result(&self, dirty: DirtyAreas) -> CommandResult {
        CommandResult {
            revision: self.revision,
            dirty,
            selection: self.selection.clone(),
            cursor: self.cursor.clone(),
            can_undo: self.can_undo(),
            can_redo: self.can_redo(),
        }
    }
}
