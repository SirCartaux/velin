//! Fortlaufendes Journal für ungesicherte Änderungen und die Wiederherstellung.

use std::fs::{self, File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};
use velin_document::Revision;
use velin_model::{Document, ObjectId};

use crate::error::FormatError;
use crate::json::{decode, encode, sha256_hex};

const JOURNAL_FORMAT: &str = "velin-journal";
const JOURNAL_VERSION: &str = "1";

#[derive(Serialize, Deserialize)]
struct JournalHeader {
    format: String,
    version: String,
    document_id: ObjectId,
    #[serde(with = "velin_model::serde_u64")]
    base_revision: u64,
    base_sha256: String,
}

#[derive(Serialize)]
struct JournalEntryRef<'a> {
    #[serde(with = "velin_model::serde_u64")]
    sequence: u64,
    #[serde(with = "velin_model::serde_u64")]
    revision: u64,
    base_sha256: String,
    #[serde(with = "velin_model::serde_u64")]
    payload_length: u64,
    payload_sha256: String,
    document: &'a Document,
}

#[derive(Deserialize)]
struct JournalEntry {
    #[serde(with = "velin_model::serde_u64")]
    sequence: u64,
    #[serde(with = "velin_model::serde_u64")]
    revision: u64,
    base_sha256: String,
    #[serde(with = "velin_model::serde_u64")]
    payload_length: u64,
    payload_sha256: String,
    document: Document,
}

/// Ein fortlaufendes Journal für ein geöffnetes Dokument.
///
/// Jeder Eintrag enthält den vollständigen, kanonisch serialisierten
/// Dokumentstand, seine Länge und Prüfsumme sowie die Prüfsumme des
/// vorhergehenden Stands. Die Einträge werden als JSON-Zeilen mit
/// abschließendem LF geschrieben und nach jedem Eintrag synchronisiert.
/// Recovery prüft die Kette bis zum ersten unvollständigen oder ungültigen
/// Block und liefert den letzten vollständig gültigen Stand.
pub struct Journal {
    file: File,
    document_id: ObjectId,
    sequence: u64,
    last_revision: Revision,
    last_sha256: String,
}

impl Journal {
    /// Beginnt ein neues Journal für einen gespeicherten Ausgangsstand.
    ///
    /// Die Datei wird ausschließlich neu angelegt. Ein vorhandenes Journal
    /// wird nicht stillschweigend überschrieben; der Aufrufer muss zuerst
    /// eine Wiederherstellung anbieten oder die Datei ausdrücklich verwerfen.
    ///
    /// # Errors
    ///
    /// Liefert [`FormatError::TargetExists`], wenn das Journal bereits
    /// existiert, oder Format- und Dateisystemfehler.
    pub fn begin(
        path: &Path,
        document: &Document,
        revision: Revision,
    ) -> Result<Self, FormatError> {
        document.validate()?;
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty());
        if let Some(parent) = parent {
            fs::create_dir_all(parent)?;
        }
        if path.exists() {
            return Err(FormatError::TargetExists(path.display().to_string()));
        }
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                return Err(FormatError::TargetExists(path.display().to_string()));
            }
            Err(error) => return Err(error.into()),
        };
        let base_sha256 = document_sha256(document)?;
        let header = JournalHeader {
            format: JOURNAL_FORMAT.to_owned(),
            version: JOURNAL_VERSION.to_owned(),
            document_id: document.id(),
            base_revision: revision.get(),
            base_sha256: base_sha256.clone(),
        };
        let bytes = encode(&header)?;
        let mut journal = Self {
            file,
            document_id: document.id(),
            sequence: 0,
            last_revision: revision,
            last_sha256: base_sha256,
        };
        journal.file.write_all(&bytes)?;
        journal.file.sync_data()?;
        Ok(journal)
    }

    /// Hängt einen vollständigen, validierten Dokumentstand an.
    ///
    /// Die Revision muss größer als die zuletzt journalisierte Revision
    /// sein. Der Eintrag wird vor der Rückkehr auf Datenträger
    /// synchronisiert.
    ///
    /// # Errors
    ///
    /// Liefert Format- und Schreibfehler.
    pub fn append(&mut self, document: &Document, revision: Revision) -> Result<u64, FormatError> {
        document.validate()?;
        if document.id() != self.document_id {
            return Err(FormatError::journal("Dokument-ID passt nicht zum Journal"));
        }
        if revision <= self.last_revision {
            return Err(FormatError::journal(
                "Revision muss größer als die vorherige Journalrevision sein",
            ));
        }
        let payload = encode(document)?;
        let payload_length = u64::try_from(payload.len())
            .map_err(|_| FormatError::journal("Dokumentstand ist zu groß"))?;
        let payload_sha256 = sha256_hex(&payload);
        let sequence = self
            .sequence
            .checked_add(1)
            .ok_or_else(|| FormatError::journal("Journalsequenz läuft über"))?;
        let entry = JournalEntryRef {
            sequence,
            revision: revision.get(),
            base_sha256: self.last_sha256.clone(),
            payload_length,
            payload_sha256: payload_sha256.clone(),
            document,
        };
        let bytes = encode(&entry)?;
        let previous_length = self.file.seek(SeekFrom::End(0))?;
        let write_result = (|| -> std::io::Result<()> {
            self.file.write_all(&bytes)?;
            self.file.sync_data()
        })();
        if let Err(error) = write_result {
            let reset_result = self
                .file
                .set_len(previous_length)
                .and_then(|()| self.file.seek(SeekFrom::End(0)).map(|_| ()));
            return match reset_result {
                Ok(()) => Err(error.into()),
                Err(reset_error) => Err(FormatError::journal(format!(
                    "Journalschreibfehler ({error}); Rücksetzen fehlgeschlagen ({reset_error})"
                ))),
            };
        }
        self.sequence = sequence;
        self.last_revision = revision;
        self.last_sha256 = payload_sha256;
        Ok(sequence)
    }

    /// Synchronisiert die Journaldatei mit dem Datenträger.
    ///
    /// # Errors
    ///
    /// Liefert Dateisystemfehler.
    pub fn sync(&mut self) -> Result<(), FormatError> {
        self.file.sync_data()?;
        Ok(())
    }

    /// Gibt die zuletzt geschriebene Sequenznummer zurück.
    #[must_use]
    pub const fn sequence(&self) -> u64 {
        self.sequence
    }

    /// Gibt die zuletzt journalisierte Revision zurück.
    #[must_use]
    pub const fn last_revision(&self) -> Revision {
        self.last_revision
    }
}

/// Ergebnis einer Journalwiederherstellung.
///
/// Der Aufrufer kann `document`/`revision` anbieten und anhand von
/// `first_invalid_entry` den ersten nicht verwendbaren Block benennen.
#[derive(Clone, Debug)]
pub struct JournalRecovery {
    /// Revision des Ausgangsstands.
    pub base_revision: Revision,
    /// Prüfsumme des Ausgangsstands.
    pub base_sha256: String,
    /// Anzahl der vollständig gültigen Einträge.
    pub valid_entries: u64,
    /// Zuletzt gültig wiederhergestellter Dokumentstand.
    pub document: Option<Document>,
    /// Revision des wiederhergestellten Stands.
    pub revision: Option<Revision>,
    /// Erster unvollständiger oder ungültiger Eintrag, 1-basiert.
    pub first_invalid_entry: Option<u64>,
}

/// Liest ein Journal und stellt den letzten vollständig gültigen Stand her.
///
/// Unvollständige letzte Zeilen und alle Blöcke ab dem ersten Fehler werden
/// nicht angewendet. Der zuletzt davor liegende validierte Stand bleibt
/// erhalten.
///
/// # Errors
///
/// Liefert Fehler beim Lesen der Journaldatei oder bei ungültiger Kopfzeile.
pub fn recover_journal(path: &Path) -> Result<JournalRecovery, FormatError> {
    let bytes = fs::read(path)?;
    let mut remaining = bytes.as_slice();
    let header_line = next_line(&mut remaining)
        .ok_or_else(|| FormatError::journal("Journalkopfzeile ist unvollständig"))?;
    let header: JournalHeader = decode(header_line)
        .map_err(|error| FormatError::journal(format!("Kopfzeile unlesbar: {error}")))?;
    if header.format != JOURNAL_FORMAT {
        return Err(FormatError::journal("unbekanntes Journalformat"));
    }
    if header.version != JOURNAL_VERSION {
        return Err(FormatError::journal("nicht unterstützte Journalversion"));
    }

    let mut previous_sha256 = header.base_sha256.clone();
    let mut previous_revision = Revision::new(header.base_revision);
    let mut valid_entries = 0_u64;
    let mut document = None;
    let mut revision = None;
    let mut first_invalid_entry = None;

    while let Some(line) = next_line(&mut remaining) {
        let expected_sequence = valid_entries + 1;
        if line.is_empty() {
            first_invalid_entry = Some(expected_sequence);
            break;
        }
        let entry: JournalEntry = match decode(line) {
            Ok(entry) => entry,
            Err(_) => {
                first_invalid_entry = Some(expected_sequence);
                break;
            }
        };
        let payload = match encode(&entry.document) {
            Ok(payload) => payload,
            Err(_) => {
                first_invalid_entry = Some(expected_sequence);
                break;
            }
        };
        let payload_length = match u64::try_from(payload.len()) {
            Ok(length) => length,
            Err(_) => {
                first_invalid_entry = Some(expected_sequence);
                break;
            }
        };
        let payload_matches =
            payload_length == entry.payload_length && sha256_hex(&payload) == entry.payload_sha256;
        let valid = entry.sequence == expected_sequence
            && entry.base_sha256 == previous_sha256
            && entry.revision > previous_revision.get()
            && entry.document.id() == header.document_id
            && payload_matches
            && entry.document.validate().is_ok();
        if !valid {
            first_invalid_entry = Some(expected_sequence);
            break;
        }
        valid_entries = entry.sequence;
        previous_sha256 = entry.payload_sha256;
        previous_revision = Revision::new(entry.revision);
        document = Some(entry.document);
        revision = Some(previous_revision);
    }
    if !remaining.is_empty() && first_invalid_entry.is_none() {
        first_invalid_entry = Some(valid_entries + 1);
    }

    Ok(JournalRecovery {
        base_revision: Revision::new(header.base_revision),
        base_sha256: header.base_sha256,
        valid_entries,
        document,
        revision,
        first_invalid_entry,
    })
}

fn next_line<'a>(remaining: &mut &'a [u8]) -> Option<&'a [u8]> {
    let position = remaining.iter().position(|byte| *byte == b'\n')?;
    let line = &remaining[..position];
    *remaining = &remaining[position + 1..];
    Some(line)
}

fn document_sha256(document: &Document) -> Result<String, FormatError> {
    Ok(sha256_hex(&encode(document)?))
}
