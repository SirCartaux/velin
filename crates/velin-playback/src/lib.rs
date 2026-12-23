//! # velin-playback
//!
//! **Wiedergabeplanung**
//!
//! Verantwortung: Formauflösung, Besuche, Zeitabbildung, Tempo, Dynamik, Artikulation, Verzierungen, Pedale, Soundflags und Transportmodell nach W.
//!
//! Grenzen: keine Abhängigkeit von Seiten oder Panels, keine Geräte-E/A. Der Planer liefert terminierte Ereignisse an velin-audio. Die fachliche Implementierung beginnt in Etappe 2.
//!
//! Diese Crate ist in Etappe 1 eine verbindliche Modulgrenze. Die fachliche
//! Implementierung folgt in Etappe 2.

#![forbid(unsafe_code)]
