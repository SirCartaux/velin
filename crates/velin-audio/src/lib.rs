//! # velin-audio
//!
//! **Audioverarbeitung und Echtzeit-Signalweg**
//!
//! Verantwortung: Echtzeit-Engine, Sampler, SoundFonts, VST3-Instanzen in Hilfsprozessen, Mixer, Aux-Rückwege, Geräte und Latenzkompensation.
//!
//! Grenzen: keine Datei-, Sperr-, Reservierungs- oder GUI-Arbeit im Audiocallback. Keine Abhängigkeit von Layoutdaten. Die fachliche Implementierung beginnt in Etappe 2.
//!
//! Diese Crate ist in Etappe 1 eine verbindliche Modulgrenze. Die fachliche
//! Implementierung folgt in Etappe 2.

#![forbid(unsafe_code)]
