//! # velin-notation
//!
//! **Semantik der Notenschrift**
//!
//! Verantwortung: musikalische Ereignisse, Köpfe, Teilungen, Anker, Tonhöhen und Schreibweisen, Bindungen, Verzierungen, Texte, Harmonik, Schlagwerk- und TAB-Semantik nach N.
//!
//! Grenzen: keine Satzentscheidung, keine Darstellung und keine Geräte. Instrumenten- und Stimmungsdaten werden referenziert.
//!
//! Umgesetzt sind bisher Intervalle, Transposition und enharmonische Wahl
//! nach N03. Die übrige Semantik folgt in den zuständigen Etappen.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod transpose;

pub use transpose::{
    EnharmonicPreference, IntervalQuality, KeyAlterations, PitchError, german_name, interval,
    respell, transpose_by_interval, transpose_diatonic,
};
