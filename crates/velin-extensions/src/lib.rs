//! # velin-extensions
//!
//! **Lokale WebAssembly-Erweiterungen**
//!
//! Verantwortung: lokale WebAssembly-Module mit Manifest, Berechtigungen, schreibgeschütztem Snapshot, validierter Befehlsliste und Transaktionsgrenze.
//!
//! Grenzen: kein pauschaler Datei- oder Netzzugriff; Änderungen nur als Transaktion. Keine Behauptung binärer Kompatibilität. VST3-Instrumente und -Effekte gehören gemäß W07 zum Audiomodul. Die fachliche Implementierung beginnt in Etappe 2.
//!
//! Diese Crate ist in Etappe 1 eine verbindliche Modulgrenze. Die fachliche
//! Implementierung folgt in Etappe 2.

#![forbid(unsafe_code)]
