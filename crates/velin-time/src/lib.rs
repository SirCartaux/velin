//! # velin-time
//!
//! **Exakte rationale Zeit für Vélin**
//!
//! Diese Crate ist die einzige Quelle für die Zeitdarstellung der Partitur.
//! Gemäß D02 ist eine Zeit ein vollständig gekürzter Bruch ganzer Noten mit
//! positivem Nenner. Die öffentliche Invariante ist:
//!
//! - der Nenner ist immer positiv,
//! - Null wird ausschließlich als `0/1` gespeichert,
//! - Zähler und Nenner sind nach der Kürzung `i64`,
//! - Zwischenschritte werden in `i128` gerechnet,
//! - ein Überlauf nach der Kürzung bricht die Operation mit einem Fehler ab.
//!
//! Es gibt bewusst keine Gleitkommaarithmetik. Die Crate kennt weder Takte
//! noch MIDI-Ticks, keine UI und keine Dateiformate.
//!
//! ## Modulgrenze
//!
//! `velin-time` ist ein Blatt des Abhängigkeitsgraphen. Fachliche Typen wie
//! Takt, Anker, Taktart oder Tuplets gehören in `velin-model` und
//! `velin-notation`; sie dürfen diese Crate verwenden, aber nicht umgekehrt.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::cmp::Ordering;
use std::error::Error;
use std::fmt;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Eine exakte, gekürzte rationale Zahl mit positivem Nenner.
///
/// Die Werte werden in ganzen Noten geführt. So ist eine Viertel `1/4`, eine
/// punktierte Achtel `3/16` und eine ganze Note `1/1`.
///
/// # Beispiele
///
/// ```
/// use velin_time::Rational64;
///
/// let quarter = Rational64::new(1, 4)?;
/// let eighth = Rational64::new(1, 8)?;
/// assert_eq!(quarter.checked_add(eighth)?, Rational64::new(3, 8)?);
/// # Ok::<(), velin_time::TimeError>(())
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Rational64 {
    numerator: i64,
    denominator: i64,
}

/// Fehler einer exakten Zeitoperation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimeError {
    /// Ein Nenner von null ist nicht zulässig.
    ZeroDenominator,
    /// Eine Division durch eine rationale Null ist nicht zulässig.
    DivisionByZero,
    /// Das gekürzte Ergebnis passt nicht in `i64`.
    Overflow,
}

impl Rational64 {
    /// Die rationale Null, kanonisch als `0/1`.
    pub const ZERO: Self = Self {
        numerator: 0,
        denominator: 1,
    };

    /// Die rationale Eins, kanonisch als `1/1`.
    pub const ONE: Self = Self {
        numerator: 1,
        denominator: 1,
    };

    /// Erzeugt einen gekürzten Bruch mit positivem Nenner.
    ///
    /// Ein negativer Nenner wird normiert. Nach der Kürzung müssen Zähler und
    /// Nenner in den Wertebereich von `i64` passen.
    ///
    /// # Errors
    ///
    /// Liefert [`TimeError::ZeroDenominator`] bei `denominator == 0` und
    /// [`TimeError::Overflow`], wenn das gekürzte Ergebnis nicht in `i64`
    /// darstellbar ist.
    pub fn new(numerator: i64, denominator: i64) -> Result<Self, TimeError> {
        Self::from_i128(i128::from(numerator), i128::from(denominator))
    }

    /// Gibt den Zähler zurück.
    #[must_use]
    pub const fn numerator(self) -> i64 {
        self.numerator
    }

    /// Gibt den positiven Nenner zurück.
    #[must_use]
    pub const fn denominator(self) -> i64 {
        self.denominator
    }

    /// Liefert `true`, wenn der Wert die rationale Null ist.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.numerator == 0
    }

    /// Liefert `true`, wenn der Wert negativ ist.
    #[must_use]
    pub const fn is_negative(self) -> bool {
        self.numerator < 0
    }

    /// Liefert `true`, wenn der Wert positiv ist.
    #[must_use]
    pub const fn is_positive(self) -> bool {
        self.numerator > 0
    }

    /// Addiert zwei Zeiten exakt.
    ///
    /// # Errors
    ///
    /// Liefert [`TimeError::Overflow`], wenn das gekürzte Ergebnis nicht in
    /// `i64` darstellbar ist.
    pub fn checked_add(self, rhs: Self) -> Result<Self, TimeError> {
        let numerator = i128::from(self.numerator) * i128::from(rhs.denominator)
            + i128::from(rhs.numerator) * i128::from(self.denominator);
        let denominator = i128::from(self.denominator) * i128::from(rhs.denominator);
        Self::from_i128(numerator, denominator)
    }

    /// Subtrahiert zwei Zeiten exakt.
    ///
    /// # Errors
    ///
    /// Liefert [`TimeError::Overflow`], wenn das gekürzte Ergebnis nicht in
    /// `i64` darstellbar ist.
    pub fn checked_sub(self, rhs: Self) -> Result<Self, TimeError> {
        let numerator = i128::from(self.numerator) * i128::from(rhs.denominator)
            - i128::from(rhs.numerator) * i128::from(self.denominator);
        let denominator = i128::from(self.denominator) * i128::from(rhs.denominator);
        Self::from_i128(numerator, denominator)
    }

    /// Multipliziert zwei Zeiten exakt.
    ///
    /// # Errors
    ///
    /// Liefert [`TimeError::Overflow`], wenn das gekürzte Ergebnis nicht in
    /// `i64` darstellbar ist.
    pub fn checked_mul(self, rhs: Self) -> Result<Self, TimeError> {
        let numerator = i128::from(self.numerator) * i128::from(rhs.numerator);
        let denominator = i128::from(self.denominator) * i128::from(rhs.denominator);
        Self::from_i128(numerator, denominator)
    }

    /// Dividiert zwei Zeiten exakt.
    ///
    /// # Errors
    ///
    /// Liefert [`TimeError::DivisionByZero`], wenn `rhs` null ist, und
    /// [`TimeError::Overflow`], wenn das gekürzte Ergebnis nicht in `i64`
    /// darstellbar ist.
    pub fn checked_div(self, rhs: Self) -> Result<Self, TimeError> {
        if rhs.is_zero() {
            return Err(TimeError::DivisionByZero);
        }
        let numerator = i128::from(self.numerator) * i128::from(rhs.denominator);
        let denominator = i128::from(self.denominator) * i128::from(rhs.numerator);
        Self::from_i128(numerator, denominator)
    }

    /// Negiert die Zeit, sofern das Ergebnis in `i64` passt.
    ///
    /// # Errors
    ///
    /// Liefert [`TimeError::Overflow`], wenn der negierte Zähler nicht in
    /// `i64` darstellbar ist.
    pub fn checked_neg(self) -> Result<Self, TimeError> {
        Self::from_i128(-i128::from(self.numerator), i128::from(self.denominator))
    }

    /// Normiert und kürzt einen Bruch aus erweiterter Ganzzahlarithmetik.
    fn from_i128(numerator: i128, denominator: i128) -> Result<Self, TimeError> {
        if denominator == 0 {
            return Err(TimeError::ZeroDenominator);
        }

        let (numerator, denominator) = if denominator < 0 {
            (
                numerator.checked_neg().ok_or(TimeError::Overflow)?,
                denominator.checked_neg().ok_or(TimeError::Overflow)?,
            )
        } else {
            (numerator, denominator)
        };

        if numerator == 0 {
            return Ok(Self::ZERO);
        }

        let divisor = gcd(numerator.unsigned_abs(), denominator.unsigned_abs());
        let reduced_numerator =
            numerator / i128::try_from(divisor).map_err(|_| TimeError::Overflow)?;
        let reduced_denominator =
            denominator / i128::try_from(divisor).map_err(|_| TimeError::Overflow)?;

        let numerator = i64::try_from(reduced_numerator).map_err(|_| TimeError::Overflow)?;
        let denominator = i64::try_from(reduced_denominator).map_err(|_| TimeError::Overflow)?;

        Ok(Self {
            numerator,
            denominator,
        })
    }
}

impl Ord for Rational64 {
    fn cmp(&self, other: &Self) -> Ordering {
        let left = i128::from(self.numerator) * i128::from(other.denominator);
        let right = i128::from(other.numerator) * i128::from(self.denominator);
        left.cmp(&right)
    }
}

impl PartialOrd for Rational64 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Rational64 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}/{}", self.numerator, self.denominator)
    }
}

impl fmt::Display for TimeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDenominator => formatter.write_str("Nenner darf nicht null sein"),
            Self::DivisionByZero => formatter.write_str("Division durch rationale Null"),
            Self::Overflow => formatter.write_str("gekürzte rationale Zeit läuft über"),
        }
    }
}

impl Error for TimeError {}

#[derive(Serialize, Deserialize)]
struct RationalJson {
    numerator: String,
    denominator: String,
}

impl Serialize for Rational64 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        RationalJson {
            numerator: self.numerator.to_string(),
            denominator: self.denominator.to_string(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Rational64 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = RationalJson::deserialize(deserializer)?;
        let numerator = value.numerator.parse::<i64>().map_err(D::Error::custom)?;
        let denominator = value.denominator.parse::<i64>().map_err(D::Error::custom)?;
        Self::new(numerator, denominator).map_err(D::Error::custom)
    }
}

/// Größter gemeinsamer Teiler zweier nichtnegativer Werte.
fn gcd(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left
}

#[cfg(test)]
mod tests {
    use super::{Rational64, TimeError, gcd};
    use std::cmp::Ordering;

    #[test]
    fn rational_serde_uses_exact_string_components() {
        let value = fraction(-7, 12);
        let json = serde_json::to_string(&value).expect("Serialisierung");
        assert_eq!(json, r#"{"numerator":"-7","denominator":"12"}"#);
        let restored: Rational64 = serde_json::from_str(&json).expect("Deserialisierung");
        assert_eq!(restored, value);
        assert!(
            serde_json::from_str::<Rational64>(r#"{"numerator":"1","denominator":"0"}"#).is_err()
        );
    }

    fn fraction(numerator: i64, denominator: i64) -> Rational64 {
        Rational64::new(numerator, denominator).expect("gültiger Bruch")
    }

    #[test]
    fn zero_has_one_canonical_representation() {
        assert_eq!(fraction(0, 7), Rational64::ZERO);
        assert_eq!(fraction(0, -7), Rational64::ZERO);
        assert_eq!(Rational64::ZERO.to_string(), "0/1");
    }

    #[test]
    fn normalization_and_sign_are_canonical() {
        assert_eq!(fraction(2, 4), fraction(1, 2));
        assert_eq!(fraction(-2, -4), fraction(1, 2));
        assert_eq!(fraction(2, -4), fraction(-1, 2));
        assert_eq!(fraction(-2, 4).denominator(), 2);
        assert_eq!(fraction(i64::MAX, i64::MAX), Rational64::ONE);
        assert_eq!(fraction(i64::MIN, i64::MIN), Rational64::ONE);
    }

    #[test]
    fn rejects_zero_denominator() {
        assert_eq!(Rational64::new(1, 0), Err(TimeError::ZeroDenominator));
        assert_eq!(
            fraction(1, 2).checked_div(Rational64::ZERO),
            Err(TimeError::DivisionByZero)
        );
    }

    #[test]
    fn arithmetic_is_exact() {
        assert_eq!(
            fraction(1, 2).checked_add(fraction(1, 3)),
            Ok(fraction(5, 6))
        );
        assert_eq!(
            fraction(1, 2).checked_sub(fraction(1, 3)),
            Ok(fraction(1, 6))
        );
        assert_eq!(
            fraction(1, 2).checked_mul(fraction(2, 3)),
            Ok(fraction(1, 3))
        );
        assert_eq!(
            fraction(1, 2).checked_div(fraction(1, 3)),
            Ok(fraction(3, 2))
        );
        assert_eq!(fraction(1, 2).checked_neg(), Ok(fraction(-1, 2)));
    }

    #[test]
    fn detects_overflow_after_reduction() {
        let largest = Rational64::new(i64::MAX, 1).expect("gültig");
        assert_eq!(
            largest.checked_add(fraction(1, 2)),
            Err(TimeError::Overflow)
        );
        assert_eq!(
            fraction(i64::MIN, 1).checked_neg(),
            Err(TimeError::Overflow)
        );
    }

    #[test]
    fn ordering_is_numeric_not_lexicographic() {
        assert!(fraction(1, 3) < fraction(1, 2));
        assert!(fraction(-1, 2) < fraction(1, 3));
        assert_eq!(fraction(1, 2).cmp(&fraction(2, 4)), Ordering::Equal);
    }

    struct XorShift64(u64);

    impl XorShift64 {
        fn next(&mut self) -> u64 {
            let mut value = self.0;
            value ^= value << 13;
            value ^= value >> 7;
            value ^= value << 17;
            self.0 = value;
            value
        }

        fn signed(&mut self) -> i64 {
            let magnitude = i64::try_from(self.next() % 1_000_001).expect("kleine Zahl");
            if self.next() & 1 == 0 {
                magnitude
            } else {
                -magnitude
            }
        }
    }

    #[test]
    fn deterministic_property_sample_preserves_invariants() {
        let mut rng = XorShift64(0x5645_4c49_4e2d_5043);
        for _ in 0..10_000 {
            let left_denominator = rng.signed();
            let right_denominator = rng.signed();
            if left_denominator == 0 || right_denominator == 0 {
                continue;
            }

            let left = fraction(rng.signed(), left_denominator);
            let right = fraction(rng.signed(), right_denominator);

            assert!(left.denominator() > 0);
            assert!(right.denominator() > 0);
            assert_eq!(
                gcd(
                    u128::from(left.numerator().unsigned_abs()),
                    u128::from(left.denominator().unsigned_abs())
                ),
                1
            );

            if let Ok(sum) = left.checked_add(right) {
                assert_eq!(sum.checked_sub(right), Ok(left));
                assert_eq!(
                    sum,
                    right.checked_add(left).expect("kommutativ und darstellbar")
                );
            }
            if let Ok(product) = left.checked_mul(right) {
                assert_eq!(
                    product,
                    right.checked_mul(left).expect("kommutativ und darstellbar")
                );
                if !right.is_zero() {
                    assert_eq!(product.checked_div(right), Ok(left));
                }
            }
        }
    }
}
