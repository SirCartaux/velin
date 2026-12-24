//! Notenwerte, Punktierungen und Teilungen nach D02.

use crate::ObjectId;
use crate::anchor::TimeAnchor;
use crate::error::ModelError;
use crate::structure::VoiceNumber;
use velin_time::Rational64;

/// Höchstzahl verschachtelter Teilungsebenen nach D02.
pub const MAX_TUPLET_LEVELS: usize = 16;

/// Der Grundwert eines Noten- oder Pausenereignisses.
///
/// Der Exponent ist die Zweierpotenz in ganzen Noten: `0` ist eine Ganze,
/// `-2` eine Viertel und `3` eine Maxima mit acht Ganzen. Zulässig sind
/// Exponenten von `-10` (1/1024) bis `3` (Maxima).
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "i8")]
pub struct NoteValue(i8);

impl TryFrom<i8> for NoteValue {
    type Error = ModelError;
    fn try_from(value: i8) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl NoteValue {
    /// Maxima mit acht Ganzen.
    pub const MAXIMA: Self = Self(3);
    /// Longa mit vier Ganzen.
    pub const LONGA: Self = Self(2);
    /// Brevis mit zwei Ganzen.
    pub const BREVIS: Self = Self(1);
    /// Ganze Note.
    pub const WHOLE: Self = Self(0);
    /// Halbe Note.
    pub const HALF: Self = Self(-1);
    /// Viertelnote.
    pub const QUARTER: Self = Self(-2);
    /// Achtelnote.
    pub const EIGHTH: Self = Self(-3);
    /// Sechzehntelnote.
    pub const SIXTEENTH: Self = Self(-4);
    /// Zweiunddreißigstelnote.
    pub const THIRTY_SECOND: Self = Self(-5);
    /// Vierundsechzigstelnote.
    pub const SIXTY_FOURTH: Self = Self(-6);
    /// Einhundertachtundzwanzigstelnote.
    pub const ONE_HUNDRED_TWENTY_EIGHTH: Self = Self(-7);
    /// Zweihundertsechsundfünfzigstelnote.
    pub const TWO_HUNDRED_FIFTY_SIXTH: Self = Self(-8);
    /// Fünfhundertzwölftelnote.
    pub const FIVE_HUNDRED_TWELFTH: Self = Self(-9);
    /// Eintausendvierundzwanzigstelnote.
    pub const ONE_THOUSAND_TWENTY_FOURTH: Self = Self(-10);

    /// Erzeugt einen Notenwert aus seinem Zweierpotenz-Exponenten.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidNoteValue`], wenn der Exponent außerhalb
    /// von `-10..=3` liegt.
    pub fn new(exponent: i8) -> Result<Self, ModelError> {
        if (-10..=3).contains(&exponent) {
            Ok(Self(exponent))
        } else {
            Err(ModelError::InvalidNoteValue(exponent))
        }
    }

    /// Gibt den Exponenten in ganzen Noten zurück.
    #[must_use]
    pub const fn exponent(self) -> i8 {
        self.0
    }

    /// Gibt die Dauer in ganzen Noten zurück.
    #[must_use]
    pub fn as_whole_notes(self) -> Rational64 {
        let duration = if self.0 >= 0 {
            Rational64::new(1_i64 << self.0, 1)
        } else {
            Rational64::new(1, 1_i64 << -self.0)
        };
        duration.expect("Notenwert wurde beim Anlegen gegen den Exponentenbereich geprüft")
    }
}

/// Punktzahl eines Notenwerts von 0 bis 4 nach D02.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "u8")]
pub struct Dots(u8);

impl TryFrom<u8> for Dots {
    type Error = ModelError;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl Dots {
    /// Keine Punktierung.
    pub const NONE: Self = Self(0);
    /// Ein Punkt.
    pub const ONE: Self = Self(1);
    /// Zwei Punkte.
    pub const TWO: Self = Self(2);
    /// Drei Punkte.
    pub const THREE: Self = Self(3);
    /// Vier Punkte.
    pub const FOUR: Self = Self(4);

    /// Erzeugt eine Punktzahl.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidDots`] außerhalb von `0..=4`.
    pub fn new(dots: u8) -> Result<Self, ModelError> {
        if dots <= 4 {
            Ok(Self(dots))
        } else {
            Err(ModelError::InvalidDots(dots))
        }
    }

    /// Gibt die Anzahl der Punkte zurück.
    #[must_use]
    pub const fn count(self) -> u8 {
        self.0
    }

    /// Gibt den Faktor `2 - 1/2^d` in ganzen Noten zurück.
    #[must_use]
    pub fn factor(self) -> Rational64 {
        let factor = Rational64::new(i64::from((2_u16 << self.0) - 1), i64::from(1_u16 << self.0));
        factor.expect("Punktzahl wurde beim Anlegen gegen den Bereich 0 bis 4 geprüft")
    }
}

/// Verhältnis einer Teilung: `normal` Noten im Wert von `actual` Noten.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize)]
pub struct TupletRatio {
    normal: u8,
    actual: u8,
    factor: Rational64,
}

impl<'de> serde::Deserialize<'de> for TupletRatio {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Raw {
            normal: u8,
            actual: u8,
            factor: Rational64,
        }
        let raw = Raw::deserialize(deserializer)?;
        let value = Self::new(raw.normal, raw.actual).map_err(serde::de::Error::custom)?;
        if raw.factor != value.factor {
            return Err(serde::de::Error::custom("Inconsistent TupletRatio.factor"));
        }
        Ok(value)
    }
}

impl TupletRatio {
    /// Erzeugt ein Teilungsverhältnis.
    ///
    /// `actual` liegt zwischen 2 und 255, `normal` zwischen 1 und 255. Der
    /// Faktor ist `normal / actual`.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidTupletRatio`] außerhalb dieser Grenzen.
    pub fn new(normal: u8, actual: u8) -> Result<Self, ModelError> {
        if normal == 0 || actual < 2 {
            return Err(ModelError::InvalidTupletRatio { normal, actual });
        }
        let factor = Rational64::new(i64::from(normal), i64::from(actual))?;
        Ok(Self {
            normal,
            actual,
            factor,
        })
    }

    /// Erzeugt das Standardverhältnis für eine tatsächliche Teilungszahl.
    ///
    /// Nach D02 gilt: 2 → 3, 3 → 2, 4 → 3, ab 5 die nächstkleinere
    /// Zweierpotenz; ist die Zahl selbst eine Zweierpotenz, drei Viertel
    /// dieser Zahl.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidTupletRatio`] für eine tatsächliche Zahl
    /// außerhalb von 2 bis 255.
    pub fn default_for(actual: u8) -> Result<Self, ModelError> {
        let normal = match actual {
            0 | 1 => {
                return Err(ModelError::InvalidTupletRatio { normal: 0, actual });
            }
            2 => 3,
            3 => 2,
            4 => 3,
            value => {
                if value.is_power_of_two() {
                    value / 4 * 3
                } else {
                    let mut lower = 1_u8;
                    while lower <= value / 2 {
                        lower *= 2;
                    }
                    lower
                }
            }
        };
        Self::new(normal, actual)
    }

    /// Gibt den normalen Zähler zurück.
    #[must_use]
    pub const fn normal(self) -> u8 {
        self.normal
    }

    /// Gibt die tatsächliche Anzahl zurück.
    #[must_use]
    pub const fn actual(self) -> u8 {
        self.actual
    }

    /// Gibt den Dauerfaktor `normal / actual` zurück.
    #[must_use]
    pub const fn factor(self) -> Rational64 {
        self.factor
    }
}

/// Sichtbarkeit der Teilungsklammer.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum TupletBracket {
    /// Klammer anzeigen.
    Show,
    /// Klammer ausblenden.
    Hide,
}

/// Dargestellte Zahl einer Teilung.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum TupletNumberFormat {
    /// Normale Anzahl.
    Normal,
    /// Tatsächliche Anzahl.
    Actual,
    /// Verhältnis als Zahl.
    Ratio,
    /// Keine Zahl anzeigen.
    None,
}

/// Eine Teilung nach D01/D02.
///
/// Anfang und Ende sind musikalische Zeitanker. Die tatsächliche Dauer einer
/// Teilung wird aus den referenzierten Ereignissen und ihrem Verhältnis
/// bestimmt; der Faktor `normal / actual` skaliert die Ereignisdauern.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Tuplet {
    id: ObjectId,
    /// Optionale äußere Teilung.
    pub parent: Option<ObjectId>,
    /// Die Zeile, in der die Teilung liegt.
    pub staff_id: ObjectId,
    /// Die Stimme, in der die Teilung liegt.
    pub voice: VoiceNumber,
    /// Linker Zeitanker.
    pub start: TimeAnchor,
    /// Rechter Zeitanker.
    pub end: TimeAnchor,
    /// Das Verhältnis von normaler zu tatsächlicher Anzahl.
    pub ratio: TupletRatio,
    /// Die Basiseinheit der Teilung.
    pub base_unit: NoteValue,
    /// Klammeranzeige.
    pub bracket: TupletBracket,
    /// Zahlenformat.
    pub number_format: TupletNumberFormat,
    /// Feste Seite der Zahl, oben wenn wahr, sonst nach den Hälsen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub above: Option<bool>,
}

impl Tuplet {
    /// Erzeugt eine Teilung mit sichtbarer Klammer und normaler Zahl.
    #[must_use]
    pub fn new(
        id: ObjectId,
        staff_id: ObjectId,
        voice: VoiceNumber,
        start: TimeAnchor,
        end: TimeAnchor,
        ratio: TupletRatio,
        base_unit: NoteValue,
    ) -> Self {
        Self {
            id,
            parent: None,
            staff_id,
            voice,
            start,
            end,
            ratio,
            base_unit,
            bracket: TupletBracket::Show,
            above: None,
            number_format: TupletNumberFormat::Normal,
        }
    }

    /// Gibt die Identität der Teilung zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Berechnet die notierte Dauer eines Ereignisses aus Grundwert, Punktzahl und
/// Teilungsverhältnissen.
///
/// Die Verhältnisse müssen von außen nach innen geordnet sein.
///
/// # Errors
///
/// Liefert [`ModelError::TooManyTupletLevels`] bei mehr als 16 Ebenen und
/// [`ModelError::Time`] bei Überlauf.
pub fn notated_duration(
    base_value: NoteValue,
    dots: Dots,
    ratios: &[TupletRatio],
) -> Result<Rational64, ModelError> {
    if ratios.len() > MAX_TUPLET_LEVELS {
        return Err(ModelError::TooManyTupletLevels(ratios.len()));
    }
    let base = base_value.as_whole_notes().checked_mul(dots.factor())?;
    let mut duration = base;
    for ratio in ratios {
        let Ok(next) = duration.checked_mul(ratio.factor()) else {
            // A later ratio may cancel an otherwise overflowing prefix.
            return reduced_product(base, ratios);
        };
        duration = next;
    }
    Ok(duration)
}

// Cold path. Cancel all positive factors before multiplying so that
// only an unrepresentable final result reports overflow.
#[cold]
fn reduced_product(base: Rational64, ratios: &[TupletRatio]) -> Result<Rational64, ModelError> {
    let mut numerators = [1_i64; MAX_TUPLET_LEVELS + 1];
    let mut denominators = numerators;
    numerators[0] = base.numerator();
    denominators[0] = base.denominator();
    for (i, ratio) in ratios.iter().enumerate() {
        numerators[i + 1] = i64::from(ratio.normal());
        denominators[i + 1] = i64::from(ratio.actual());
    }
    for n in &mut numerators {
        for d in &mut denominators {
            if *n == 1 {
                break;
            }
            if *d == 1 {
                continue;
            }
            let reduced = Rational64::new(*n, *d)?;
            *n = reduced.numerator();
            *d = reduced.denominator();
        }
    }
    let product = |values: &[i64]| {
        values
            .iter()
            .copied()
            .try_fold(1_i64, i64::checked_mul)
            .ok_or(velin_time::TimeError::Overflow)
    };
    Ok(Rational64::new(
        product(&numerators)?,
        product(&denominators)?,
    )?)
}

#[cfg(test)]
mod tests {
    use super::{
        Dots, MAX_TUPLET_LEVELS, NoteValue, TupletNumberFormat, TupletRatio, notated_duration,
    };
    use crate::error::ModelError;
    use velin_time::Rational64;

    fn fraction(numerator: i64, denominator: i64) -> Rational64 {
        Rational64::new(numerator, denominator).expect("gültiger Bruch")
    }

    #[test]
    fn note_values_cover_maxima_through_1024th() {
        assert_eq!(NoteValue::MAXIMA.as_whole_notes(), fraction(8, 1));
        assert_eq!(NoteValue::WHOLE.as_whole_notes(), fraction(1, 1));
        assert_eq!(NoteValue::QUARTER.as_whole_notes(), fraction(1, 4));
        assert_eq!(
            NoteValue::ONE_THOUSAND_TWENTY_FOURTH.as_whole_notes(),
            fraction(1, 1024)
        );
        assert!(NoteValue::new(-11).is_err());
        assert!(NoteValue::new(4).is_err());
    }

    #[test]
    fn dots_apply_the_specified_factor() {
        assert_eq!(Dots::NONE.factor(), fraction(1, 1));
        assert_eq!(Dots::ONE.factor(), fraction(3, 2));
        assert_eq!(Dots::TWO.factor(), fraction(7, 4));
        assert_eq!(Dots::FOUR.factor(), fraction(31, 16));
        assert!(Dots::new(5).is_err());
    }

    #[test]
    fn triplet_and_nested_tuplet_durations_are_exact() {
        let triplet = TupletRatio::new(2, 3).expect("3:2");
        let quintuplet = TupletRatio::new(4, 5).expect("5:4");
        assert_eq!(triplet.normal(), 2);
        assert_eq!(triplet.actual(), 3);
        assert_eq!(
            notated_duration(NoteValue::EIGHTH, Dots::NONE, &[triplet]).expect("Darstellung"),
            fraction(1, 12)
        );
        assert_eq!(
            notated_duration(NoteValue::EIGHTH, Dots::NONE, &[triplet, quintuplet])
                .expect("Darstellung"),
            fraction(1, 15)
        );
        assert_eq!(
            triplet
                .factor()
                .checked_mul(quintuplet.factor())
                .expect("Faktor"),
            fraction(8, 15)
        );
    }

    #[test]
    fn dotted_eighth_inside_triplet_occupies_eighth() {
        let ratio = TupletRatio::new(2, 3).expect("3:2");
        assert_eq!(
            notated_duration(NoteValue::EIGHTH, Dots::ONE, &[ratio]).expect("Darstellung"),
            fraction(1, 8)
        );
    }

    #[test]
    fn tuplet_defaults_match_d02() {
        assert_eq!(TupletRatio::default_for(2).expect("2").normal(), 3);
        assert_eq!(TupletRatio::default_for(3).expect("3").normal(), 2);
        assert_eq!(TupletRatio::default_for(4).expect("4").normal(), 3);
        assert_eq!(TupletRatio::default_for(5).expect("5").normal(), 4);
        assert_eq!(TupletRatio::default_for(6).expect("6").normal(), 4);
        assert_eq!(TupletRatio::default_for(8).expect("8").normal(), 6);
        assert_eq!(TupletRatio::default_for(9).expect("9").normal(), 8);
        assert!(TupletRatio::default_for(1).is_err());
    }

    #[test]
    fn cancellation_across_sixteen_levels_precedes_overflow() {
        let small = TupletRatio::new(2, 255).unwrap();
        let large = TupletRatio::new(255, 2).unwrap();
        let mut ratios = [small; 16];
        assert!(notated_duration(NoteValue::QUARTER, Dots::NONE, &ratios).is_err());
        ratios[8..].fill(large);
        for _ in 0..2 {
            assert_eq!(
                notated_duration(NoteValue::QUARTER, Dots::NONE, &ratios).unwrap(),
                fraction(1, 4)
            );
            ratios.reverse();
        }
    }

    #[test]
    fn more_than_sixteen_tuplet_levels_are_rejected() {
        let ratio = TupletRatio::new(2, 3).expect("3:2");
        let ratios = vec![ratio; MAX_TUPLET_LEVELS + 1];
        assert_eq!(
            notated_duration(NoteValue::WHOLE, Dots::NONE, &ratios),
            Err(ModelError::TooManyTupletLevels(17))
        );
        assert!(
            notated_duration(NoteValue::WHOLE, Dots::NONE, &ratios[..MAX_TUPLET_LEVELS]).is_ok()
        );
    }

    #[test]
    fn enumeration_values_are_constructible() {
        assert!(matches!(
            TupletNumberFormat::Ratio,
            TupletNumberFormat::Ratio
        ));
    }
}
