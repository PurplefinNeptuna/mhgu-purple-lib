//! Mod Options in the game's own Options window (start menu object 31, `cUIOOptionWindowForGame`).
//! The window is opened through the game's Options runner with its vtable pointer swapped for a
//! copy of ForGame's whose count, title, describe, get, set, redraw and per-frame slots are ours.
//! The shared base update keeps input, paging, editing and B: every Left or Right in editing calls
//! the set slot at once, and B restores the value the row had when A was pressed.
use crate::native::{self, base};
use crate::platform::{byte, half, readable, word, write_byte, write_half, write_word};
use crate::EVENTS;
use core::cell::UnsafeCell;
use core::ffi::CStr;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use purple_lib_core::events::Event;
use purple_lib_core::pages::{self, MAX_LABELS, MAX_ROWS, Row, Set, TEST_SETS};
use purple_lib_core::*;

const WORDS: usize = VTABLE_HEADER_WORDS + VTABLE_WORDS;
struct Table(UnsafeCell<[u32; WORDS]>);
// SAFETY: written once in `build`, before any hook or virtual call can read it.
unsafe impl Sync for Table {}
static TABLE: Table = Table(UnsafeCell::new([0; WORDS]));
static READY: AtomicBool = AtomicBool::new(false);

/// The set on screen, and every row's value, kept for the session.
static SET: AtomicUsize = AtomicUsize::new(0);
static VALUES: [[AtomicU8; MAX_ROWS]; 2] = [const { [const { AtomicU8::new(0) }; MAX_ROWS] }; 2];

pub fn sets() -> &'static [Set] {
    &TEST_SETS
}
fn set() -> &'static Set {
    &sets()[SET.load(Ordering::Relaxed) % sets().len()]
}
pub fn value(set: usize, row: usize) -> u8 {
    VALUES[set][row].load(Ordering::Relaxed)
}
fn row_at(page: u32, row: u32) -> Option<(usize, &'static Row)> {
    let index = pages::row_index(page, row);
    set().rows.get(index).map(|r| (index, r))
}

/// The address an instance stores for the copy: slot 0, after the two header words.
fn ours() -> u32 {
    TABLE.0.get() as u32 + (VTABLE_HEADER_WORDS * 4) as u32
}
fn forgame() -> u32 {
    base() + FORGAME_VTABLE
}

/// Copy ForGame's vtable once its identifying slots match, and point the replaced slots at ours.
pub fn build() -> Result<(), &'static str> {
    let source = forgame() - (VTABLE_HEADER_WORDS * 4) as u32;
    if !readable(source, (WORDS * 4) as u32) {
        return Err("Inactive: Options window vtable unreadable");
    }
    if FORGAME_SLOTS.iter().any(|&(slot, offset)| word(forgame() + slot) != base() + offset) {
        return Err("Inactive: Options window vtable differs");
    }
    if sets().iter().any(|s| !s.valid()) || sets().len() > VALUES.len() {
        return Err("Inactive: an option set is invalid");
    }
    // SAFETY: called before any hook is installed, so nothing reads the table during this write.
    let table = unsafe { &mut *TABLE.0.get() };
    for (i, slot) in table.iter_mut().enumerate() {
        *slot = word(source + i as u32 * 4);
    }
    let replace: [(u32, u32); 7] = [
        (SLOT_COUNT, v_count as *const () as u32),
        (SLOT_TITLE, v_title as *const () as u32),
        (SLOT_DESCRIBE, v_describe as *const () as u32),
        (SLOT_GET, v_get as *const () as u32),
        (SLOT_SET, v_set as *const () as u32),
        (SLOT_REDRAW, v_redraw as *const () as u32),
        (SLOT_FRAME, v_frame as *const () as u32),
    ];
    for (slot, function) in replace {
        table[VTABLE_HEADER_WORDS + slot as usize / 4] = function;
    }
    READY.store(true, Ordering::Release);
    Ok(())
}

/// The start menu's Options window, when its vtable is ForGame's or our copy.
fn window(menu: u32) -> Option<u32> {
    let objects = word(menu + MENU_OBJECTS);
    let window = if objects == 0 { 0 } else { word(objects + OPTION_WINDOW * 4) };
    (window != 0 && [forgame(), ours()].contains(&word(window))).then_some(window)
}

/// Before the runner opens the window: the copy for Mod Options, ForGame's for the game's
/// Options. False when the window is missing or has a vtable this plugin does not know.
pub fn prepare(menu: u32, mods: bool) -> bool {
    let Some(window) = window(menu) else { return false };
    if mods && READY.load(Ordering::Acquire) {
        SET.store(0, Ordering::Relaxed);
        write_word(window, ours());
    } else {
        write_word(window, forgame());
    }
    true
}

/// Put ForGame's vtable back; true when the copy was on the window.
pub fn restore(menu: u32) -> Option<u8> {
    let window = window(menu)?;
    if word(window) != ours() {
        return None;
    }
    write_word(window, forgame());
    Some(SET.load(Ordering::Relaxed) as u8)
}

// The slots. `this` is the window the base update or redraw calls through.

extern "C" fn v_count(_this: u32) -> u32 {
    set().rows.len() as u32
}

extern "C" fn v_title(_this: u32) -> *const u8 {
    set().title.as_ptr().cast()
}

/// Fill the caller's row record: kind 8 shows `label[value]`, values 0..labels-1 wrapping.
extern "C" fn v_describe(_this: u32, record: u32, page: u32, row: u32) {
    let Some((_, row)) = row_at(page, row) else { return };
    let labels = row.labels.len().min(MAX_LABELS);
    write_word(record + RECORD_NAME, row.name.as_ptr() as u32);
    write_word(record + RECORD_KIND, KIND_LABELS);
    write_byte(record + RECORD_WRAP, 1);
    write_half(record + RECORD_MIN, 0);
    write_half(record + RECORD_MAX, labels as u16 - 1);
    write_byte(record + RECORD_LABEL_COUNT, labels as u8);
    for (i, label) in row.labels[..labels].iter().enumerate() {
        write_word(record + RECORD_LABELS + i as u32 * 4, label.as_ptr() as u32);
    }
}

extern "C" fn v_get(_this: u32, page: u32, row: u32) -> u32 {
    let set_index = SET.load(Ordering::Relaxed) % sets().len();
    match row_at(page, row) {
        Some((index, row)) => pages::shown_value(value(set_index, index), row.labels.len()) as u32,
        None => 0,
    }
}

/// Called on every Left or Right while editing, and with the old value on B: applied at once.
extern "C" fn v_set(_this: u32, page: u32, row: u32, _record: u32, value: u32) {
    let set_index = SET.load(Ordering::Relaxed) % sets().len();
    let Some((index, row)) = row_at(page, row) else { return };
    if (value as usize) < row.labels.len() {
        VALUES[set_index][index].store(value as u8, Ordering::Relaxed);
        EVENTS.push(Event::Set { set: set_index as u8, row: index as u8, value: value as u8 });
    }
}

/// The base redraw, then the cursor row's help line, as ForGame's redraw does with its own.
extern "C" fn v_redraw(this: u32) {
    native::base_redraw(this);
    if let Some((_, row)) = row_at(half(this + WINDOW_PAGE) as u32, byte(this + WINDOW_ROW) as u32) {
        native::help_line(row.help);
    }
}

/// Every update while shown: L and R switch sets while browsing. The window's cursor pages with
/// Left and Right and moves with Up and Down, and the base update reads only A, B, Left and Right,
/// so nothing else in the window answers L or R.
extern "C" fn v_frame(this: u32) {
    if word(this + WINDOW_STATE) != STATE_BROWSING || sets().len() < 2 {
        return;
    }
    let pad = word(base() + PAD_CELL);
    if pad == 0 {
        return;
    }
    let pressed = word(pad + PAD_PRESSED);
    let (l, r) = native::shoulder_masks();
    let forward = pressed & r != 0;
    if !forward && pressed & l == 0 {
        return;
    }
    let next = pages::next_set(SET.load(Ordering::Relaxed), sets().len(), forward);
    SET.store(next, Ordering::Relaxed);
    native::cursor_length(this + WINDOW_CURSOR, sets()[next].rows.len() as u32);
    write_half(this + WINDOW_PAGE, 0);
    write_byte(this + WINDOW_ROW, 0);
    write_word(this + WINDOW_DIRTY, word(this + WINDOW_DIRTY) | 1);
    native::sound(TONE_MOVE);
    EVENTS.push(Event::Switched { set: next as u8, forward });
}

pub fn title(set: usize) -> &'static CStr {
    sets()[set].title
}
