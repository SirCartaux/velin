//! Geschriebene und klingende Tonhöhe nach N03/W05.

use velin_time::{Rational64, TimeError};

/// Die sieben diatonischen Stammtöne.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
pub enum PitchStep {
    /// C.
    C,
    /// D.
    D,
    /// E.
    E,
    /// F.
    F,
    /// G.
    G,
    /// A.
    A,
    /// B (deutsch: H).
    B,
}

impl PitchStep {
    /// Gibt den Halbtonabstand vom C der Oktave zurück.
    #[must_use]
    pub const fn natural_semitone(self) -> i8 {
        match self {
            Self::C => 0,
            Self::D => 2,
            Self::E => 4,
            Self::F => 5,
            Self::G => 7,
            Self::A => 9,
            Self::B => 11,
        }
    }
}

/// Ein dargestelltes Versetzungszeichen.
///
/// Der Klangwert einer Note steht unabhängig davon in
/// [`WrittenPitch::alteration`] und in der klingenden Tonhöhe. Ein
/// benutzerdefiniertes Zeichen trägt seinen SMuFL-Codepunkt.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Accidental {
    /// Auflösungszeichen.
    Natural,
    /// Einfaches Kreuz.
    Sharp,
    /// Doppeltes Kreuz.
    DoubleSharp,
    /// Dreifaches Kreuz.
    TripleSharp,
    /// Einfaches Be.
    Flat,
    /// Doppeltes Be.
    DoubleFlat,
    /// Dreifaches Be.
    TripleFlat,
    /// Viertelton-Kreuz.
    QuarterToneSharp,
    /// Dreiviertelton-Kreuz.
    ThreeQuarterToneSharp,
    /// Viertelton-Be.
    QuarterToneFlat,
    /// Dreiviertelton-Be.
    ThreeQuarterToneFlat,
    /// Benutzerdefiniertes Zeichen mit SMuFL-Codepunkt.
    Custom(u16),
}

/// Ein geschriebener Ton mit Oktavlage und exakter Alteration.
///
/// Internationale Oktavnummern verwenden C4 = MIDI 60. Die Alteration ist ein
/// rationaler Vielfacher eines Halbtons und umfasst damit auch Viertelton- und
/// andere mikrotonale Schreibweisen.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WrittenPitch {
    step: PitchStep,
    octave: i8,
    alteration: Rational64,
}

impl WrittenPitch {
    /// Erzeugt eine geschriebene Tonhöhe.
    #[must_use]
    pub const fn new(step: PitchStep, octave: i8, alteration: Rational64) -> Self {
        Self {
            step,
            octave,
            alteration,
        }
    }

    /// Gibt die Stammstufe zurück.
    #[must_use]
    pub const fn step(self) -> PitchStep {
        self.step
    }

    /// Gibt die Oktave zurück.
    #[must_use]
    pub const fn octave(self) -> i8 {
        self.octave
    }

    /// Gibt die Alteration in Halbtönen zurück.
    #[must_use]
    pub const fn alteration(self) -> Rational64 {
        self.alteration
    }

    /// Gibt den unalterierten Halbtonwert mit C4 = 60 zurück.
    #[must_use]
    pub fn natural_semitone(self) -> i64 {
        (i64::from(self.octave) + 1) * 12 + i64::from(self.step.natural_semitone())
    }

    /// Gibt den geschriebenen Halbtonwert inklusive Alteration zurück.
    ///
    /// # Errors
    ///
    /// Liefert [`TimeError::Overflow`], wenn die Alteration nicht addierbar ist.
    pub fn semitone(self) -> Result<Rational64, TimeError> {
        Rational64::new(self.natural_semitone(), 1)?.checked_add(self.alteration)
    }
}

/// Die klingende Tonhöhe in Halbtönen ab MIDI 0 mit zusätzlicher Feinstimmung.
///
/// Die Feinstimmung wird in Tausendstelcent geführt. Sie ist eine eigene
/// Angabe neben dem rationalen Halbtonwert, damit die Datenhaltung die
/// Schreibweise und die spätere instrumentseitige Feinabstimmung trennt.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SoundingPitch {
    semitones: Rational64,
    fine_millicents: i32,
}

impl SoundingPitch {
    /// Erzeugt eine klingende Tonhöhe.
    #[must_use]
    pub const fn new(semitones: Rational64, fine_millicents: i32) -> Self {
        Self {
            semitones,
            fine_millicents,
        }
    }

    /// Gibt die rationalen Halbtonposition ab MIDI 0 zurück.
    #[must_use]
    pub const fn semitones(self) -> Rational64 {
        self.semitones
    }

    /// Gibt die Feinstimmung in Tausendstelcent zurück.
    #[must_use]
    pub const fn fine_millicents(self) -> i32 {
        self.fine_millicents
    }

    /// Gibt die Gesamthöhe in Tausendstelcent zurück.
    ///
    /// # Errors
    ///
    /// Liefert [`TimeError::Overflow`], wenn die Multiplikation mit 100 000
    /// nicht darstellbar ist.
    pub fn total_millicents(self) -> Result<Rational64, TimeError> {
        self.semitones
            .checked_mul(Rational64::new(100_000, 1)?)?
            .checked_add(Rational64::new(i64::from(self.fine_millicents), 1)?)
    }

    /// Vergleicht zwei Tonhöhen nach gesamter klingender Höhe.
    ///
    /// # Errors
    ///
    /// Liefert [`TimeError::Overflow`], wenn die Vergleichsrechnung nicht
    /// darstellbar ist.
    pub fn same_height(self, other: Self) -> Result<bool, TimeError> {
        Ok(self.total_millicents()? == other.total_millicents()?)
    }
}

/// Ein klingender Tonumfang.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SoundingRange {
    /// Untere klingende Grenze.
    pub low: SoundingPitch,
    /// Obere klingende Grenze.
    pub high: SoundingPitch,
}

impl SoundingRange {
    /// Erzeugt einen klingenden Tonumfang.
    #[must_use]
    pub const fn new(low: SoundingPitch, high: SoundingPitch) -> Self {
        Self { low, high }
    }
}

/// Einfacher und erweiterter Spielbereich eines Instruments.
///
/// Der Spielbereich ist Teil des Instrumentenmodells. Die Auflösung gegen
/// Instrumentenprofile und die Anzeige von Warnringen folgen in Etappe 8.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlayingRange {
    /// Einfacher Spielbereich.
    pub simple: SoundingRange,
    /// Erweiterter Spielbereich.
    pub extended: SoundingRange,
}

impl PlayingRange {
    /// Erzeugt einen Spielbereich aus einfachem und erweitertem Umfang.
    #[must_use]
    pub const fn new(simple: SoundingRange, extended: SoundingRange) -> Self {
        Self { simple, extended }
    }
}

/// Transposition eines Instruments in diatonischen Schritten und Halbtönen.
///
/// Die Spezifikation führt für transponierende Instrumente beide Angaben. Für
/// die klingende Berechnung ist die Halbtonangabe maßgeblich; die diatonische
/// Angabe bleibt für die Schreibweise erhalten.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Transposition {
    diatonic_steps: i16,
    chromatic_semitones: i16,
}

impl Transposition {
    /// Die unveränderte Transposition.
    pub const IDENTITY: Self = Self {
        diatonic_steps: 0,
        chromatic_semitones: 0,
    };

    /// Erzeugt eine Transposition.
    #[must_use]
    pub const fn new(diatonic_steps: i16, chromatic_semitones: i16) -> Self {
        Self {
            diatonic_steps,
            chromatic_semitones,
        }
    }

    /// Gibt die diatonischen Schritte zurück.
    #[must_use]
    pub const fn diatonic_steps(self) -> i16 {
        self.diatonic_steps
    }

    /// Gibt die Halbtöne zurück.
    #[must_use]
    pub const fn chromatic_semitones(self) -> i16 {
        self.chromatic_semitones
    }

    /// Berechnet die klingende Tonhöhe einer geschriebenen Tonhöhe.
    ///
    /// # Errors
    ///
    /// Liefert [`TimeError::Overflow`], wenn die rationale Addition nicht
    /// darstellbar ist.
    pub fn sound(
        self,
        written: WrittenPitch,
        fine_millicents: i32,
    ) -> Result<SoundingPitch, TimeError> {
        let semitones = written
            .semitone()?
            .checked_add(Rational64::new(i64::from(self.chromatic_semitones), 1)?)?;
        Ok(SoundingPitch::new(semitones, fine_millicents))
    }
}

#[cfg(test)]
mod tests {
    use super::{Accidental, PitchStep, SoundingPitch, Transposition, WrittenPitch};
    use velin_time::Rational64;

    fn third(numerator: i64, denominator: i64) -> Rational64 {
        Rational64::new(numerator, denominator).expect("gültiger Bruch")
    }

    #[test]
    fn enharmonic_spellings_have_the_same_sounding_height() {
        let c_sharp = WrittenPitch::new(PitchStep::C, 4, Rational64::ONE);
        let d_flat = WrittenPitch::new(PitchStep::D, 4, Rational64::new(-1, 1).expect("gültig"));
        assert_ne!(c_sharp, d_flat);
        assert_eq!(
            c_sharp.semitone().expect("Cis4"),
            Rational64::new(61, 1).expect("gültig")
        );
        assert_eq!(
            d_flat.semitone().expect("Des4"),
            Rational64::new(61, 1).expect("gültig")
        );
        let c_sharp_sound = SoundingPitch::new(c_sharp.semitone().expect("Cis4"), 0);
        let d_flat_sound = SoundingPitch::new(d_flat.semitone().expect("Des4"), 0);
        assert!(c_sharp_sound.same_height(d_flat_sound).expect("Vergleich"));
    }

    #[test]
    fn b_flat_clarinet_transposes_written_c4_to_b3() {
        let clarinet = Transposition::new(-1, -2);
        let written_c4 = WrittenPitch::new(PitchStep::C, 4, Rational64::ZERO);
        let sounding = clarinet.sound(written_c4, 0).expect("klingend");
        assert_eq!(
            sounding.semitones(),
            Rational64::new(58, 1).expect("gültig")
        );
        assert_eq!(sounding.fine_millicents(), 0);
    }

    #[test]
    fn microtonal_spelling_keeps_the_exact_rational_height() {
        let quarter_sharp = WrittenPitch::new(PitchStep::F, 4, third(1, 2));
        assert_eq!(
            quarter_sharp.semitone().expect("Viertelton"),
            Rational64::new(131, 2).expect("gültig")
        );
    }

    #[test]
    fn accidental_values_are_distinct() {
        assert_ne!(Accidental::Sharp, Accidental::Flat);
        assert_ne!(Accidental::Custom(0xE000), Accidental::Natural);
    }
}
