//! Klingende Notation transponierender Instrumente. Köpfe speichern die
//! geschriebene Höhe, die Partitur zeigt die klingende.
use crate::{EnharmonicPreference, KeyAlterations, PitchError, respell, transpose_by_interval};
use velin_model::{Transposition, WrittenPitch};

/// Abstand zwischen gespeicherter und gezeigter Schreibweise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Concert(Transposition);

const fn difference(from: Transposition, to: Transposition) -> Transposition {
    Transposition::new(
        from.diatonic_steps() - to.diatonic_steps(),
        from.chromatic_semitones() - to.chromatic_semitones(),
    )
}

impl Concert {
    /// Anzeige eines Instruments. Reine Oktaven wie bei Kontrabass, Gitarre
    /// oder Piccolo bleiben auch in der klingenden Partitur geschrieben.
    #[must_use]
    pub const fn new(instrument: Transposition) -> Self {
        let steps = instrument.diatonic_steps();
        if steps % 7 == 0 && instrument.chromatic_semitones() == steps / 7 * 12 {
            Self(Transposition::IDENTITY)
        } else {
            Self(instrument)
        }
    }
    /// Abstand von geschrieben nach gezeigt.
    #[must_use]
    pub const fn transposition(self) -> Transposition {
        self.0
    }
    /// Dieselbe Anzeige unter einer Oktavlinie, die um so viele Oktaven
    /// höher klingt, als sie zeigt.
    #[must_use]
    pub const fn lifted(self, octaves: i8) -> Self {
        let by = octaves as i16;
        Self(Transposition::new(
            self.0.diatonic_steps() - 7 * by,
            self.0.chromatic_semitones() - 12 * by,
        ))
    }
    /// Gezeigte Tonhöhe.
    ///
    /// # Errors
    ///
    /// Liefert [`PitchError`] außerhalb der darstellbaren Oktaven.
    pub fn show(self, written: WrittenPitch) -> Result<WrittenPitch, PitchError> {
        if self.0 == Transposition::IDENTITY {
            return Ok(written);
        }
        transpose_by_interval(written, self.0)
    }
    /// Gespeicherte Tonhöhe zu einer gezeigten.
    ///
    /// # Errors
    ///
    /// Liefert [`PitchError`] außerhalb der darstellbaren Oktaven.
    pub fn store(self, shown: WrittenPitch) -> Result<WrittenPitch, PitchError> {
        if self.0 == Transposition::IDENTITY {
            return Ok(shown);
        }
        transpose_by_interval(shown, difference(Transposition::IDENTITY, self.0))
    }
}

/// Schreibt eine Tonhöhe für ein anderes Instrument um. Der Klang bleibt.
///
/// # Errors
///
/// Liefert [`PitchError`] außerhalb der darstellbaren Oktaven.
pub fn rewrite(
    written: WrittenPitch,
    from: Transposition,
    to: Transposition,
) -> Result<WrittenPitch, PitchError> {
    if from == to {
        return Ok(written);
    }
    let mut sound = transpose_by_interval(written, from)?;
    // Doppelte Vorzeichen entstehen nur durch die Schreibweise der Quelle.
    if sound.alteration().denominator() == 1 && sound.alteration().numerator().abs() > 1 {
        sound = respell(sound, KeyAlterations::NEUTRAL, EnharmonicPreference::Key)?;
    }
    transpose_by_interval(sound, difference(Transposition::IDENTITY, to))
}

#[cfg(test)]
mod tests {
    use super::*;
    use velin_model::PitchStep;
    use velin_time::Rational64;

    fn pitch(step: PitchStep, octave: i8, sign: i64) -> WrittenPitch {
        WrittenPitch::new(step, octave, Rational64::new(sign, 1).unwrap())
    }
    /// MS-119, Anzeige: Geschriebenes C4 der B-Klarinette klingt als B3.
    #[test]
    fn a_clarinet_shows_its_sound() {
        let clarinet = Concert::new(Transposition::new(-1, -2));
        let shown = clarinet.show(pitch(PitchStep::C, 4, 0)).unwrap();
        assert_eq!(shown, pitch(PitchStep::B, 3, -1));
        assert_eq!(clarinet.store(shown).unwrap(), pitch(PitchStep::C, 4, 0));
    }
    #[test]
    fn every_shown_pitch_survives_storage() {
        for (steps, semitones) in [
            (-1, -2),
            (-2, -3),
            (2, 3),
            (-4, -7),
            (-5, -9),
            (-8, -14),
            (-7, -12),
        ] {
            let concert = Concert::new(Transposition::new(steps, semitones));
            for step in [
                PitchStep::C,
                PitchStep::D,
                PitchStep::E,
                PitchStep::F,
                PitchStep::G,
                PitchStep::A,
                PitchStep::B,
            ] {
                for sign in -1..=1 {
                    let shown = pitch(step, 4, sign);
                    assert_eq!(concert.show(concert.store(shown).unwrap()).unwrap(), shown);
                }
            }
        }
        // Reine Oktaven bleiben, wie sie geschrieben sind.
        let bass = Concert::new(Transposition::new(-7, -12));
        assert_eq!(
            bass.show(pitch(PitchStep::E, 2, 0)).unwrap(),
            pitch(PitchStep::E, 2, 0)
        );
        let cello = rewrite(
            pitch(PitchStep::E, 2, 0),
            Transposition::IDENTITY,
            Transposition::new(-7, -12),
        );
        assert_eq!(cello.unwrap(), pitch(PitchStep::E, 3, 0));
    }
}
