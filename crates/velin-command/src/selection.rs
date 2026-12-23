//! Auswahl, Cursor und Befehlszustand.

use velin_model::{ObjectId, TimeAnchor, VoiceNumber};
use velin_time::Rational64;

/// Eine Auswahl über Zeilen und einen halboffenen Zeitbereich.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectionRange {
    /// Einbezogene Zeilen in Partiturreihenfolge.
    pub staff_ids: Vec<ObjectId>,
    /// Einschließender Beginn.
    pub start: TimeAnchor,
    /// Ausschließendes Ende.
    pub end: TimeAnchor,
}

/// Auswahl diskreter Objekte, Zeitbereiche und vollständiger Takte.
///
/// Eine Auswahl enthält keine Musik, sondern nur stabile Verweise und
/// Zeitgrenzen. Die Auswahl wird vor und nach einem Befehl im Verlauf
/// gespeichert und beim Rückgängig oder Wiederholen mit restauriert.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Selection {
    /// Diskret markierte Objekte.
    pub object_ids: Vec<ObjectId>,
    /// Optionaler halboffener Zeitbereich.
    pub range: Option<SelectionRange>,
    /// Vollständig markierte Takte.
    pub measure_ids: Vec<ObjectId>,
}

impl Selection {
    /// Leert die Auswahl.
    pub fn clear(&mut self) {
        self.object_ids.clear();
        self.range = None;
        self.measure_ids.clear();
    }

    /// Markiert genau ein Objekt.
    pub fn select_object(&mut self, object_id: ObjectId) {
        self.clear();
        self.object_ids.push(object_id);
    }

    /// Gibt zurück, ob die Auswahl leer ist.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.object_ids.is_empty() && self.range.is_none() && self.measure_ids.is_empty()
    }
}

/// Die aktuelle Eingabeposition im Satz.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cursor {
    /// Zeile, in der die Eingabe steht.
    pub staff_id: ObjectId,
    /// Takt der Eingabe.
    pub measure_id: ObjectId,
    /// Einsatz relativ zum Taktbeginn.
    pub offset: Rational64,
    /// Stimme 1 bis 4.
    pub voice: VoiceNumber,
}

/// Zustand, den ein Befehl während seiner Ausführung lesen und ändern darf.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandContext {
    /// Aktuelle Auswahl.
    pub selection: Selection,
    /// Aktueller Cursor.
    pub cursor: Option<Cursor>,
}
