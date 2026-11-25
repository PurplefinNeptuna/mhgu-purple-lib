//! Which page the Mod Options window shows: the list of the mods' sets, or one set. Only the game's
//! update and redraw change it, on the game's thread; any thread may read it.
use crate::native;
use crate::platform::{word, write_byte, write_half, write_word};
use crate::registry;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use purple_lib_core::api::Options;
use purple_lib_core::pages;
use purple_lib_core::values::Shape;
use purple_lib_core::window::*;

/// The set on screen, as its position among the sets on show, when `IN_SET`; else the list is on screen.
static SET: AtomicUsize = AtomicUsize::new(0);
static IN_SET: AtomicBool = AtomicBool::new(false);

/// A set is on screen, not the list.
pub fn in_set() -> bool {
    IN_SET.load(Ordering::Relaxed)
}
/// The list, as when the window opens.
pub fn reset() {
    SET.store(0, Ordering::Relaxed);
    IN_SET.store(false, Ordering::Relaxed);
}
/// Show the set at list position `n`.
pub fn enter(n: usize) {
    SET.store(n, Ordering::Relaxed);
    IN_SET.store(true, Ordering::Relaxed);
}
/// Back to the list; the list position of the set that was on screen.
pub fn leave() -> usize {
    IN_SET.store(false, Ordering::Relaxed);
    SET.load(Ordering::Relaxed)
}

/// The set on screen: registry index and record. None on the list.
pub fn current() -> Option<(usize, Options)> {
    let count = registry::shown_sets();
    if count == 0 || !in_set() {
        return None;
    }
    registry::shown(SET.load(Ordering::Relaxed) % count)
}
/// The row at the window's (page, row) of the set on screen: registry index, record, row index
/// and its shape from the check.
pub fn row_at(page: u32, row: u32) -> Option<(usize, Options, u32, Shape)> {
    let (set, options) = current()?;
    let index = pages::row_index(page, row);
    let shape = registry::shape(set, index)?;
    (index < options.row_count as usize).then_some((set, options, index as u32, shape))
}

/// Point the window's cursor at `rows` rows, on (page, row), and redraw.
pub fn show(this: u32, rows: u32, (page, row): (u32, u32)) {
    native::cursor_length(this + WINDOW_CURSOR, rows);
    write_half(this + WINDOW_PAGE, page as u16);
    write_byte(this + WINDOW_ROW, row as u8);
    write_word(this + WINDOW_DIRTY, word(this + WINDOW_DIRTY) | 1);
}
