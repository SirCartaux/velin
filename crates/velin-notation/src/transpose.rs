//! Intervalle, Transposition und enharmonische Wahl nach N03.
//!
//! Ein vorgegebenes Intervall bestimmt zuerst den neuen Buchstaben, danach
//! die Alteration. Diatonische Schritte folgen dagegen der Vorzeichnung. Beide
//! Wege arbeiten mit exakten Brüchen, damit Mikrotöne erhalten bleiben.

use std::fmt;
use velin_model::{PitchStep, Transposition, WrittenPitch};
use velin_time::{Rational64, TimeError};

const STEPS: [PitchStep; 7] = [
    PitchStep::C,
    PitchStep::D,
    PitchStep::E,
    PitchStep::F,
    PitchStep::G,
    PitchStep::A,
    PitchStep::B,
];

/// Größte Alteration, für die das Modell ein Versetzungszeichen kennt.
const MAX_ALTERATION: i64 = 3;

/// Ursache einer nicht darstellbaren Tonhöhe.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PitchError {
    /// Die Oktavlage liegt außerhalb des Modells.
    Octave,
    /// Das Ergebnis bräuchte mehr als ein dreifaches Versetzungszeichen.
    Alteration,
    /// Die Bruchrechnung läuft über.
    Overflow,
}

impl fmt::Display for PitchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Octave => "Oktavlage nicht darstellbar",
            Self::Alteration => "Mehr als drei Versetzungszeichen nötig",
            Self::Overflow => "Tonhöhe nicht berechenbar",
        })
    }
}

impl std::error::Error for PitchError {}

impl From<TimeError> for PitchError {
    fn from(_: TimeError) -> Self {
        Self::Overflow
    }
}

/// Qualität eines Intervalls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntervalQuality {
    /// Vermindert.
    Diminished,
    /// Klein.
    Minor,
    /// Rein.
    Perfect,
    /// Groß.
    Major,
    /// Übermäßig.
    Augmented,
}

/// Erzeugt ein gerichtetes Intervall aus Stufenzahl und Qualität.
///
/// Die Zählung beginnt musikalisch bei 1 für die Prime. Unzulässige
/// Kombinationen wie eine reine Terz oder eine verminderte Prime ergeben
/// `None`. Unterstützt werden Prime bis Doppeloktave.
#[must_use]
pub fn interval(number: u8, quality: IntervalQuality, downward: bool) -> Option<Transposition> {
    if !(1..=15).contains(&number) {
        return None;
    }
    let steps = i16::from(number) - 1;
    let class = steps.rem_euclid(7);
    let is_perfect_class = matches!(class, 0 | 3 | 4);
    let offset = match (quality, is_perfect_class) {
        (IntervalQuality::Perfect, true) | (IntervalQuality::Major, false) => 0,
        (IntervalQuality::Minor, false) => -1,
        (IntervalQuality::Diminished, true) if steps > 0 => -1,
        (IntervalQuality::Diminished, false) => -2,
        (IntervalQuality::Augmented, _) => 1,
        _ => return None,
    };
    let natural = i16::from(STEPS[class as usize].natural_semitone());
    let semitones = 12 * steps.div_euclid(7) + natural + offset;
    let sign = if downward { -1 } else { 1 };
    Some(Transposition::new(sign * steps, sign * semitones))
}

/// Alterationen einer Vorzeichnung in der Reihenfolge C bis H.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct KeyAlterations([i8; 7]);

impl KeyAlterations {
    /// Ohne Vorzeichen, etwa C-Dur.
    pub const NEUTRAL: Self = Self([0; 7]);

    /// Erzeugt eine Vorzeichnung aus den Alterationen von C, D, E, F, G, A, H.
    #[must_use]
    pub const fn new(alterations: [i8; 7]) -> Self {
        Self(alterations)
    }

    /// Alterationen der Stufen C bis H.
    #[must_use]
    pub const fn values(self) -> [i8; 7] {
        self.0
    }

    fn at(self, step: PitchStep) -> Result<Rational64, TimeError> {
        Rational64::new(i64::from(self.0[step as usize]), 1)
    }

    fn prefers_flats(self) -> bool {
        self.0.iter().map(|&n| i32::from(n)).sum::<i32>() < 0
    }
}

/// Richtung der freien enharmonischen Wahl.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnharmonicPreference {
    /// Zur Vorzeichnung passend, ohne Vorzeichnung Kreuz vor Be.
    Key,
    /// Kreuze bevorzugen.
    Sharps,
    /// Be bevorzugen.
    Flats,
}

fn index(pitch: WrittenPitch) -> i32 {
    i32::from(pitch.octave()) * 7 + pitch.step() as i32
}

fn natural(index: i32) -> Result<(PitchStep, i8, i64), PitchError> {
    let octave = i8::try_from(index.div_euclid(7)).map_err(|_| PitchError::Octave)?;
    let step = STEPS[index.rem_euclid(7) as usize];
    let height = WrittenPitch::new(step, octave, Rational64::ZERO).natural_semitone();
    Ok((step, octave, height))
}

fn magnitude(value: Rational64) -> Result<Rational64, TimeError> {
    if value.is_negative() {
        value.checked_neg()
    } else {
        Ok(value)
    }
}

fn checked(
    step: PitchStep,
    octave: i8,
    alteration: Rational64,
) -> Result<WrittenPitch, PitchError> {
    if magnitude(alteration)? > Rational64::new(MAX_ALTERATION, 1)? {
        return Err(PitchError::Alteration);
    }
    Ok(WrittenPitch::new(step, octave, alteration))
}

/// Versetzt eine Tonhöhe um ein Intervall. Erst der Buchstabe, dann die
/// Alteration. Die Schreibweise bleibt relativ zum Ausgangston erhalten.
///
/// # Errors
///
/// Liefert [`PitchError`], wenn das Ergebnis nicht geschrieben werden kann.
pub fn transpose_by_interval(
    pitch: WrittenPitch,
    interval: Transposition,
) -> Result<WrittenPitch, PitchError> {
    let target = pitch.semitone()?.checked_add(Rational64::new(
        i64::from(interval.chromatic_semitones()),
        1,
    )?)?;
    let (step, octave, height) = natural(index(pitch) + i32::from(interval.diatonic_steps()))?;
    checked(
        step,
        octave,
        target.checked_sub(Rational64::new(height, 1)?)?,
    )
}

/// Versetzt eine Tonhöhe um Stufen der Tonart. Eine Abweichung von der
/// Vorzeichnung bleibt auf der neuen Stufe erhalten, aus Fis wird Gis.
///
/// # Errors
///
/// Liefert [`PitchError`], wenn das Ergebnis nicht geschrieben werden kann.
pub fn transpose_diatonic(
    pitch: WrittenPitch,
    steps: i16,
    key: KeyAlterations,
) -> Result<WrittenPitch, PitchError> {
    let deviation = pitch.alteration().checked_sub(key.at(pitch.step())?)?;
    let (step, octave, _) = natural(index(pitch) + i32::from(steps))?;
    checked(step, octave, key.at(step)?.checked_add(deviation)?)
}

/// Wählt eine Schreibweise bei unverändertem Klang.
///
/// Es gewinnt die kleinste Abweichung von der Vorzeichnung, dann die kleinste
/// Alteration, dann die passende Richtung. Eine ausdrückliche Vorliebe steht
/// an erster Stelle, natürliche Töne bleiben dabei zulässig.
///
/// # Errors
///
/// Liefert [`PitchError`], wenn keine Schreibweise darstellbar ist.
pub fn respell(
    pitch: WrittenPitch,
    key: KeyAlterations,
    preference: EnharmonicPreference,
) -> Result<WrittenPitch, PitchError> {
    let target = pitch.semitone()?;
    let flats = match preference {
        EnharmonicPreference::Key => key.prefers_flats(),
        EnharmonicPreference::Sharps => false,
        EnharmonicPreference::Flats => true,
    };
    let explicit = preference != EnharmonicPreference::Key;
    let mut best = None;
    // Ein dreifaches Zeichen überbrückt höchstens zwei Stufen. Die Oktavlage
    // weicht dabei nur am Rand ab, daher genügt dieser Ausschnitt.
    for candidate in index(pitch) - 4..=index(pitch) + 4 {
        let Ok((step, octave, height)) = natural(candidate) else {
            continue;
        };
        let alteration = target.checked_sub(Rational64::new(height, 1)?)?;
        let Ok(spelled) = checked(step, octave, alteration) else {
            continue;
        };
        let against = if flats {
            alteration.is_positive()
        } else {
            alteration.is_negative()
        };
        let rank = (
            explicit && against,
            magnitude(alteration.checked_sub(key.at(step)?)?)?,
            magnitude(alteration)?,
            against,
            candidate,
        );
        if best.is_none_or(|(old, _)| rank < old) {
            best = Some((rank, spelled));
        }
    }
    best.map(|(_, spelled)| spelled)
        .ok_or(PitchError::Alteration)
}

thread_local! {
    static ENGLISH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Wählt für diesen Faden englische (B♭, B) statt deutscher Namen (B, H).
pub fn use_english_names(on: bool) {
    ENGLISH.set(on);
}
/// Ob dieser Faden englische Namen schreibt.
#[must_use]
pub fn english_names() -> bool {
    ENGLISH.get()
}
/// Deutscher Tonname mit Oktavnummer, C4 entspricht MIDI 60.
///
/// Die natürliche siebte Stufe heißt H, ihre einfache Erniedrigung B.
#[must_use]
pub fn pitch_name(pitch: WrittenPitch) -> String {
    let english = ENGLISH.get();
    let last = if english { "B" } else { "H" };
    let letter = ["C", "D", "E", "F", "G", "A", last][pitch.step() as usize];
    let alteration = pitch.alteration();
    let octave = pitch.octave();
    if alteration.denominator() != 1 {
        return format!("{letter}({alteration}){octave}");
    }
    match (pitch.step(), alteration.numerator()) {
        (PitchStep::B, -1) if !english => format!("B{octave}"),
        (_, n) => {
            let sign = if n < 0 { "♭" } else { "♯" };
            format!("{letter}{}{octave}", sign.repeat(n.unsigned_abs() as usize))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use IntervalQuality::{Augmented, Diminished, Major, Minor, Perfect};

    fn pitch(step: PitchStep, octave: i8, alteration: i64) -> WrittenPitch {
        WrittenPitch::new(
            step,
            octave,
            Rational64::new(alteration, 1).expect("Alteration"),
        )
    }
    fn moved(from: WrittenPitch, number: u8, quality: IntervalQuality, down: bool) -> String {
        let step = interval(number, quality, down).expect("Intervall");
        pitch_name(transpose_by_interval(from, step).expect("Ziel"))
    }

    #[test]
    fn interval_sizes_follow_number_and_quality() {
        let size =
            |n, q| interval(n, q, false).map(|i| (i.diatonic_steps(), i.chromatic_semitones()));
        assert_eq!(size(1, Augmented), Some((0, 1)));
        assert_eq!(size(2, Minor), Some((1, 1)));
        assert_eq!(size(2, Major), Some((1, 2)));
        assert_eq!(size(3, Diminished), Some((2, 2)));
        assert_eq!(size(4, Augmented), Some((3, 6)));
        assert_eq!(size(5, Diminished), Some((4, 6)));
        assert_eq!(size(7, Minor), Some((6, 10)));
        assert_eq!(size(8, Perfect), Some((7, 12)));
        assert_eq!(size(10, Major), Some((9, 16)));
        for (n, q) in [
            (1, Diminished),
            (1, Major),
            (3, Perfect),
            (5, Minor),
            (0, Perfect),
            (16, Major),
        ] {
            assert_eq!(size(n, q), None);
        }
        let down = interval(3, Minor, true).expect("Terz");
        assert_eq!(
            (down.diatonic_steps(), down.chromatic_semitones()),
            (-2, -3)
        );
    }

    #[test]
    fn letter_is_chosen_before_alteration() {
        use PitchStep::*;
        let chord = [pitch(C, 4, 0), pitch(E, 4, 0), pitch(G, 4, 0)];
        assert_eq!(
            chord.map(|p| moved(p, 2, Major, false)),
            ["D4", "F♯4", "A4"]
        );
        // Gleicher Klang, verschiedene Buchstaben.
        assert_eq!(moved(pitch(C, 4, 0), 4, Augmented, false), "F♯4");
        assert_eq!(moved(pitch(C, 4, 0), 5, Diminished, false), "G♭4");
        // Handgewählte Schreibweise bleibt relativ erhalten.
        assert_eq!(moved(pitch(D, 4, -1), 2, Major, false), "E♭4");
        assert_eq!(moved(pitch(C, 4, 1), 2, Major, false), "D♯4");
    }

    #[test]
    fn octave_borders_and_german_b_and_h() {
        use PitchStep::*;
        assert_eq!(moved(pitch(C, 4, 0), 2, Major, true), "B3");
        assert_eq!(moved(pitch(C, 4, 0), 2, Minor, true), "H3");
        assert_eq!(moved(pitch(B, 3, -1), 2, Major, false), "C4");
        assert_eq!(moved(pitch(B, 3, 0), 2, Minor, false), "C4");
        assert_eq!(moved(pitch(A, 3, 0), 2, Minor, false), "B3");
        assert_eq!(moved(pitch(B, 4, -1), 1, Augmented, true), "H♭♭4");
        // Ces5 liegt in Oktave 5, klingt aber wie H4.
        assert_eq!(moved(pitch(B, 4, -1), 2, Minor, false), "C♭5");
    }

    #[test]
    fn interval_round_trip_restores_every_spelling() {
        for step in STEPS {
            for alteration in -1..=1 {
                for number in 1..=8 {
                    for quality in [Diminished, Minor, Perfect, Major, Augmented] {
                        let (Some(up), Some(down)) = (
                            interval(number, quality, false),
                            interval(number, quality, true),
                        ) else {
                            continue;
                        };
                        let from = pitch(step, 4, alteration);
                        let there = transpose_by_interval(from, up).expect("aufwärts");
                        assert_eq!(transpose_by_interval(there, down), Ok(from));
                    }
                }
            }
        }
    }

    #[test]
    fn diatonic_steps_follow_the_key() {
        use PitchStep::*;
        let up = |p, key| pitch_name(transpose_diatonic(p, 1, key).expect("Stufe"));
        assert_eq!(up(pitch(E, 4, 0), KeyAlterations::NEUTRAL), "F4");
        assert_eq!(up(pitch(B, 4, 0), KeyAlterations::NEUTRAL), "C5");
        assert_eq!(up(pitch(F, 4, 1), KeyAlterations::NEUTRAL), "G♯4");
        let d_major = KeyAlterations::new([1, 0, 0, 1, 0, 0, 0]);
        assert_eq!(up(pitch(E, 4, 0), d_major), "F♯4");
        assert_eq!(up(pitch(F, 4, 1), d_major), "G4");
    }

    #[test]
    fn free_spelling_follows_the_documented_order() {
        use EnharmonicPreference::{Flats, Key, Sharps};
        use PitchStep::*;
        let name =
            |p, key, preference| pitch_name(respell(p, key, preference).expect("Schreibweise"));
        let neutral = KeyAlterations::NEUTRAL;
        assert_eq!(name(pitch(D, 4, -1), neutral, Key), "C♯4");
        assert_eq!(name(pitch(C, 4, 1), neutral, Flats), "D♭4");
        assert_eq!(name(pitch(D, 4, -1), neutral, Sharps), "C♯4");
        assert_eq!(name(pitch(E, 4, 1), neutral, Sharps), "F4");
        assert_eq!(name(pitch(B, 3, 1), neutral, Flats), "C4");
        assert_eq!(name(pitch(C, 5, -1), neutral, Key), "H4");
        assert_eq!(name(pitch(A, 4, 1), neutral, Flats), "B4");
        assert_eq!(name(pitch(C, 4, 3), neutral, Key), "D♯4");
        let f_major = KeyAlterations::new([0, 0, 0, 0, 0, 0, -1]);
        assert_eq!(name(pitch(A, 4, 1), f_major, Key), "B4");
        assert_eq!(name(pitch(D, 4, 1), f_major, Key), "E♭4");
        for semitone in 0..12 {
            for preference in [Key, Sharps, Flats] {
                let from = pitch(C, 4, 0);
                let raised =
                    transpose_by_interval(from, Transposition::new(semitone / 2, semitone));
                let raised = raised.expect("Ton");
                let free = respell(raised, neutral, preference).expect("frei");
                assert_eq!(free.semitone(), raised.semitone());
                assert!(magnitude(free.alteration()).expect("Betrag") <= Rational64::ONE);
            }
        }
    }

    #[test]
    fn microtones_survive_and_limits_are_reported() {
        let quarter = WrittenPitch::new(PitchStep::F, 4, Rational64::new(1, 2).expect("halb"));
        let second = interval(2, Major, false).expect("Sekunde");
        let up = transpose_by_interval(quarter, second).expect("Viertelton");
        assert_eq!(
            (up.step(), up.alteration()),
            (PitchStep::G, quarter.alteration())
        );
        let edge = pitch(PitchStep::B, i8::MAX, 0);
        assert_eq!(transpose_by_interval(edge, second), Err(PitchError::Octave));
        let triple = pitch(PitchStep::E, 4, 3);
        assert_eq!(
            transpose_by_interval(triple, second),
            Err(PitchError::Alteration)
        );
    }
}
