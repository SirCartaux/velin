//! Fehler bei der Konstruktion einzelner Modellwerte.

use std::error::Error;
use std::fmt;
use velin_time::TimeError;

/// Fehler beim Anlegen oder Prüfen eines Modellwerts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModelError {
    /// Eine exakte Zeitoperation ist nicht darstellbar.
    Time(TimeError),
    /// Der Exponent eines Notenwerts liegt außerhalb von Maxima bis 1/1024.
    InvalidNoteValue(i8),
    /// Die Punktzahl liegt außerhalb von 0 bis 4.
    InvalidDots(u8),
    /// Ein Teilungsverhältnis verletzt die Grenzen für normal und tatsächlich.
    InvalidTupletRatio {
        /// Die normale Anzahl.
        normal: u8,
        /// Die tatsächliche Anzahl.
        actual: u8,
    },
    /// Eine Teilungskette hat mehr als 16 Ebenen.
    TooManyTupletLevels(usize),
    /// Eine Taktart braucht mindestens eine Gruppe.
    EmptyTimeSignature,
    /// Nur 4/4 und 2/2 haben ein altes Zeichen.
    NoClassicSign,
    /// Ein gedruckter Text ist keine Taktart.
    UnknownMeterFace,
    /// Eine Taktartgruppe verletzt die Grenzen für Zähler und Nenner.
    InvalidMeterGroup {
        /// Der Zähler der Gruppe.
        count: u16,
        /// Der Nenner der Gruppe.
        denominator: u16,
    },
    /// Die Summe einer Taktart ist nicht in `Rational64` darstellbar.
    TimeSignatureOverflow,
    /// Eine Stimme liegt außerhalb von 1 bis 4.
    InvalidVoice(u8),
    /// Eine Notenzeile hat eine unzulässige Linienzahl.
    InvalidStaffLineCount(u8),
    /// Eine Taktlänge ist nicht positiv.
    InvalidMeasureDuration,
    /// Eine Sektionspause ist negativ.
    InvalidSectionPause,
    /// Eine Sichtmaske ist leer oder hat Bits außerhalb der vier Stimmen.
    InvalidVoiceMask(u8),
    /// Ein Akkord oder eine Vorschlagsnote hat keinen Notenkopf.
    EmptyChord,
    /// Die Inhalte eines Ereignisses sind inkonsistent.
    InvalidEventContent,
    /// Der Anker passt nicht zum Zeichentyp.
    InvalidMarkAnchor,
}

impl From<TimeError> for ModelError {
    fn from(value: TimeError) -> Self {
        Self::Time(value)
    }
}

impl fmt::Display for ModelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Time(error) => write!(formatter, "Zeitfehler: {error}"),
            Self::InvalidNoteValue(value) => {
                write!(formatter, "Notenwert mit Exponent {value} ist unzulässig")
            }
            Self::InvalidDots(value) => {
                write!(formatter, "Punktzahl {value} liegt außerhalb von 0 bis 4")
            }
            Self::InvalidTupletRatio { normal, actual } => {
                write!(
                    formatter,
                    "Teilung {actual}:{normal} verletzt die Grenzen (tatsächlich 2–255, normal 1–255)"
                )
            }
            Self::TooManyTupletLevels(levels) => {
                write!(
                    formatter,
                    "Teilungskette mit {levels} Ebenen überschreitet 16"
                )
            }
            Self::EmptyTimeSignature => {
                formatter.write_str("Taktart braucht mindestens eine Gruppe")
            }
            Self::UnknownMeterFace => {
                formatter.write_str("Eine gedruckte Taktart besteht aus Zahlen, + und /")
            }
            Self::NoClassicSign => formatter.write_str("Nur 4/4 und 2/2 haben ein altes Zeichen"),
            Self::InvalidMeterGroup { count, denominator } => {
                write!(
                    formatter,
                    "Taktartgruppe {count}/{denominator} ist unzulässig"
                )
            }
            Self::TimeSignatureOverflow => {
                formatter.write_str("Summe der Taktart ist nicht darstellbar")
            }
            Self::InvalidVoice(value) => {
                write!(formatter, "Stimme {value} liegt außerhalb von 1 bis 4")
            }
            Self::InvalidStaffLineCount(value) => {
                write!(formatter, "Zeilenzahl {value} liegt außerhalb von 1 bis 16")
            }
            Self::InvalidMeasureDuration => formatter.write_str("Taktlänge muss positiv sein"),
            Self::InvalidSectionPause => {
                formatter.write_str("Sektionspause darf nicht negativ sein")
            }
            Self::InvalidVoiceMask(value) => {
                write!(formatter, "Stimmmaske {value:#06b} ist unzulässig")
            }
            Self::EmptyChord => formatter.write_str("Akkord braucht mindestens einen Kopf"),
            Self::InvalidEventContent => {
                formatter.write_str("Ereignisinhalt passt nicht zur referenzierten Akkord-ID")
            }
            Self::InvalidMarkAnchor => {
                formatter.write_str("Zeichenanker passt nicht zum Zeichentyp")
            }
        }
    }
}

impl Error for ModelError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Time(error) => Some(error),
            _ => None,
        }
    }
}
