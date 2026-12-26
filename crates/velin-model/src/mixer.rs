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

/// Ein fremdes Instrument mit seinen Einstellungen.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Plugin {
    /// Format und Kennung, etwa `au:aumu:dls :appl`.
    pub id: String,
    /// Name für die Anzeige, falls das Instrument auf einem Gerät fehlt.
    pub name: String,
    /// Einstellungen in Base64. Geteilt, weil sie sehr groß sein können.
    #[serde(with = "shared")]
    pub state: std::sync::Arc<str>,
}
mod shared {
    use serde::{Deserialize, Deserializer, Serializer};
    use std::sync::Arc;
    pub fn serialize<S: Serializer>(text: &Arc<str>, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(text)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Arc<str>, D::Error> {
        String::deserialize(from).map(Into::into)
    }
}

/// Ein Platz in der Effektkette eines Streifens.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Insert {
    id: ObjectId,
    /// Art des eigenen Effekts oder `plugin`. Unbekannte Arten bleiben stumm
    /// erhalten.
    pub kind: String,
    /// Reglerwerte in der Reihenfolge der Art, fehlende stehen auf Vorgabe.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<i32>,
    /// Fremder Effekt mit seinen Einstellungen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<Plugin>,
    /// Überbrückt, der Klang geht unverändert hindurch.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bypassed: bool,
}
impl Insert {
    /// Höchstzahl der Plätze je Streifen.
    pub const MOST: usize = 16;
    /// Ein aktiver Effekt mit den Vorgaben seiner Art.
    #[must_use]
    pub fn new(id: ObjectId, kind: impl Into<String>) -> Self {
        Self {
            id,
            kind: kind.into(),
            values: Vec::new(),
            plugin: None,
            bypassed: false,
        }
    }
    /// Gibt die Identität des Platzes zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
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
    /// Steht vorn: Die anderen Instrumente machen ihm Platz.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub front: bool,
    /// Wie weit vorn in Prozent, ohne Angabe 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front_depth: Option<u16>,
    /// Anteil zum Hall in Dezibel hinter dem Regler, ohne Angabe die Vorgabe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hall_decibels: Option<Rational64>,
    /// Fremdes Instrument statt des eigenen Klangs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<Plugin>,
    /// Effekte vor dem Regler, in der Reihenfolge des Klangwegs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inserts: Vec<Insert>,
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
            front: false,
            front_depth: None,
            hall_decibels: None,
            plugin: None,
            inserts: Vec::new(),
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
    /// Kammerton und Stimmung, ohne Angabe 440 Hz gleichstufig.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tuning: Option<crate::Tuning>,
}
