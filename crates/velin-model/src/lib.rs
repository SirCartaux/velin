//! # velin-model
//!
//! **Musikalisches Datenmodell und stabile Identitäten**
//!
//! Diese Crate besitzt die dauerhaften Identitäten und die fachlichen
//! Kerntypen aus D01/D02: Dokumente, Sätze, Abschnitte, Instrumente,
//! Notenzeilen, Takte, vier Stimmen, Ereignisse, Notenköpfe, Pausen,
//! Vorschläge, Teilungen, Zeitanker, Zeichen und verknüpfte Sichten. Dazu
//! gehören Stil, Mixer, Ressourcen, globale Zeit-/Formspuren,
//! Schlüssel-/Tonartspuren, Sicht-Layout und die W06-Ausführungswerte.
//!
//! ## Invarianten
//!
//! - Jede Identität ist eine unveränderliche UUIDv4 in Kleinschreibung.
//! - Identitäten werden nie aus Anzeigereihenfolge, Seitenzahl, Taktnummer
//!   oder Speicheradresse abgeleitet.
//! - Zeit ist ein exakter Bruch ganzer Noten; das Modell verwendet keine
//!   Gleitkommazahlen und keine festen MIDI-Ticks.
//! - Das Modell kennt weder Dateiformate noch Qt, Audioquellen oder
//!   Layoutdienste.
//!
//! Die Modellvalidierung prüft die Beziehungen zwischen den Typen. Sie ist
//! nicht die spätere Befehls-, Satz- oder Wiedergabevalidierung.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod anchor;
mod attributes;
pub mod base64;
mod content;
mod error;
mod form;
mod frame;
mod kit;
mod lane;
mod layout;
mod look;
mod mark;
mod meter;
mod tick_grid;
pub use lane::Lane;
pub use tick_grid::TickGrid;
mod mixer;
mod pitch;
mod quick;
mod resource;
mod rhythm;
pub mod serde_u64;
mod strings;
mod structure;
mod style;
mod tuning;
mod validation;
mod view;

pub use anchor::{AnchorSide, TimeAnchor};
pub use attributes::{Clef, ClefChange, KeyAccidental, KeyChange, KeyMode, KeySignature};
pub use content::{
    Event, EventExecution, EventKind, EventSpec, GraceGroup, GraceNote, GracePlacement, NoteHead,
    Rest, RestKind, StringFret,
};
pub use error::ModelError;
pub use form::{FormLink, FormLinkKind, JumpEnd, TimeTrack, TimeTrackKind};
pub use frame::{Frame, FrameAlign, FrameKind, FramePicture};
pub use kit::{Kit, Stroke, StrokeHead, StrokeStem, rebind};
pub use layout::{Paper, ViewBreak, ViewBreakKind, ViewPositionOverride};
pub use look::{BeamLook, EventLook, FanLook, HeadLook, SignLook, SlashLook, StemLook};
pub use mark::{
    LineData, LineEnd, LinePoint, LineTrajectory, Mark, MarkAnchor, MarkAnchorKind, MarkKind,
    MarkParameters, MarkScope, PlaybackMode, Syllable,
};
pub use meter::{Barline, Measure, MeasureNumberRule, MeterGroup, TimeSignature, measure_starts};
pub use mixer::{Insert, Mixer, MixerTarget, MixerTrack, Plugin};
pub use pitch::{
    Accidental, PitchStep, PlayingRange, SoundingPitch, SoundingRange, Transposition, WrittenPitch,
};
pub use resource::{Content, EmbeddingRight, Resource, ResourceKind, ResourceOrigin};
pub use rhythm::{
    Dots, MAX_TUPLET_LEVELS, NoteValue, Tuplet, TupletBracket, TupletNumberFormat, TupletRatio,
    notated_duration,
};
pub use strings::Strings;
pub use structure::{
    Document, Instrument, InstrumentChange, Metadata, MetadataField, SchemaVersion, Score, Section,
    Staff, StaffFamily, StaffMeasure, StaffType, StaffTypeChange, VoiceNumber, Voices,
};
pub use style::{Style, StyleSetting, StyleValue};
pub use tuning::{Temperament, Tuning};
pub use validation::{ValidationCode, ValidationError};
pub use view::{PitchDisplay, Placement, ScoreView, ViewKind, ViewSource, ViewStaff, VoiceMask};

use std::fmt;
use std::str::FromStr;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Eine unveränderliche UUIDv4 als geschlossener 16-Byte-Wert.
///
/// Der Konstruktor akzeptiert ausschließlich syntaktisch gültige UUIDv4 mit
/// RFC-4122-Variante. Der Wert ist `Copy`, `Eq` und `Hash`, damit er in
/// Modellindizes und Nachrichten verwendet werden kann, ohne Identität durch
/// Zeiger oder Anzeigereihenfolge zu ersetzen.
///
/// # Beispiele
///
/// ```
/// use std::str::FromStr;
/// use velin_model::ObjectId;
///
/// let id = ObjectId::from_str("550e8400-e29b-41d4-a716-446655440000")?;
/// assert_eq!(id.to_string(), "550e8400-e29b-41d4-a716-446655440000");
/// # Ok::<(), velin_model::ObjectIdError>(())
/// ```
#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ObjectId([u8; 16]);

/// Fehler beim Prüfen oder Lesen einer [`ObjectId`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObjectIdError {
    /// Die Zeichenkette hat nicht das Format `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`.
    InvalidLength,
    /// Ein Zeichen ist kein zulässiges hexadezimales Zeichen.
    InvalidCharacter,
    /// Das Versionsfeld ist nicht 4.
    InvalidVersion,
    /// Die Variantenbits entsprechen nicht der RFC-4122-Variante.
    InvalidVariant,
    /// Die Betriebssystemquelle lieferte keine Zufallsbytes.
    EntropyUnavailable,
}

impl ObjectId {
    /// Erzeugt eine neue zufällige UUIDv4 aus der Betriebssystemquelle.
    ///
    /// # Errors
    ///
    /// Liefert [`ObjectIdError::EntropyUnavailable`], wenn keine Zufallsbytes
    /// verfügbar sind.
    pub fn new_v4() -> Result<Self, ObjectIdError> {
        let mut bytes = [0_u8; 16];
        getrandom::fill(&mut bytes).map_err(|_| ObjectIdError::EntropyUnavailable)?;
        bytes[6] = (bytes[6] & 0x0f) | 0x40;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        Self::from_v4_bytes(bytes)
    }

    /// Erzeugt eine Identität aus 16 Rohbytes und prüft Version und Variante.
    ///
    /// # Errors
    ///
    /// Liefert [`ObjectIdError::InvalidVersion`] oder
    /// [`ObjectIdError::InvalidVariant`], wenn die Bytes keine UUIDv4 sind.
    pub fn from_v4_bytes(bytes: [u8; 16]) -> Result<Self, ObjectIdError> {
        validate_v4(&bytes)?;
        Ok(Self(bytes))
    }

    /// Gibt die 16 zugrunde liegenden Bytes zurück.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, byte) in self.0.iter().enumerate() {
            if matches!(index, 4 | 6 | 8 | 10) {
                formatter.write_str("-")?;
            }
            write!(formatter, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for ObjectId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ObjectId({self})")
    }
}

impl FromStr for ObjectId {
    type Err = ObjectIdError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let bytes = value.as_bytes();
        if bytes.len() != 36 {
            return Err(ObjectIdError::InvalidLength);
        }
        if !matches!(bytes[8], b'-')
            || !matches!(bytes[13], b'-')
            || !matches!(bytes[18], b'-')
            || !matches!(bytes[23], b'-')
        {
            return Err(ObjectIdError::InvalidLength);
        }

        let mut raw = [0_u8; 16];
        let mut target = 0_usize;
        let mut position = 0_usize;
        while position < bytes.len() {
            if matches!(position, 8 | 13 | 18 | 23) {
                position += 1;
                continue;
            }
            let high = hex_value(bytes[position]).ok_or(ObjectIdError::InvalidCharacter)?;
            let low = hex_value(bytes[position + 1]).ok_or(ObjectIdError::InvalidCharacter)?;
            raw[target] = (high << 4) | low;
            target += 1;
            position += 2;
        }

        validate_v4(&raw)?;
        Ok(Self(raw))
    }
}

impl Serialize for ObjectId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for ObjectId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        value.parse::<Self>().map_err(D::Error::custom)
    }
}

impl fmt::Display for ObjectIdError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidLength => "UUID hat nicht das Format 8-4-4-4-12",
            Self::InvalidCharacter => "UUID enthält ein ungültiges Hexadezimalzeichen",
            Self::InvalidVersion => "UUID ist keine Version 4",
            Self::InvalidVariant => "UUID hat keine RFC-4122-Variante",
            Self::EntropyUnavailable => "Betriebssystem lieferte keine Zufallsbytes",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for ObjectIdError {}

fn validate_v4(bytes: &[u8; 16]) -> Result<(), ObjectIdError> {
    if bytes[6] >> 4 != 4 {
        return Err(ObjectIdError::InvalidVersion);
    }
    if bytes[8] & 0b1100_0000 != 0b1000_0000 {
        return Err(ObjectIdError::InvalidVariant);
    }
    Ok(())
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{ObjectId, ObjectIdError};
    use std::str::FromStr;

    const VALID_V4: &str = "550e8400-e29b-41d4-a716-446655440000";

    #[test]
    fn parses_and_formats_a_uuid_v4() {
        let id = ObjectId::from_str(VALID_V4).expect("gültige UUIDv4");
        assert_eq!(id.to_string(), VALID_V4);
        assert_eq!(id.as_bytes().len(), 16);
        assert_eq!(ObjectId::from_str(&VALID_V4.to_uppercase()), Ok(id));
    }

    #[test]
    fn rejects_invalid_version_and_variant() {
        let version_one = "550e8400-e29b-11d4-a716-446655440000";
        let wrong_variant = "550e8400-e29b-41d4-0716-446655440000";
        assert_eq!(
            ObjectId::from_str(version_one),
            Err(ObjectIdError::InvalidVersion)
        );
        assert_eq!(
            ObjectId::from_str(wrong_variant),
            Err(ObjectIdError::InvalidVariant)
        );
    }

    #[test]
    fn rejects_invalid_shape_and_characters() {
        assert_eq!(
            ObjectId::from_str("550e8400e29b41d4a716446655440000"),
            Err(ObjectIdError::InvalidLength)
        );
        assert_eq!(
            ObjectId::from_str("550e8400-e29b-41d4-a716-44665544000z"),
            Err(ObjectIdError::InvalidCharacter)
        );
        assert_eq!(
            ObjectId::from_str("550e8400-e29b-41d4-a716-44665544000"),
            Err(ObjectIdError::InvalidLength)
        );
    }

    #[test]
    fn byte_constructor_enforces_v4_invariants() {
        let mut bytes = [0_u8; 16];
        bytes[6] = 0x40;
        bytes[8] = 0x80;
        assert!(ObjectId::from_v4_bytes(bytes).is_ok());

        bytes[6] = 0x30;
        assert_eq!(
            ObjectId::from_v4_bytes(bytes),
            Err(ObjectIdError::InvalidVersion)
        );
    }

    #[test]
    fn generates_valid_unique_uuid_v4_values() {
        let mut ids = std::collections::HashSet::new();
        for _ in 0..1_000 {
            let id = ObjectId::new_v4().expect("Betriebssystem liefert Zufallsbytes");
            assert_eq!(id.as_bytes()[6] >> 4, 4);
            assert_eq!(id.as_bytes()[8] & 0b1100_0000, 0b1000_0000);
            assert!(ids.insert(id));
        }
    }
}
