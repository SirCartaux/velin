//! Automatische Sicherung in einem eigenen Thread.
//!
//! Der Bedienfaden übergibt nur geteilte Schnappschüsse. Der Schreiber fasst
//! schnelle Folgen zusammen, hängt spätestens nach der eingestellten Zeit
//! einen vollständigen Stand an das Journal und verdichtet es regelmäßig.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

use velin_document::DocumentSnapshot;
use velin_format::{
    FormatError, Journal, JournalBase, JournalRecovery, journal_in_use, read_velin, recover_journal,
};
use velin_model::ObjectId;

const EXTENSION: &str = "velin-journal";

/// Zeitgrenzen der automatischen Sicherung.
#[derive(Clone, Copy, Debug)]
pub struct AutoSaveTiming {
    /// Längste Wartezeit von der ersten Änderung bis zum Schreiben.
    pub delay: Duration,
    /// Abstand neuer Versuche nach einem Fehler.
    pub retry: Duration,
    /// Spätester Abstand zweier Verdichtungen, sofern Änderungen anfallen.
    pub compact_after: Duration,
    /// Einträge bis zur nächsten Verdichtung.
    pub compact_entries: u64,
    /// Dateigröße, ab der sofort verdichtet wird.
    pub compact_bytes: u64,
}

impl Default for AutoSaveTiming {
    fn default() -> Self {
        Self {
            delay: Duration::from_millis(500),
            retry: Duration::from_secs(5),
            compact_after: Duration::from_secs(60),
            compact_entries: 200,
            compact_bytes: 32 * 1024 * 1024,
        }
    }
}

enum Message {
    Reset(DocumentSnapshot, Option<PathBuf>),
    Adopt(Box<Journal>),
    Change(DocumentSnapshot),
    Flush(Sender<()>),
    Delay(Duration),
}

/// Schreibt Änderungen im Hintergrund in ein lokales Journal.
///
/// Beim Beenden sichert der Schreiber den letzten offenen Stand und behält
/// die Datei. Nur [`Self::reset`] entfernt sie.
pub struct AutoSave {
    sender: Option<Sender<Message>>,
    worker: Option<JoinHandle<()>>,
    error: Arc<Mutex<Option<String>>>,
}

impl AutoSave {
    /// Startet den Schreiber für einen lokalen Ordner.
    ///
    /// # Errors
    ///
    /// Liefert einen Fehler, wenn kein Thread gestartet werden kann.
    pub fn start(directory: PathBuf, timing: AutoSaveTiming) -> std::io::Result<Self> {
        let (sender, receiver) = channel();
        let error = Arc::new(Mutex::new(None));
        let writer = Writer {
            directory,
            timing,
            base: None,
            journal: None,
            compacted: Instant::now(),
            entries: 0,
            error: Arc::clone(&error),
        };
        let worker = std::thread::Builder::new()
            .name("velin-autosave".into())
            .spawn(move || writer.run(&receiver))?;
        Ok(Self {
            sender: Some(sender),
            worker: Some(worker),
            error,
        })
    }

    fn send(&self, message: Message) {
        if let Some(sender) = &self.sender {
            // Ein beendeter Schreiber hat seinen Fehler bereits gemeldet.
            let _ = sender.send(message);
        }
    }

    /// Erklärt den Stand für gesichert oder ausdrücklich verworfen. Das
    /// bisherige Journal entfällt, der Stand ist die neue Ausgangsbasis.
    pub fn reset(&self, base: DocumentSnapshot, source: Option<PathBuf>) {
        self.send(Message::Reset(base, source));
    }

    /// Führt das Journal eines wiederhergestellten Stands weiter.
    pub fn adopt(&self, journal: Journal) {
        self.send(Message::Adopt(Box::new(journal)));
    }

    /// Merkt eine ungesicherte Änderung zum Schreiben vor.
    pub fn change(&self, snapshot: DocumentSnapshot) {
        self.send(Message::Change(snapshot));
    }

    /// Ändert die längste Wartezeit für alle folgenden Änderungen.
    pub fn delay(&self, delay: Duration) {
        self.send(Message::Delay(delay));
    }

    /// Wartet, bis alle bisherigen Aufträge abgearbeitet sind.
    pub fn flush(&self) {
        let (reply, done) = channel();
        self.send(Message::Flush(reply));
        let _ = done.recv();
    }

    /// Verständliche Ursache, falls die letzte Sicherung scheiterte.
    #[must_use]
    pub fn error(&self) -> Option<String> {
        self.error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Drop for AutoSave {
    fn drop(&mut self) {
        self.sender = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

struct Writer {
    directory: PathBuf,
    timing: AutoSaveTiming,
    base: Option<JournalBase>,
    journal: Option<Journal>,
    compacted: Instant,
    entries: u64,
    error: Arc<Mutex<Option<String>>>,
}

impl Writer {
    fn run(mut self, receiver: &Receiver<Message>) {
        let mut pending: Option<(DocumentSnapshot, Instant)> = None;
        loop {
            let message = match &pending {
                Some((_, due)) => {
                    receiver.recv_timeout(due.saturating_duration_since(Instant::now()))
                }
                None => receiver.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match message {
                Ok(Message::Change(next)) => {
                    let due = pending
                        .take()
                        .map_or_else(|| Instant::now() + self.timing.delay, |(_, due)| due);
                    pending = Some((next, due));
                    continue;
                }
                Ok(Message::Delay(delay)) => {
                    self.timing.delay = delay;
                    // Schon Vorgemerktes wartet nicht länger als neu gewählt.
                    if let Some((_, due)) = &mut pending {
                        *due = (*due).min(Instant::now() + delay);
                    }
                    continue;
                }
                Ok(Message::Reset(base, source)) => {
                    pending = None;
                    let removed = self.journal.take().map_or(Ok(()), Journal::remove);
                    let base = JournalBase::new(base.document(), base.revision(), source);
                    let result = removed.and(base).map(|base| self.base = Some(base));
                    self.report(result);
                    continue;
                }
                Ok(Message::Adopt(journal)) => {
                    pending = None;
                    let removed = self.journal.take().map_or(Ok(()), Journal::remove);
                    self.report(removed);
                    self.entries = journal.sequence();
                    self.journal = Some(*journal);
                    continue;
                }
                _ => {}
            }
            let mut retry = None;
            if let Some((snapshot, _)) = pending.take() {
                let result = self.write(&snapshot);
                if result.is_err() {
                    retry = Some((snapshot, Instant::now() + self.timing.retry));
                }
                self.report(result);
            }
            pending = retry;
            match message {
                Ok(Message::Flush(reply)) => {
                    let _ = reply.send(());
                }
                Err(RecvTimeoutError::Disconnected) => return,
                _ => {}
            }
        }
    }

    fn report(&self, result: Result<(), FormatError>) {
        *self.error.lock().unwrap_or_else(PoisonError::into_inner) =
            result.err().map(|error| match error {
                FormatError::Io(e) if e.kind() == std::io::ErrorKind::StorageFull => {
                    "Der Datenträger ist voll.".to_owned()
                }
                FormatError::Io(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                    "Der Sicherungsordner ist schreibgeschützt.".to_owned()
                }
                FormatError::Io(_) => "Der Sicherungsordner ist nicht erreichbar.".to_owned(),
                other => format!("{other}."),
            });
    }

    fn write(&mut self, snapshot: &DocumentSnapshot) -> Result<(), FormatError> {
        let (document, revision) = (snapshot.document(), snapshot.revision());
        if self.journal.is_none() {
            let base = self
                .base
                .clone()
                .ok_or_else(|| FormatError::invalid("Ausgangsstand fehlt"))?;
            let id = ObjectId::new_v4().map_err(|e| FormatError::Other(e.to_string()))?;
            let path = self.directory.join(format!("{id}.{EXTENSION}"));
            self.journal = Some(Journal::begin_from(&path, base)?);
            self.compacted = Instant::now();
            self.entries = 0;
        }
        let Some(journal) = &mut self.journal else {
            return Ok(());
        };
        let compact = self.entries >= self.timing.compact_entries
            || journal.length() >= self.timing.compact_bytes
            || (self.entries > 0 && self.compacted.elapsed() >= self.timing.compact_after);
        // Ohne Platz für eine zweite Datei genügt der gewöhnliche Eintrag.
        if compact && journal.compact(document, revision).is_ok() {
            self.compacted = Instant::now();
            self.entries = 1;
            return Ok(());
        }
        journal.append(document, revision)?;
        self.entries += 1;
        Ok(())
    }
}

/// Ein zurückgelassenes Journal.
#[derive(Debug)]
pub struct RecoveryCandidate {
    /// Pfad der Journaldatei.
    pub path: PathBuf,
    /// Letzte Änderung der Datei.
    pub modified: Option<SystemTime>,
    /// Inhalt oder die Ursache, weshalb er unlesbar ist.
    pub content: Result<JournalRecovery, String>,
}

fn already_saved(recovery: &JournalRecovery) -> bool {
    let saved = recovery.source.as_deref().map(read_velin);
    matches!(saved, Some(Ok(saved)) if Some(&saved.document) == recovery.document.as_ref())
}

/// Sucht Journale beendeter Sitzungen, das neueste zuerst.
///
/// Journale laufender Instanzen bleiben außen vor. Entfernt werden nur
/// Dateien ohne jede Änderung, Reste abgebrochener Verdichtungen und Stände,
/// die ihre Originaldatei bereits vollständig enthält.
///
/// # Errors
///
/// Liefert Dateisystemfehler beim Lesen des Ordners.
pub fn find_recoveries(directory: &Path) -> std::io::Result<Vec<RecoveryCandidate>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut found = Vec::new();
    for entry in entries {
        let path = entry?.path();
        let extension = path.extension().and_then(|e| e.to_str());
        if !matches!(extension, Some(EXTENSION | "tmp")) || journal_in_use(&path) {
            continue;
        }
        if extension == Some("tmp") {
            let _ = fs::remove_file(&path);
            continue;
        }
        let content = recover_journal(&path).map_err(|error| error.to_string());
        if let Ok(recovery) = &content
            && recovery.first_invalid_entry.is_none()
            && (recovery.document.is_none() || already_saved(recovery))
        {
            let _ = fs::remove_file(&path);
            continue;
        }
        found.push(RecoveryCandidate {
            modified: fs::metadata(&path).and_then(|m| m.modified()).ok(),
            path,
            content,
        });
    }
    found.sort_by_key(|candidate| std::cmp::Reverse(candidate.modified));
    Ok(found)
}
