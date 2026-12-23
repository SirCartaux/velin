//! # velin-format
//!
//! **Dateiformate, Speicherung und Austausch**
//!
//! Verantwortung: natives .velin-Format, Journal, atomares Speichern, Migrationen, MusicXML/MXL, MSCZ/MSCX, MEI, MIDI-Dateien und Ausgabeformate nach X.
//!
//! Grenzen: keine Mutation eines offenen Werks während einer Konvertierung. Externe Parser laufen isoliert; unbekannte Hauptversionen öffnen schreibgeschützt. Die fachliche Implementierung beginnt in Etappe 2.
//!
//! Diese Crate ist in Etappe 1 eine verbindliche Modulgrenze. Die fachliche
//! Implementierung folgt in Etappe 2.

#![forbid(unsafe_code)]
