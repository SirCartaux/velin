//! # velin-render
//!
//! **Renderer-Daten und Trefferindex**
//!
//! Verantwortung: Vektorlisten, Glyphenatlanten, Kacheln, Trefferindex und Darstellung des Seitenplans in Qt Quick sowie im CPU-Referenzweg.
//!
//! Grenzen: keine Textmessung und keine Satzentscheidung im Renderthread. Pan und Zoom transformieren bestehende Listen; Musik wird nicht verändert. Die fachliche Implementierung beginnt in Etappe 2.
//!
//! Diese Crate ist in Etappe 1 eine verbindliche Modulgrenze. Die fachliche
//! Implementierung folgt in Etappe 2.

#![forbid(unsafe_code)]
