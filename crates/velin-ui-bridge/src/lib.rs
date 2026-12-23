//! # velin-ui-bridge
//!
//! **Versionierte C-ABI-Brücke zwischen Vélin-Kern und Qt**
//!
//! Diese Crate ist die einzige Rust-Bibliothek, die direkt aus C++ geladen
//! wird. Sie kapselt die C-Schnittstelle und darf ausschließlich einfache,
//! dokumentierte Eigentumsregeln nach außen geben.
//!
//! ## Regeln
//!
//! - Die ABI-Version wird unabhängig von der Paketversion geführt.
//! - Ein Zeiger auf eine statische Zeichenkette bleibt bis zum Programmende
//!   gültig; der Aufrufer gibt ihn niemals frei.
//! - Panics dürfen eine `extern "C"`-Grenze nicht überschreiten. Die
//!   derzeitigen Funktionen enthalten keine fehlbare Logik.
//! - Spätere veränderliche Operationen erhalten opake Handles mit expliziten
//!   Lebenszyklusfunktionen und kopieren Daten nur über Aufruferpuffer oder
//!   klar dokumentierte Rückrufe.
//!
//! In Etappe 1 werden ausschließlich unveränderliche Metadaten für den
//! Rust-Qt-Verbindungsnachweis bereitgestellt. Die fachliche Nutzlast folgt
//! in Etappe 2.

#![warn(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::ffi::c_char;

/// Version der C-ABI-Schnittstelle.
pub const ABI_VERSION: u32 = 1;

static CORE_VERSION: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();
static APPLICATION_NAME: &[u8] = "Vélin\0".as_bytes();

/// Gibt die ABI-Version zurück.
#[unsafe(no_mangle)]
pub extern "C" fn velin_abi_version() -> u32 {
    ABI_VERSION
}

/// Gibt die Version des Kerns als statische UTF-8-Zeichenkette zurück.
#[unsafe(no_mangle)]
pub extern "C" fn velin_core_version() -> *const c_char {
    CORE_VERSION.as_ptr().cast::<c_char>()
}

/// Gibt den sichtbaren Anwendungsnamen als statische UTF-8-Zeichenkette zurück.
#[unsafe(no_mangle)]
pub extern "C" fn velin_application_name() -> *const c_char {
    APPLICATION_NAME.as_ptr().cast::<c_char>()
}

/// Gibt 1 für einen Debug-Build und 0 für einen Release-Build zurück.
#[unsafe(no_mangle)]
pub extern "C" fn velin_is_debug_build() -> u32 {
    u32::from(cfg!(debug_assertions))
}
