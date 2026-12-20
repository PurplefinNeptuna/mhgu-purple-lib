//! Which page the Mod Options window shows: the list of the mods' top pages, or a page. Pages open on
//! a stack (`core::stack`). Only the game's update opens and closes them, on the game's thread; any
//! thread may ask for the page on screen.
use crate::native;
use crate::platform::{word, write_byte, write_half, write_word};
use crate::{registry, EVENTS};
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, Ordering};
use purple_lib_core::api::{Options, NO_ROW};
use purple_lib_core::events::Event;
use purple_lib_core::pages;
use purple_lib_core::stack::{check, NoRows, Stack};
use purple_lib_core::values::Shape;
use purple_lib_core::window::*;

static STACK: Stack = Stack::new();
/// The most bytes the open pages' rows have held, for the log.
static MOST_BYTES: AtomicU32 = AtomicU32::new(0);

/// A page is on screen, not the list.
pub fn in_set() -> bool {
    STACK.depth() > 0
}
/// The list, as when the window opens; also when it closes, which frees every page's rows.
pub fn reset() {
    STACK.clear();
}

/// Open the page `set` above what is on screen, the list or a page, from its row `from` (a list
/// position on the list), and show it. The nesting check's limit keeps the stack from being full.
pub fn open(this: u32, set: usize, from: u32) {
    let Some(options) = registry::OPTIONS.get(set).filter(|_| !STACK.full()) else {
        return;
    };
    let from_row = if in_set() { from } else { NO_ROW };
    let count = options.rows.map_or(options.row_count, |rows| rows(options.context, from_row));
    let number = set as u16;
    let rows = check(count, |index| registry::checked_shape(&options, index)).unwrap_or_else(|why| {
        EVENTS.push(match why {
            NoRows::TooMany => Event::TooManyRows { set: number, count },
            NoRows::NoMemory => Event::RowsNoMemory { set: number, count },
        });
        Vec::new()
    });
    STACK.open(number, from, rows);
    let malformed = STACK.malformed();
    if malformed != 0 {
        EVENTS.push(Event::RowsMalformed {
            set: number,
            count: malformed,
        });
    }
    let bytes = STACK.bytes();
    if bytes > MOST_BYTES.load(Ordering::Relaxed) {
        MOST_BYTES.store(bytes, Ordering::Relaxed);
        EVENTS.push(Event::RowBytes { bytes });
    }
    show(this, shown_rows(), (0, 0));
    crate::window::cursor_at(0, 0);
}

/// Close the page on screen and show what it opened from, the cursor on the row that was pressed.
pub fn back(this: u32) {
    let Some(from) = STACK.back() else { return };
    let count = if in_set() {
        shown_rows()
    } else {
        registry::shown_sets() as u32
    };
    let (page, row) = pages::list_position(from as usize);
    show(this, count, (page, row));
    crate::window::cursor_at(page, row);
}

/// The page on screen: registry index and record. None on the list.
pub fn current() -> Option<(usize, Options)> {
    let set = STACK.top()?;
    Some((set, registry::OPTIONS.get(set)?))
}
/// Rows the page on screen has.
pub fn row_count() -> u32 {
    STACK.row_count()
}
/// Rows the window pages for it: an empty page shows one gray row, since a window of 0 rows draws
/// eight (`0x5e63c0`).
pub fn shown_rows() -> u32 {
    row_count().max(1)
}
/// The page on screen has no rows.
pub fn empty() -> bool {
    in_set() && row_count() == 0
}
/// The shape of row `index` of the page on screen, from the check as it opened; None for a malformed
/// row.
pub fn shape(index: usize) -> Option<Shape> {
    STACK.shape(index)
}
/// The row at the window's (page, row) of the page on screen: registry index, record, row index
/// and its shape from the check.
pub fn row_at(page: u32, row: u32) -> Option<(usize, Options, u32, Shape)> {
    let (set, options) = current()?;
    let index = pages::row_index(page, row);
    Some((set, options, index as u32, shape(index)?))
}

/// Point the window's cursor at `rows` rows, on (page, row), and redraw.
pub fn show(this: u32, rows: u32, (page, row): (u32, u32)) {
    native::cursor_length(this + WINDOW_CURSOR, rows);
    write_half(this + WINDOW_PAGE, page as u16);
    write_byte(this + WINDOW_ROW, row as u8);
    write_word(this + WINDOW_DIRTY, word(this + WINDOW_DIRTY) | 1);
}
