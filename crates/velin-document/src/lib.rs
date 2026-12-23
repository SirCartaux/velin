//! # velin-document
//!
//! **Dokumentverwaltung**
//!
//! Verantwortung: einziger Schreiber je Dokument, Revisionsfolge, unveränderliche Snapshots, Sitzungs- und Dokumentenzustand ohne Musikduplikation.
//!
//! Grenzen: keine Zeichnung, keine Audiogeräte, keine Dateidialoge und kein Layout. Befehle werden von velin-command gegen Revisionen formuliert. Die fachliche Implementierung beginnt in Etappe 2.
//!
//! Diese Crate ist in Etappe 1 eine verbindliche Modulgrenze. Die fachliche
//! Implementierung folgt in Etappe 2.

#![forbid(unsafe_code)]
