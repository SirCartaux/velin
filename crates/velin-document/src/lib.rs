//! # velin-document
//!
//! **Dokumentverwaltung**
//!
//! Verantwortung: einziger Schreiber je Dokument, Revisionsfolge,
//! unveränderliche Snapshots, Sitzungs- und Dokumentenzustand ohne
//! Musikduplikation.
//!
//! Grenzen: keine Zeichnung, keine Audiogeräte, keine Dateidialoge und kein
//! Layout. Befehle werden von `velin-command` gegen Revisionen formuliert.
//!
//! Die Crate stellt die Revisions- und Snapshottypen bereit. Der
//! schreibende Zugriff liegt in der Befehlssitzung, die nur einen
//! gleichzeitigen Schreiber zulässt.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;

use velin_model::Document;

/// Eine monoton steigende Dokumentrevision.
///
/// Jede erfolgreiche Veröffentlichung, einschließlich Rückgängig und
/// Wiederholen, erzeugt eine neue Revision. Fehlgeschlagene Operationen
/// verbrauchen keine Revision.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Revision(u64);

impl Revision {
    /// Die Ausgangsrevision eines neu geöffneten Dokuments.
    pub const INITIAL: Self = Self(0);

    /// Erzeugt eine Revision aus einer Zahl.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Gibt die Revisionsnummer zurück.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Gibt die nächste Revision zurück, sofern der Wertebereich reicht.
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }
}

impl fmt::Display for Revision {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

/// Ein unveränderlicher Dokumentstand mit Revisionsnummer.
///
/// Ein Snapshot teilt den Dokumentinhalt über `Arc`. Solange ein Leser den
/// Snapshot hält, erzeugt der einzelne Schreiber bei der nächsten Änderung
/// automatisch eine getrennte Kopie des geänderten Stands. Die
/// Revisionsnummer bleibt unabhängig von der Adresse und ist der
/// Vergleichsschlüssel für verzögerte Ergebnisse.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentSnapshot {
    revision: Revision,
    document: Arc<Document>,
}

impl DocumentSnapshot {
    /// Erzeugt einen Snapshot für einen geprüften Dokumentstand.
    #[must_use]
    pub fn new(revision: Revision, document: Arc<Document>) -> Self {
        Self { revision, document }
    }

    /// Erzeugt einen Snapshot aus einem Dokumentwert.
    #[must_use]
    pub fn from_document(revision: Revision, document: Document) -> Self {
        Self::new(revision, Arc::new(document))
    }

    /// Gibt die Revisionsnummer zurück.
    #[must_use]
    pub const fn revision(&self) -> Revision {
        self.revision
    }

    /// Gibt den gelesenen Dokumentstand zurück.
    #[must_use]
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// Gibt eine geteilte Referenz auf den Dokumentstand zurück.
    #[must_use]
    pub fn shared_document(&self) -> Arc<Document> {
        Arc::clone(&self.document)
    }
}

#[cfg(test)]
mod tests {
    use super::Revision;

    #[test]
    fn revisions_increment_without_wrapping() {
        assert_eq!(Revision::INITIAL.get(), 0);
        assert_eq!(Revision::INITIAL.next().map(Revision::get), Some(1));
        assert_eq!(Revision::new(u64::MAX).next(), None);
    }
}
