//! Stufen und Funktionen unter dem System und Ziffern eines Generalbasses.
use fonts::{Runs, Style};

use super::*;

const SIZE: f64 = 19.;
/// Ziffern des Generalbasses und ihr Zeilenabstand.
pub(super) const DIGIT: f64 = 15.;
pub(super) const STEP: f64 = 13.5;

const fn accidental(c: char) -> Option<char> {
    match c {
        'b' | '♭' => Some('♭'),
        '#' | '♯' => Some('♯'),
        'n' | '♮' => Some('♮'),
        _ => None,
    }
}
/// Hochgestellte Ziffern der Eingabe als gewöhnliche.
fn plain(text: &str) -> String {
    let digit = |c: char| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|d| d == c);
    let show = |c| {
        digit(c)
            .and_then(|d| char::from_digit(d as u32, 10))
            .unwrap_or(c)
    };
    text.chars().map(show).collect()
}
/// Teile einer Bezeichnung: Vorzeichen und Buchstaben, Beschaffenheit,
/// Ziffern von oben nach unten und der Rest hinter einem Schrägstrich.
#[derive(Debug, Default, PartialEq, Eq)]
struct Parts {
    head: String,
    quality: String,
    figures: Vec<String>,
    tail: String,
}
fn split(text: &str) -> Parts {
    let text = plain(text.trim());
    let whole = || Parts {
        head: text.clone(),
        ..Parts::default()
    };
    let mut all = Parts::default();
    let mut rest = text.as_str();
    while let Some(c) = rest.chars().next() {
        // Ein b vor dem Zeichen ist ein Vorzeichen, danach ein Buchstabe.
        let sign = accidental(c).filter(|_| all.head.chars().all(|h| "♭♯♮".contains(h)));
        let figure = rest[c.len_utf8()..].starts_with(|c: char| c.is_ascii_digit());
        if sign.is_none() && accidental(c).is_some() && figure {
            break;
        }
        if sign.is_none() && !c.is_alphabetic() || (c == 'o' || c == 'ø') && !all.head.is_empty() {
            break;
        }
        all.head.push(sign.unwrap_or(c));
        rest = &rest[c.len_utf8()..];
    }
    if all.head.is_empty() {
        return whole();
    }
    while let Some(c) = rest.chars().next().filter(|c| "°oø+".contains(*c)) {
        all.quality.push(if c == 'o' { '°' } else { c });
        rest = &rest[c.len_utf8()..];
    }
    loop {
        let own = rest.strip_prefix('/').unwrap_or(rest);
        if own.len() < rest.len() && all.figures.is_empty() {
            break;
        }
        let mut sign = String::new();
        let mut inner = own;
        if let Some(c) = own.chars().next()
            && let Some(own) = accidental(c)
        {
            sign.push(own);
            inner = &inner[c.len_utf8()..];
        }
        let end = inner
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(inner.len());
        let digits = &inner[..end];
        if digits.is_empty() {
            break;
        }
        // 65 sind zwei Ziffern, 11 und 13 je eine.
        let single = digits.len() == 1 || matches!(digits, "10" | "11" | "12" | "13");
        if single {
            all.figures.push(format!("{sign}{digits}"));
        } else {
            for (i, digit) in digits.chars().enumerate() {
                let sign = if i == 0 { sign.as_str() } else { "" };
                all.figures.push(format!("{sign}{digit}"));
            }
        }
        rest = &inner[end..];
    }
    if !(rest.is_empty() || rest.starts_with(['/', ' ', '-'])) || all.figures.len() > 3 {
        return whole();
    }
    all.tail = rest.to_owned();
    all
}
/// Setzt eine Stufe ab `x` auf die Grundlinie `y` und liefert ihr Ende.
pub(super) fn analysis(runs: &mut Runs, text: &str, (x, y): (f64, f64)) -> f64 {
    let own = split(text);
    let style = Style::Roman;
    let mut x = runs.add(&own.head, (x, y), SIZE, style);
    if !own.quality.is_empty() {
        x = runs.add(&own.quality, (x + 0.5, y - 5.5), 0.72 * SIZE, style);
    }
    let count = own.figures.len();
    let (size, places): (f64, &[f64]) = match count {
        0 | 1 => (0.7 * SIZE, &[-6.5]),
        2 => (0.6 * SIZE, &[-8., 2.5]),
        _ => (0.52 * SIZE, &[-12.5, -4., 4.5]),
    };
    let mut end = x;
    for (figure, lift) in own.figures.iter().zip(places) {
        end = end.max(runs.add(figure, (x + 1., y + lift), size, style));
    }
    let gap = if own.tail.is_empty() || count == 0 {
        0.
    } else {
        1.8
    };
    runs.add(&own.tail, (end + gap, y), SIZE, style)
}
pub(super) fn analysis_width(text: &str) -> f64 {
    analysis(&mut Runs::default(), text, (0., 0.))
}

/// Eine Ziffer mit Vorzeichen und ob sie gehalten wird.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Figure {
    pub(super) text: String,
    pub(super) held: bool,
}
/// Ziffern von oben nach unten: „6 4“, „#6 b3“, „7_“ oder nur „#“.
pub(super) fn column(text: &str) -> Option<Vec<Figure>> {
    let mut all = Vec::new();
    for word in plain(text)
        .split([' ', ',', '\n', '/'])
        .filter(|w| !w.is_empty())
    {
        let held = word.ends_with('_');
        let body = word.trim_end_matches('_');
        let show = |c: char| match c {
            '0'..='9' | '+' => Some(c),
            c => accidental(c),
        };
        let text: Option<String> = body.chars().map(show).collect();
        let text = text.filter(|t| t.chars().count() <= 5 && (held || !t.is_empty()))?;
        all.push(Figure { text, held });
    }
    (1..=5).contains(&all.len()).then_some(all)
}
/// Einheitliche Schreibweise einer Spalte.
pub(super) fn tidy(text: &str) -> Option<String> {
    let show = |f: Figure| format!("{}{}", f.text, if f.held { "_" } else { "" });
    let all: Vec<_> = column(text)?.into_iter().map(show).collect();
    Some(all.join(" "))
}
pub(super) fn column_width(text: &str) -> f64 {
    let wide = |f: &Figure| fonts::serif(&f.text, DIGIT);
    let all = column(text).unwrap_or_default();
    all.iter().map(wide).fold(0., f64::max)
}

/// Stufe oder Funktion für MusicXML.
pub(super) fn export(text: &str) -> String {
    let own = split(text);
    let letters = own.head.trim_start_matches(['♭', '♯', '♮']);
    let roman = ["i", "ii", "iii", "iv", "v", "vi", "vii"];
    let root = roman.iter().position(|r| *r == letters.to_lowercase());
    let escape = velin_format::xml::escape;
    let rest = |from: &str| {
        plain(text.trim())
            .get(from.len()..)
            .unwrap_or("")
            .to_owned()
    };
    let Some(root) = root else {
        return format!(
            "<function>{}</function><kind text=\"\">other</kind>",
            escape(text)
        );
    };
    // Kopf wie eingegeben, damit der Rest genau dahinter beginnt.
    let typed = plain(text.trim());
    let size = own.head.chars().count();
    let head: String = typed.chars().take(size).collect();
    format!(
        "<numeral><numeral-root text=\"{}\">{}</numeral-root></numeral><kind text=\"{}\">other</kind>",
        escape(&head),
        root + 1,
        escape(&rest(&head))
    )
}
/// Liest, was [`export`] oder ein anderes Programm geschrieben hat, und ob
/// es eine Zahl statt einer Stufe in Buchstaben ist.
pub(super) fn import(node: &velin_format::xml::Node) -> Option<(String, bool)> {
    if let Some(own) = node.value("function") {
        return Some((own.to_owned(), false));
    }
    let root = node.child("numeral")?.child("numeral-root")?;
    let kind = node.child("kind").and_then(|k| k.attribute("text"));
    let number = root
        .text()
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=7).contains(n))?;
    if let Some(text) = root.attribute("text").filter(|t| !t.is_empty()) {
        let all = format!("{text}{}", kind.unwrap_or(""));
        let digit = text.trim_start_matches(['b', '#', '♭', '♯']);
        return Some((all, digit.starts_with(|c: char| c.is_ascii_digit())));
    }
    Some((format!("{number}{}", kind.unwrap_or("")), true))
}
/// Vorsätze der Ziffern in MusicXML.
const PREFIX: [(&str, char); 3] = [("flat", '♭'), ("sharp", '♯'), ("natural", '♮')];
/// Eine Ziffernspalte für MusicXML.
pub(super) fn export_column(text: &str, ticks: usize) -> String {
    let mut out = String::from("<figured-bass>");
    for figure in column(text).unwrap_or_default() {
        out.push_str("<figure>");
        let sign = PREFIX.iter().find(|p| figure.text.starts_with(p.1));
        if let Some(sign) = sign {
            out.push_str(&format!("<prefix>{}</prefix>", sign.0));
        }
        let digits: String = figure.text.chars().filter(char::is_ascii_digit).collect();
        if !digits.is_empty() {
            out.push_str(&format!("<figure-number>{digits}</figure-number>"));
        }
        if figure.text.ends_with('+') {
            out.push_str("<suffix>plus</suffix>");
        }
        if figure.held {
            out.push_str("<extend type=\"start\"/>");
        }
        out.push_str("</figure>");
    }
    out.push_str(&format!("<duration>{ticks}</duration></figured-bass>"));
    out
}
pub(super) fn import_column(node: &velin_format::xml::Node) -> Option<String> {
    let mut all = Vec::new();
    for figure in node.all("figure") {
        let sign = figure.value("prefix");
        let sign = PREFIX.iter().find(|p| Some(p.0) == sign);
        let mut text = sign.map_or(String::new(), |s| s.1.to_string());
        text.push_str(figure.value("figure-number").unwrap_or(""));
        if figure.value("suffix") == Some("plus") {
            text.push('+');
        }
        let kind = figure.child("extend").map(|e| e.attribute("type"));
        if kind.is_some_and(|k| k != Some("stop")) {
            text.push('_');
        }
        if !text.is_empty() {
            all.push(text);
        }
    }
    let text = all.join(" ");
    column(&text).map(|_| text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numerals_split_into_their_parts() {
        let read = |text: &str| {
            let p = split(text);
            format!(
                "{}|{}|{}|{}",
                p.head,
                p.quality,
                p.figures.join(","),
                p.tail
            )
        };
        for (text, wanted) in [
            ("I", "I|||"),
            ("ii6", "ii||6|"),
            ("ii⁶", "ii||6|"),
            ("V7", "V||7|"),
            ("V65/V", "V||6,5|/V"),
            ("V6/5", "V||6,5|"),
            ("viio7", "vii|°|7|"),
            ("bVII", "♭VII|||"),
            ("Vb9", "V||♭9|"),
            ("Dø7", "D|ø|7|"),
            ("Sp", "Sp|||"),
            ("V13", "V||13|"),
            ("I - V", "I||| - V"),
        ] {
            assert_eq!(read(text), wanted, "{text}");
        }
    }
    #[test]
    fn figured_columns_keep_signs_and_lines() {
        let read = |text: &str| {
            let all = column(text)?;
            let show = |f: Figure| format!("{}{}", f.text, if f.held { "_" } else { "" });
            Some(all.into_iter().map(show).collect::<Vec<_>>().join(","))
        };
        assert_eq!(read("6 4").as_deref(), Some("6,4"));
        assert_eq!(read("#6 b3_").as_deref(), Some("♯6,♭3_"));
        assert_eq!(read("_ 4").as_deref(), Some("_,4"));
        assert_eq!(read("#").as_deref(), Some("♯"));
        assert_eq!(read("sechs"), None);
        assert_eq!(read(""), None);
    }
}
