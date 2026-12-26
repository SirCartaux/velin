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
pub const ABI_VERSION: u32 = 6;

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
pub struct VelinEditor(editor::Editor, Vec<Guest>, Vec<Insert>);

/// Key pressed or, with velocity 0, released at a frame of the block.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct VelinKey {
    /// Frame inside the block.
    pub offset: u32,
    /// MIDI pitch.
    pub pitch: u8,
    /// Attack, 0 releases the key.
    pub velocity: u8,
}
/// Fills `frames` interleaved stereo frames, at most 512, on the audio thread.
pub type VelinInstrument = unsafe extern "C" fn(*mut c_void, *const VelinKey, u32, *mut f32, u32);
#[derive(Clone, Copy)]
struct Guest {
    channel: u16,
    render: VelinInstrument,
    context: *mut c_void,
}
struct Hosted(Guest, [VelinKey; 64]);
// SAFETY: The caller of `velin_editor_instrument` guarantees a context that
// one audio thread at a time may use.
unsafe impl Send for Hosted {}
impl velin_audio::Instrument for Hosted {
    fn render(&mut self, events: &[velin_audio::Event], out: &mut [[f32; 2]]) {
        // Mehr als 64 Tasten in 11 ms spielt kein Stück, der Rest entfällt.
        let count = events.len().min(self.1.len());
        for (key, event) in self.1.iter_mut().zip(events) {
            *key = VelinKey {
                offset: event.offset,
                pitch: event.pitch,
                velocity: event.velocity,
            };
        }
        // SAFETY: Both buffers live for the call and have the stated length.
        unsafe {
            (self.0.render)(
                self.0.context,
                self.1.as_ptr(),
                count as u32,
                out.as_mut_ptr().cast(),
                out.len() as u32,
            );
        }
    }
}
/// Let a foreign instrument play a mixer channel in players created later.
/// Without a function the channel returns to its own sound.
///
/// # Safety
/// Pass a live editor. The context must outlive every player created
/// meanwhile, and only one of them may render at a time.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_editor_instrument(
    editor: *mut VelinEditor,
    channel: u16,
    render: Option<VelinInstrument>,
    context: *mut c_void,
) {
    let Some(editor) = (unsafe { editor.as_mut() }) else {
        return;
    };
    editor.1.retain(|g| g.channel != channel);
    editor.1.extend(render.map(|render| Guest {
        channel,
        render,
        context,
    }));
}
/// Changes `frames` interleaved stereo frames in place, at most 512, on the
/// audio thread.
pub type VelinEffect = unsafe extern "C" fn(*mut c_void, *mut f32, u32);
#[derive(Clone, Copy)]
struct Insert {
    strip: u16,
    place: u16,
    render: VelinEffect,
    context: *mut c_void,
}
// SAFETY: The caller of `velin_editor_effect` guarantees a context that one
// audio thread at a time may use.
unsafe impl Send for Insert {}
impl velin_audio::Effect for Insert {
    fn render(&mut self, sound: &mut [[f32; 2]]) {
        let frames = sound.len() as u32;
        // SAFETY: The buffer lives for the call and has the stated length.
        unsafe { (self.render)(self.context, sound.as_mut_ptr().cast(), frames) }
    }
}
/// Let a foreign effect work at a place of a mixer strip's rack in players
/// created later. Without a function the place passes the sound unchanged.
///
/// # Safety
/// As for `velin_editor_instrument`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_editor_effect(
    editor: *mut VelinEditor,
    strip: u16,
    place: u16,
    render: Option<VelinEffect>,
    context: *mut c_void,
) {
    let Some(editor) = (unsafe { editor.as_mut() }) else {
        return;
    };
    editor.2.retain(|e| (e.strip, e.place) != (strip, place));
    editor.2.extend(render.map(|render| Insert {
        strip,
        place,
        render,
        context,
    }));
}

/// Create a piano document or return null on initialization failure.
#[unsafe(no_mangle)]
pub extern "C" fn velin_editor_new() -> *mut VelinEditor {
    catch_unwind(|| {
        editor::Editor::new()
            .ok()
            .map(|e| Box::into_raw(Box::new(VelinEditor(e, Vec::new(), Vec::new()))))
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

/// Everything a player needs, independent of later edits.
pub struct VelinOrder(editor::Order, editor::Guests);
// Ein Auftrag wandert auf den Thread, der ihn ausführt.
const _: fn() = || {
    fn movable<T: Send>() {}
    movable::<VelinOrder>();
};

/// Take down what to play. Returns at once, even for a long score.
///
/// # Safety
/// The editor must be a live handle with no concurrent mutations.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_order_new(
    editor: *const VelinEditor,
    start: u32,
    speed: f64,
    preview: i32,
) -> *mut VelinOrder {
    if editor.is_null() || preview < -2 {
        return std::ptr::null_mut();
    }
    catch_unwind(AssertUnwindSafe(|| {
        let editor = unsafe { &*editor };
        let guests = editor.1.iter().map(|g| {
            let own: Box<dyn velin_audio::Instrument> =
                Box::new(Hosted(*g, [VelinKey::default(); 64]));
            (g.channel, own)
        });
        let effects = editor.2.iter().map(|e| {
            let own: Box<dyn velin_audio::Effect> = Box::new(*e);
            (e.strip, e.place, own)
        });
        let guests = editor::Guests {
            instruments: guests.collect(),
            effects: effects.collect(),
        };
        let staff = usize::try_from(preview).ok();
        let order = editor
            .0
            .order(start as usize, speed, staff, preview == -2)?;
        Some(Box::into_raw(Box::new(VelinOrder(order, guests))))
    }))
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}
/// Prepare the timeline and read its sounds, which may take a while. Consumes
/// the order and returns null if nothing sounds.
///
/// # Safety
/// Pass null or an owned order once, on any thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_order_play(order: *mut VelinOrder) -> *mut VelinPlayer {
    if order.is_null() {
        return std::ptr::null_mut();
    }
    let order = unsafe { Box::from_raw(order) };
    catch_unwind(AssertUnwindSafe(|| {
        let player = order.0.player(order.1)?;
        Some(Box::into_raw(Box::new(VelinPlayer(player))))
    }))
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}
/// Drop an order that is no longer wanted.
///
/// # Safety
/// Pass null or an owned order once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_order_free(order: *mut VelinOrder) {
    if !order.is_null() {
        drop(unsafe { Box::from_raw(order) });
    }
}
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
    unsafe { velin_order_play(velin_order_new(editor, start, speed, preview)) }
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
/// Exact written position of the next frame, `speed` gets ticks per frame.
///
/// # Safety
/// Pass a live player from the rendering thread and a writable number.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_player_place(player: *const VelinPlayer, speed: *mut f64) -> f64 {
    let (Some(player), Some(speed)) = (unsafe { player.as_ref() }, unsafe { speed.as_mut() })
    else {
        return 0.;
    };
    let (at, own) = player.0.place();
    *speed = own;
    at
}
/// Frames since the beginning of the music, counted as at the usual tempo.
///
/// # Safety
/// Pass a live player from the rendering thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_player_elapsed(player: *const VelinPlayer) -> u64 {
    unsafe { player.as_ref() }.map_or(0, |p| p.0.elapsed())
}
/// Ticks played since the beginning, over repeats, jumps and loops.
///
/// # Safety
/// Pass a live player from the rendering thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_player_travelled(player: *const VelinPlayer) -> f64 {
    unsafe { player.as_ref() }.map_or(0., |p| p.0.travelled())
}
/// Get ready to go on from `place`, reached by another player after `near`
/// frames. Returns the frames to render silently first, or -1 if the music no
/// longer passes there.
///
/// # Safety
/// Pass an exclusive player that is not playing yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_player_seek(player: *mut VelinPlayer, place: f64, near: u64) -> i64 {
    let Some(player) = (unsafe { player.as_mut() }) else {
        return -1;
    };
    let roll = player.0.seek(place, near);
    roll.and_then(|r| i64::try_from(r).ok()).unwrap_or(-1)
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
/// Hears a melody in one channel of audio at 22050 Hz.
///
/// # Safety
/// `samples` must hold `count` values. The callback must copy the string
/// synchronously and never unwind.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn velin_listen(
    samples: *const f32,
    count: u64,
    context: *mut c_void,
    reply: unsafe extern "C" fn(*mut c_void, *const c_char),
) -> i32 {
    // Zehn Minuten und etwas Luft.
    if samples.is_null() || count > 16_000_000 {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let own = unsafe { std::slice::from_raw_parts(samples, count as usize) };
        let heard = velin_audio::listen(own);
        let tones = heard.tones.iter();
        let tones: Vec<_> = tones.map(|t| (t.key, t.from, t.to, t.sure)).collect();
        let text = serde_json::json!({"tones":tones,"tempo":heard.tempo,"clear":heard.clear});
        let Ok(text) = CString::new(text.to_string()) else {
            return -2;
        };
        unsafe { reply(context, text.as_ptr()) };
        0
    }))
    .unwrap_or(-3)
}
