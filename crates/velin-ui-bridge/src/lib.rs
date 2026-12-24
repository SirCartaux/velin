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
//! - ABI 2 adds an opaque, single-owner piano session. Each request copies
//!   its response through a synchronous callback before returning.

#![warn(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::ffi::c_char;

/// Version der C-ABI-Schnittstelle.
pub const ABI_VERSION: u32 = 3;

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
mod editor;

use std::ffi::{CStr, CString, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Opaque editor session.
pub struct VelinEditor(editor::Editor);

/// Create a piano document or return null on initialization failure.
#[unsafe(no_mangle)]
pub extern "C" fn velin_editor_new() -> *mut VelinEditor {
    catch_unwind(|| {
        editor::Editor::new()
            .ok()
            .map(|e| Box::into_raw(Box::new(VelinEditor(e))))
    })
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}

/// Release a session.
///
/// # Safety
/// Pass null or an exclusively owned live handle from velin_editor_new once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_editor_free(editor: *mut VelinEditor) {
    if !editor.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(editor) })));
    }
}

/// Send a command. Returns zero after a successful response delivery.
///
/// # Safety
/// The handle must be live and exclusive. The request must be NUL-terminated.
/// The callback must copy the string synchronously and never unwind or reenter.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_editor_request(
    editor: *mut VelinEditor,
    request: *const c_char,
    context: *mut c_void,
    reply: unsafe extern "C" fn(*mut c_void, *const c_char),
) -> i32 {
    if editor.is_null() || request.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let response = unsafe { &mut *editor }
            .0
            .respond(unsafe { CStr::from_ptr(request) }.to_bytes());
        let Ok(text) = CString::new(response) else {
            return -2;
        };
        unsafe { reply(context, text.as_ptr()) };
        0
    }))
    .unwrap_or(-3)
}

/// Detached audio timeline. No document or GUI references.
pub struct VelinPlayer(velin_audio::Player);

/// Prepare a timeline on the control thread.
///
/// # Safety
/// The editor must be a live handle with no concurrent mutations.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_player_new(
    editor: *const VelinEditor,
    start: u32,
    speed: f64,
    preview: i32,
) -> *mut VelinPlayer {
    if editor.is_null() || preview < -2 {
        return std::ptr::null_mut();
    }
    catch_unwind(AssertUnwindSafe(|| {
        unsafe { &*editor }
            .0
            .player(
                start as usize,
                speed,
                usize::try_from(preview).ok(),
                preview == -2,
            )
            .map(|p| Box::into_raw(Box::new(VelinPlayer(p))))
    }))
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}
/// Frame count remaining.
///
/// # Safety
/// The live player must be idle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_player_remaining(player: *const VelinPlayer) -> u64 {
    unsafe { player.as_ref() }.map_or(0, |p| p.0.remaining())
}
/// Generate render frames, zeroing the unused part of the final buffer.
///
/// # Safety
/// Pass an exclusive player, a writable buffer of frames*2 floats, and a
/// distinct writable slot pointer. Do not call concurrently or after free.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_player_render(
    player: *mut VelinPlayer,
    stereo: *mut f32,
    frames: u32,
    slot: *mut u32,
) -> u32 {
    if player.is_null() || stereo.is_null() || slot.is_null() || frames > 1_048_576 {
        return 0;
    }
    let player = &mut unsafe { &mut *player }.0;
    let buffer = unsafe { std::slice::from_raw_parts_mut(stereo, 2 * frames as usize) };
    let written = player.render(buffer);
    unsafe {
        *slot = player.slot() as u32;
    }
    written as u32
}
/// Destroy a detached player.
///
/// # Safety
/// Pass an owned player once after all audio callbacks have stopped.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_player_free(player: *mut VelinPlayer) {
    if !player.is_null() {
        drop(unsafe { Box::from_raw(player) });
    }
}
