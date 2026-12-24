//! Tempoangaben in Worten, mit Notenwert oder als Verhältnis zweier Werte:
//! „Allegro“, „Andante 8=96“, „4.=60“, „4=4.“ und „Tempo primo“.

/// Übliche Tempi in Vierteln je Minute, das erste passende Wort zählt.
const USUAL: [(&str, u16); 24] = [
    ("grave", 40),
    ("largo", 50),
    ("lento", 52),
    ("larghetto", 63),
    ("adagio", 70),
    ("adagietto", 72),
    ("andante", 84),
    ("andantino", 90),
    ("maestoso", 88),
    ("moderato", 108),
    ("allegretto", 116),
    ("allegro", 132),
    ("vivace", 160),
    ("vivo", 160),
    ("presto", 180),
    ("prestissimo", 200),
    ("langsam", 60),
    ("ruhig", 72),
    ("gehend", 84),
    ("mäßig", 104),
    ("bewegt", 120),
    ("lebhaft", 140),
    ("schnell", 152),
    ("rasch", 152),
];

/// Notenwert als Bruchteil der Ganzen, etwa 4 mit Punkt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit {
    pub part: u8,
    pub dotted: bool,
}
impl Unit {
    fn parse(text: &str) -> Option<Self> {
        let (digits, dotted) = match text.strip_suffix('.') {
            Some(digits) => (digits, true),
            None => (text, false),
        };
        let part = digits.parse().ok()?;
        matches!(part, 1 | 2 | 4 | 8 | 16).then_some(Self { part, dotted })
    }
    /// Länge in Vierteln.
    #[must_use]
    pub fn quarters(self) -> f64 {
        4. / f64::from(self.part) * if self.dotted { 1.5 } else { 1. }
    }
    fn text(self) -> String {
        format!("{}{}", self.part, if self.dotted { "." } else { "" })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// Schläge je Minute.
    Rate(u16),
    /// Dauert künftig so lange wie der erste Wert bisher.
    Unit(Unit),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// Viertel je Minute.
    Rate(f64),
    /// Faktor auf das bisherige Tempo.
    Scale(f64),
    /// Zurück zum Tempo des Anfangs.
    Primo,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marking {
    pub words: String,
    pub equation: Option<(Unit, Goal)>,
}

/// Liest eine Angabe. Worte ohne übliches Tempo brauchen eine Zahl.
#[must_use]
pub fn parse(text: &str) -> Option<Marking> {
    const QUARTER: Unit = Unit {
        part: 4,
        dotted: false,
    };
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() || text.chars().count() > 60 || text.chars().any(char::is_control) {
        return None;
    }
    // Verläufe und Swing haben eigene Regeln.
    let first = text.split([' ', '.']).next().unwrap_or("").to_lowercase();
    if matches!(first.as_str(), "rit" | "accel" | "swing" | "gerade") {
        return None;
    }
    let split = |text: &str| -> (String, String) {
        match text.rsplit_once(' ') {
            Some((words, last)) => (words.to_owned(), last.to_owned()),
            None => (String::new(), text.to_owned()),
        }
    };
    let (words, equation) = if let Some((left, right)) = text.split_once('=') {
        let (words, unit) = split(left.trim());
        let unit = Unit::parse(&unit)?;
        let right = right.trim();
        let goal = match Unit::parse(right) {
            Some(unit) => Goal::Unit(unit),
            None => Goal::Rate(right.parse().ok()?),
        };
        (words, Some((unit, goal)))
    } else {
        let (words, last) = split(&text);
        match last.parse() {
            Ok(rate) if !words.is_empty() => (words, Some((QUARTER, Goal::Rate(rate)))),
            _ => (text, None),
        }
    };
    let marking = Marking { words, equation };
    match marking.change()? {
        Change::Rate(rate) if !(1. ..=1000.).contains(&rate) => None,
        _ => Some(marking),
    }
}
impl Marking {
    #[must_use]
    pub fn change(&self) -> Option<Change> {
        if let Some((unit, goal)) = self.equation {
            return Some(match goal {
                Goal::Rate(rate) => Change::Rate(f64::from(rate) * unit.quarters()),
                Goal::Unit(new) => Change::Scale(new.quarters() / unit.quarters()),
            });
        }
        let words = self.words.to_lowercase();
        if matches!(words.as_str(), "primo" | "tempo primo" | "tempo i") {
            return Some(Change::Primo);
        }
        let known = |word: &str| USUAL.iter().find(|u| u.0 == word);
        let found = words.split(|c: char| !c.is_alphabetic()).find_map(known)?;
        Some(Change::Rate(f64::from(found.1)))
    }
    /// Einheitliche Schreibweise, die [`parse`] wieder gleich liest.
    #[must_use]
    pub fn text(&self) -> String {
        let Some((unit, goal)) = self.equation else {
            return match self.change() {
                Some(Change::Primo) => "Tempo primo".into(),
                _ => self.words.clone(),
            };
        };
        let goal = match goal {
            Goal::Rate(rate) => rate.to_string(),
            Goal::Unit(unit) => unit.text(),
        };
        let gap = if self.words.is_empty() { "" } else { " " };
        format!("{}{gap}{}={goal}", self.words, unit.text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_values_and_ratios() {
        let rate = |text: &str| parse(text).and_then(|m| m.change());
        assert_eq!(rate("Allegro con brio"), Some(Change::Rate(132.)));
        assert_eq!(rate("Groovig 96"), Some(Change::Rate(96.)));
        assert_eq!(rate("4. = 60"), Some(Change::Rate(90.)));
        assert_eq!(rate("Schwungvoll 8=120"), Some(Change::Rate(60.)));
        assert_eq!(rate("4=4."), Some(Change::Scale(1.5)));
        assert_eq!(rate("Tempo Primo"), Some(Change::Primo));
        for wrong in [
            "",
            "Groovig",
            "4=",
            "3=60",
            "4=0",
            "1.=900",
            "96",
            "rit 90",
            "swing 16 55",
        ] {
            assert_eq!(rate(wrong), None, "{wrong}");
        }
        for text in ["Allegro", "Groovig 4=96", "4.=60", "4=4.", "Tempo primo"] {
            assert_eq!(parse(text).unwrap().text(), text);
        }
    }
}
