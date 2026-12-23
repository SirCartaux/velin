//! Mixerspuren und Klangkanäle nach D01/W08.

use crate::ObjectId;
use velin_time::Rational64;

/// Ein Ziel im Mischer.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum MixerTarget {
    /// Der Hauptkanal eines Instruments.
    Instrument {
        /// Das Instrument.
        instrument_id: ObjectId,
    },
    /// Ein Kanal für einen Instrumentenwechsel.
    InstrumentChange {
        /// Das Instrument.
        instrument_id: ObjectId,
        /// Der Eintrag in dessen Wechselspur.
        change_id: ObjectId,
    },
    /// Der Kanal für Akkordsymbole.
    ChordSymbols,
    /// Der Metronomkanal.
    Metronome,
    /// Ein Aux-Rückweg.
    Aux {
        /// Nummer des Aux-Rückwegs, 1 oder 2.
        index: u8,
    },
    /// Der Masterkanal.
    Master,
}

/// Ein Mischerstreifen.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MixerTrack {
    id: ObjectId,
    /// Anzeigename des Streifens.
    pub name: String,
    /// Ziel, das dieser Streifen bedient.
    pub target: MixerTarget,
    /// Faderwert in Dezibel.
    pub volume_decibels: Rational64,
    /// Panorama von links (−100) bis rechts (+100).
    pub pan: Rational64,
    /// Stummschaltung.
    pub muted: bool,
    /// Solistenschaltung.
    pub solo: bool,
}

impl MixerTrack {
    /// Erzeugt einen Mischerstreifen mit Standardwerten.
    #[must_use]
    pub fn new(id: ObjectId, name: impl Into<String>, target: MixerTarget) -> Self {
        Self {
            id,
            name: name.into(),
            target,
            volume_decibels: Rational64::ZERO,
            pan: Rational64::ZERO,
            muted: false,
            solo: false,
        }
    }

    /// Gibt die Identität des Streifens zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Der Mixer eines Dokuments.
///
/// Die Signalverarbeitung und Insert-/Send-Ketten folgen in der
/// Wiedergabeetappe. Der Datenmodellkern hält die stabilen Kanäle und
/// Grundwerte fest.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mixer {
    /// Geordnete Mischerstreifen.
    pub tracks: Vec<MixerTrack>,
}
