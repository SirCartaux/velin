//! Akkordsymbole nach N09: Grundton, Struktur, Zusätze, veränderte Stufen und
//! Basston. Gespeichert wird die Eingabe, alles Weitere wird daraus gelesen.
use crate::{EnharmonicPreference, KeyAlterations, PitchError, respell, transpose_by_interval};
use velin_model::{PitchStep, Transposition, WrittenPitch};
use velin_time::Rational64;

const STEPS: [PitchStep; 7] = [
    PitchStep::C,
    PitchStep::D,
    PitchStep::E,
    PitchStep::F,
    PitchStep::G,
    PitchStep::A,
    PitchStep::B,
];
const LETTERS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "H"];

/// Tonname ohne Oktave: Stufe und Vorzeichen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tone(pub PitchStep, pub i8);
impl Tone {
    /// Liest einen Tonnamen am Anfang. `B` allein ist wie im Deutschen ein B,
    /// der Ton einen Halbton höher heißt H.
    fn read(text: &str) -> Option<(Self, &str)> {
        let mut chars = text.chars();
        let letter = chars.next()?.to_ascii_uppercase();
        let rest = chars.as_str();
        let step = match letter {
            'B' | 'H' => PitchStep::B,
            _ => STEPS[LETTERS.iter().position(|l| l.starts_with(letter))?],
        };
        for (sign, alter) in [("♭", -1), ("b", -1), ("♯", 1), ("#", 1), ("is", 1)] {
            if let Some(rest) = rest.strip_prefix(sign) {
                return Some((Self(step, alter), rest));
            }
        }
        let flat = match letter {
            'E' | 'A' => rest.strip_prefix('s').filter(|r| !r.starts_with("us")),
            'B' | 'H' => None,
            _ => rest.strip_prefix("es"),
        };
        if let Some(rest) = flat {
            return Some((Self(step, -1), rest));
        }
        Some((Self(step, if letter == 'B' { -1 } else { 0 }), rest))
    }
    /// Eindeutige Anzeige, B♭ statt B.
    #[must_use]
    pub fn name(self) -> String {
        let letter = LETTERS[self.0 as usize];
        let letter = if letter == "H" && self.1 < 0 {
            "B"
        } else {
            letter
        };
        let sign = if self.1 < 0 { "♭" } else { "♯" };
        format!(
            "{letter}{}",
            sign.repeat(usize::from(self.1.unsigned_abs()))
        )
    }
    fn pitch(self, octave: i8) -> Result<WrittenPitch, PitchError> {
        Ok(WrittenPitch::new(
            self.0,
            octave,
            Rational64::new(i64::from(self.1), 1)?,
        ))
    }
    fn of(pitch: WrittenPitch) -> Self {
        let alter = i8::try_from(pitch.alteration().numerator()).unwrap_or(0);
        Self(pitch.step(), alter)
    }
    fn moved(self, by: Transposition) -> Result<Self, PitchError> {
        let moved = transpose_by_interval(self.pitch(4)?, by)?;
        if moved.alteration().numerator().abs() < 2 {
            return Ok(Self::of(moved));
        }
        let key = KeyAlterations::NEUTRAL;
        Ok(Self::of(respell(moved, key, EnharmonicPreference::Key)?))
    }
    /// Tonhöhe in der Oktave ab `lowest`.
    fn above(self, lowest: i64) -> Result<WrittenPitch, PitchError> {
        let mut found = self.pitch(4)?;
        for octave in 0..8 {
            found = self.pitch(octave)?;
            if found.semitone()?.numerator() >= lowest {
                break;
            }
        }
        Ok(found)
    }
}

/// Ein gelesenes Akkordsymbol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChordSymbol {
    /// Grundton, fehlt bei „N.C.“ und reinem Text.
    pub root: Option<Tone>,
    /// Alles zwischen Grundton und Basston, für die Anzeige vereinheitlicht.
    pub suffix: String,
    /// Stufe über dem Grundton und Abstand in Halbtönen.
    pub members: Vec<(u8, u8)>,
    /// Ausdrücklich veränderte Stufen mit ihrem Vorzeichen.
    pub alterations: Vec<(u8, i8)>,
    /// Abweichender Basston.
    pub bass: Option<Tone>,
    /// Nicht verstandener Rest. Dann bleibt das Symbol stumm.
    pub unknown: String,
}

/// Übliche Halbtöne einer Stufe.
const fn regular(degree: u8) -> u8 {
    match degree {
        2 => 2,
        3 => 4,
        4 => 5,
        5 => 7,
        6 => 9,
        7 => 10,
        9 => 14,
        11 => 17,
        13 => 21,
        _ => 0,
    }
}

impl ChordSymbol {
    /// Liest ein Symbol. Unverstandenes steht danach in `unknown`.
    #[must_use]
    pub fn parse(input: &str) -> Self {
        let input = input.trim();
        let plain = Self {
            root: None,
            suffix: input.to_owned(),
            members: Vec::new(),
            alterations: Vec::new(),
            bass: None,
            unknown: input.to_owned(),
        };
        let compact: String = input.to_lowercase().replace(['.', ' '], "");
        if compact == "nc" {
            return Self {
                suffix: "N.C.".into(),
                unknown: String::new(),
                ..plain
            };
        }
        let Some((root, rest)) = Tone::read(input) else {
            return plain;
        };
        // 6/9 gehört zur Qualität, jeder andere Schrägstrich nennt den Bass.
        let rest = rest.replace("6/9", "69");
        let (body, bass) = match rest.rsplit_once('/') {
            Some((body, bass)) => match Tone::read(bass.trim()) {
                Some((bass, "")) => (body.to_owned(), Some(bass)),
                _ => (rest.clone(), None),
            },
            None => (rest.clone(), None),
        };
        let mut chord = Self {
            root: Some(root),
            suffix: show(&body),
            members: vec![(1, 0), (3, 4), (5, 7)],
            alterations: Vec::new(),
            bass,
            unknown: String::new(),
        };
        chord.unknown = chord.quality(&body);
        chord
    }
    /// Vorzeichen, Stufe und Rest einer Stufenzahl wie „4“, „b7“ oder „2-“.
    fn degree(text: &str) -> Option<(i8, u8, &str)> {
        let text = text.trim();
        let (sign, rest) = match text.chars().next()? {
            'b' | '♭' => (-1, text.trim_start_matches(['b', '♭'])),
            '#' | '♯' => (1, text.trim_start_matches(['#', '♯'])),
            _ => (0, text),
        };
        let digit = rest.chars().next()?.to_digit(10)?;
        let degree = u8::try_from(digit).ok().filter(|d| (1..=7).contains(d))?;
        Some((sign, degree, &rest[1..]))
    }
    /// Ob ein Symbol als Stufe der Tonart geschrieben ist (Nashville).
    #[must_use]
    pub fn is_number(text: &str) -> bool {
        Self::degree(text).is_some()
    }
    /// Zahl, Zusatz und Basszahl für die Anzeige.
    #[must_use]
    pub fn number_parts(text: &str) -> [Option<String>; 3] {
        let show = |(sign, degree, _): (i8, u8, &str)| {
            let sign = match sign {
                -1 => "♭",
                1 => "♯",
                _ => "",
            };
            format!("{sign}{degree}")
        };
        let slash = text.rsplit_once('/').filter(|s| s.1 != "9");
        let bass = slash.and_then(|s| Self::degree(s.1));
        let body = slash.filter(|_| bass.is_some()).map_or(text, |s| s.0);
        let own = Self::degree(body);
        let rest = own.map(|o| crate::chord::show(o.2.trim()));
        [own.map(show), rest, bass.map(show)]
    }
    /// Liest ein Symbol, eine Stufenzahl in der Durtonart mit `fifths`
    /// Kreuzen oder, negativ, Been.
    #[must_use]
    pub fn in_key(text: &str, fifths: i8) -> Self {
        let tone = |(sign, degree, _): (i8, u8, &str)| {
            // Quinten der Stufe über dem Grundton, F ist die nullte.
            let place = fifths + 1 + [0, 2, 4, -1, 1, 3, 5][usize::from(degree - 1)];
            let step = [3, 0, 4, 1, 5, 2, 6][place.rem_euclid(7) as usize];
            Tone(STEPS[step], place.div_euclid(7) + sign)
        };
        let slash = text.rsplit_once('/').filter(|s| s.1 != "9");
        let bass = slash.and_then(|s| Self::degree(s.1));
        let body = slash.filter(|_| bass.is_some()).map_or(text, |s| s.0);
        let Some(own) = Self::degree(body) else {
            return Self::parse(text);
        };
        let root = tone(own);
        // Ein neutraler Grundton trägt den Zusatz durch dieselbe Lesart.
        let mut chord = Self::parse(&format!("C{}", own.2.trim()));
        chord.root = Some(root);
        chord.bass = bass.map(tone);
        chord
    }
    /// „N.C.“ beendet die Begleitung.
    #[must_use]
    pub fn is_silence(&self) -> bool {
        self.root.is_none() && self.unknown.is_empty()
    }
    fn set(&mut self, degree: u8, semitones: u8) {
        self.members.retain(|m| m.0 != degree);
        self.members.push((degree, semitones));
    }
    /// Wertet die Qualität aus und liefert den unverstandenen Rest.
    fn quality(&mut self, body: &str) -> String {
        let text: String = body
            .chars()
            .filter_map(|c| match c {
                '♭' => Some('b'),
                '♯' => Some('#'),
                '−' | '–' => Some('-'),
                '(' | ')' | ',' | ' ' => None,
                _ => Some(c),
            })
            .collect();
        let mut rest = text.as_str();
        let mut major = false;
        let mut flat_seventh = 10;
        let take = |rest: &mut &str, names: &[&str]| {
            let found = names.iter().find_map(|n| rest.strip_prefix(n));
            if let Some(after) = found {
                *rest = after;
            }
            found.is_some()
        };
        if take(&mut rest, &["maj", "Maj", "ma", "Ma", "M", "j"]) {
            major = true;
        } else if take(&mut rest, &["Δ"]) {
            major = true;
            if !rest.starts_with(['7', '9', '1']) {
                self.set(7, 11);
            }
        } else if take(&mut rest, &["dim", "°", "o"]) {
            self.set(3, 3);
            self.set(5, 6);
            flat_seventh = 9;
        } else if take(&mut rest, &["ø"]) {
            self.set(3, 3);
            self.set(5, 6);
            self.set(7, 10);
            take(&mut rest, &["7"]);
        } else if take(&mut rest, &["aug", "+"]) {
            self.set(5, 8);
        } else if take(&mut rest, &["min", "moll", "mi", "m", "-"]) {
            self.set(3, 3);
            major = take(&mut rest, &["maj", "Maj", "ma", "Ma", "M", "Δ"]);
        } else {
            take(&mut rest, &["dur"]);
        }
        let seventh = if major { 11 } else { flat_seventh };
        if take(&mut rest, &["13"]) {
            for (degree, height) in [(7, seventh), (9, 14), (11, 17), (13, 21)] {
                self.set(degree, height);
            }
        } else if take(&mut rest, &["11"]) {
            for (degree, height) in [(7, seventh), (9, 14), (11, 17)] {
                self.set(degree, height);
            }
        } else if take(&mut rest, &["69"]) {
            self.set(6, 9);
            self.set(9, 14);
        } else if take(&mut rest, &["9"]) {
            self.set(7, seventh);
            self.set(9, 14);
        } else if take(&mut rest, &["7"]) {
            self.set(7, seventh);
        } else if take(&mut rest, &["6"]) {
            self.set(6, 9);
        } else if take(&mut rest, &["5"]) {
            self.members.retain(|m| m.0 != 3);
        }
        while !rest.is_empty() {
            let before = rest;
            if take(&mut rest, &["sus2"]) {
                self.members.retain(|m| m.0 != 3);
                self.set(2, 2);
            } else if take(&mut rest, &["sus4", "sus"]) {
                self.members.retain(|m| m.0 != 3);
                self.set(4, 5);
            } else if take(&mut rest, &["maj7", "Maj7", "M7", "j7"]) {
                self.set(7, 11);
            } else if take(&mut rest, &["add"]) {
                match number(&mut rest) {
                    Some(n @ (2 | 4 | 6 | 9 | 11 | 13)) => self.set(n, regular(n)),
                    _ => return before.to_owned(),
                }
            } else if take(&mut rest, &["omit", "no"]) {
                match number(&mut rest) {
                    Some(n @ (3 | 5 | 7 | 9)) => self.members.retain(|m| m.0 != n),
                    _ => return before.to_owned(),
                }
            } else if rest.starts_with(['b', '#', '+', '-']) {
                let up = rest.starts_with(['#', '+']);
                rest = &rest[1..];
                let Some(n @ (5 | 6 | 9 | 11 | 13)) = number(&mut rest) else {
                    return before.to_owned();
                };
                let height = if up { regular(n) + 1 } else { regular(n) - 1 };
                let sign = if up { 1 } else { -1 };
                // ♭9 und ♯9 bestehen nebeneinander, die reine Stufe entfällt.
                self.members.retain(|m| *m != (n, regular(n)));
                self.members.push((n, height));
                self.alterations.push((n, sign));
            } else {
                return before.to_owned();
            }
        }
        self.members.sort_unstable_by_key(|m| (m.1, m.0));
        String::new()
    }

    /// Eingabetext, aus dem dasselbe Symbol wieder entsteht.
    #[must_use]
    pub fn text(&self) -> String {
        let bass = self
            .bass
            .map_or(String::new(), |b| format!("/{}", b.name()));
        let root = self.root.map_or(String::new(), Tone::name);
        format!("{root}{}{bass}", self.suffix)
    }
    /// Versetzt Grundton und Bass, die Struktur bleibt.
    ///
    /// # Errors
    ///
    /// Liefert [`PitchError`], wenn ein Ton nicht geschrieben werden kann.
    pub fn moved(&self, by: Transposition) -> Result<Self, PitchError> {
        let shift = |tone: Option<Tone>| tone.map(|t| t.moved(by)).transpose();
        Ok(Self {
            root: shift(self.root)?,
            bass: shift(self.bass)?,
            ..self.clone()
        })
    }
    /// Tonklassen mit der Angabe, ob sie unverzichtbar sind, und der Bass.
    /// `None`, wenn das Symbol keine Töne nennt.
    #[must_use]
    pub fn classes(&self) -> Option<(Vec<(u8, bool)>, u8)> {
        let root = self.root.filter(|_| self.unknown.is_empty())?;
        let of = |tone: Tone| {
            let own = tone.above(48).ok()?.semitone().ok()?;
            u8::try_from(own.numerator().rem_euclid(12)).ok()
        };
        let root = of(root)?;
        let mut all: Vec<(u8, bool)> = Vec::new();
        let count = self.members.len();
        let highest = self.members.iter().map(|m| m.0).max();
        for &(degree, height) in &self.members {
            let tone = (root + height) % 12;
            // Bei vier und mehr Tönen darf die reine Quinte fehlen, bei
            // großen Akkorden auch, was zwischen Septime und Spitze liegt.
            let free = (degree, height) == (5, 7) && count > 3
                || count > 4 && degree > 7 && Some(degree) != highest;
            if !all.iter().any(|t| t.0 == tone) {
                all.push((tone, !free));
            }
        }
        let bass = match self.bass {
            Some(bass) => of(bass)?,
            None => root,
        };
        if !all.iter().any(|t| t.0 == bass) {
            all.push((bass, true));
        }
        (all.len() > 1).then_some((all, bass))
    }
    /// Klingende Töne in der Lage nach N09: Grundton ab C3, Basston ab C2.
    ///
    /// # Errors
    ///
    /// Liefert [`PitchError`], wenn ein Ton nicht geschrieben werden kann.
    pub fn pitches(&self) -> Result<Vec<WrittenPitch>, PitchError> {
        let Some(root) = self.root.filter(|_| self.unknown.is_empty()) else {
            return Ok(Vec::new());
        };
        let mut result = Vec::new();
        if let Some(bass) = self.bass {
            result.push(bass.above(36)?);
        }
        let root = root.above(48)?;
        for &(degree, height) in &self.members {
            let by = Transposition::new(i16::from(degree) - 1, i16::from(height));
            let mut pitch = transpose_by_interval(root, by)?;
            if pitch.alteration().numerator().abs() > 1 {
                let key = KeyAlterations::NEUTRAL;
                pitch = respell(pitch, key, EnharmonicPreference::Key)?;
            }
            result.push(pitch);
        }
        Ok(result)
    }
}
fn number(rest: &mut &str) -> Option<u8> {
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    // 13 und 11 sind zweistellig, sonst zählt nur eine Ziffer.
    let digits = if rest.starts_with('1') {
        digits.min(2)
    } else {
        digits.min(1)
    };
    let (number, after) = rest.split_at(digits);
    let number = number.parse().ok()?;
    *rest = after;
    Some(number)
}
/// Einheitliche Vorzeichen für die Anzeige.
fn show(body: &str) -> String {
    let body = body.replace("69", "6/9");
    let mut result = String::new();
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        let digit = chars.peek().is_some_and(char::is_ascii_digit);
        result.push(match c {
            'b' if digit => '♭',
            '#' if digit => '♯',
            '-' if result.is_empty() => 'm',
            _ => c,
        });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heights(text: &str) -> Vec<u8> {
        let chord = ChordSymbol::parse(text);
        assert_eq!(chord.unknown, "", "{text}");
        chord.members.iter().map(|m| m.1).collect()
    }
    fn midi(text: &str) -> Vec<i64> {
        let pitches = ChordSymbol::parse(text).pitches().unwrap();
        let semitone = |p: &WrittenPitch| p.semitone().unwrap().numerator();
        pitches.iter().map(semitone).collect()
    }
    /// Alle Qualitäten der Tabelle in N09.
    #[test]
    fn qualities_have_the_specified_intervals() {
        for (names, expected) in [
            (&["C", "Cmaj", "CM", "Cdur"][..], &[0, 4, 7][..]),
            (&["Cm", "Cmin", "C-", "Cmoll"], &[0, 3, 7]),
            (&["Cdim", "C°"], &[0, 3, 6]),
            (&["Caug", "C+"], &[0, 4, 8]),
            (&["Csus2"], &[0, 2, 7]),
            (&["Csus4", "Csus"], &[0, 5, 7]),
            (&["C5"], &[0, 7]),
            (&["C6"], &[0, 4, 7, 9]),
            (&["C6/9", "C69"], &[0, 4, 7, 9, 14]),
            (&["C7"], &[0, 4, 7, 10]),
            (&["Cmaj7", "CΔ7", "CΔ", "CM7"], &[0, 4, 7, 11]),
            (&["Cdim7", "C°7"], &[0, 3, 6, 9]),
            (&["Cø", "Cm7♭5", "Cm7b5", "Cø7"], &[0, 3, 6, 10]),
            (&["CmMaj7"], &[0, 3, 7, 11]),
            (&["C9"], &[0, 4, 7, 10, 14]),
            (&["Cmaj9"], &[0, 4, 7, 11, 14]),
            (&["C11"], &[0, 4, 7, 10, 14, 17]),
            (&["C13"], &[0, 4, 7, 10, 14, 17, 21]),
            (&["C7(♭9)", "C7b9", "C7-9"], &[0, 4, 7, 10, 13]),
            (&["C7(♭9,♯9)"], &[0, 4, 7, 10, 13, 15]),
            (&["C7#11"], &[0, 4, 7, 10, 18]),
            (&["Cadd9"], &[0, 4, 7, 14]),
            (&["C7no5"], &[0, 4, 10]),
            (&["C7sus4"], &[0, 5, 7, 10]),
        ] {
            for name in names {
                assert_eq!(heights(name), expected, "{name}");
            }
        }
    }
    /// MS-222: Grundton, Struktur, Alteration und Bass getrennt erkennbar.
    #[test]
    fn parts_are_recognised_separately() {
        let chord = ChordSymbol::parse("G7(♭9)");
        assert_eq!(chord.root, Some(Tone(PitchStep::G, 0)));
        assert_eq!(chord.alterations, [(9, -1)]);
        let chord = ChordSymbol::parse("C/E");
        assert_eq!(chord.bass, Some(Tone(PitchStep::E, 0)));
        assert_eq!(chord.suffix, "");
        assert_eq!(midi("C/E"), [40, 48, 52, 55]);
        for (text, name) in [
            ("Bbmaj7", "B♭maj7"),
            ("B7", "B♭7"),
            ("H7", "H7"),
            ("Es", "E♭"),
            ("Esus4", "Esus4"),
            ("Asus2", "Asus2"),
            ("As7/Ges", "A♭7/G♭"),
            ("Fis-7", "F♯m7"),
            ("F#m7b5/C", "F♯m7♭5/C"),
            ("n.c.", "N.C."),
        ] {
            let chord = ChordSymbol::parse(text);
            assert_eq!(chord.text(), name);
            assert_eq!(ChordSymbol::parse(&chord.text()), chord, "{text}");
        }
        assert!(ChordSymbol::parse("N.C.").is_silence());
        assert_eq!(ChordSymbol::parse("Cxyz").unknown, "xyz");
        assert!(ChordSymbol::parse("Cxyz").pitches().unwrap().is_empty());
        assert_eq!(ChordSymbol::parse("?").root, None);
    }
    #[test]
    fn transposing_keeps_the_structure() {
        let up = Transposition::new(1, 2);
        for (text, moved) in [
            ("Cmaj7", "Dmaj7"),
            ("F/A", "G/H"),
            ("Bbm7", "Cm7"),
            ("H", "C♯"),
        ] {
            let chord = ChordSymbol::parse(text).moved(up).unwrap();
            assert_eq!(chord.text(), moved);
        }
        let back = Transposition::new(-1, -2);
        let chord = ChordSymbol::parse("Db7").moved(up).unwrap();
        assert_eq!(chord.moved(back).unwrap().text(), "D♭7");
    }
}
