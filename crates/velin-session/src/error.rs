//! Fehler der Sitzungssteuerung.

use std::error::Error;
use std::fmt;

use velin_command::CommandError;
use velin_format::FormatError;

/// Fehler beim Öffnen, Bearbeiten, Sichern oder Wiederherstellen einer Sitzung.
#[derive(Debug)]
pub enum WorkspaceError {
    /// Fehler der Befehlssitzung.
    Command(CommandError),
    /// Fehler der Format-, Sicherungs- oder Journalschicht.
    Format(FormatError),
    /// Die Sitzung hat kein Dateiziel.
    NoFile,
    /// Es ist kein Journal angehängt.
    NoJournal,
    /// Es ist bereits ein Journal angehängt.
    JournalAlreadyAttached,
}

impl From<CommandError> for WorkspaceError {
    fn from(error: CommandError) -> Self {
        Self::Command(error)
    }
}

impl From<FormatError> for WorkspaceError {
    fn from(error: FormatError) -> Self {
        Self::Format(error)
    }
}

impl From<std::io::Error> for WorkspaceError {
    fn from(error: std::io::Error) -> Self {
        Self::Format(FormatError::Io(error))
    }
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Command(error) => write!(formatter, "Befehlsfehler: {error}"),
            Self::Format(error) => write!(formatter, "Formatfehler: {error}"),
            Self::NoFile => formatter.write_str("Die Sitzung hat kein Dateiziel"),
            Self::NoJournal => formatter.write_str("Es ist kein Journal angehängt"),
            Self::JournalAlreadyAttached => {
                formatter.write_str("Es ist bereits ein Journal angehängt")
            }
        }
    }
}

impl Error for WorkspaceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Command(error) => Some(error),
            Self::Format(error) => Some(error),
            _ => None,
        }
    }
}
