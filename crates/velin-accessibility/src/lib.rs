//! # velin-accessibility
//!
//! **Barrierefreie Projektionen**
//!
//! Verantwortung: Ansagen, Fokus- und Auswahlbeschreibungen, Braille-Transkription und BRF, Notenlesezeile und virtuelle Zugriffe nach B05.
//!
//! Grenzen: native Accessibility-APIs und Fensterfokus liegen in apps/velin-desktop; diese Crate liefert die plattformunabhängige Semantik. Die fachliche Implementierung beginnt in Etappe 2.
//!
//! Diese Crate ist in Etappe 1 eine verbindliche Modulgrenze. Die fachliche
//! Implementierung folgt in Etappe 2.

#![forbid(unsafe_code)]
