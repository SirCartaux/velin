//! # velin-session
//!
//! **Lokale Sitzung und Benutzerprofile**
//!
//! Verantwortung: Einstellungen, Arbeitsbereiche, Kürzel, zuletzt geöffnete
//! Dateien, Sitzungswiederanlauf und lokale Ansichts-/Fensterzustände. Der
//! [`DocumentWorkspace`] koordiniert genau eine [`DocumentSession`] mit dem
//! Dateiziel und einem optionalen Journal.
//!
//! Grenzen: keine zweite Musikwahrheit, keine Zugangsdaten und keine
//! Gerätekennungen im Dokument. Der Score wird durch den Arbeitsbereich nur
//! über die Befehlssitzung verändert; jede Änderung wird validiert und
//! atomar veröffentlicht. Die Oberfläche nutzt [`AutoSave`] für die
//! automatische Sicherung im Hintergrund.
//!
//! [`DocumentSession`]: velin_command::DocumentSession

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod autosave;
mod error;
mod workspace;

pub use autosave::{AutoSave, AutoSaveTiming, RecoveryCandidate, find_recoveries};
pub use error::WorkspaceError;
pub use workspace::{
    CommandOutcome, DocumentWorkspace, JournalOutcome, RecoveryInfo, inspect_recovery,
    pending_recovery,
};
