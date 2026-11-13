//! Mod Options in the game's own Options window (start menu object 31, `cUIOOptionWindowForGame`).
//! The window is opened through the game's Options runner with its vtable pointer swapped for a
//! copy of ForGame's whose count, title, describe, get, set, redraw and per-frame slots are ours;
//! those call the registered mods (`registry`). The shared base update keeps input, paging,
//! editing and B: every Left or Right in editing calls the set slot at once, and B restores the
//! value the row had when A was pressed.
use crate::native::{self, base};
use crate::platform::{byte, half, readable, word, write_byte, write_half, write_word};
use crate::registry;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use purple_lib_core::api::{self, Options};
use purple_lib_core::pages;
use purple_lib_core::text::{self, GUIDE_NEXT, GUIDE_PREVIOUS};
use purple_lib_core::*;
use core::ffi::c_char;

const WORDS: usize = VTABLE_HEADER_WORDS + VTABLE_WORDS;
struct Table(UnsafeCell<[u32; WORDS]>);
// SAFETY: written once in `build`, before any hook or virtual call can read it.
unsafe impl Sync for Table {}
static TABLE: Table = Table(UnsafeCell::new([0; WORDS]));
static READY: AtomicBool = AtomicBool::new(false);

/// The set on screen, as its position among the sets on show.
static SET: AtomicUsize = AtomicUsize::new(0);
/// Registry indices of the sets whose `set` ran since the window opened (bit per set).
const _: () = assert!(api::MAX_SETS % 32 == 0);
static CHANGED: [AtomicU32; api::MAX_SETS / 32] = [const { AtomicU32::new(0) }; api::MAX_SETS / 32];

/// The set on screen: registry index and record.
fn current() -> Option<(usize, Options)> {
    let count = registry::shown_sets();
    if count == 0 {
        return None;
    }
    registry::shown(SET.load(Ordering::Relaxed) % count)
}
/// The row at the window's (page, row) of the set on screen, with its checked label count.
fn row_at(page: u32, row: u32) -> Option<(usize, Options, u32, usize)> {
    let (set, options) = current()?;
    let index = pages::row_index(page, row);
    let labels = registry::label_count(set, index);
    (index < options.row_count as usize && labels >= 2).then_some((set, options, index as u32, labels))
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

/// Whether Mod Options has anything to show: some mod's set passed the check.
pub fn available() -> bool {
    READY.load(Ordering::Acquire) && registry::shown_sets() > 0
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
    if mods && available() {
        SET.store(0, Ordering::Relaxed);
        CHANGED.iter().for_each(|w| w.store(0, Ordering::Relaxed));
        write_word(window, ours());
    } else {
        write_word(window, forgame());
    }
    true
}

/// Put ForGame's vtable back; true when the copy was on the window.
pub fn restore(menu: u32) -> bool {
    let Some(window) = window(menu) else { return false };
    if word(window) != ours() {
        return false;
    }
    write_word(window, forgame());
    true
}

/// After the window closed (from `forge_onUpdate`): `closed` for every set changed while it was open.
pub fn notify_closed() {
    let changed: [u32; api::MAX_SETS / 32] = core::array::from_fn(|w| CHANGED[w].swap(0, Ordering::AcqRel));
    for (set, options) in (0..registry::shown_sets()).filter_map(registry::shown) {
        if changed[set / 32] & (1 << (set % 32)) != 0 {
            if let Some(closed) = options.closed {
                closed(options.context);
            }
        }
    }
}

// The slots. `this` is the window the base update or redraw calls through.

extern "C" fn v_count(_this: u32) -> u32 {
    current().map_or(0, |(_, o)| o.row_count)
}

/// The game's text setter `strlen`s the title, so a null from the mod becomes an empty title.
extern "C" fn v_title(_this: u32) -> *const u8 {
    let title = current().map_or(core::ptr::null(), |(_, o)| (o.title.unwrap())(o.context, registry::language()));
    if title.is_null() { c"".as_ptr().cast() } else { title.cast() }
}

/// Fill the caller's row record: kind 8 shows `label[value]`, values 0..labels-1 wrapping. A row
/// the mod now describes with another label count than at the check is left blank.
extern "C" fn v_describe(_this: u32, record: u32, page: u32, row: u32) {
    let Some((_, options, index, labels)) = row_at(page, row) else { return };
    let Some(described) = registry::row(&options, index) else { return };
    if described.label_count as usize != labels {
        return;
    }
    write_word(record + RECORD_NAME, described.name as u32);
    write_word(record + RECORD_KIND, KIND_LABELS);
    write_byte(record + RECORD_WRAP, 1);
    write_half(record + RECORD_MIN, 0);
    write_half(record + RECORD_MAX, labels as u16 - 1);
    write_byte(record + RECORD_LABEL_COUNT, labels as u8);
    for i in 0..labels {
        // SAFETY: `row_acceptable` checked `labels` non-null pointers at `described.labels`.
        let label = unsafe { *described.labels.add(i) };
        write_word(record + RECORD_LABELS + i as u32 * 4, label as u32);
    }
}

extern "C" fn v_get(_this: u32, page: u32, row: u32) -> u32 {
    let Some((_, options, index, labels)) = row_at(page, row) else { return 0 };
    let value = (options.get.unwrap())(options.context, index);
    if (value as usize) < labels { value } else { 0 }
}

/// Called on every Left or Right while editing, and with the old value on B: passed on at once.
extern "C" fn v_set(_this: u32, page: u32, row: u32, _record: u32, value: u32) {
    let Some((set, options, index, labels)) = row_at(page, row) else { return };
    if (value as usize) < labels {
        (options.set.unwrap())(options.context, index, value);
        CHANGED[set / 32].fetch_or(1 << (set % 32), Ordering::AcqRel);
    }
}

/// The base redraw, then the cursor row's help line, as ForGame's redraw does with its own.
extern "C" fn v_redraw(this: u32) {
    native::base_redraw(this);
    let Some((_, options, index, _)) = row_at(half(this + WINDOW_PAGE) as u32, byte(this + WINDOW_ROW) as u32) else { return };
    if let Some(row) = registry::row(&options, index) {
        if !row.help.is_null() {
            native::help_line_raw(row.help);
        }
    }
}

/// Every update while shown: L and R switch sets while browsing. The window's cursor pages with
/// Left and Right and moves with Up and Down, and the base update reads only A, B, Left and Right,
/// so nothing else in the window answers L or R.
extern "C" fn v_frame(this: u32) {
    let count = registry::shown_sets();
    if count >= 2 {
        let language = text::language_index(registry::language());
        let (l, r) = native::shoulder_icons();
        guide_sync(&[(l, GUIDE_PREVIOUS[language].as_ptr()), (r, GUIDE_NEXT[language].as_ptr())]);
    }
    if word(this + WINDOW_STATE) != STATE_BROWSING || count < 2 {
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
    let next = pages::next_set(SET.load(Ordering::Relaxed) % count, count, forward);
    SET.store(next, Ordering::Relaxed);
    let rows = registry::shown(next).map_or(0, |(_, o)| o.row_count);
    native::cursor_length(this + WINDOW_CURSOR, rows);
    write_half(this + WINDOW_PAGE, 0);
    write_byte(this + WINDOW_ROW, 0);
    write_word(this + WINDOW_DIRTY, word(this + WINDOW_DIRTY) | 1);
    native::sound(TONE_MOVE);
}

/// The button guide, when it exists.
fn guide() -> Option<u32> {
    let cell = word(base() + GUIDE_CELL);
    let guide = if cell == 0 { 0 } else { native::ui_object(cell, 0, GUIDE_OBJECT) };
    (guide != 0).then_some(guide)
}
fn our_label(text: u32) -> bool {
    GUIDE_PREVIOUS.iter().chain(GUIDE_NEXT.iter()).any(|l| l.as_ptr() as u32 == text)
}

/// Leave exactly `want` ({icon, label}) among the guide's extra entries that carry a Purple-lib
/// label, adding missing ones in order and leaving the game's and other mods' entries alone. An
/// unwanted Purple-lib entry is freed by hand and the guide laid out again with its own preset.
pub fn guide_sync(want: &[(u32, *const c_char)]) {
    let Some(guide) = guide() else { return };
    let mut slots = [(GUIDE_FREE, 0u32); 4];
    for (i, slot) in slots.iter_mut().enumerate() {
        let at = guide + GUIDE_EXTRAS + i as u32 * 8;
        *slot = (word(at), word(at + 4));
    }
    let wanted = |(icon, text): (u32, u32)| want.iter().any(|&(i, l)| i == icon && l as u32 == text);
    let mut freed = false;
    for (i, slot) in slots.iter_mut().enumerate() {
        if slot.0 != GUIDE_FREE && our_label(slot.1) && !wanted(*slot) {
            let at = guide + GUIDE_EXTRAS + i as u32 * 8;
            write_word(at, GUIDE_FREE);
            write_word(at + 4, 0);
            *slot = (GUIDE_FREE, 0);
            freed = true;
        }
    }
    if freed {
        native::guide_layout(guide, word(guide + GUIDE_PRESET), word(guide + GUIDE_FLAGS));
    }
    for &(icon, label) in want {
        if slots.contains(&(icon, label as u32)) {
            continue;
        }
        let Some(free) = slots.iter_mut().find(|s| s.0 == GUIDE_FREE) else { return };
        native::guide_add(icon, label);
        *free = (icon, label as u32);
    }
}
