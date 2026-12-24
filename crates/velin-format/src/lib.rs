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
mod journal;
mod json;
mod package;

pub use error::FormatError;
pub use journal::{Journal, JournalBase, JournalRecovery, journal_in_use, recover_journal};
pub use package::{
    FORMAT_NAME, FORMAT_VERSION, LoadedDocument, MEASURES_PER_BLOCK, SaveReport, create_velin,
    file_sha256, read_folder, read_velin, save_velin, write_folder, write_velin,
};
