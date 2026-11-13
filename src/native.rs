//! Calls into the game. Every target is a signature-checked window (`core::signatures`) and is
//! called only after `install` succeeded, from the game's own thread (a hook or a virtual call).
use core::sync::atomic::{AtomicU32, Ordering};
use purple_lib_core::*;

/// main's load address, set once in `forge_onInit` before any hook exists.
pub static BASE: AtomicU32 = AtomicU32::new(0);

pub fn base() -> u32 {
    BASE.load(Ordering::Relaxed)
}

macro_rules! native {
    // Callers wrap the call in `unsafe`: a signature-checked ARM function of exactly this AAPCS
    // signature, reached only after `install` succeeded.
    ($offset:expr, fn($($arg:ty),*) $(-> $ret:ty)?) => {
        core::mem::transmute::<usize, unsafe extern "C" fn($($arg),*) $(-> $ret)?>((base() + $offset) as usize)
    };
}

/// `cUIOOptionWindowBase` redraw: title, the visible rows through the vtable, cursor, arrows.
pub fn base_redraw(window: u32) {
    unsafe { native!(BASE_REDRAW, fn(u32))(window) }
}
/// Set a cursor's length; mode 3 pages with Left and Right, as the window's open does.
pub fn cursor_length(cursor: u32, count: u32) {
    unsafe { native!(CURSOR_LENGTH, fn(u32, u32, u32))(cursor, count, 3) }
}
/// Size the start menu's submenu cursor, as the game's own sizers do.
pub fn submenu_rows(menu: u32, rows: u32) {
    unsafe { native!(SUBMENU_ROWS, fn(u32, u32, u32))(menu, rows, 1) }
}
pub fn sound(tone: u32) {
    unsafe { native!(MENU_SOUND, fn(u32, u32))(0, tone) }
}
/// The help bar's line: CommonMsg 14 is "%s", formatted with `text`, as `0x65e67c` does. The bar
/// keeps the pointer, so `text` must stay valid for the process.
pub fn help_line(text: &'static core::ffi::CStr) {
    help_line_raw(text.as_ptr())
}
pub fn help_line_raw(text: *const core::ffi::c_char) {
    unsafe { native!(HELP_BAR, fn(u32, u32, u32, u32, u32, u32, u32))(4, 0, 1, 14, 0, 1, text as u32) }
}
/// The pad bits of L and R in the menu view, swapped as the player's L/R setting swaps them.
pub fn shoulder_masks() -> (u32, u32) {
    unsafe { (native!(L_MASK, fn() -> u32)(), native!(R_MASK, fn() -> u32)()) }
}
/// Write a plain string into a UI part; the UI keeps the pointer, so `text` must stay valid.
pub fn text_set(object: u32, instance: u32, part: u32, text: *const core::ffi::c_char) {
    unsafe { native!(TEXT_SET, fn(u32, u32, u32, u32))(object, instance, part, text as u32) }
}
/// Write a plain string into a message instance (the help page body).
pub fn body_set(object: u32, instance: u32, text: *const core::ffi::c_char) {
    unsafe { native!(BODY_SET, fn(u32, u32, u32))(object, instance, text as u32) }
}
/// Close the help as B on its topic grid does.
pub fn help_close(help: u32) {
    unsafe { native!(HELP_CLOSE, fn(u32, u32))(help, 0) }
}
