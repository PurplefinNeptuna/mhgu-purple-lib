//! Calls into the game. Every target is a signature-checked window (`core::signatures`) and is
//! called only after `install` succeeded, from the game's own thread (a hook or a virtual call).
use core::sync::atomic::{AtomicU32, Ordering};
use purple_lib_core::{guide::*, help::*, menu::*, pad::*, window::*};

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
/// The window cursor's mode: 1 while a row is edited, 0 otherwise.
pub fn cursor_mode(cursor: u32, mode: u32) {
    unsafe { native!(CURSOR_MODE, fn(u32, u32))(cursor, mode) }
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
/// A text holder's AutoWrap and AutoScale through its class's DTI getter (`wrap::Accessors`).
pub fn text_wrap(getter: u32, holder: u32) -> u32 {
    unsafe { native!(getter, fn(u32) -> u32)(holder) }
}
pub fn text_scale(getter: u32, holder: u32) -> u32 {
    unsafe { native!(getter, fn(u32) -> u32)(holder) }
}
/// Set a text holder's AutoWrap through its class's DTI setter, which only stores the field.
pub fn set_text_wrap(setter: u32, holder: u32, value: u32) {
    unsafe { native!(setter, fn(u32, u32))(holder, value) }
}
/// `0x55d2b4(manager cell, index)` then `0x65cb3c(manager, slot)`: a UI object.
pub fn ui_object(cell: u32, index: u32, slot: u32) -> u32 {
    let manager = unsafe { native!(UI_MANAGER, fn(u32, u32) -> u32)(cell, index) };
    if manager == 0 {
        0
    } else {
        unsafe { native!(UI_OBJECT, fn(u32, u32) -> u32)(manager, slot) }
    }
}
/// Open the game's help screen on `category` (`0xffff`: its topic grid).
pub fn help_open(category: u32, topic: u32) {
    unsafe { native!(HELP_OPEN, fn(u32, u32))(category, topic) }
}
/// The game's help button, a menu-pad bit.
pub fn help_button() -> u32 {
    unsafe { native!(HELP_BUTTON, fn() -> u32)() }
}
/// The game's setters of the no-help flag.
pub fn no_help(on: bool) {
    unsafe { native!(if on { NO_HELP_SET } else { NO_HELP_CLEAR }, fn())() }
}
/// The caption bar's text; it keeps the pointer.
pub fn caption(text: *const core::ffi::c_char) {
    unsafe { native!(CAPTION, fn(u32, *const core::ffi::c_char, u32, u32))(1, text, 0, 55) }
}
/// Add an extra button guide entry; the guide keeps the label pointer.
pub fn guide_add(icon: u32, label: *const core::ffi::c_char) {
    unsafe { native!(GUIDE_ADD, fn(u32, u32))(icon, label as u32) }
}
pub fn guide_layout(guide: u32, preset: u32, flags: u32) {
    unsafe { native!(GUIDE_LAYOUT, fn(u32, u32, u32, u32))(guide, preset, flags, 1) }
}
/// The help button's guide icon: (−) or, when the game's setting swaps it, (+).
pub fn help_icon() -> u32 {
    if help_button() == HELP_BUTTON_START {
        ICON_PLUS
    } else {
        ICON_MINUS
    }
}
/// ForGame's update (slot 0x4c), which runs the base update.
pub fn forgame_update(window: u32) {
    unsafe { native!(purple_lib_core::disabled::FORGAME_UPDATE, fn(u32))(window) }
}
/// A `cGUIObjMessage` or `cGUIObjText` part's color, through its DTI getter (out, holder).
pub fn text_color(holder: u32) -> u32 {
    let mut color = 0u32;
    unsafe { native!(purple_lib_core::disabled::COLOR_GET, fn(*mut u32, u32))(&mut color, holder) };
    color
}
/// Set that part's color through its DTI setter, which stores it and asks the part to redraw.
pub fn set_text_color(holder: u32, color: u32) {
    unsafe { native!(purple_lib_core::disabled::COLOR_SET, fn(u32, *const u32))(holder, &color) }
}
