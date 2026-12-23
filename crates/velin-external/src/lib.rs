//! # velin-external
//!
//! **Explizite externe Arbeitsweisen**
//!
//! Verantwortung: optionale Adapter für Scan-, Audio-/Videoerkennung, lokale Ersatzwege und Freigabekopien; Prozessisolation und ausdrückliche Übertragungsfreigabe.
//!
//! Grenzen: kein Netzwerk ohne ausdrückliche Anforderung, keine verdeckte Übertragung und kein Zwang zu Anbieterzugängen. Die fachliche Implementierung beginnt in Etappe 2.
//!
//! Diese Crate ist in Etappe 1 eine verbindliche Modulgrenze. Die fachliche
//! Implementierung folgt in Etappe 2.

#![forbid(unsafe_code)]
