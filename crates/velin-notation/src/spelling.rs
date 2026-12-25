//! Zerlegt den Zusatz eines Akkordsymbols in Zeichen, Zahl und Alterationen,
//! damit jeder Teil nach der gewählten Schreibweise gesetzt werden kann.
use crate::ChordSymbol;

/// Geschlecht eines Akkords, für das es mehrere Schreibweisen gibt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Quality {
    /// Durdreiklang, auch mit Sexte oder kleiner Septime.
    Major,
    /// Mit großer Septime.
    MajorSeventh,
    /// Kleine Terz.
    Minor,
    /// Kleine Terz und große Septime.
    MinorMajor,
    /// Kleine Terz und verminderte Quinte.
    Diminished,
    /// Dazu die kleine Septime.
    HalfDiminished,
    /// Übermäßige Quinte.
    Augmented,
}

/// Ein Zusatz in seinen Teilen.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Spelling {
    /// Geschlecht des Akkords.
    pub quality: Quality,
    /// Das Zeichen dafür, wie es eingegeben wurde.
    pub typed: String,
    /// Zahl dahinter, etwa 7, 6/9 oder 13.
    pub number: String,
    /// Wörter wie sus4, add9 oder no5.
    pub words: Vec<String>,
    /// Veränderte Stufen wie ♭9.
    pub altered: Vec<String>,
}

fn take(rest: &mut &str, names: &[&'static str]) -> Option<&'static str> {
    let found = names.iter().find(|n| rest.starts_with(**n))?;
    *rest = &rest[found.len()..];
    Some(found)
}
fn digits(rest: &mut &str) -> String {
    let count = match rest.starts_with('1') {
        true => 2,
        false => 1,
    };
    let (own, after) = rest.split_at(count.min(rest.len()));
    *rest = after;
    own.to_owned()
}

impl Spelling {
    /// Liest den Zusatz eines Symbols, `None` bei allem, was
    /// [`ChordSymbol`] nicht versteht.
    #[must_use]
    pub fn read(suffix: &str) -> Option<Self> {
        if !ChordSymbol::parse(&format!("C{suffix}")).unknown.is_empty() {
            return None;
        }
        let text = suffix.replace('b', "♭").replace('#', "♯");
        let text = text.replace(['(', ')', ',', ' '], "");
        let text = text.replace(['−', '–'], "-").replace("6/9", "69");
        let mut rest = text.as_str();
        let major = &["maj", "Maj", "ma", "Ma", "M", "j", "Δ"];
        let mut own = Self {
            quality: Quality::Major,
            typed: String::new(),
            number: String::new(),
            words: Vec::new(),
            altered: Vec::new(),
        };
        let mut sign = "";
        if let Some(found) = take(&mut rest, major) {
            sign = found;
            let seventh = found == "Δ" || rest.starts_with(['7', '9', '1']);
            if seventh {
                own.quality = Quality::MajorSeventh;
            }
        } else if let Some(found) = take(&mut rest, &["dim", "°", "o"]) {
            sign = found;
            own.quality = Quality::Diminished;
        } else if let Some(found) = take(&mut rest, &["ø"]) {
            sign = found;
            own.quality = Quality::HalfDiminished;
        } else if let Some(found) = take(&mut rest, &["aug", "+"]) {
            sign = found;
            own.quality = Quality::Augmented;
        } else if let Some(found) = take(&mut rest, &["min", "moll", "mi", "m", "-"]) {
            sign = found;
            own.quality = Quality::Minor;
            if take(&mut rest, major).is_some() {
                own.quality = Quality::MinorMajor;
            }
        } else {
            take(&mut rest, &["dur"]);
        }
        own.typed = sign.to_owned();
        if let Some(number) = take(&mut rest, &["13", "11", "69", "9", "7", "6", "5"]) {
            own.number = number.replace("69", "6/9");
        }
        while !rest.is_empty() {
            if let Some(word) = take(&mut rest, &["sus2", "sus4", "sus"]) {
                let word = if word == "sus" { "sus4" } else { word };
                own.words.push(word.to_owned());
            } else if take(&mut rest, &["maj7", "Maj7", "M7", "j7"]).is_some() {
                own.words.push("maj7".to_owned());
            } else if let Some(word) = take(&mut rest, &["add", "omit", "no"]) {
                own.words.push(format!("{word}{}", digits(&mut rest)));
            } else {
                let up = rest.starts_with(['♯', '+']);
                rest = rest.trim_start_matches(['♯', '♭', '+', '-']);
                let sign = if up { "♯" } else { "♭" };
                own.altered.push(format!("{sign}{}", digits(&mut rest)));
            }
        }
        let half = own.altered.iter().position(|a| a == "♭5");
        if let (Quality::Minor, "7", Some(at)) = (own.quality, own.number.as_str(), half) {
            own.quality = Quality::HalfDiminished;
            own.altered.remove(at);
        }
        if own.quality == Quality::HalfDiminished {
            own.number = "7".to_owned();
        }
        Some(own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn suffixes_fall_into_their_parts() {
        use Quality::*;
        type Case = (
            &'static str,
            Quality,
            &'static str,
            &'static str,
            &'static [&'static str],
            &'static [&'static str],
        );
        let cases: &[Case] = &[
            ("", Major, "", "", &[], &[]),
            ("maj", Major, "maj", "", &[], &[]),
            ("7", Major, "", "7", &[], &[]),
            ("6/9", Major, "", "6/9", &[], &[]),
            ("maj7", MajorSeventh, "maj", "7", &[], &[]),
            ("Δ", MajorSeventh, "Δ", "", &[], &[]),
            ("Δ7", MajorSeventh, "Δ", "7", &[], &[]),
            ("m", Minor, "m", "", &[], &[]),
            ("-7", Minor, "-", "7", &[], &[]),
            ("mMaj7", MinorMajor, "m", "7", &[], &[]),
            ("°7", Diminished, "°", "7", &[], &[]),
            ("m7♭5", HalfDiminished, "m", "7", &[], &[]),
            ("ø", HalfDiminished, "ø", "7", &[], &[]),
            ("+", Augmented, "+", "", &[], &[]),
            ("7(♭9,♯11)", Major, "", "7", &[], &["♭9", "♯11"]),
            ("7b9#11", Major, "", "7", &[], &["♭9", "♯11"]),
            ("7-9", Major, "", "7", &[], &["♭9"]),
            ("sus", Major, "", "", &["sus4"], &[]),
            ("sus2", Major, "", "", &["sus2"], &[]),
            ("7sus4", Major, "", "7", &["sus4"], &[]),
            ("add9", Major, "", "", &["add9"], &[]),
            ("m7add11no5", Minor, "m", "7", &["add11", "no5"], &[]),
        ];
        for (text, quality, typed, number, words, altered) in cases {
            let own = Spelling::read(text).unwrap();
            assert_eq!(own.quality, *quality, "{text}");
            assert_eq!((own.typed.as_str(), own.number.as_str()), (*typed, *number));
            assert_eq!((own.words, own.altered), (list(words), list(altered)));
        }
        assert_eq!(Spelling::read("7xyz"), None);
    }
    fn list(own: &[&str]) -> Vec<String> {
        own.iter().map(|o| (*o).to_owned()).collect()
    }
}
