//! # velin-accessibility
//!
//! **Barrierefreie Projektionen**
//!
//! Verantwortung: Ansagen, Fokus- und Auswahlbeschreibungen, Braille-Transkription und BRF, Notenlesezeile und virtuelle Zugriffe nach B05.
//!
//! Grenzen: native Accessibility-APIs und Fensterfokus liegen in apps/velin-desktop; diese Crate liefert die plattformunabhängige Semantik.
//!
//! Umgesetzt ist die Übertragung in Musikbraille mit BRF-Ausgabe. Ansagen und
//! Notenlesezeile entstehen bisher in der Oberfläche.

#![forbid(unsafe_code)]

pub mod braille;
