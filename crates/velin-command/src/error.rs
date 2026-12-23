//! Fehler der Befehlsschicht.

use std::error::Error;
use std::fmt;

use velin_document::Revision;
use velin_model::{ObjectId, ValidationError};

/// Fehler beim Prüfen, Anwenden oder Rückgängigmachen eines Befehls.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommandError {
    /// Ein Zielobjekt existiert nicht.
    InvalidTarget(ObjectId),
    /// Eine Identität wird bereits verwendet.
    DuplicateIdentity(ObjectId),
    /// Ein Argument ist fachlich unzulässig.
    InvalidArgument(String),
    /// Die Sitzung erwartet eine andere Revision.
    RevisionMismatch {
        /// Erwartete Revision.
        expected: Revision,
        /// Tatsächliche Revision.
        actual: Revision,
    },
    /// Der Dokumentstand wird von einer früheren inkonsistenten Operation
    /// blockiert.
    SessionPoisoned,
    /// Das Ergebnis verletzt eine Modellinvariante.
    Validation(ValidationError),
    /// Ein interner Vorgang konnte nicht durchgeführt werden.
    Internal(String),
}

impl CommandError {
    /// Erzeugt einen internen Fehler mit fester Beschreibung.
    #[must_use]
    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal(message.into())
    }
}

impl From<ValidationError> for CommandError {
    fn from(error: ValidationError) -> Self {
        Self::Validation(error)
    }
}

impl fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTarget(id) => write!(formatter, "Zielobjekt {id} existiert nicht"),
            Self::DuplicateIdentity(id) => {
                write!(formatter, "Identität {id} wird bereits verwendet")
            }
            Self::InvalidArgument(message) => write!(formatter, "Ungültiges Argument: {message}"),
            Self::RevisionMismatch { expected, actual } => write!(
                formatter,
                "Revision veraltet: erwartet {expected}, tatsächlich {actual}"
            ),
            Self::SessionPoisoned => {
                write!(
                    formatter,
                    "Die Sitzung ist nach einem inkonsistenten Stand gesperrt"
                )
            }
            Self::Validation(error) => {
                write!(formatter, "Musikvalidierung fehlgeschlagen: {error}")
            }
            Self::Internal(message) => write!(formatter, "Interner Befehlsfehler: {message}"),
        }
    }
}

impl Error for CommandError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Validation(error) => Some(error),
            _ => None,
        }
    }
}
