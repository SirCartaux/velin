//! # velin-notation
//!
//! **Semantik der Notenschrift**
//!
//! Verantwortung: musikalische Ereignisse, Köpfe, Teilungen, Anker, Tonhöhen und Schreibweisen, Bindungen, Verzierungen, Texte, Harmonik, Schlagwerk- und TAB-Semantik nach N.
//!
//! Grenzen: keine Satzentscheidung, keine Darstellung und keine Geräte. Instrumenten- und Stimmungsdaten werden referenziert.
//!
//! Umgesetzt sind bisher Tonarten, Intervalle, Transposition und enharmonische Wahl
//! nach N03 sowie Akkordsymbole nach N09. Die übrige Semantik folgt in den zuständigen Etappen.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod chord;
mod concert;
mod diagram;
mod key;
mod shapes;
mod spelling;
mod transpose;

pub use chord::{ChordSymbol, Tone};
pub use concert::{Concert, rewrite};
pub use diagram::{Grip, grips};
pub use key::{
    custom_key, german_key_name, key_alterations, key_at, key_fifths, key_interval,
    parse_german_key, transpose_key,
};
pub use spelling::{Quality, Spelling};
pub use transpose::{
    EnharmonicPreference, IntervalQuality, KeyAlterations, PitchError, english_names, interval,
    pitch_name, respell, transpose_by_interval, transpose_diatonic, use_english_names,
};
