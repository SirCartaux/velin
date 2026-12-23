//! Koordination von Befehlssitzung, Datei und Journal.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use velin_command::{
    CommandPreview, CommandResult, Cursor, DocumentSession, EditCommand, Selection,
};
use velin_document::Revision;
use velin_format::{
    FormatError, Journal, JournalRecovery, SaveReport, create_velin, recover_journal,
};
use velin_model::Document;

use crate::error::WorkspaceError;

/// Status eines Journals nach einer veröffentlichten Änderung.
#[derive(Debug)]
pub enum JournalOutcome {
    /// Es ist kein Journal angehängt.
    Disabled,
    /// Der Eintrag wurde geschrieben und synchronisiert.
    Written(u64),
    /// Der Eintrag konnte nicht geschrieben werden; das Journal wurde
    /// anschließend vom Arbeitsbereich abgehängt. Die Musik bleibt im
    /// Speicher erhalten.
    Failed(FormatError),
}

/// Zusammenfassung einer vorhandenen Journalwiederherstellung für die
/// Anzeige und die Auswahl zwischen Original und Kopie.
#[derive(Debug)]
pub struct RecoveryInfo {
    /// Pfad der Journaldatei.
    pub journal_path: PathBuf,
    /// Dateiname der Journaldatei.
    pub journal_file_name: String,
    /// Zeitpunkt der letzten Änderung der Journaldatei, sofern verfügbar.
    pub modified: Option<SystemTime>,
    /// Gültige Journalkette mit Dokumentstand und Zählerständen.
    pub recovery: JournalRecovery,
}

/// Ergebnis einer veröffentlichten Änderung oder Rücknahme.
#[derive(Debug)]
pub struct CommandOutcome {
    /// Ergebnis der Befehlssitzung.
    pub result: CommandResult,
    /// Ergebnis der Journalisierung.
    pub journal: JournalOutcome,
}

/// Koordiniert genau eine Befehlssitzung mit einer `.velin`-Datei und einem
/// optionalen Journal.
///
/// Alle Musikänderungen laufen über die [`DocumentSession`]. Nach jeder
/// erfolgreichen Änderung, jedem Undo und jedem Redo wird der aktuelle
/// Dokumentstand ans Journal angehängt. Ein Fehler beim Journalisieren nimmt
/// die musikalische Änderung nicht zurück; der Status wird im
/// [`JournalOutcome`] gemeldet und das Journal abgehängt. Das Speichern nutzt
/// die atomare Dateisicherung mit Prüfung der erwarteten Vorfassung aus
/// `velin-format`.
pub struct DocumentWorkspace {
    session: DocumentSession,
    file: Option<PathBuf>,
    file_sha256: Option<String>,
    journal: Option<Journal>,
    journal_path: Option<PathBuf>,
}

impl DocumentWorkspace {
    /// Öffnet ein vorhandenes `.velin`-Paket.
    ///
    /// Der geladene Stand gilt als letzte erfolgreiche Sicherung. Die
    /// Revisionsnummer aus dem Manifest bleibt erhalten. Ein Journal wird
    /// nicht automatisch angehängt; dafür ist [`Self::attach_journal`]
    /// vorgesehen.
    ///
    /// # Errors
    ///
    /// Liefert Formatfehler, wenn die Datei nicht gelesen, geprüft oder
    /// validiert werden kann.
    pub fn open(path: &Path) -> Result<Self, WorkspaceError> {
        let loaded = velin_format::read_velin(path)?;
        let file_sha256 = velin_format::file_sha256(path)?;
        let session = DocumentSession::from_saved(loaded.document, loaded.revision)?;
        Ok(Self {
            session,
            file: Some(path.to_path_buf()),
            file_sha256: Some(file_sha256),
            journal: None,
            journal_path: None,
        })
    }

    /// Eröffnet einen neuen, ungespeicherten Arbeitsbereich.
    ///
    /// Der Stand beginnt mit Revision 0 und gilt als ungespeichert. Ein
    /// Dateiziel wird erst mit [`Self::save_as_new`] festgelegt; ein Journal
    /// kann über [`Self::attach_journal`] angehängt werden.
    ///
    /// # Errors
    ///
    /// Liefert [`WorkspaceError::Command`], wenn das Dokument die
    /// Modellinvarianten verletzt.
    pub fn new(document: Document) -> Result<Self, WorkspaceError> {
        let session = DocumentSession::new(document)?;
        Ok(Self {
            session,
            file: None,
            file_sha256: None,
            journal: None,
            journal_path: None,
        })
    }

    /// Eröffnet einen Arbeitsbereich aus einem wiederhergestellten Journalstand.
    ///
    /// Der Stand gilt als ungespeichert und hat noch kein Dateiziel. Er kann
    /// mit [`Self::save_as_new`] als Kopie gespeichert werden, ohne die
    /// Originaldatei zu überschreiben.
    ///
    /// # Errors
    ///
    /// Liefert [`WorkspaceError::Command`], wenn das wiederhergestellte
    /// Dokument die Modellinvarianten verletzt.
    pub fn from_recovered(document: Document, revision: Revision) -> Result<Self, WorkspaceError> {
        let session = DocumentSession::from_recovered(document, revision)?;
        Ok(Self {
            session,
            file: None,
            file_sha256: None,
            journal: None,
            journal_path: None,
        })
    }

    /// Hängt ein neues Journal für die aktuelle Dokumentfassung an.
    ///
    /// Die Journaldatei muss neu sein. Ein vorhandenes Journal wird nicht
    /// stillschweigend überschrieben; der Aufrufer kann es zuvor mit
    /// [`pending_recovery`] prüfen und anschließend ausdrücklich verwerfen.
    ///
    /// # Errors
    ///
    /// Liefert [`WorkspaceError::JournalAlreadyAttached`], wenn bereits ein
    /// Journal angehängt ist, oder Format-/Dateisystemfehler.
    pub fn attach_journal(&mut self, path: &Path) -> Result<(), WorkspaceError> {
        if self.journal.is_some() || self.journal_path.is_some() {
            return Err(WorkspaceError::JournalAlreadyAttached);
        }
        let journal = Journal::begin(path, self.session.document(), self.session.revision())?;
        self.journal = Some(journal);
        self.journal_path = Some(path.to_path_buf());
        Ok(())
    }

    /// Verwirft das angehängte Journal ausdrücklich.
    ///
    /// Die Journaldatei wird entfernt. Neuere, noch nicht gespeicherte
    /// Musikänderungen bleiben im Speicher erhalten; die automatische
    /// Journalisierung ist danach deaktiviert, bis ein neues Journal
    /// angehängt wird.
    ///
    /// # Errors
    ///
    /// Liefert [`WorkspaceError::NoJournal`], wenn kein Journal angehängt ist,
    /// oder einen Dateisystemfehler beim Entfernen.
    pub fn discard_journal(&mut self) -> Result<(), WorkspaceError> {
        let Some(path) = self.journal_path.clone() else {
            return Err(WorkspaceError::NoJournal);
        };
        self.journal = None;
        match fs::remove_file(&path) {
            Ok(()) => {
                self.journal_path = None;
                Ok(())
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                self.journal_path = None;
                Ok(())
            }
            Err(error) => Err(error.into()),
        }
    }

    /// Führt einen Befehl gegen die aktuelle Revision aus und journalisiert
    /// den veröffentlichten Stand.
    ///
    /// # Errors
    ///
    /// Liefert Befehlsfehler, wenn der Befehl nicht angewendet oder validiert
    /// werden kann. Ein Journalfehler wird im Ergebnis gemeldet.
    pub fn execute(
        &mut self,
        command: Box<dyn EditCommand>,
    ) -> Result<CommandOutcome, WorkspaceError> {
        let result = self.session.execute(command)?;
        Ok(self.finish_change(result))
    }

    /// Führt einen Befehl nur bei passender Ausgangsrevision aus.
    ///
    /// # Errors
    ///
    /// Liefert Befehlsfehler einschließlich
    /// [`velin_command::CommandError::RevisionMismatch`].
    pub fn execute_at(
        &mut self,
        expected: Revision,
        command: Box<dyn EditCommand>,
    ) -> Result<CommandOutcome, WorkspaceError> {
        let result = self.session.execute_at(expected, command)?;
        Ok(self.finish_change(result))
    }

    /// Macht den letzten Schritt rückgängig und journalisiert den Stand.
    ///
    /// # Errors
    ///
    /// Liefert Befehlsfehler, wenn die Rücknahme nicht möglich ist oder die
    /// Validierung scheitert. Ein Journalfehler wird im Ergebnis gemeldet.
    pub fn undo(&mut self) -> Result<Option<CommandOutcome>, WorkspaceError> {
        let Some(result) = self.session.undo()? else {
            return Ok(None);
        };
        Ok(Some(self.finish_change(result)))
    }

    /// Wiederholt den letzten rückgängig gemachten Schritt und journalisiert
    /// den Stand.
    ///
    /// # Errors
    ///
    /// Liefert Befehlsfehler, wenn die Wiederholung nicht möglich ist oder die
    /// Validierung scheitert. Ein Journalfehler wird im Ergebnis gemeldet.
    pub fn redo(&mut self) -> Result<Option<CommandOutcome>, WorkspaceError> {
        let Some(result) = self.session.redo()? else {
            return Ok(None);
        };
        Ok(Some(self.finish_change(result)))
    }

    /// Speichert den aktuellen Stand atomar in die geöffnete Datei.
    ///
    /// Vor dem Ersetzen wird die erwartete Prüfsumme der zuletzt geöffneten
    /// oder gespeicherten Fassung geprüft. Nach erfolgreichem Speichern gilt
    /// die Sitzung als unverändert und die neue Dateiprüfsumme wird zur
    /// Grundlage weiterer Speicherungen.
    ///
    /// # Errors
    ///
    /// Liefert Formatfehler, wenn die Zieldatei inzwischen verändert wurde,
    /// die Prüfung der neuen Datei scheitert oder die Datei nicht geschrieben
    /// werden kann.
    pub fn save(&mut self) -> Result<SaveReport, WorkspaceError> {
        let file = self.file.as_ref().ok_or(WorkspaceError::NoFile)?;
        let expected = self.file_sha256.as_deref().ok_or(WorkspaceError::NoFile)?;
        let report = velin_format::save_velin(
            self.session.document(),
            self.session.revision(),
            file,
            Some(expected),
        )?;
        self.session.mark_saved();
        self.file_sha256 = Some(report.sha256.clone());
        Ok(report)
    }

    /// Speichert den aktuellen Stand unter einem neuen, noch nicht
    /// existierenden Dateinamen.
    ///
    /// Die Datei wird exklusiv angelegt; eine vorhandene Datei wird nicht
    /// überschrieben. Nach Erfolg ist das neue Dateiziel das Ziel weiterer
    /// Speicherungen und die Sitzung gilt als gespeichert.
    ///
    /// # Errors
    ///
    /// Liefert [`WorkspaceError::Format`] mit
    /// [`FormatError::TargetExists`], wenn das Ziel bereits existiert, oder
    /// Format-/Dateisystemfehler.
    pub fn save_as_new(&mut self, path: &Path) -> Result<SaveReport, WorkspaceError> {
        let report = create_velin(self.session.document(), self.session.revision(), path)?;
        self.session.mark_saved();
        self.file = Some(path.to_path_buf());
        self.file_sha256 = Some(report.sha256.clone());
        Ok(report)
    }

    /// Speichert den aktuellen Stand als Kopie unter einem neuen Namen.
    ///
    /// Die Kopie wird exklusiv angelegt. Das aktuelle Dateiziel, seine
    /// erwartete Prüfsumme und der Gespeichert-/Ungespeichert-Zustand der
    /// Sitzung bleiben unverändert. Die Kopie enthält bei Bedarf auch
    /// ungespeicherte Änderungen.
    ///
    /// # Errors
    ///
    /// Liefert [`WorkspaceError::Format`] mit
    /// [`FormatError::TargetExists`], wenn das Ziel bereits existiert, oder
    /// Format-/Dateisystemfehler.
    pub fn save_copy(&self, path: &Path) -> Result<SaveReport, WorkspaceError> {
        let report = create_velin(self.session.document(), self.session.revision(), path)?;
        Ok(report)
    }

    /// Berechnet eine Vorschau ohne Mutation.
    ///
    /// # Errors
    ///
    /// Liefert den Fehler des Befehls oder einen Vergiftungszustand.
    pub fn preview(&self, command: &dyn EditCommand) -> Result<CommandPreview, WorkspaceError> {
        Ok(self.session.preview(command)?)
    }

    /// Gibt den aktuellen Dokumentstand nur lesbar zurück.
    #[must_use]
    pub fn document(&self) -> &Document {
        self.session.document()
    }

    /// Gibt die aktuelle Revision zurück.
    #[must_use]
    pub const fn revision(&self) -> Revision {
        self.session.revision()
    }

    /// Gibt zurück, ob der Inhalt von der letzten Sicherung abweicht.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.session.is_dirty()
    }

    /// Gibt zurück, ob ein Schritt rückgängig gemacht werden kann.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        self.session.can_undo()
    }

    /// Gibt zurück, ob ein Schritt wiederholt werden kann.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        self.session.can_redo()
    }

    /// Gibt zurück, ob die Sitzung nach einem internen Fehler gesperrt ist.
    #[must_use]
    pub const fn is_poisoned(&self) -> bool {
        self.session.is_poisoned()
    }

    /// Gibt die aktuelle Auswahl zurück.
    #[must_use]
    pub fn selection(&self) -> &Selection {
        self.session.selection()
    }

    /// Gibt den aktuellen Cursor zurück.
    #[must_use]
    pub fn cursor(&self) -> Option<&Cursor> {
        self.session.cursor()
    }

    /// Setzt die Auswahl ohne musikalisches Ereignis.
    pub fn set_selection(&mut self, selection: Selection) {
        self.session.set_selection(selection);
    }

    /// Setzt den Cursor ohne musikalisches Ereignis.
    pub fn set_cursor(&mut self, cursor: Option<Cursor>) {
        self.session.set_cursor(cursor);
    }

    /// Gibt den Pfad der geöffneten oder zuletzt gespeicherten `.velin`-Datei
    /// zurück.
    #[must_use]
    pub fn file_path(&self) -> Option<&Path> {
        self.file.as_deref()
    }

    /// Gibt die Prüfsumme der zuletzt geöffneten oder gespeicherten Datei
    /// zurück.
    #[must_use]
    pub fn expected_file_sha256(&self) -> Option<&str> {
        self.file_sha256.as_deref()
    }

    /// Gibt den Pfad des Journals zurück, auch wenn es nach einem
    /// Schreibfehler abgehängt wurde.
    #[must_use]
    pub fn journal_path(&self) -> Option<&Path> {
        self.journal_path.as_deref()
    }

    fn finish_change(&mut self, result: CommandResult) -> CommandOutcome {
        let journal = self.record_journal();
        CommandOutcome { result, journal }
    }

    fn record_journal(&mut self) -> JournalOutcome {
        let Some(mut journal) = self.journal.take() else {
            return JournalOutcome::Disabled;
        };
        match journal.append(self.session.document(), self.session.revision()) {
            Ok(sequence) => {
                self.journal = Some(journal);
                JournalOutcome::Written(sequence)
            }
            Err(error) => JournalOutcome::Failed(error),
        }
    }
}

/// Prüft, ob für den angegebenen Journalpfad eine Wiederherstellung vorliegt.
///
/// Ein nicht vorhandenes Journal liefert `Ok(None)`. Eine vorhandene Datei
/// wird mit [`recover_journal`] gelesen; ungültige Kopfzeilen werden als
/// Fehler gemeldet und nicht stillschweigend ignoriert.
///
/// # Errors
///
/// Liefert Dateisystem- oder Journalfehler.
pub fn pending_recovery(path: &Path) -> Result<Option<JournalRecovery>, WorkspaceError> {
    match fs::metadata(path) {
        Ok(_) => Ok(Some(recover_journal(path)?)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Prüft eine Journaldatei und liefert die Daten für die
/// Wiederherstellungsanzeige.
///
/// Die Datei wird nicht verändert. Neben der gültigen Journalkette enthält
/// das Ergebnis den Journal-Dateinamen und, sofern das Dateisystem ihn
/// liefert, den Zeitpunkt der letzten Änderung. Ein nicht vorhandenes Journal
/// liefert `Ok(None)`.
///
/// # Errors
///
/// Liefert Dateisystem- oder Journalfehler.
pub fn inspect_recovery(path: &Path) -> Result<Option<RecoveryInfo>, WorkspaceError> {
    let Some(recovery) = pending_recovery(path)? else {
        return Ok(None);
    };
    let metadata = fs::metadata(path)?;
    let journal_file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(Some(RecoveryInfo {
        journal_path: path.to_path_buf(),
        journal_file_name,
        modified: metadata.modified().ok(),
        recovery,
    }))
}
