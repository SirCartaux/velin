//! Schreibweise der Akkordsymbole: ein Stück schreibt gleiche Akkorde immer
//! gleich, ob mit Wort, Buchstabe oder Zeichen.
use super::{fonts, place, *};
use velin_notation::{ChordSymbol, Quality, Spelling};

/// Höchste Nummer je Einstellung.
const MOST: [u8; 8] = [4, 6, 4, 2, 3, 2, 2, 1];

/// Gewählte Schreibweisen, 0 lässt jedes Symbol, wie es getippt wurde.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Look {
    /// Dur: nichts, maj, M oder das Dreieck.
    major: u8,
    /// Große Septime: maj, ma, M, Dreieck, Dreieck ohne 7 oder j.
    seventh: u8,
    /// Moll: m, −, mi oder min.
    minor: u8,
    /// Vermindert: dim oder °.
    diminished: u8,
    /// Halbvermindert: m7♭5, ø oder ø7.
    half: u8,
    /// Übermäßig: aug oder +.
    augmented: u8,
    /// Zusatz auf der Zeile, hochgestellt oder nur die Zahl hochgestellt.
    place: u8,
    /// Grotesk oder die Schrift des Blatts.
    face: u8,
}
impl Look {
    fn all(self) -> [u8; 8] {
        [
            self.major,
            self.seventh,
            self.minor,
            self.diminished,
            self.half,
            self.augmented,
            self.place,
            self.face,
        ]
    }
    pub(super) fn read(text: &str) -> Self {
        let own: Self = serde_json::from_str(text).unwrap_or_default();
        let fits = own.all().iter().zip(MOST).all(|(own, most)| *own <= most);
        if fits { own } else { Self::default() }
    }
}
/// Änderung einzelner Einstellungen, was fehlt, bleibt.
#[derive(Deserialize)]
pub(super) struct Wish(serde_json::Map<String, Value>);
impl Wish {
    /// Einstellungen eines neuen Stücks.
    pub(super) fn apply(&self, session: &mut DocumentSession) -> Result<()> {
        let old = place::chords(session.document());
        let mut all = serde_json::to_value(old)?;
        // Der bekannte Stand der Oberfläche gehört nicht zur Schreibweise.
        for (key, value) in self.0.iter().filter(|e| e.0 != "since") {
            let known = all
                .get_mut(key)
                .ok_or("Diese Schreibweise gibt es nicht.")?;
            known.clone_from(value);
        }
        let new: Look = serde_json::from_value(all)?;
        if Look::read(&serde_json::to_string(&new)?) != new {
            return Err("Diese Schreibweise gibt es nicht.".into());
        }
        place::spell(session, new)
    }
}

thread_local! {
    /// Schreibweise des Stücks, das gerade gesetzt wird.
    static NOW: std::cell::Cell<Look> = const { std::cell::Cell::new(Look {
        major: 0, seventh: 0, minor: 0, diminished: 0, half: 0, augmented: 0, place: 0, face: 0,
    }) };
}
pub(super) fn choose(look: Look) {
    NOW.set(look);
}

const DELTA: char = '\u{e873}';
const CIRCLE: char = '\u{e870}';
const HALF: char = '\u{e871}';
const PLUS: char = '\u{e872}';
/// Zeichen aus der Notenschrift mit ihrer Breite in Tausendsteln und der
/// Größe neben Buchstaben derselben Zeile.
const SIGNS: [(char, f64, f64); 4] = [
    (DELTA, 559., 1.4),
    (CIRCLE, 473., 1.3),
    (HALF, 474., 1.3),
    (PLUS, 395., 1.4),
];

/// Zeichen für das Geschlecht samt Zahl.
fn sign(look: Look, own: &Spelling) -> (String, String) {
    let number = own.number.clone();
    let typed = |text: &str| -> String {
        match text {
            "Δ" => DELTA.into(),
            "°" | "o" => CIRCLE.into(),
            "ø" => HALF.into(),
            "+" => PLUS.into(),
            "-" => "m".into(),
            _ => text.into(),
        }
    };
    let pick = |list: &[&str], choice: u8| -> String {
        match choice.checked_sub(1) {
            Some(i) => typed(list[usize::from(i)]),
            None => typed(&own.typed),
        }
    };
    let minor = |own: &str| match look.minor {
        1 => "m".to_owned(),
        2 => "−".to_owned(),
        3 => "mi".to_owned(),
        4 => "min".to_owned(),
        _ => typed(own),
    };
    let sevenths = ["maj", "ma", "M", "Δ", "Δ", "j"];
    match own.quality {
        Quality::Major if number.is_empty() && own.words.is_empty() && own.altered.is_empty() => {
            (pick(&["", "maj", "M", "Δ"], look.major), number)
        }
        Quality::Major => (String::new(), number),
        Quality::MajorSeventh => {
            let sign = pick(&sevenths, look.seventh);
            // Steht das Dreieck schon für Dur, bleibt die 7 zur Unterscheidung.
            let bare = look.seventh == 5 && look.major != 4;
            let number = match number.as_str() {
                "7" if bare => String::new(),
                "" if !bare && (look.seventh > 0 || look.major == 4) => "7".to_owned(),
                _ => number,
            };
            (sign, number)
        }
        Quality::Minor => (minor(&own.typed), number),
        Quality::MinorMajor => {
            let choice = usize::from(look.seventh.max(1) - 1);
            let second = typed(sevenths[choice]);
            let bare = look.seventh == 5 && number == "7";
            let number = if bare { "" } else { &number };
            (minor(&own.typed), format!("({second}{number})"))
        }
        Quality::Diminished => (pick(&["dim", "°"], look.diminished), number),
        Quality::HalfDiminished => match (look.half, own.typed.as_str()) {
            (2, _) | (0, "ø") => (HALF.into(), String::new()),
            (3, _) => (HALF.into(), number),
            (_, "ø") => (minor("m"), format!("{number}♭5")),
            (_, typed) => (minor(typed), format!("{number}♭5")),
        },
        Quality::Augmented => (pick(&["aug", "+"], look.augmented), number),
    }
}

/// Setzt Grundton, Zusatz und Bass ab `x` und liefert die Breite.
pub(super) fn draw(parts: [&str; 3], (x, y): (f64, f64), size: f64) -> (fonts::Runs, f64) {
    let look = NOW.get();
    let style = match look.face {
        0 => fonts::Style::Sans,
        _ => fonts::Style::Roman,
    };
    let mut runs = fonts::Runs::default();
    let mut end = runs.add(parts[0], (x, y), size, style);
    let text = |runs: &mut fonts::Runs, own: &str, (mut at, y): (f64, f64), size: f64| {
        let mut plain = String::new();
        for c in own.chars() {
            if let Some((_, wide, grown)) = SIGNS.iter().find(|s| s.0 == c) {
                at = runs.add(&std::mem::take(&mut plain), (at, y), size, style);
                runs.glyph(c, (at + 0.05 * size, y), grown * size);
                at += (wide * grown / 1000. + 0.12) * size;
            } else {
                plain.push(c);
            }
        }
        runs.add(&plain, (at, y), size, style)
    };
    let suffix = parts[1];
    match Spelling::read(suffix).filter(|_| !parts[0].is_empty()) {
        _ if suffix.is_empty() && look.major < 2 => {}
        None => end = text(&mut runs, suffix, (end, y), size),
        Some(own) => {
            let (sign, number) = sign(look, &own);
            let small = 0.78 * size;
            let lift = 0.3 * size;
            let (first, second) = match look.place {
                0 => ((small, 0.), (small, 0.)),
                1 => ((0.74 * size, lift), (0.74 * size, lift)),
                _ => ((small, 0.), (0.66 * size, lift)),
            };
            // Nach einem Vorzeichen braucht der Zusatz etwas Luft.
            end += 0.04 * size;
            end = text(&mut runs, &sign, (end, y - first.1), first.0);
            end = text(&mut runs, &number, (end, y - second.1), second.0);
            for word in &own.words {
                end = text(&mut runs, word, (end + 0.06 * size, y - second.1), second.0);
            }
            let bare = sign.is_empty() && number.is_empty() && own.words.is_empty();
            match own.altered.as_slice() {
                [] => {}
                [one] if !bare => end = text(&mut runs, one, (end, y - second.1), second.0),
                [one] => {
                    let one = format!("({one})");
                    end = text(&mut runs, &one, (end, y - second.1), second.0);
                }
                all => end = stack(&mut runs, all, (end + 0.04 * size, y), size, style),
            }
        }
    }
    if !parts[2].is_empty() {
        end = runs.add(
            &format!("/{}", parts[2]),
            (end + 0.04 * size, y),
            0.94 * size,
            style,
        );
    }
    (runs, end - x)
}
/// Mehrere Alterationen stehen übereinander in einer Klammer.
fn stack(
    runs: &mut fonts::Runs,
    all: &[String],
    (x, y): (f64, f64),
    size: f64,
    style: fonts::Style,
) -> f64 {
    let own = 0.62 * size;
    let line = 0.6 * size;
    let high = line * all.len() as f64;
    // Mittig zur Höhe des Grundtons, aber nie weit unter die Zeile.
    let foot = (0.36 * size - high / 2.).max(-0.18 * size);
    let brace = 1.02 * high;
    let base = y - foot - 0.2 * brace;
    let from = runs.add("(", (x, base), brace, style);
    let mut end = from;
    for (i, text) in all.iter().rev().enumerate() {
        let at = y - foot - 0.09 * size - i as f64 * line;
        end = end.max(runs.add(text, (from, at), own, style));
    }
    runs.add(")", (end + 0.03 * size, base), brace, style)
}
/// Art eines Zusatzes für die Eigenschaften.
pub(super) fn quality(suffix: &str) -> &'static str {
    match Spelling::read(suffix).map(|s| s.quality) {
        Some(Quality::Major) => "major",
        Some(Quality::MajorSeventh | Quality::MinorMajor) => "seventh",
        Some(Quality::Minor) => "minor",
        Some(Quality::Diminished) => "diminished",
        Some(Quality::HalfDiminished) => "half",
        Some(Quality::Augmented) => "augmented",
        None => "",
    }
}
/// Lesbarer Text eines Symbols in der gewählten Schreibweise.
pub(super) fn spoken(symbol: &ChordSymbol) -> String {
    let name = |t: Option<velin_notation::Tone>| t.map_or(String::new(), |t| t.name());
    let root = name(symbol.root);
    let own = Spelling::read(&symbol.suffix).filter(|_| !root.is_empty());
    let Some(own) = own else { return symbol.text() };
    let (sign, number) = sign(NOW.get(), &own);
    let shown = format!(
        "{sign}{number}{}{}",
        own.words.join(""),
        own.altered.join("")
    );
    let shown = [(DELTA, "△"), (CIRCLE, "°"), (HALF, "ø"), (PLUS, "+")]
        .iter()
        .fold(shown, |text, (from, to)| text.replace(*from, to));
    let bass = symbol
        .bass
        .map_or(String::new(), |b| format!("/{}", b.name()));
    format!("{root}{shown}{bass}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn write(e: &mut Editor, text: &str) {
        ok(
            e,
            json!({"op":"text","kind":"chord","staff":0,"slot":0,"text":text}),
        );
    }
    fn shown(e: &mut Editor) -> String {
        ok(e, json!({"op":"state"}))["marks"][0]["shown"]
            .as_str()
            .unwrap()
            .to_owned()
    }
    /// Texte und Notenzeichen eines Symbols mit Lage und Größe.
    fn runs(e: &mut Editor) -> Vec<(f64, f64, f64, String)> {
        let state = ok(e, json!({"op":"state"}));
        let list = state["marks"][0]["runs"].as_array().unwrap();
        let read = |r: &Value| {
            let number = |i: usize| r[i].as_f64().unwrap();
            let text = r[3].as_str().unwrap().to_owned();
            (number(0), number(1), number(2), text)
        };
        list.iter().map(read).collect()
    }
    #[test]
    fn a_piece_spells_its_chords_one_way() {
        let mut e = Editor::new().unwrap();
        let cases: &[(&str, Value, &str)] = &[
            ("Cmaj7", json!({}), "Cmaj7"),
            ("CΔ7", json!({}), "C△7"),
            ("Cmaj7", json!({"seventh":4}), "C△7"),
            ("Cmaj7", json!({"seventh":5}), "C△"),
            ("C", json!({"major":4}), "C△"),
            // Bedeutet das Dreieck schon Dur, zeigt die Septime ihre Zahl.
            ("Cmaj7", json!({}), "C△7"),
            ("C6", json!({}), "C6"),
            ("Cmaj9", json!({"seventh":1,"major":0}), "Cmaj9"),
            ("CΔ", json!({}), "Cmaj7"),
            ("Am7", json!({"minor":2}), "A−7"),
            ("Ammaj7", json!({}), "A−(maj7)"),
            ("Am7b5", json!({}), "A−7♭5"),
            ("Am7b5", json!({"half":2}), "Aø"),
            ("Adim7", json!({"diminished":2}), "A°7"),
            ("C+", json!({"augmented":1}), "Caug"),
            ("C7(b9,#11)/E", json!({}), "C7♭9♯11/E"),
            ("Csus", json!({}), "Csus4"),
        ];
        for (text, change, wanted) in cases {
            write(&mut e, text);
            if change.as_object().is_some_and(|c| !c.is_empty()) {
                let mut change = change.clone();
                change["op"] = "chords".into();
                change["since"] = 0.into();
                ok(&mut e, change);
            }
            assert_eq!(shown(&mut e), *wanted, "{text}");
        }
        // Gespeichert und zu lesen bleibt, was getippt wurde.
        write(&mut e, "Am7");
        let state = ok(&mut e, json!({"op":"state"}));
        assert_eq!(state["marks"][0]["value"], "Am7");
        assert_eq!(state["frame"]["page"]["chords"]["minor"], 2);
        ok(&mut e, json!({"op":"undo"}));
        for wrong in [json!({"minor":9}), json!({"farbe":1}), json!({"minor":"m"})] {
            let mut wrong = wrong;
            wrong["op"] = "chords".into();
            assert!(e.request(wrong.to_string().as_bytes())["error"].is_string());
        }
        // Ein neues Stück beginnt mit der gemerkten Schreibweise.
        ok(
            &mut e,
            json!({"op":"create","count":4,"meter":"4/4","title":"Neu","ensemble":["piano"],
                "chords":{"minor":2,"seventh":4}}),
        );
        write(&mut e, "Dm7");
        assert_eq!(shown(&mut e), "D−7");
    }
    #[test]
    fn symbols_stand_on_the_line_with_stacked_alterations() {
        let mut e = Editor::new().unwrap();
        write(&mut e, "Cm7");
        let own = runs(&mut e);
        assert_eq!(own[0].3, "C");
        assert!(own[1..].iter().all(|r| r.1 == own[0].1 && r.2 < own[0].2));
        ok(&mut e, json!({"op":"chords","place":2}));
        let own = runs(&mut e);
        assert_eq!(own[1].1, own[0].1);
        assert!(own[2].1 < own[0].1);
        ok(&mut e, json!({"op":"chords","place":0}));
        write(&mut e, "C7(b9,#11)");
        let own = runs(&mut e);
        let at = |text: &str| own.iter().find(|r| r.3 == text).unwrap();
        // Beide Stufen beginnen untereinander in einer gemeinsamen Klammer.
        assert!(at("9").1 < at("11").1);
        assert!(at("(").0 < at("9").0 && at(")").0 > at("11").0);
    }
}
