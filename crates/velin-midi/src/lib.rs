//! # velin-midi
//!
//! **MIDI-Ein- und -Ausgabe**
//!
//! Verantwortung: Gerätewahl, MIDI-Nachrichten, Kanalzuteilung, Biegebereich, Eingabegruppierung und MIDI-Dateischnittstellen nach W09/X02.
//!
//! Grenzen: kein eigener Audiomixer. Eingaben werden über den Befehlskern wirksam. Die fachliche Implementierung beginnt in Etappe 2.
//!
//! Diese Crate ist in Etappe 1 eine verbindliche Modulgrenze. Die fachliche
//! Implementierung folgt in Etappe 2.

#![forbid(unsafe_code)]
