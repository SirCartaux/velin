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
/// Inter in derselben Einheit, für Seiten in Grotesk.
const SANS: [u16; 95] = [
    219, 195, 211, 571, 550, 792, 534, 121, 253, 253, 438, 574, 195, 376, 195, 261, 556, 305, 536,
    531, 579, 509, 521, 516, 519, 521, 195, 193, 574, 574, 574, 449, 942, 595, 604, 660, 651, 559,
    532, 676, 672, 187, 505, 546, 510, 832, 709, 685, 549, 685, 578, 550, 589, 660, 595, 884, 580,
    596, 595, 253, 260, 253, 338, 432, 221, 490, 546, 497, 546, 512, 237, 546, 521, 153, 156, 414,
    153, 804, 521, 517, 546, 546, 263, 447, 230, 521, 487, 719, 476, 487, 446, 333, 210, 333, 574,
];
thread_local! {
    /// Die Schriftart der Ansicht, die gerade gesetzt wird.
    static PLAIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Alle folgenden Breiten gelten für Grotesk oder wieder für Serifen.
pub(super) fn choose(plain: bool) {
    PLAIN.set(plain);
}
/// Schnitt eines Textstücks auf der Seite.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Style {
    Roman = 0,
    Italic = 1,
    Bold = 2,
    /// Bravura, für Vorzeichen in Akkordsymbolen.
    Music = 3,
    /// Kursiv und fett.
    Slanted = 4,
    /// Grotesk unabhängig von der Schrift des Blatts, für Akkordsymbole.
    Sans = 5,
}
/// Fertig gesetzte Textstücke als `[x, y, Größe, Text, Schnitt]`.
#[derive(Default)]
pub(super) struct Runs(pub(super) Vec<Value>);
impl Runs {
    /// Setzt ein Zeichen der Notenschrift.
    pub(super) fn glyph(&mut self, c: char, (x, y): (f64, f64), size: f64) {
        self.0
            .push(json!([x, y, size, c.to_string(), Style::Music as u8]));
    }
    /// Setzt `text` ab `x` und liefert das Ende.
    pub(super) fn add(&mut self, text: &str, (x, y): (f64, f64), size: f64, style: Style) -> f64 {
        let mut x = x;
        let mut part = String::new();
        let plain = |text: &str| measure(text, size, style == Style::Sans || PLAIN.get());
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
                '♮' => '\u{ED61}',
                _ => {
                    part.push(c);
                    continue;
                }
            };
            flush(&mut part, &mut x, &mut self.0);
            let glyph = glyph.to_string();
            // Neben den geraden Buchstaben braucht ein Vorzeichen Luft.
            let air = if style == Style::Sans {
                0.05 * size
            } else {
                0.
            };
            x += air;
            self.0.push(json!([
                x + 0.01 * size,
                y,
                0.9 * size,
                glyph,
                Style::Music as u8
            ]));
            x += plain(&c.to_string()) + air / 2.;
        }
        flush(&mut part, &mut x, &mut self.0);
        x
    }
}
/// Fette Schrift läuft etwas breiter.
pub(super) fn width(text: &str, size: f64, style: Style) -> f64 {
    let wide = match style {
        Style::Sans => return 1.02 * measure(text, size, true),
        Style::Bold | Style::Slanted => 1.07,
        _ => 1.,
    };
    serif(text, size) * wide
}
/// Breite in Seiteneinheiten bei `size`.
pub(super) fn serif(text: &str, size: f64) -> f64 {
    measure(text, size, PLAIN.get())
}
fn measure(text: &str, size: f64, plain: bool) -> f64 {
    let width = |c: char| match c {
        ' '..='~' if plain => SANS[c as usize - 32],
        'ä' if plain => 490,
        'ö' if plain => 517,
        'ü' if plain => 521,
        'Ä' if plain => 595,
        'Ö' if plain => 685,
        'Ü' if plain => 660,
        'ß' if plain => 516,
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
        '♮' => 200,
        '„' | '“' | '”' => 380,
        '’' | '‘' | '‚' => 200,
        '–' => 470,
        '−' => 574,
        '…' => 760,
        '·' => 270,
        '°' => 330,
        'á' | 'à' | 'â' | 'ã' | 'å' => 480,
        'é' | 'è' | 'ê' | 'ë' => 460,
        'í' | 'ì' | 'î' | 'ï' => 264,
        'ó' | 'ò' | 'ô' | 'õ' | 'ø' => 495,
        'ú' | 'ù' | 'û' => 535,
        'ñ' => 540,
        'ç' => 440,
        'É' | 'È' => 540,
        _ => 640,
    };
    text.chars().map(|c| f64::from(width(c))).sum::<f64>() * size / 1000.
}
