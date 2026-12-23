//! Notenschlüssel-, Tonart- und Instrumentenzustände nach D01/N02/N03.

use crate::ObjectId;
use crate::anchor::TimeAnchor;
use crate::pitch::{Accidental, PitchStep};
use velin_time::Rational64;

/// Ein Notenschlüssel.
///
/// Die Linienzählung beginnt unten mit Zeile 1. Die Oktavverschiebung ist
/// der Wert des Schlüsseloktavzeichens und zählt in der Gesamttransposition
/// genau einmal.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Clef {
    /// G-Schlüssel auf Zeile 1 oder 2.
    G {
        /// Linie von unten, 1 oder 2.
        line: u8,
        /// Oktavverschiebung von −2 bis +2.
        octave_shift: i8,
    },
    /// F-Schlüssel auf Zeile 3, 4 oder 5.
    F {
        /// Linie von unten.
        line: u8,
        /// Oktavverschiebung von −2 bis +2.
        octave_shift: i8,
    },
    /// C-Schlüssel auf einer der fünf Linien.
    C {
        /// Linie von unten.
        line: u8,
        /// Oktavverschiebung von −2 bis +2.
        octave_shift: i8,
    },
    /// Französischer Tenorschlüssel.
    FrenchTenor,
    /// Neutraler Schlagzeugschlüssel.
    Percussion,
    /// Standard-Tabulaturschlüssel.
    TabStandard,
    /// Serifen-Tabulaturschlüssel.
    TabSerif,
}

/// Kirchentonart beziehungsweise Dur-/Mollgeschlecht.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum KeyMode {
    /// Dur.
    Major,
    /// Natürliches Moll.
    NaturalMinor,
    /// Harmonisches Moll.
    HarmonicMinor,
    /// Melodisches Moll.
    MelodicMinor,
    /// Ionisch.
    Ionian,
    /// Dorisch.
    Dorian,
    /// Phrygisch.
    Phrygian,
    /// Lydisch.
    Lydian,
    /// Mixolydisch.
    Mixolydian,
    /// Äolisch.
    Aeolian,
    /// Lokrisch.
    Locrian,
}

/// Eine einzelne Alteration einer eigenen Vorzeichnung.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KeyAccidental {
    /// Stammstufe.
    pub step: PitchStep,
    /// Alteration in Halbtönen.
    pub alteration: Rational64,
    /// Optionales dargestelltes Zeichen.
    pub symbol: Option<Accidental>,
    /// Reihenfolge in der Vorzeichnung.
    pub order: u8,
    /// Optionale Oktavlage des Zeichens.
    pub octave: Option<i8>,
}

/// Eine Tonart beziehungsweise Vorzeichnung.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum KeySignature {
    /// Tonale Vorzeichnung aus Grundton und Modus.
    Key {
        /// Grundton.
        tonic: PitchStep,
        /// Alteration des Grundtons.
        tonic_alteration: Rational64,
        /// Modus.
        mode: KeyMode,
    },
    /// Frei ohne Vorzeichnung.
    Free,
    /// Atonal.
    Atonal,
    /// Eigene Vorzeichnung mit geordneten Alterationen.
    Custom {
        /// Alterationen der eigenen Vorzeichnung.
        alterations: Vec<KeyAccidental>,
    },
}

/// Eine Änderung des Notenschlüssels an einer Zeitposition.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ClefChange {
    id: ObjectId,
    /// Position der Änderung.
    pub anchor: TimeAnchor,
    /// Neuer Schlüssel.
    pub clef: Clef,
}

impl ClefChange {
    /// Erzeugt einen Schlüsselwechsel.
    #[must_use]
    pub const fn new(id: ObjectId, anchor: TimeAnchor, clef: Clef) -> Self {
        Self { id, anchor, clef }
    }

    /// Gibt die Identität des Wechsels zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Eine Änderung der Tonart an einer Zeitposition.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KeyChange {
    id: ObjectId,
    /// Position der Änderung.
    pub anchor: TimeAnchor,
    /// Neue Vorzeichnung.
    pub signature: KeySignature,
}

impl KeyChange {
    /// Erzeugt einen Tonartwechsel.
    #[must_use]
    pub fn new(id: ObjectId, anchor: TimeAnchor, signature: KeySignature) -> Self {
        Self {
            id,
            anchor,
            signature,
        }
    }

    /// Gibt die Identität des Wechsels zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}
