//! Tonarten nach N03: Vorzeichnung, Gültigkeit und deutsche Namen.

use crate::transpose::KeyAlterations;
use velin_model::{
    KeyAccidental, KeyChange, KeyMode, KeySignature, PitchStep, Score, Staff, Transposition,
    WrittenPitch,
};
use velin_time::Rational64;

/// Stufen C bis H und ihre Lage im Quintenzirkel, F entspricht 0.
const FIFTH_ORDER: [i16; 7] = [1, 3, 5, 0, 2, 4, 6];
const STEPS: [PitchStep; 7] = [
    PitchStep::C,
    PitchStep::D,
    PitchStep::E,
    PitchStep::F,
    PitchStep::G,
    PitchStep::A,
    PitchStep::B,
];

const MODES: [(KeyMode, i16, &str); 11] = [
    (KeyMode::Major, 0, "Dur"),
    (KeyMode::NaturalMinor, -3, "Moll"),
    (KeyMode::HarmonicMinor, -3, "harmonisch Moll"),
    (KeyMode::MelodicMinor, -3, "melodisch Moll"),
    (KeyMode::Ionian, 0, "ionisch"),
    (KeyMode::Dorian, -2, "dorisch"),
    (KeyMode::Phrygian, -4, "phrygisch"),
    (KeyMode::Lydian, 1, "lydisch"),
    (KeyMode::Mixolydian, -1, "mixolydisch"),
    (KeyMode::Aeolian, -3, "äolisch"),
    (KeyMode::Locrian, -5, "lokrisch"),
];

fn mode_info(mode: KeyMode) -> (i16, &'static str) {
    MODES
        .iter()
        .find(|entry| entry.0 == mode)
        .map_or((0, ""), |entry| (entry.1, entry.2))
}

/// Lage im Quintenzirkel, positiv für Kreuze und negativ für Be.
///
/// Ohne Vorzeichnung ist sie 0. Eigene Vorzeichnungen und mikrotonale
/// Grundtöne haben keine Lage und liefern `None`.
#[must_use]
pub fn key_fifths(signature: &KeySignature) -> Option<i16> {
    match signature {
        KeySignature::Key {
            tonic,
            tonic_alteration,
            mode,
        } => {
            let alteration = i16::try_from(tonic_alteration.numerator()).ok()?;
            if tonic_alteration.denominator() != 1 || !(-3..=3).contains(&alteration) {
                return None;
            }
            Some(FIFTH_ORDER[*tonic as usize] - 1 + 7 * alteration + mode_info(*mode).0)
        }
        KeySignature::Free | KeySignature::Atonal => Some(0),
        KeySignature::Custom { .. } => None,
    }
}

/// Alterationen aller Stufen. Doppelte Vorzeichen jenseits von sieben
/// Quinten sind enthalten. Mikrotonale eigene Vorzeichnungen liefern `None`.
#[must_use]
pub fn key_alterations(signature: &KeySignature) -> Option<KeyAlterations> {
    let mut result = [0_i8; 7];
    if let KeySignature::Custom { alterations } = signature {
        for entry in alterations {
            if entry.alteration.denominator() != 1 {
                return None;
            }
            result[entry.step as usize] = i8::try_from(entry.alteration.numerator()).ok()?;
        }
        return Some(KeyAlterations::new(result));
    }
    let fifths = key_fifths(signature)?;
    for (value, order) in result.iter_mut().zip(FIFTH_ORDER) {
        *value = i8::try_from((fifths - order + 6).div_euclid(7)).ok()?;
    }
    Some(KeyAlterations::new(result))
}

/// Gültige Tonart einer Zeile an einer Position. `None` steht für den
/// Anfangszustand ohne Vorzeichnung.
#[must_use]
pub fn key_at<'a>(
    score: &Score,
    staff: &'a Staff,
    measure: usize,
    offset: Rational64,
) -> Option<&'a KeySignature> {
    let position = |change: &KeyChange| {
        let index = score.measure_index(change.anchor.measure_id()?)?;
        Some((index, change.anchor.offset()?))
    };
    staff
        .key_track
        .iter()
        .take_while(|change| position(change).is_some_and(|at| at <= (measure, offset)))
        .last()
        .map(|change| &change.signature)
}

fn tone_name(step: PitchStep, count: i64) -> String {
    let letter = ["C", "D", "E", "F", "G", "A", "H"][step as usize];
    match (letter, count) {
        ("H", -1) => "B".to_owned(),
        ("E" | "A", n) if n < 0 => {
            format!("{letter}s{}", "es".repeat(n.unsigned_abs() as usize - 1))
        }
        (_, n) if n < 0 => format!("{letter}{}", "es".repeat(n.unsigned_abs() as usize)),
        (_, n) => format!("{letter}{}", "is".repeat(n.unsigned_abs() as usize)),
    }
}

/// Eigene Vorzeichnung aus Stufen und Alterationen in dieser Reihenfolge.
#[must_use]
pub fn custom_key(signs: &[(PitchStep, i8)]) -> KeySignature {
    let signs = signs.iter().filter(|s| s.1 != 0);
    let alterations = signs
        .zip(0_u8..)
        .map(|(&(step, alter), order)| KeyAccidental {
            step,
            alteration: Rational64::new(alter.into(), 1).unwrap_or(Rational64::ZERO),
            symbol: None,
            order,
            octave: None,
        });
    KeySignature::Custom {
        alterations: alterations.collect(),
    }
}

/// Liest eine eigene Vorzeichnung wie `fis b` oder `Vorzeichen es ais`.
fn parse_custom(text: &str) -> Option<KeySignature> {
    let text = text.strip_prefix("vorzeichen ").unwrap_or(text);
    let mut signs: Vec<(PitchStep, i8)> = Vec::new();
    for word in text.split([' ', ',']).filter(|w| !w.is_empty()) {
        let names = STEPS
            .iter()
            .flat_map(|&step| [-2, -1, 1, 2].map(|n| (step, n)));
        let mut names = names.filter(|&(step, n)| tone_name(step, n.into()).to_lowercase() == word);
        let (step, alter) = match word {
            "heses" => (PitchStep::B, -2),
            _ => names.next()?,
        };
        if signs.iter().any(|s| s.0 == step) {
            return None;
        }
        signs.push((step, alter));
    }
    (!signs.is_empty()).then(|| custom_key(&signs))
}

/// Deutscher Name, etwa `Es-Dur`, `fis-Moll` oder `D dorisch`.
#[must_use]
pub fn german_key_name(signature: &KeySignature) -> String {
    let KeySignature::Key {
        tonic,
        tonic_alteration,
        mode,
    } = signature
    else {
        return match signature {
            KeySignature::Free => "Ohne Vorzeichnung".to_owned(),
            KeySignature::Custom { alterations } if !alterations.is_empty() => {
                let mut list: Vec<_> = alterations.iter().collect();
                list.sort_by_key(|a| a.order);
                let names = list
                    .iter()
                    .map(|a| tone_name(a.step, a.alteration.numerator()));
                format!("Vorzeichen {}", names.collect::<Vec<_>>().join(" "))
            }
            _ => "Atonal".to_owned(),
        };
    };
    let tonic = tone_name(*tonic, tonic_alteration.numerator());
    match mode_info(*mode).1 {
        "Dur" => format!("{tonic}-Dur"),
        name if name.ends_with("Moll") => {
            let tonic = tonic.to_lowercase();
            name.strip_suffix(" Moll")
                .map_or(format!("{tonic}-Moll"), |kind| {
                    format!("{tonic}-Moll {kind}")
                })
        }
        name => format!("{tonic} {name}"),
    }
}

/// Englische Namen wie `e♭ major` oder `f sharp minor`. Das Wort für das
/// Geschlecht entscheidet, `b major` ist darum H-Dur.
fn parse_english(text: &str) -> Option<KeySignature> {
    const KINDS: [(&str, KeyMode); 11] = [
        ("harmonic minor", KeyMode::HarmonicMinor),
        ("melodic minor", KeyMode::MelodicMinor),
        ("major", KeyMode::Major),
        ("minor", KeyMode::NaturalMinor),
        ("ionian", KeyMode::Ionian),
        ("dorian", KeyMode::Dorian),
        ("phrygian", KeyMode::Phrygian),
        ("mixolydian", KeyMode::Mixolydian),
        ("lydian", KeyMode::Lydian),
        ("aeolian", KeyMode::Aeolian),
        ("locrian", KeyMode::Locrian),
    ];
    let mut kinds = KINDS.iter();
    let (tonic, mode) = kinds.find_map(|k| Some((text.strip_suffix(k.0)?.trim(), k.1)))?;
    let mut rest = tonic.chars();
    let step = STEPS["cdefgab".find(rest.next()?)?];
    let alteration = match rest.as_str().trim() {
        "" => 0,
        "b" | "♭" | "flat" => -1,
        "#" | "♯" | "sharp" => 1,
        _ => return None,
    };
    Some(KeySignature::Key {
        tonic: step,
        tonic_alteration: Rational64::new(alteration, 1).ok()?,
        mode,
    })
}

/// Liest einen deutschen oder englischen Tonartnamen. Groß- und Kleinschreibung sowie
/// Bindestriche sind frei, `B` ist die erniedrigte siebte Stufe.
#[must_use]
pub fn parse_german_key(input: &str) -> Option<KeySignature> {
    let text = input.trim().to_lowercase().replace(['-', '\u{2011}'], " ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match text.as_str() {
        "ohne vorzeichnung" | "ohne vorzeichen" | "frei" | "offen" => {
            return Some(KeySignature::Free);
        }
        "atonal" => return Some(KeySignature::Atonal),
        _ => {}
    }
    if let Some(custom) = parse_custom(&text) {
        return Some(custom);
    }
    if let Some(key) = parse_english(&text) {
        return Some(key);
    }
    let (tonic, mode) = text.split_once(' ')?;
    let mode = match mode {
        "moll harmonisch" => KeyMode::HarmonicMinor,
        "moll melodisch" => KeyMode::MelodicMinor,
        _ => MODES.iter().find(|entry| entry.2.to_lowercase() == mode)?.0,
    };
    let mut characters = tonic.chars();
    let letter = characters.next()?;
    let rest = characters.as_str();
    let step = STEPS[match letter {
        'b' => 6,
        'h' => 6,
        _ => "cdefga".find(letter)?,
    }];
    let alteration = match (letter, rest) {
        ('b', "") => -1,
        ('h', "es") => -1,
        ('b', _) => return None,
        (_, "") => 0,
        (_, "is") => 1,
        ('e' | 'a', "s") => -1,
        ('e' | 'a', _) => return None,
        (_, "es") => -1,
        _ => return None,
    };
    Some(KeySignature::Key {
        tonic: step,
        tonic_alteration: Rational64::new(alteration, 1).ok()?,
        mode,
    })
}

/// Intervall vom Grundton einer Tonart zum Grundton einer anderen, aufwärts
/// innerhalb einer Oktave. Abwärts liegt es eine Oktave tiefer.
#[must_use]
pub fn key_interval(from: &KeySignature, to: &KeySignature) -> Option<Transposition> {
    let tonic = |signature: &KeySignature| match signature {
        KeySignature::Key {
            tonic,
            tonic_alteration,
            ..
        } if tonic_alteration.denominator() == 1 => {
            let natural = WrittenPitch::new(*tonic, 4, Rational64::ZERO).natural_semitone();
            Some((*tonic as i64, natural + tonic_alteration.numerator()))
        }
        _ => None,
    };
    let ((from_step, from_height), (to_step, to_height)) = (tonic(from)?, tonic(to)?);
    let octave = i64::from(to_step < from_step);
    Some(Transposition::new(
        i16::try_from(to_step - from_step + 7 * octave).ok()?,
        i16::try_from(to_height - from_height + 12 * octave).ok()?,
    ))
}

/// Versetzt den Grundton. Tonarten ohne Grundton bleiben unverändert.
#[must_use]
pub fn transpose_key(signature: &KeySignature, interval: Transposition) -> Option<KeySignature> {
    let KeySignature::Key {
        tonic,
        tonic_alteration,
        mode,
    } = signature
    else {
        return Some(signature.clone());
    };
    let moved =
        crate::transpose_by_interval(WrittenPitch::new(*tonic, 4, *tonic_alteration), interval)
            .ok()?;
    Some(KeySignature::Key {
        tonic: moved.step(),
        tonic_alteration: moved.alteration(),
        mode: *mode,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(name: &str) -> KeySignature {
        parse_german_key(name).unwrap_or_else(|| panic!("{name}"))
    }

    #[test]
    fn circle_of_fifths_matches_german_names() {
        let major = [
            "Ces", "Ges", "Des", "As", "Es", "B", "F", "C", "G", "D", "A", "E", "H", "Fis", "Cis",
        ];
        let minor = [
            "as", "es", "b", "f", "c", "g", "d", "a", "e", "h", "fis", "cis", "gis", "dis", "ais",
        ];
        for (index, (major, minor)) in major.iter().zip(minor).enumerate() {
            let fifths = index as i16 - 7;
            for name in [format!("{major}-Dur"), format!("{minor}-Moll")] {
                let signature = key(&name);
                assert_eq!(key_fifths(&signature), Some(fifths), "{name}");
                assert_eq!(german_key_name(&signature), name);
                let sum: i16 = (0..7)
                    .map(|i| i16::from(key_alterations(&signature).unwrap().values()[i]))
                    .sum();
                assert_eq!(sum, fifths);
            }
        }
        assert_eq!(
            key_alterations(&key("d-dur")).unwrap().values(),
            [1, 0, 0, 1, 0, 0, 0]
        );
        assert_eq!(
            key_alterations(&key("es dur")).unwrap().values(),
            [0, 0, -1, 0, 0, -1, -1]
        );
    }

    #[test]
    fn modes_share_signatures_and_unknown_names_are_rejected() {
        for (name, fifths) in [
            ("D dorisch", 0),
            ("E phrygisch", 0),
            ("F lydisch", 0),
            ("G mixolydisch", 0),
            ("H lokrisch", 0),
            ("a-Moll harmonisch", 0),
            ("atonal", 0),
            ("frei", 0),
        ] {
            assert_eq!(key_fifths(&key(name)), Some(fifths), "{name}");
        }
        assert_eq!(
            german_key_name(&key("a moll harmonisch")),
            "a-Moll harmonisch"
        );
        assert_eq!(
            key(&german_key_name(&key("fis moll melodisch"))),
            key("fis moll melodisch")
        );
        for name in ["", "dur", "x-dur", "bes dur", "ees dur", "c", "c durr"] {
            assert_eq!(parse_german_key(name), None, "{name}");
        }
    }

    #[test]
    fn key_intervals_choose_letters_first() {
        let size = |from, to| {
            let step = key_interval(&key(from), &key(to)).unwrap();
            (step.diatonic_steps(), step.chromatic_semitones())
        };
        assert_eq!(size("c-dur", "es-dur"), (2, 3));
        assert_eq!(size("c-dur", "dis-moll"), (1, 3));
        assert_eq!(size("a-dur", "c-dur"), (2, 3));
        assert_eq!(size("h-dur", "ces-dur"), (1, 0));
        assert_eq!(size("c-dur", "c-moll"), (0, 0));
        let third = key_interval(&key("c-dur"), &key("es-dur")).unwrap();
        let moved = transpose_key(&key("a-moll"), third).unwrap();
        assert_eq!(german_key_name(&moved), "c-Moll");
        assert_eq!(key_interval(&key("atonal"), &key("c-dur")), None);
    }
}
