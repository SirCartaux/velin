//! Fehler beim Lesen und Schreiben nativer Vélin-Pakete.

use std::error::Error;
use std::fmt;

use velin_model::ValidationError;

/// Fehler der Format- und Sicherungsschicht.
#[derive(Debug)]
pub enum FormatError {
    /// Dateisystemfehler.
    Io(std::io::Error),
    /// Ungültige JSON-Daten.
    Json(String),
    /// Fehler beim Lesen oder Schreiben des ZIP-Containers.
    Zip(String),
    /// Paketstruktur, Manifest oder Zuordnung sind ungültig.
    InvalidPackage(String),
    /// Eine im Manifest genannte Datei fehlt.
    MissingEntry(String),
    /// Eine Datei hat eine andere Länge als im Manifest angekündigt.
    LengthMismatch {
        /// Betroffener Paketpfad.
        path: String,
    },
    /// Eine Datei hat eine andere Prüfsumme als im Manifest angekündigt.
    ChecksumMismatch {
        /// Betroffener Paketpfad.
        path: String,
    },
    /// Das Format hat eine nicht unterstützte Hauptversion oder Version.
    UnsupportedVersion(String),
    /// Das Paket verlangt ein nicht unterstütztes Pflichtmerkmal.
    UnsupportedFeature(String),
    /// Der Dokumentstand verletzt eine Modellinvariante.
    Document(ValidationError),
    /// Ein neues Ziel wurde nicht geschrieben, weil der Zielpfad existiert.
    TargetExists(String),
    /// Eine Änderung würde eine veränderte Fremdfassung überschreiben.
    ConcurrentModification(String),
    /// Das Journal ist ungültig oder nicht lesbar.
    Journal(String),
    /// Sonstiger Format- oder Sicherungsfehler.
    Other(String),
}

impl FormatError {
    /// Erzeugt einen Paketfehler mit fester Beschreibung.
    #[must_use]
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::InvalidPackage(message.into())
    }

    pub(crate) fn journal(message: impl Into<String>) -> Self {
        Self::Journal(message.into())
    }
}

impl From<std::io::Error> for FormatError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for FormatError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error.to_string())
    }
}

impl From<zip::result::ZipError> for FormatError {
    fn from(error: zip::result::ZipError) -> Self {
        Self::Zip(error.to_string())
    }
}

impl From<ValidationError> for FormatError {
    fn from(error: ValidationError) -> Self {
        Self::Document(error)
    }
}

impl fmt::Display for FormatError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "Dateisystemfehler: {error}"),
            Self::Json(message) => write!(formatter, "Ungültige JSON-Daten: {message}"),
            Self::Zip(message) => write!(formatter, "ZIP-Fehler: {message}"),
            Self::InvalidPackage(message) => write!(formatter, "Ungültiges Vélin-Paket: {message}"),
            Self::MissingEntry(path) => write!(formatter, "Paketeintrag fehlt: {path}"),
            Self::LengthMismatch { path } => {
                write!(formatter, "Länge des Paketeintrags stimmt nicht: {path}")
            }
            Self::ChecksumMismatch { path } => {
                write!(
                    formatter,
                    "Prüfsumme des Paketeintrags stimmt nicht: {path}"
                )
            }
            Self::UnsupportedVersion(version) => {
                write!(formatter, "Nicht unterstützte Formatversion: {version}")
            }
            Self::UnsupportedFeature(feature) => {
                write!(formatter, "Nicht unterstütztes Pflichtmerkmal: {feature}")
            }
            Self::Document(error) => {
                write!(formatter, "Dokumentvalidierung fehlgeschlagen: {error}")
            }
            Self::TargetExists(path) => {
                write!(formatter, "Zielpfad existiert bereits: {path}")
            }
            Self::ConcurrentModification(path) => write!(
                formatter,
                "Fremde Änderung erkannt; nicht überschrieben: {path}"
            ),
            Self::Journal(message) => write!(formatter, "Journalfehler: {message}"),
            Self::Other(message) => write!(formatter, "{message}"),
        }
    }
}

impl Error for FormatError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Document(error) => Some(error),
            _ => None,
        }
    }
}
