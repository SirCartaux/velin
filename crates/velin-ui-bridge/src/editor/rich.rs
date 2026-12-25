//! Auszeichnung in Texten: `*kursiv*`, `**fett**`, `__unterstrichen__`,
//! `^hoch^` und Zeichen der Musikschrift wie `{viertel}`, auf Wunsch mit Größe `{segno 150}`. Der
//! Text bleibt eine schlichte Zeichenkette und lässt sich so kopieren.
use super::*;
use fonts::{Runs, Style};
use symbols::Symbol;

/// Zeilenabstand als Vielfaches der Schriftgröße.
pub(super) const LEADING: f64 = 1.25;
/// Größe eines Musikzeichens gegenüber der Schrift daneben.
const MUSIC: f64 = 1.35;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Look {
    pub(super) italic: bool,
    pub(super) bold: bool,
    pub(super) raised: bool,
    pub(super) lined: bool,
}
impl Look {
    const fn of(style: Style) -> Self {
        Self {
            italic: matches!(style, Style::Italic | Style::Slanted),
            bold: matches!(style, Style::Bold | Style::Slanted),
            raised: false,
            lined: false,
        }
    }
    const fn style(self) -> Style {
        match (self.italic, self.bold) {
            (true, true) => Style::Slanted,
            (true, false) => Style::Italic,
            (false, true) => Style::Bold,
            (false, false) => Style::Roman,
        }
    }
}
pub(super) enum Piece<'a> {
    Text(&'a str, Look),
    /// Zeichen und Größe in Prozent.
    Symbol(&'static Symbol, u16, Look),
}

/// Ende einer Auszeichnung. Sie umschließt Text ohne Leerraum am Rand.
fn closing(inner: &str, mark: &str) -> Option<usize> {
    let mut at = 0;
    while let Some(c) = inner[at..].chars().next() {
        if mark == "*" && inner[at..].starts_with("**") {
            at += 2;
            continue;
        }
        if inner[at..].starts_with(mark) {
            // In „***x***“ schließt das erste Sternchen den inneren Schnitt.
            let single = inner[..at].replace("**", "").matches('*').count();
            if mark == "**" && single % 2 == 1 && inner[at..].starts_with("***") {
                at += 1;
            }
            let own = &inner[..at];
            return (!own.is_empty() && own.trim() == own).then_some(at);
        }
        at += c.len_utf8();
    }
    None
}
fn symbol(inner: &str) -> Option<(&'static Symbol, u16)> {
    if let Some(own) = symbols::named(inner) {
        return Some((own, 100));
    }
    let (name, size) = inner.trim().rsplit_once(' ')?;
    let size = size.trim_end_matches('%').parse().ok()?;
    (25..=400).contains(&size).then_some(())?;
    symbols::named(name).map(|s| (s, size))
}
fn walk<'a>(text: &'a str, look: Look, out: &mut Vec<Piece<'a>>) {
    let (mut from, mut at) = (0, 0);
    'next: while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        let flush = |to: usize, out: &mut Vec<Piece<'a>>| {
            if from < to {
                out.push(Piece::Text(&text[from..to], look));
            }
        };
        for (mark, own) in [
            (
                "**",
                Look {
                    bold: !look.bold,
                    ..look
                },
            ),
            (
                "*",
                Look {
                    italic: !look.italic,
                    ..look
                },
            ),
            (
                "^",
                Look {
                    raised: true,
                    ..look
                },
            ),
            (
                "__",
                Look {
                    lined: true,
                    ..look
                },
            ),
        ] {
            let Some(inner) = rest.strip_prefix(mark) else {
                continue;
            };
            if let Some(end) = closing(inner, mark) {
                flush(at, out);
                walk(&inner[..end], own, out);
                at += 2 * mark.len() + end;
                from = at;
                continue 'next;
            }
            // Ein offenes „**“ ist nicht der Beginn zweier „*“.
            at += mark.len();
            continue 'next;
        }
        if let Some(end) = rest.find('}').filter(|_| c == '{')
            && let Some((own, size)) = symbol(&rest[1..end])
        {
            flush(at, out);
            out.push(Piece::Symbol(own, size, look));
            at += end + 1;
            from = at;
            continue;
        }
        at += c.len_utf8();
    }
    if from < text.len() {
        out.push(Piece::Text(&text[from..], look));
    }
}
/// Zerlegt eine Zeile.
pub(super) fn pieces(text: &str, base: Style) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    walk(text, Look::of(base), &mut out);
    out
}
/// Setzt eine Zeile und liefert ihr Ende.
pub(super) fn line(runs: &mut Runs, text: &str, (x, y): (f64, f64), size: f64, base: Style) -> f64 {
    let mut x = x;
    for piece in pieces(text, base) {
        let look = match piece {
            Piece::Text(_, look) | Piece::Symbol(.., look) => look,
        };
        let (start, base_line, full) = (x, y, size);
        let (y, size) = if look.raised {
            (y - 0.36 * size, 0.65 * size)
        } else {
            (y, size)
        };
        x = match piece {
            Piece::Text(text, _) => runs.add(text, (x, y), size, look.style()),
            Piece::Symbol(own, percent, _) => {
                let em = MUSIC * size * f64::from(percent) / 100.;
                let glyph = own.glyph.to_string();
                let from = x - f64::from(own.left.min(0)) / 1000. * em;
                runs.0.push(json!([from, y, em, glyph, Style::Music as u8]));
                from + f64::from(own.right) / 1000. * em + 0.08 * size
            }
        };
        if look.lined {
            underline(runs, (start, base_line), x - start, full);
        }
    }
    x
}
/// Eine Linie aus Unterstrichen, die lückenlos aneinanderstoßen. So bleibt
/// sie in jeder Ausgabe schlichter Text derselben Schrift.
fn underline(runs: &mut Runs, (x, y): (f64, f64), wide: f64, size: f64) {
    let one = fonts::width("_", size, Style::Roman);
    if one <= 0. || wide <= 0. {
        return;
    }
    let count = (wide / one).ceil().max(1.);
    let own = size * wide / (one * count);
    let text = "_".repeat(count as usize);
    runs.0.push(json!([x, y, own, text, Style::Roman as u8]));
}
pub(super) fn width(text: &str, size: f64, base: Style) -> f64 {
    let line = |text| line(&mut Runs::default(), text, (0., 0.), size, base);
    text.split('\n').map(line).fold(0., f64::max)
}
/// Höhe aller Zeilen nach der ersten.
pub(super) fn drop(text: &str, size: f64) -> f64 {
    text.matches('\n').count() as f64 * LEADING * size
}
/// Setzt alle Zeilen untereinander, die erste auf `y`.
pub(super) fn block(text: &str, (x, y): (f64, f64), size: f64, base: Style) -> Runs {
    let mut runs = Runs::default();
    for (i, own) in text.split('\n').enumerate() {
        line(
            &mut runs,
            own,
            (x, y + i as f64 * LEADING * size),
            size,
            base,
        );
    }
    runs
}

/// Ersetzt gerade Anführungszeichen durch typografische der gewählten
/// Sprache. Ein Apostroph bleibt ein Apostroph.
pub(super) fn quotes(text: &str) -> String {
    let (open, close) = if velin_notation::english_names() {
        ('“', '”')
    } else {
        ('„', '“')
    };
    let mut before = ' ';
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let starts = before.is_whitespace() || "([{*^–-/".contains(before);
        out.push(match c {
            '"' if starts => open,
            '"' => close,
            '\'' => '’',
            _ => c,
        });
        // Ein Sternchen nach einem Wort schließt eine Auszeichnung.
        if !(c == '*' && !starts) {
            before = c;
        }
    }
    out
}

/// Zeichen von SMuFL, wie MusicXML sie nennt, zu denen Vélin ein Bild hat.
const NAMES: [(&str, &str); 19] = [
    ("ganze", "metNoteWhole"),
    ("halbe", "metNoteHalfUp"),
    ("viertel", "metNoteQuarterUp"),
    ("achtel", "metNote8thUp"),
    ("sechzehntel", "metNote16thUp"),
    ("zweiunddreißigstel", "metNote32ndUp"),
    ("punkt", "metAugmentationDot"),
    ("be", "accidentalFlat"),
    ("auflösung", "accidentalNatural"),
    ("kreuz", "accidentalSharp"),
    ("segno", "segno"),
    ("coda", "coda"),
    ("fermate", "fermataAbove"),
    ("p", "dynamicPiano"),
    ("m", "dynamicMezzo"),
    ("f", "dynamicForte"),
    ("triller", "ornamentTrill"),
    ("abstrich", "stringsDownBow"),
    ("aufstrich", "stringsUpBow"),
];
/// Name eines Zeichens in einer MusicXML-Datei. Ohne Eintrag in der Liste
/// steht dort der Codepunkt.
pub(super) fn smufl(own: &Symbol) -> String {
    let known = NAMES.iter().find(|n| n.0 == own.name);
    known.map_or_else(
        || format!("uni{:04X}", own.glyph as u32),
        |n| n.1.to_owned(),
    )
}
pub(super) fn from_smufl(name: &str) -> Option<&'static Symbol> {
    if let Some(known) = NAMES.iter().find(|n| n.1 == name) {
        return symbols::named(known.0);
    }
    let code = u32::from_str_radix(name.strip_prefix("uni")?, 16).ok()?;
    symbols::with(char::from_u32(code)?)
}
/// Schreibt einen Text als `words` und `symbol`.
pub(super) fn export(text: &str, base: Style) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for (i, line) in text.split('\n').enumerate() {
        let lead = if i > 0 { "\n" } else { "" };
        let all = pieces(line, base);
        if all.is_empty() && i > 0 {
            out.push_str("<words xml:space=\"preserve\">\n</words>");
        }
        for (k, piece) in all.into_iter().enumerate() {
            let lead = if k == 0 { lead } else { "" };
            match piece {
                Piece::Text(text, look) => {
                    let style = |on, yes, no| if on { yes } else { no };
                    let _ = write!(
                        out,
                        "<words{}{}{}{} xml:space=\"preserve\">{lead}{}</words>",
                        style(
                            look.italic,
                            " font-style=\"italic\"",
                            " font-style=\"normal\""
                        ),
                        style(look.bold, " font-weight=\"bold\"", ""),
                        style(look.raised, " valign=\"top\" font-size=\"8\"", ""),
                        style(look.lined, " underline=\"1\"", ""),
                        velin_format::xml::escape(text)
                    );
                }
                Piece::Symbol(own, size, _) => {
                    if !lead.is_empty() {
                        out.push_str("<words xml:space=\"preserve\">\n</words>");
                    }
                    let size = f64::from(size) / 100. * 12.;
                    let _ = write!(out, "<symbol font-size=\"{size}\">{}</symbol>", smufl(own));
                }
            }
        }
    }
    out
}
/// Stücke eines Texts der Datei: Inhalt, Auszeichnung und bei Zeichen die
/// Größe. Ohne Angabe gilt der Schnitt, den Vélin dort ohnehin setzt.
pub(super) fn gather(node: &velin_format::xml::Node, base: Style) -> String {
    let base = Look::of(base);
    let types = node.all("direction-type").flat_map(|t| &t.children);
    let mut out = String::new();
    for own in types.filter(|c| c.name == "words" || c.name == "symbol") {
        let look = Look {
            italic: own
                .attribute("font-style")
                .map_or(base.italic, |s| s == "italic"),
            bold: own
                .attribute("font-weight")
                .map_or(base.bold, |s| s == "bold"),
            raised: own.attribute("valign") == Some("top") && own.attribute("font-size").is_some(),
            lined: own
                .attribute("underline")
                .is_some_and(|n| n != "0" && !n.is_empty()),
        };
        let size = own
            .attribute("font-size")
            .and_then(|s| s.parse::<f64>().ok());
        let size = (own.name == "symbol").then(|| size.unwrap_or(12.));
        // Steuerzeichen außer dem Umbruch bedeuten in Texten nichts.
        let text: String = own
            .raw()
            .chars()
            .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
            .collect();
        // Nur Vélin bewahrt Leerraum ausdrücklich, sonst ist er Einrückung.
        let text = match own.attribute("space").or(own.attribute("xml:space")) {
            Some("preserve") => text,
            _ => text.trim().to_owned(),
        };
        if let Some(size) = size {
            let Some(own) = from_smufl(text.trim()) else {
                continue;
            };
            let size = (size / 12. * 100.).round();
            out.push_str(&if (size - 100.).abs() < 0.5 {
                format!("{{{}}}", own.name)
            } else {
                format!("{{{} {size}}}", own.name)
            });
            continue;
        }
        // Leerraum am Rand steht außerhalb der Auszeichnung.
        let inner = text.trim();
        if inner.is_empty() {
            out.push_str(&text);
            continue;
        }
        let from = text.len() - text.trim_start().len();
        out.push_str(&text[..from]);
        let marks = [
            (look.bold != base.bold, "**"),
            (look.italic != base.italic, "*"),
            (look.raised, "^"),
            (look.lined, "__"),
        ];
        let marks: Vec<_> = marks.iter().filter(|m| m.0).map(|m| m.1).collect();
        marks.iter().for_each(|m| out.push_str(m));
        out.push_str(inner);
        marks.iter().rev().for_each(|m| out.push_str(m));
        out.push_str(&text[from + inner.len()..]);
    }
    let lines = out.split('\n').take(12);
    let lines = lines.map(|l| l.chars().take(120).collect::<String>());
    lines.collect::<Vec<_>>().join("\n").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(text: &str) -> Vec<String> {
        let show = |p: Piece<'_>| match p {
            Piece::Text(t, l) => {
                let on = |b, c| if b { c } else { "" };
                format!(
                    "{t}|{}{}{}{}",
                    on(l.italic, "k"),
                    on(l.bold, "f"),
                    on(l.raised, "h"),
                    on(l.lined, "u")
                )
            }
            Piece::Symbol(s, size, _) => format!("{{{} {size}}}", s.name),
        };
        pieces(text, Style::Roman).into_iter().map(show).collect()
    }
    #[test]
    fn marks_close_or_stay_letters() {
        assert_eq!(read("ein *leises* Wort"), ["ein |", "leises|k", " Wort|"]);
        assert_eq!(read("**96** und 1^mo^"), ["96|f", " und 1|", "mo|h"]);
        assert_eq!(read("*a **b** c*"), ["a |k", "b|kf", " c|k"]);
        assert_eq!(read("***a*** b"), ["a|kf", " b|"]);
        assert_eq!(read("a __b *c*__ d_e_"), ["a |", "b |u", "c|ku", " d_e_|"]);
        assert_eq!(read("*a **b***"), ["a |k", "b|kf"]);
        assert_eq!(read("5 * 3 * 2, a* und ^"), ["5 * 3 * 2, a* und ^|"]);
        assert_eq!(
            read("{viertel} = {segno 150}"),
            ["{viertel 100}", " = |", "{segno 150}"]
        );
        assert_eq!(read("{nichts} **offen"), ["{nichts} **offen|"]);
    }
    #[test]
    fn files_keep_every_mark() {
        let text = "Ruhig *und* **96** __hier__ 1^mo^ {achtel} {segno 150}\nzweite Zeile";
        let xml = export(text, Style::Italic);
        assert_eq!(xml.matches("<symbol").count(), 2, "{xml}");
        assert!(xml.contains("metNote8thUp"));
        for (english, wanted) in [(false, "„So“ geht’s"), (true, "“So” geht’s")] {
            velin_notation::use_english_names(english);
            assert_eq!(quotes("\"So\" geht's"), wanted);
        }
        velin_notation::use_english_names(false);
        assert_eq!(quotes("*\"Los\"*, sagt sie"), "*„Los“*, sagt sie");
    }
}
