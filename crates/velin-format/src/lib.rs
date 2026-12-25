//! # velin-format
//!
//! **Dateiformate, Speicherung und Austausch**
//!
//! Verantwortung: natives `.velin`-Format, Journal, atomares Speichern,
//! Migrationen, MusicXML/MXL, MSCZ/MSCX, MEI, MIDI-Dateien und
//! Ausgabeformate nach X.
//!
//! Grenzen: keine Mutation eines offenen Werks während einer Konvertierung.
//! Externe Parser laufen isoliert; unbekannte Hauptversionen oder
//! Pflichtmerkmale werden nicht stillschweigend umgedeutet.
//!
//! Die erste Ausbaustufe schreibt und liest das native Paket als Ordner oder
//! ZIP64-Container. Das Manifest nennt Formatversion, Dokument-ID,
//! Revision, Satzreihenfolge sowie Länge und SHA-256 jeder Nutzdatei.
//! Musikdaten liegen in Blöcken zu höchstens 32 Takten.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod error;
pub mod foreign;
mod journal;
mod json;
pub mod muse;
mod package;
pub mod xml;

pub use error::FormatError;
pub use journal::{Journal, JournalBase, JournalRecovery, journal_in_use, recover_journal};
pub use package::{
    BACKUPS, FORMAT_NAME, FORMAT_VERSION, LoadedDocument, MEASURES_PER_BLOCK, SaveReport,
    backup_path, create_velin, file_sha256, read_folder, read_velin, save_velin, write_folder,
    write_velin,
};

/// Prüfsumme beliebiger Bytes in der Schreibweise des Formats.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    json::sha256_hex(bytes)
}
/// Schreibt eine Datei vollständig neben das Ziel und ersetzt es dann.
///
/// # Errors
///
/// Liefert den Fehler des Dateisystems. Eine vorhandene Datei bleibt dann
/// unverändert.
pub fn replace_file(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let id = velin_model::ObjectId::new_v4().map_err(std::io::Error::other)?;
    let part = path.with_extension(format!("{id}.part"));
    let written = std::fs::write(&part, bytes).and_then(|()| std::fs::rename(&part, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    written
}
