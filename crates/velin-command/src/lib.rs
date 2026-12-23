//! # velin-command
//!
//! **Befehle, Vorschau und Undo/Redo**
//!
//! Verantwortung: einheitlicher Befehlskatalog mit Voraussetzungen, Parametern, Vorschau, Mutation, betroffenen Bereichen und Gegenänderung; Transaktionen, Auswahl, Zwischenablage und Verlauf.
//!
//! Grenzen: keine zweite Musikspeicherung, keine Layoutentscheidung und keine oberflächenspezifische Semantik. UI, Befehlssuche, Tastatur, CLI und Erweiterungen nutzen denselben Kern. Die fachliche Implementierung beginnt in Etappe 2.
//!
//! Diese Crate ist in Etappe 1 eine verbindliche Modulgrenze. Die fachliche
//! Implementierung folgt in Etappe 2.

#![forbid(unsafe_code)]
