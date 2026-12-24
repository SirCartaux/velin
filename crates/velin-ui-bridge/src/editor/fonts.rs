//! Zeichenbreiten der mitgelieferten Textschriften in Tausendsteln der
//! Schriftgröße, gemessen aus den Schriftdateien. So hängt kein Umbruch von
//! der Textausgabe des Systems ab.
use super::*;

const SERIF: [u16; 95] = [
    212, 276, 260, 512, 460, 780, 668, 136, 292, 292, 408, 500, 272, 288, 272, 270, 460, 460, 460,
    460, 460, 460, 460, 460, 460, 460, 272, 272, 500, 500, 500, 344, 812, 614, 540, 598, 636, 540,
    516, 632, 704, 310, 331, 603, 516, 835, 697, 648, 522, 648, 608, 488, 556, 692, 614, 882, 588,
    598, 496, 267, 270, 267, 496, 472, 400, 460, 524, 432, 520, 440, 316, 468, 546, 264, 248, 488,
    264, 800, 546, 480, 528, 504, 372, 388, 300, 552, 476, 720, 452, 480, 410, 328, 276, 328, 500,
];
/// Schnitt eines Textstücks auf der Seite.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Style {
    Roman = 0,
    Italic = 1,
    Bold = 2,
    /// Bravura, für Vorzeichen in Akkordsymbolen.
    Music = 3,
}
/// Fertig gesetzte Textstücke als `[x, y, Größe, Text, Schnitt]`.
#[derive(Default)]
pub(super) struct Runs(pub(super) Vec<Value>);
impl Runs {
    /// Setzt `text` ab `x` und liefert das Ende.
    pub(super) fn add(&mut self, text: &str, (x, y): (f64, f64), size: f64, style: Style) -> f64 {
        let mut x = x;
        let mut part = String::new();
        let flush = |part: &mut String, x: &mut f64, list: &mut Vec<Value>| {
            if !part.is_empty() {
                list.push(json!([*x, y, size, part, style as u8]));
                *x += width(part, size, style);
                part.clear();
            }
        };
        for c in text.chars() {
            let glyph = match c {
                '♭' => '\u{ED60}',
                '♯' => '\u{ED62}',
                _ => {
                    part.push(c);
                    continue;
                }
            };
            flush(&mut part, &mut x, &mut self.0);
            let glyph = glyph.to_string();
            self.0.push(json!([
                x + 0.01 * size,
                y,
                0.9 * size,
                glyph,
                Style::Music as u8
            ]));
            x += serif(&c.to_string(), size);
        }
        flush(&mut part, &mut x, &mut self.0);
        x
    }
}
/// Fette Schrift läuft etwas breiter.
pub(super) fn width(text: &str, size: f64, style: Style) -> f64 {
    let wide = if style == Style::Bold { 1.07 } else { 1. };
    serif(text, size) * wide
}
/// Breite in Seiteneinheiten bei `size`.
pub(super) fn serif(text: &str, size: f64) -> f64 {
    let width = |c: char| match c {
        ' '..='~' => SERIF[c as usize - 32],
        'ä' => 460,
        'ö' => 480,
        'ü' => 552,
        'Ä' => 614,
        'Ö' => 648,
        'Ü' => 692,
        'ß' => 548,
        // Vorzeichen kommen aus der Notenschrift.
        '♭' => 270,
        '♯' => 300,
        _ => 640,
    };
    text.chars().map(|c| f64::from(width(c))).sum::<f64>() * size / 1000.
}
