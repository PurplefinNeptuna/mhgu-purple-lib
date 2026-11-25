//! Which page the Mod Options window shows: the list of the mods' top pages, or a page. Pages open
//! on a stack, a top page from the list first, then each child page from a page row of the one
//! below it (`nesting::MAX_DEPTH` at most). Only the game's update changes the stack, on the game's
//! thread; any thread may read the page on screen.
use crate::native;
use crate::platform::{word, write_byte, write_half, write_word};
use crate::registry;
use core::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use purple_lib_core::api::Options;
use purple_lib_core::nesting::MAX_DEPTH;
use purple_lib_core::pages;
use purple_lib_core::values::Shape;
use purple_lib_core::window::*;

/// Registry indices of the open pages, the one on screen at `DEPTH - 1`. Each entry is written
/// before `DEPTH` grows to cover it, so a reader that loads `DEPTH` first sees a whole stack.
static STACK: [AtomicU8; MAX_DEPTH as usize] = [const { AtomicU8::new(0) }; MAX_DEPTH as usize];
/// Pages open, 0 while the list is on screen.
static DEPTH: AtomicUsize = AtomicUsize::new(0);

/// Where B on the page on screen goes back to.
pub enum Back {
    /// The list, with the cursor on this list position.
    List(usize),
    /// The page below, with the cursor on the row the page opened from.
    Parent(usize, u32),
}

/// A page is on screen, not the list.
pub fn in_set() -> bool {
    DEPTH.load(Ordering::Acquire) > 0
}
/// The list, as when the window opens.
pub fn reset() {
    DEPTH.store(0, Ordering::Release);
}
/// Open the top page at list position `n` from the list.
pub fn enter(n: usize) {
    if let Some((set, _)) = registry::shown(n) {
        STACK[0].store(set as u8, Ordering::Relaxed);
        DEPTH.store(1, Ordering::Release);
    }
}
/// Open the child page `set` above the page on screen; false when the stack is full, which the
/// nesting check's depth limit rules out.
pub fn open(set: usize) -> bool {
    let depth = DEPTH.load(Ordering::Acquire);
    if depth == 0 || depth >= MAX_DEPTH as usize {
        return false;
    }
    STACK[depth].store(set as u8, Ordering::Relaxed);
    DEPTH.store(depth + 1, Ordering::Release);
    true
}
/// Close the page on screen.
pub fn back() -> Back {
    let depth = DEPTH.load(Ordering::Acquire);
    let set = STACK[depth.saturating_sub(1)].load(Ordering::Relaxed) as usize;
    DEPTH.store(depth.saturating_sub(1), Ordering::Release);
    match registry::parent_of(set) {
        Some((parent, row)) if depth > 1 => Back::Parent(parent, row),
        _ => Back::List(registry::list_position(set).unwrap_or(0)),
    }
}

/// The page on screen: registry index and record. None on the list.
pub fn current() -> Option<(usize, Options)> {
    let depth = DEPTH.load(Ordering::Acquire);
    let set = STACK.get(depth.checked_sub(1)?)?.load(Ordering::Relaxed) as usize;
    Some((set, registry::OPTIONS.get(set)?))
}
/// The row at the window's (page, row) of the page on screen: registry index, record, row index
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
