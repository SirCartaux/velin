//! # velin-testkit
//!
//! **Deterministische Testdaten für die P03-Belastungsszenarien**
//!
//! Diese Crate erzeugt die S-, M- und L-Testdaten aus P03 vollständig
//! algorithmisch. Sie ist ausdrücklich Testwerkzeug und keine
//! Produktimplementierung des Notensatzes.
//!
//! Der in Etappe 1 verwendete Fixture-Aufbau (`velin.p03-fixture/1`) ist
//! bewusst noch nicht das native `.velin`-Produktformat. Der native Writer
//! muss zuerst den Feldvertrag nach X01 einfrieren; anschließend können
//! native Fixture-Dateien aus denselben Profilen erzeugt werden.
//!
//! ## Bestandteile
//!
//! - [`P03Profile`] beschreibt S, M und L mit den Kennzahlen aus P03.
//! - [`generate_fixture`] schreibt Ereignis-TSV und Manifest-JSON.
//! - [`write_summary`] schreibt eine kompakte SHA-256-Übersicht.
//! - Das Binary `velin-fixturegen` stellt die Erzeugung als Entwicklerwerkzeug
//!   bereit.

#![forbid(unsafe_code)]

mod fixture;
mod p03;

pub use fixture::{FixtureError, GeneratedFixture, generate_fixture, write_summary};
pub use p03::{NoteEvent, P03_MELODY, P03Profile, P03Spec};
