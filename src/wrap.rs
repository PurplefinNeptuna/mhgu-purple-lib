//! The game's own wrapping of the help bar's text while Mod Options is open, so a mod's long help
//! line breaks into rows instead of being squeezed onto one. The text holder is found through the
//! path in `purple_lib_core::wrap` and is written only when its class is one of the four text
//! classes. Its original AutoWrap goes back when the window closes, so the game's own help lines
//! are untouched. Game thread only, from the Options runner and close hooks.
use crate::native::{self, base};
use crate::platform::{readable, word};
use core::sync::atomic::{AtomicU32, Ordering};
use purple_lib_core::guide::GUIDE_CELL;
use purple_lib_core::wrap::*;

/// The text holder written to, 0 for none, and its AutoWrap from before.
static TARGET: AtomicU32 = AtomicU32::new(0);
static SAVED_WRAP: AtomicU32 = AtomicU32::new(0);
/// What the first open found, for the log: 0 nothing yet, else a `Found` packed by `pack`.
static REPORT: AtomicU32 = AtomicU32::new(0);

/// What the first look for the help bar's text found.
#[derive(Clone, Copy)]
pub enum Found {
    /// The text holder, its class index in `CLASSES`, and its AutoWrap and AutoScale from before.
    Text { class: u32, wrap: u32, scale: u32 },
    /// The step that failed: 1 the help bar, 2 its GUI or instance table, 3 instance 1, 4 part 13,
    /// 5 a class that is not a text class.
    Missing(u32),
}
/// The text classes, by the index `Found::Text` carries.
pub const CLASSES: [&str; 4] = ["cGUIObjMessage", "cGUIObjText", "cGUIInstMessage", "cGUIInstText"];

fn pack(found: Found) -> u32 {
    match found {
        Found::Text { class, wrap, scale } => 1 << 31 | class << 8 | wrap << 4 | scale,
        Found::Missing(step) => 1 << 30 | step,
    }
}
fn unpack(word: u32) -> Option<Found> {
    if word & 1 << 31 != 0 {
        Some(Found::Text { class: word >> 8 & 0xff, wrap: word >> 4 & 0xf, scale: word & 1 })
    } else if word & 1 << 30 != 0 {
        Some(Found::Missing(word & 0xff))
    } else {
        None
    }
}

/// A word at `address` when it is readable, else 0.
fn read(address: u32) -> u32 {
    if address != 0 && readable(address, 4) { word(address) } else { 0 }
}

/// The help bar's text holder: its address and accessors, or the step that failed.
fn find() -> Result<(u32, Accessors, u32), u32> {
    let cell = read(base() + GUIDE_CELL);
    let bar = if cell == 0 { 0 } else { native::ui_object(cell, 0, HELP_BAR_OBJECT) };
    if bar == 0 || read(bar) != base() + HELP_BAR_VTABLE {
        return Err(1);
    }
    let gui = read(bar + UI_GUI);
    let table = read(gui + GUI_INSTANCES);
    if gui == 0 || table == 0 || read(gui + GUI_INSTANCE_COUNT) <= TEXT_INSTANCE {
        return Err(2);
    }
    let instance = read(table + TEXT_INSTANCE * 4);
    if instance == 0 {
        return Err(3);
    }
    // A message instance holds the text itself; any other instance holds it as part 13.
    let holder = match accessors(read(instance).wrapping_sub(base())) {
        Some(_) => instance,
        None => {
            let objects = read(instance + INSTANCE_OBJECTS);
            let part = if objects == 0 { 0 } else { read(objects + TEXT_PART * 4) };
            if part == 0 {
                return Err(4);
            }
            part
        }
    };
    let vtable = read(holder).wrapping_sub(base());
    let Some((accessors, name)) = accessors(vtable) else { return Err(5) };
    let class = CLASSES.iter().position(|&c| c == name).unwrap_or(0) as u32;
    Ok((holder, accessors, class))
}

/// When Mod Options opens: turn on AutoWrap on the help bar's text, saving its value first.
pub fn enable() {
    let found = match find() {
        Ok((holder, accessors, class)) => {
            let wrap = native::text_wrap(accessors.get_wrap, holder);
            let scale = native::text_scale(accessors.get_scale, holder);
            SAVED_WRAP.store(wrap, Ordering::Relaxed);
            TARGET.store(holder, Ordering::Relaxed);
            native::set_text_wrap(accessors.set_wrap, holder, WRAP_ON);
            Found::Text { class, wrap, scale }
        }
        Err(step) => Found::Missing(step),
    };
    let _ = REPORT.compare_exchange(0, pack(found), Ordering::AcqRel, Ordering::Relaxed);
}

/// When the window closes: put AutoWrap back, if the same text holder is still there.
pub fn restore() {
    let holder = TARGET.swap(0, Ordering::Relaxed);
    if holder == 0 {
        return;
    }
    if let Some((accessors, _)) = accessors(read(holder).wrapping_sub(base())) {
        native::set_text_wrap(accessors.set_wrap, holder, SAVED_WRAP.load(Ordering::Relaxed));
    }
}

/// What the first open found, once, for the log; None before then and after it was taken.
pub fn take_report() -> Option<Found> {
    let word = REPORT.load(Ordering::Acquire);
    let found = unpack(word)?;
    // Taken once: the top bits cleared, leaving a nonzero word so `enable` does not store again.
    REPORT.store(1, Ordering::Release);
    Some(found)
}
