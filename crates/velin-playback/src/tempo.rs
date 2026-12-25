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

/// Worte, die langsamer machen, danach die, die schneller machen.
const SLOWER: [&str; 24] = [
    "rit",
    "ritard",
    "ritardando",
    "riten",
    "ritenuto",
    "rall",
    "rallent",
    "rallentando",
    "allarg",
    "allargando",
    "largando",
    "slent",
    "slentando",
    "calando",
    "morendo",
    "smorz",
    "smorzando",
    "langsamer",
    "verlangsamen",
    "verlangsamend",
    "breiter",
    "zurückhalten",
    "zurückhaltend",
    "verbreiternd",
];
const FASTER: [&str; 13] = [
    "accel",
    "accelerando",
    "string",
    "stringendo",
    "affrett",
    "affrettando",
    "incalzando",
    "schneller",
    "beschleunigen",
    "beschleunigend",
    "drängend",
    "eilend",
    "vorwärts",
];
/// Begleitende Worte ohne eigene Richtung.
const AROUND: [&str; 21] = [
    "poco",
    "a",
    "molto",
    "più",
    "piu",
    "sempre",
    "subito",
    "un",
    "e",
    "assai",
    "al",
    "fine",
    "allmählich",
    "etwas",
    "sehr",
    "immer",
    "ein",
    "wenig",
    "nach",
    "werden",
    "werdend",
];
/// Kürzel, die im Druck einen Punkt tragen.
const SHORT: [&str; 11] = [
    "rit", "ritard", "riten", "rall", "rallent", "allarg", "slent", "smorz", "accel", "string",
    "affrett",
];

/// Allmähliche Änderung wie „rit.“ oder „poco a poco accel. 140“.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gradual {
    pub words: String,
    /// Wird schneller statt langsamer.
    pub up: bool,
    /// Zieltempo in Vierteln je Minute, sonst folgt es aus den Worten.
    pub goal: Option<u16>,
    /// Tempo am Ende in Prozent des Anfangs, statt eines Zieltempos.
    pub share: Option<u16>,
}
/// Liest eine allmähliche Änderung. Andere Texte ergeben nichts.
#[must_use]
pub fn gradual(text: &str) -> Option<Gradual> {
    if text.chars().count() > 60 || text.chars().any(char::is_control) {
        return None;
    }
    let mut parts: Vec<&str> = text.split_whitespace().collect();
    let last = *parts.last()?;
    let (mut goal, mut share) = (None, None);
    if let Some(own) = last.strip_suffix('%') {
        parts.pop();
        let own = if own.is_empty() { parts.pop()? } else { own };
        share = Some(own.parse().ok().filter(|s| (10..=400).contains(s))?);
    } else if let Ok(own) = last.parse::<u16>() {
        parts.pop();
        goal = Some(own).filter(|g| (1..=1000).contains(g));
        goal?;
    }
    let mut up = None;
    let mut words = Vec::with_capacity(parts.len());
    for part in parts {
        let bare = part.trim_end_matches('.');
        let lower = bare.to_lowercase();
        let own = lower.as_str();
        match (SLOWER.contains(&own), FASTER.contains(&own)) {
            (true, _) if up != Some(true) => up = Some(false),
            (_, true) if up != Some(false) => up = Some(true),
            (false, false) if AROUND.contains(&own) => {}
            _ => return None,
        }
        words.push(match SHORT.contains(&own) {
            true => format!("{bare}."),
            false => part.to_owned(),
        });
    }
    Some(Gradual {
        words: words.join(" "),
        up: up?,
        goal,
        share,
    })
}
impl Gradual {
    /// Einheitliche Schreibweise, die [`gradual`] wieder gleich liest.
    #[must_use]
    pub fn text(&self) -> String {
        match (self.goal, self.share) {
            (Some(goal), _) => format!("{} {goal}", self.words),
            (None, Some(share)) => format!("{} {share}%", self.words),
            (None, None) => self.words.clone(),
        }
    }
    /// Faktor auf das bisherige Tempo, wenn kein Ziel genannt ist.
    #[must_use]
    pub fn factor(&self) -> f64 {
        if let Some(share) = self.share {
            return f64::from(share) / 100.;
        }
        let words = self.words.to_lowercase();
        let has = |own: &[&str]| words.split(' ').any(|w| own.contains(&w));
        let slight = has(&["poco", "etwas", "wenig"]) && !words.contains("poco a poco");
        match (self.up, has(&["molto", "sehr", "assai"]), slight) {
            (false, true, _) => 0.6,
            (false, _, true) => 0.88,
            (false, ..) => 0.75,
            (true, true, _) => 1.6,
            (true, _, true) => 1.15,
            (true, ..) => 1.33,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradual_words_and_goals() {
        let own = |text: &str| gradual(text).map(|g| (g.text(), g.up, g.factor()));
        assert_eq!(own("rit"), Some(("rit.".into(), false, 0.75)));
        assert_eq!(
            own("Molto rall. 60"),
            Some(("Molto rall. 60".into(), false, 0.6))
        );
        assert_eq!(
            own("poco a poco accel"),
            Some(("poco a poco accel.".into(), true, 1.33))
        );
        assert_eq!(
            own("poco ritardando"),
            Some(("poco ritardando".into(), false, 0.88))
        );
        assert_eq!(
            own("allmählich schneller werden"),
            Some(("allmählich schneller werden".into(), true, 1.33))
        );
        for wrong in [
            "",
            "poco",
            "a tempo",
            "90",
            "rit 0",
            "rit 2000",
            "rit accel",
            "rit Allegro",
            "Andante",
        ] {
            assert_eq!(own(wrong), None, "{wrong}");
        }
        for text in [
            "rit.",
            "rall. 80%",
            "poco rit. 90",
            "Stringendo",
            "a poco rall.",
        ] {
            assert_eq!(gradual(text).unwrap().text(), text);
        }
    }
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
