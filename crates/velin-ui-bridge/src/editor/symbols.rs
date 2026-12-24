//! Benannte Zeichen der Musikschrift für Texte und zum Anheften an Noten.
//! Die Maße stammen aus Bravura, in Tausendsteln des Gevierts.
use super::*;

pub(super) struct Symbol {
    pub(super) name: &'static str,
    /// Englischer Name, leer ohne üblichen.
    pub(super) other: &'static str,
    pub(super) group: &'static str,
    pub(super) glyph: char,
    pub(super) left: i16,
    pub(super) right: i16,
    /// Höhe über und Tiefe unter der Grundlinie.
    pub(super) up: i16,
    pub(super) down: i16,
}
#[rustfmt::skip]
const ALL: [Symbol; 82] = [
    Symbol { name: "hebel", other: "whammy", group: "Gitarre", glyph: '\u{e831}', left: 0, right: 534, up: 525, down: 0 },
    Symbol { name: "scoop", other: "whammy scoop", group: "Gitarre", glyph: '\u{e830}', left: 0, right: 509, up: 526, down: 0 },
    Symbol { name: "ganze", other: "whole", group: "Noten", glyph: '\u{e1d2}', left: 0, right: 459, up: 136, down: 137 },
    Symbol { name: "halbe", other: "half", group: "Noten", glyph: '\u{e1d3}', left: 0, right: 341, up: 875, down: 145 },
    Symbol { name: "viertel", other: "quarter", group: "Noten", glyph: '\u{e1d5}', left: 0, right: 332, up: 875, down: 141 },
    Symbol { name: "achtel", other: "eighth", group: "Noten", glyph: '\u{e1d7}', left: 0, right: 566, up: 873, down: 138 },
    Symbol { name: "sechzehntel", other: "16th", group: "Noten", glyph: '\u{e1d9}', left: 0, right: 581, up: 873, down: 138 },
    Symbol { name: "zweiunddreißigstel", other: "32nd", group: "Noten", glyph: '\u{e1db}', left: 0, right: 563, up: 1023, down: 138 },
    Symbol { name: "punkt", other: "dot", group: "Noten", glyph: '\u{e1e7}', left: 0, right: 100, up: 50, down: 50 },
    Symbol { name: "ganze pause", other: "whole rest", group: "Noten", glyph: '\u{e4e3}', left: 0, right: 283, up: 9, down: 135 },
    Symbol { name: "halbe pause", other: "half rest", group: "Noten", glyph: '\u{e4e4}', left: 0, right: 283, up: 142, down: 2 },
    Symbol { name: "viertelpause", other: "quarter rest", group: "Noten", glyph: '\u{e4e5}', left: 0, right: 270, up: 373, down: 375 },
    Symbol { name: "achtelpause", other: "eighth rest", group: "Noten", glyph: '\u{e4e6}', left: 0, right: 250, up: 174, down: 251 },
    Symbol { name: "sechzehntelpause", other: "16th rest", group: "Noten", glyph: '\u{e4e7}', left: 0, right: 320, up: 179, down: 500 },
    Symbol { name: "be", other: "flat", group: "Vorzeichen", glyph: '\u{e260}', left: 0, right: 226, up: 439, down: 175 },
    Symbol { name: "auflösung", other: "natural", group: "Vorzeichen", glyph: '\u{e261}', left: 0, right: 168, up: 341, down: 335 },
    Symbol { name: "kreuz", other: "sharp", group: "Vorzeichen", glyph: '\u{e262}', left: 0, right: 249, up: 350, down: 348 },
    Symbol { name: "doppelkreuz", other: "double sharp", group: "Vorzeichen", glyph: '\u{e263}', left: 0, right: 250, up: 127, down: 125 },
    Symbol { name: "doppel-be", other: "double flat", group: "Vorzeichen", glyph: '\u{e264}', left: 0, right: 413, up: 437, down: 175 },
    Symbol { name: "segno", other: "segno", group: "Form", glyph: '\u{e047}', left: 0, right: 557, up: 759, down: 27 },
    Symbol { name: "coda", other: "coda", group: "Form", glyph: '\u{e048}', left: -4, right: 955, up: 898, down: 158 },
    Symbol { name: "fermate", other: "fermata", group: "Form", glyph: '\u{e4c0}', left: 0, right: 605, up: 329, down: 3 },
    Symbol { name: "kurze fermate", other: "short fermata", group: "Form", glyph: '\u{e4c4}', left: 0, right: 604, up: 341, down: 0 },
    Symbol { name: "lange fermate", other: "long fermata", group: "Form", glyph: '\u{e4c6}', left: 0, right: 605, up: 333, down: 1 },
    Symbol { name: "atemzeichen", other: "breath", group: "Form", glyph: '\u{e4ce}', left: 0, right: 153, up: 251, down: 0 },
    Symbol { name: "zäsur", other: "caesura", group: "Form", glyph: '\u{e4d1}', left: 0, right: 385, up: 532, down: 1 },
    Symbol { name: "faulenzer", other: "repeat bar", group: "Form", glyph: '\u{e500}', left: 0, right: 533, up: 279, down: 250 },
    Symbol { name: "p", other: "", group: "Dynamik", glyph: '\u{e520}', left: -89, right: 366, up: 274, down: 142 },
    Symbol { name: "m", other: "", group: "Dynamik", glyph: '\u{e521}', left: -20, right: 446, up: 274, down: 10 },
    Symbol { name: "f", other: "", group: "Dynamik", glyph: '\u{e522}', left: -141, right: 364, up: 444, down: 152 },
    Symbol { name: "r", other: "", group: "Dynamik", glyph: '\u{e523}', left: -20, right: 277, up: 274, down: 0 },
    Symbol { name: "s", other: "", group: "Dynamik", glyph: '\u{e524}', left: 0, right: 229, up: 273, down: 10 },
    Symbol { name: "z", other: "", group: "Dynamik", glyph: '\u{e525}', left: -30, right: 244, up: 268, down: 10 },
    Symbol { name: "niente", other: "", group: "Dynamik", glyph: '\u{e526}', left: -23, right: 308, up: 274, down: 10 },
    Symbol { name: "triller", other: "trill", group: "Verzierung", glyph: '\u{e566}', left: 0, right: 521, up: 390, down: 10 },
    Symbol { name: "doppelschlag", other: "turn", group: "Verzierung", glyph: '\u{e567}', left: 0, right: 460, up: 218, down: 0 },
    Symbol { name: "praller", other: "short trill", group: "Verzierung", glyph: '\u{e56c}', left: 0, right: 730, up: 245, down: 0 },
    Symbol { name: "mordent", other: "mordent", group: "Verzierung", glyph: '\u{e56d}', left: 0, right: 729, up: 319, down: 73 },
    Symbol { name: "abstrich", other: "down bow", group: "Streicher", glyph: '\u{e610}', left: 0, right: 312, up: 318, down: 0 },
    Symbol { name: "aufstrich", other: "up bow", group: "Streicher", glyph: '\u{e612}', left: 0, right: 250, up: 495, down: 0 },
    Symbol { name: "flageolett", other: "harmonic", group: "Streicher", glyph: '\u{e614}', left: 0, right: 200, up: 200, down: 0 },
    Symbol { name: "mit dämpfer", other: "mute on", group: "Streicher", glyph: '\u{e616}', left: 0, right: 388, up: 195, down: 1 },
    Symbol { name: "ohne dämpfer", other: "mute off", group: "Streicher", glyph: '\u{e617}', left: 0, right: 388, up: 196, down: 0 },
    Symbol { name: "daumen", other: "thumb", group: "Streicher", glyph: '\u{e624}', left: 0, right: 172, up: 296, down: 0 },
    Symbol { name: "jeté", other: "jete", group: "Streicher", glyph: '\u{e620}', left: 0, right: 713, up: 239, down: 0 },
    Symbol { name: "bartók", other: "snap", group: "Streicher", glyph: '\u{e631}', left: 0, right: 200, up: 300, down: 0 },
    Symbol { name: "offen", other: "open", group: "Bläser", glyph: '\u{e5e7}', left: 0, right: 305, up: 304, down: 0 },
    Symbol { name: "gestopft", other: "stopped", group: "Bläser", glyph: '\u{e5e5}', left: 0, right: 272, up: 272, down: 0 },
    Symbol { name: "halb gestopft", other: "half stopped", group: "Bläser", glyph: '\u{e5e6}', left: 0, right: 305, up: 304, down: 0 },
    Symbol { name: "doppelzunge", other: "double tongue", group: "Bläser", glyph: '\u{e5f0}', left: -2, right: 445, up: 239, down: 0 },
    Symbol { name: "dreifachzunge", other: "triple tongue", group: "Bläser", glyph: '\u{e5f2}', left: -1, right: 575, up: 239, down: 0 },
    Symbol { name: "abfall", other: "fall", group: "Bläser", glyph: '\u{e5d7}', left: 0, right: 293, up: 42, down: 345 },
    Symbol { name: "anlauf", other: "lift", group: "Bläser", glyph: '\u{e5d4}', left: 0, right: 320, up: 353, down: 33 },
    Symbol { name: "pedal", other: "ped", group: "Tasten", glyph: '\u{e650}', left: 0, right: 1019, up: 555, down: 8 },
    Symbol { name: "pedal auf", other: "ped up", group: "Tasten", glyph: '\u{e655}', left: 0, right: 450, up: 450, down: 0 },
    Symbol { name: "sostenuto", other: "sost", group: "Tasten", glyph: '\u{e659}', left: 0, right: 1107, up: 591, down: 15 },
    Symbol { name: "ferse", other: "heel", group: "Tasten", glyph: '\u{e661}', left: 0, right: 426, up: 531, down: 0 },
    Symbol { name: "spitze", other: "toe", group: "Tasten", glyph: '\u{e664}', left: 0, right: 438, up: 532, down: 0 },
    Symbol { name: "mitte", other: "center", group: "Schlagwerk", glyph: '\u{e7f9}', left: -61, right: 345, up: 344, down: 62 },
    Symbol { name: "rand", other: "rim shot", group: "Schlagwerk", glyph: '\u{e803}', left: 0, right: 534, up: 534, down: 0 },
    Symbol { name: "dämpfen", other: "damp", group: "Schlagwerk", glyph: '\u{e7fd}', left: -124, right: 123, up: 126, down: 126 },
    Symbol { name: "wirbel z", other: "buzz", group: "Schlagwerk", glyph: '\u{e22a}', left: -155, right: 156, up: 116, down: 116 },
    Symbol { name: "piccolo", other: "", group: "Akkordeon", glyph: '\u{e8a0}', left: 0, right: 782, up: 782, down: 0 },
    Symbol { name: "klarinette", other: "", group: "Akkordeon", glyph: '\u{e8a1}', left: 0, right: 782, up: 782, down: 0 },
    Symbol { name: "fagott", other: "", group: "Akkordeon", glyph: '\u{e8a4}', left: 0, right: 782, up: 782, down: 0 },
    Symbol { name: "oboe", other: "", group: "Akkordeon", glyph: '\u{e8a5}', left: 0, right: 784, up: 782, down: 0 },
    Symbol { name: "violine", other: "", group: "Akkordeon", glyph: '\u{e8a6}', left: 0, right: 784, up: 782, down: 0 },
    Symbol { name: "musette", other: "", group: "Akkordeon", glyph: '\u{e8a7}', left: 0, right: 782, up: 782, down: 0 },
    Symbol { name: "orgel", other: "", group: "Akkordeon", glyph: '\u{e8a9}', left: 0, right: 784, up: 782, down: 0 },
    Symbol { name: "harmonium", other: "", group: "Akkordeon", glyph: '\u{e8aa}', left: 0, right: 784, up: 782, down: 0 },
    Symbol { name: "bandoneon", other: "", group: "Akkordeon", glyph: '\u{e8ab}', left: 0, right: 782, up: 782, down: 0 },
    Symbol { name: "akkordeon", other: "", group: "Akkordeon", glyph: '\u{e8ac}', left: 0, right: 782, up: 782, down: 0 },
    Symbol { name: "master", other: "", group: "Akkordeon", glyph: '\u{e8ad}', left: 0, right: 782, up: 782, down: 0 },
    Symbol { name: "bass 8", other: "", group: "Akkordeon", glyph: '\u{e8bb}', left: 0, right: 782, up: 782, down: 0 },
    Symbol { name: "bass 16", other: "", group: "Akkordeon", glyph: '\u{e8bc}', left: 0, right: 783, up: 782, down: 0 },
    Symbol { name: "bass 8+16", other: "", group: "Akkordeon", glyph: '\u{e8bd}', left: 0, right: 785, up: 782, down: 0 },
    Symbol { name: "bass master", other: "", group: "Akkordeon", glyph: '\u{e8c0}', left: 0, right: 782, up: 782, down: 0 },
    Symbol { name: "tempus perfectum maior", other: "", group: "Alte Musik", glyph: '\u{e910}', left: 0, right: 532, up: 265, down: 266 },
    Symbol { name: "tempus perfectum minor", other: "", group: "Alte Musik", glyph: '\u{e911}', left: 0, right: 532, up: 265, down: 266 },
    Symbol { name: "tempus imperfectum maior", other: "", group: "Alte Musik", glyph: '\u{e914}', left: 0, right: 495, up: 265, down: 266 },
    Symbol { name: "tempus imperfectum minor", other: "", group: "Alte Musik", glyph: '\u{e915}', left: 0, right: 495, up: 265, down: 266 },
    Symbol { name: "alla breve", other: "", group: "Alte Musik", glyph: '\u{e918}', left: 0, right: 495, up: 363, down: 380 },
];
/// Das Zeichen dieses Namens.
pub(super) fn named(name: &str) -> Option<&'static Symbol> {
    let name = name.trim().to_lowercase();
    let own = |s: &&Symbol| s.name == name || (!s.other.is_empty() && s.other == name);
    ALL.iter().find(own)
}
/// Das Zeichen mit diesem Bild.
pub(super) fn with(glyph: char) -> Option<&'static Symbol> {
    ALL.iter().find(|s| s.glyph == glyph)
}
/// Alle Zeichen für die Auswahl im Fenster.
pub(super) fn list() -> Value {
    let one = |s: &Symbol| json!([s.name, s.glyph.to_string(), s.group, s.other]);
    ALL.iter().map(one).collect()
}
