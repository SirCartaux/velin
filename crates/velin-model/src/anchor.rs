//! Musikalische Zeitanker nach D01.

use crate::ObjectId;
use velin_time::Rational64;

/// Bindung an die linke oder rechte Seite einer Taktgrenze.
///
/// An einer Taktgrenze liegen zwei unterscheidbare Anker: das rechte Ende des
/// vorangehenden Takts und der linke Anfang des folgenden Takts. Das Taktende
/// wird bei vorhandenem Folgetakt als dessen Null mit Bindung [`Self::Right`]
/// gespeichert. Der rechte Rand des letzten Takts ist ein
/// [`TimeAnchor::ScoreEnd`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum AnchorSide {
    /// Linke Seite der Grenze.
    Left,
    /// Rechte Seite der Grenze.
    Right,
}

/// Ein Zeitanker im Satz.
///
/// Ein Anker benennt einen Takt und einen rationalen Offset in ganzen Noten.
/// Das Satzende ist ein eigener Anker, damit der letzte rechte Rand nicht als
/// Taktmitte oder Taktanfang missverstanden werden kann.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum TimeAnchor {
    /// Ein Punkt relativ zum Beginn eines Takts.
    Measure {
        /// Der referenzierte Takt.
        measure_id: ObjectId,
        /// Der Offset in ganzen Noten ab Taktbeginn.
        offset: Rational64,
        /// Die Bindung an die linke oder rechte Seite der Grenze.
        side: AnchorSide,
    },
    /// Der rechte Rand des Satzes.
    ScoreEnd {
        /// Der Satz, dessen Ende gemeint ist.
        score_id: ObjectId,
    },
}

impl TimeAnchor {
    /// Erzeugt einen Anker am Taktbeginn (linke Bindung, Offset 0).
    #[must_use]
    pub const fn measure_start(measure_id: ObjectId) -> Self {
        Self::Measure {
            measure_id,
            offset: Rational64::ZERO,
            side: AnchorSide::Left,
        }
    }

    /// Erzeugt einen Anker mit Offset und linker Bindung.
    #[must_use]
    pub const fn measure_offset(measure_id: ObjectId, offset: Rational64) -> Self {
        Self::Measure {
            measure_id,
            offset,
            side: AnchorSide::Left,
        }
    }

    /// Erzeugt einen Anker mit Offset und Bindung.
    #[must_use]
    pub const fn measure(measure_id: ObjectId, offset: Rational64, side: AnchorSide) -> Self {
        Self::Measure {
            measure_id,
            offset,
            side,
        }
    }

    /// Erzeugt den rechten Rand eines Satzes.
    #[must_use]
    pub const fn score_end(score_id: ObjectId) -> Self {
        Self::ScoreEnd { score_id }
    }

    /// Gibt den referenzierten Takt zurück, sofern es kein Satzende ist.
    #[must_use]
    pub const fn measure_id(self) -> Option<ObjectId> {
        match self {
            Self::Measure { measure_id, .. } => Some(measure_id),
            Self::ScoreEnd { .. } => None,
        }
    }

    /// Gibt den Offset zurück, sofern es kein Satzende ist.
    #[must_use]
    pub const fn offset(self) -> Option<Rational64> {
        match self {
            Self::Measure { offset, .. } => Some(offset),
            Self::ScoreEnd { .. } => None,
        }
    }
}
