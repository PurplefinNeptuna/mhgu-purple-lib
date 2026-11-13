//! Mod Options in the game's own Options window (start menu object 31, `cUIOOptionWindowForGame`).
//! The window is opened through the game's Options runner with its vtable pointer swapped for a
//! copy of ForGame's whose count, title, describe, get, set, redraw and per-frame slots are ours;
//! those call the registered mods (`registry`). The shared base update keeps input, paging,
//! editing and B: every Left or Right in editing calls the set slot at once, and B restores the
//! value the row had when A was pressed. Numbers and text rows, and labels rows of more than 16
//! labels, are shown as three labels around the mod's value (`values`).
use crate::native::{self, base};
use crate::platform::{byte, half, readable, word, write_byte, write_half, write_word};
use crate::registry;
use crate::EVENTS;
use purple_lib_core::events::Event;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use purple_lib_core::api::{self, OptionRow, Options};
use purple_lib_core::pages;
use purple_lib_core::values::{self, Shape, Step, TEXT_BYTES};
use core::ffi::CStr;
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
/// The window is open with the copy (from `prepare` for Mod Options to `restore`), and the cursor's
/// set row there, from `v_frame`: what `purplelib_options_shown` and `purplelib_options_row` answer,
/// from any thread.
static OPEN: AtomicBool = AtomicBool::new(false);
static CURSOR: AtomicU32 = AtomicU32::new(0);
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
/// The row at the window's (page, row) of the set on screen: registry index, record, row index
/// and its shape from the check.
fn row_at(page: u32, row: u32) -> Option<(usize, Options, u32, Shape)> {
    let (set, options) = current()?;
    let index = pages::row_index(page, row);
    let shape = registry::shape(set, index)?;
    (index < options.row_count as usize).then_some((set, options, index as u32, shape))
}

/// The mod's value for a row, 0 when it is not below the row's value count.
fn value_of(options: &Options, index: u32, shape: Shape) -> u32 {
    let value = (options.get.unwrap())(options.context, index);
    if value < shape.count { value } else { 0 }
}
fn changed(set: usize) {
    CHANGED[set / 32].fetch_or(1 << (set % 32), Ordering::AcqRel);
}

/// Text for the three labels of a long row on each of the page's eight rows. Only the game's
/// update and redraw write and read them, on the game's thread; the window's text setter takes
/// the pointers, and the buffers are never freed.
struct Texts(UnsafeCell<[[[u8; TEXT_BYTES]; 3]; pages::ROWS_PER_PAGE as usize]>);
// SAFETY: see above.
unsafe impl Sync for Texts {}
static TEXTS: Texts = Texts(UnsafeCell::new([[[0; TEXT_BYTES]; 3]; pages::ROWS_PER_PAGE as usize]));

/// Write the text of `value` into the buffer of label `slot` on page row `row`; its address.
fn value_text(options: &Options, row: &OptionRow, index: u32, value: u32, page_row: u32, slot: usize) -> u32 {
    // SAFETY: game thread only, as `Texts` says; nothing holds a reference across calls.
    let out = unsafe { &mut (*TEXTS.0.get())[page_row as usize % pages::ROWS_PER_PAGE as usize][slot] };
    if row.kind == api::ROW_LABELS {
        // SAFETY: `labels_present` checked every label at the first update, and `value` is below
        // the row's label count.
        let label = unsafe { *row.labels.add(value as usize) };
        let bytes = if label.is_null() { &[][..] } else { unsafe { CStr::from_ptr(label) }.to_bytes() };
        values::copy_text(bytes, out);
    } else if row.kind == api::ROW_NUMBERS {
        let suffix = if row.suffix.is_null() { &[][..] } else { unsafe { CStr::from_ptr(row.suffix) }.to_bytes() };
        values::number_text(row.first, row.step, value, suffix, out);
    } else {
        let text = registry::value_text(options, index, value);
        // SAFETY: a NUL-terminated string from the mod, valid until its next call.
        let bytes = if text.is_null() { &[][..] } else { unsafe { CStr::from_ptr(text) }.to_bytes() };
        values::copy_text(bytes, out);
    }
    out.as_ptr() as u32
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
    let replace: [(u32, u32); 9] = [
        (SLOT_UPDATE, v_update as *const () as u32),
        (SLOT_COUNT, v_count as *const () as u32),
        (SLOT_TITLE, v_title as *const () as u32),
        (SLOT_DESCRIBE, v_describe as *const () as u32),
        (SLOT_GET, v_get as *const () as u32),
        (SLOT_SET, v_set as *const () as u32),
        (SLOT_STATE, v_state as *const () as u32),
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
        CURSOR.store(0, Ordering::Relaxed);
        write_word(window, ours());
        OPEN.store(true, Ordering::Release);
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
    OPEN.store(false, Ordering::Release);
    write_word(window, forgame());
    true
}

/// The registered set whose mod passed `options` is the one on screen.
fn on_screen(options: *const Options) -> bool {
    OPEN.load(Ordering::Acquire) && current().is_some_and(|(set, _)| registry::address(set) == options as u32)
}

/// True while the Options window is open on the set registered with `options` (the record the mod
/// passed to `purplelib_add_options`): from when it opens or L/R reach it, to when L/R leave it or
/// the window closes, the forced close included. Any thread.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_options_shown(options: *const Options) -> bool {
    on_screen(options)
}

/// The row under the cursor (0-based, across pages) while that set is on screen, else -1.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_options_row(options: *const Options) -> i32 {
    if on_screen(options) { CURSOR.load(Ordering::Acquire) as i32 } else { -1 }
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

/// Fill the caller's row record, kind 8 (`label[value]`). A labels row of up to 16 labels gives the
/// window its labels and lets it step 0..count-1, wrapping unless the row stops. Any other row
/// shows three labels around the mod's value (`values::Range::window`). A row the mod now describes with
/// another shape than at the check is left blank.
extern "C" fn v_describe(_this: u32, record: u32, page: u32, row: u32) {
    let Some((_, options, index, shape)) = row_at(page, row) else { return };
    let Some(described) = registry::row(&options, index) else { return };
    if Shape::of(&described) != shape {
        return;
    }
    write_word(record + RECORD_NAME, described.name as u32);
    write_word(record + RECORD_KIND, KIND_LABELS);
    if shape.action() {
        // One label, the text on the right, and nothing to step: A never reaches editing.
        let text = if described.label_count == 1 { unsafe { *described.labels } } else { c"".as_ptr() };
        write_byte(record + RECORD_WRAP, 0);
        write_half(record + RECORD_MIN, 0);
        write_half(record + RECORD_MAX, 0);
        write_byte(record + RECORD_LABEL_COUNT, 1);
        write_word(record + RECORD_LABELS, text as u32);
        return;
    }
    if !shape.long_at(index as usize) {
        write_byte(record + RECORD_WRAP, shape.wraps as u8);
        write_half(record + RECORD_MIN, 0);
        write_half(record + RECORD_MAX, shape.count as u16 - 1);
        write_byte(record + RECORD_LABEL_COUNT, shape.count as u8);
        for i in 0..shape.count as usize {
            // SAFETY: `row_acceptable` checked `count` non-null pointers at `described.labels`.
            let label = unsafe { *described.labels.add(i) };
            write_word(record + RECORD_LABELS + i as u32 * 4, label as u32);
        }
        return;
    }
    let window = shape.range().window(value_of(&options, index, shape));
    write_byte(record + RECORD_WRAP, 0);
    write_half(record + RECORD_MIN, window.min);
    write_half(record + RECORD_MAX, window.max);
    write_byte(record + RECORD_LABEL_COUNT, 3);
    for (slot, &value) in window.labels.iter().enumerate() {
        let text = value_text(&options, &described, index, value, row, slot);
        write_word(record + RECORD_LABELS + slot as u32 * 4, text);
    }
}

/// A labels row's value; a long row is always on its middle label, an action row on its only one.
extern "C" fn v_get(_this: u32, page: u32, row: u32) -> u32 {
    let Some((_, options, index, shape)) = row_at(page, row) else { return 0 };
    if shape.action() {
        0
    } else if shape.long_at(index as usize) {
        values::CURRENT
    } else {
        value_of(&options, index, shape)
    }
}

/// Called on every Left or Right while editing, and with the value from when A was pressed on a
/// cancel: passed on at once. For a long row 0 and 2 step back and forward, and 1 is the cancel,
/// which restores the value `v_frame` recorded before editing began.
extern "C" fn v_set(_this: u32, page: u32, row: u32, _record: u32, value: u32) {
    let Some((set, options, index, shape)) = row_at(page, row) else { return };
    if shape.action() {
        return;
    }
    let to = if !shape.long_at(index as usize) {
        (value < shape.count).then_some(value)
    } else {
        match shape.range().step(value_of(&options, index, shape), value) {
            Step::To(to) => Some(to),
            Step::Cancel => before_editing(set, index),
            Step::Ignore => None,
        }
    };
    if let Some(to) = to {
        (options.set.unwrap())(options.context, index, to);
        changed(set);
    }
}

/// Called whenever the base update stores a new state. A on an action row has just entered
/// editing (state 2, the cursor in its editing mode, the A tone played): put the window back to
/// browsing as leaving editing does (`0x5e5bc4`..`0x5e5c00`), and have `forge_onUpdate` call the
/// set's `action`.
extern "C" fn v_state(this: u32, page: u32, row: u32, _record: u32) {
    if word(this + WINDOW_STATE) != STATE_EDITING {
        return;
    }
    let Some((set, _, index, shape)) = row_at(page, row) else { return };
    if !shape.action() {
        return;
    }
    native::cursor_mode(this + WINDOW_CURSOR, 0);
    write_word(this + WINDOW_STATE, STATE_BROWSING);
    write_word(this + WINDOW_DIRTY, word(this + WINDOW_DIRTY) | 1);
    EVENTS.push(Event::Action { set: set as u8, row: index as u8 });
}

/// From `forge_onUpdate`: the set's `action` for row `row`.
pub fn action(set: usize, row: u32) {
    let shown = (0..registry::shown_sets()).filter_map(registry::shown).find(|&(index, _)| index == set);
    if let Some((_, options)) = shown {
        if let Some(action) = options.action {
            action(options.context, row);
        }
    }
}

/// The cursor row's value while browsing, so a cancel can restore it: registry index, row index
/// and value, packed as set << 24 | row << 16 | value, or u32::MAX for none.
static BEFORE: AtomicU32 = AtomicU32::new(u32::MAX);
fn before_editing(set: usize, index: u32) -> Option<u32> {
    let packed = BEFORE.load(Ordering::Relaxed);
    (packed != u32::MAX && packed >> 24 == set as u32 && (packed >> 16 & 0xff) == index).then_some(packed & 0xffff)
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

/// Every update while shown. Browsing: remember the cursor row's value for a cancel, and L and R
/// switch sets (the window's cursor pages with Left and Right and moves with Up and Down, and the
/// base update reads only A, B, Left and Right, so nothing else answers L or R). Editing: a held
/// Left or Right steps the row, which the base update does only on a press.
extern "C" fn v_frame(this: u32) {
    let count = registry::shown_sets();
    if count >= 2 {
        let language = text::language_index(registry::language());
        let (l, r) = native::shoulder_icons();
        guide_sync(&[(l, GUIDE_PREVIOUS[language].as_ptr()), (r, GUIDE_NEXT[language].as_ptr())]);
    }
    let pad = word(base() + PAD_CELL);
    let (page, row) = (half(this + WINDOW_PAGE) as u32, byte(this + WINDOW_ROW) as u32);
    CURSOR.store(pages::row_index(page, row) as u32, Ordering::Release);
    let state = word(this + WINDOW_STATE);
    if state == STATE_EDITING {
        if pad != 0 {
            hold(this, page, row, word(pad + PAD_PRESSED), word(pad + PAD_REPEAT));
        }
        return;
    }
    if state != STATE_BROWSING {
        return;
    }
    remember(page, row);
    if pad != 0 && word(pad + PAD_PRESSED) & native::help_button() != 0 {
        press_help();
        return;
    }
    if count < 2 || pad == 0 {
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

// ---- Diagnostic: (−) in Mod Options opens the game's Village/Hub help ----
//
// What phase 1 of `work/purple-lib-mod-help/PLAN.md` measures: whether `0x65ed60` opens the help
// from the Options page, whether the window keeps still while the copy's update waits, and what
// the help leaves in the button guide. `forge_onUpdate` logs the values (`log_help_diagnostic`).

/// The help opened from Mod Options is open: the copy's update waits.
static HELP_OPEN_FROM_OPTIONS: AtomicBool = AtomicBool::new(false);
/// At the press: `NO_HELP`, manager-cell +0x200 and +0x1a4, whether the help opened; the guide's
/// preset and flags before opening and after the close.
pub static DIAG: [AtomicU32; 11] = [const { AtomicU32::new(0) }; 11];
pub const DIAG_NO_HELP: usize = 0;
pub const DIAG_BLOCK: usize = 1;
pub const DIAG_OPEN_BLOCK: usize = 2;
pub const DIAG_OPENED: usize = 3;
pub const DIAG_PRESET: usize = 4;
pub const DIAG_FLAGS: usize = 5;
pub const DIAG_PRESET_AFTER: usize = 6;
pub const DIAG_FLAGS_AFTER: usize = 7;
/// The quest start menu's +0xb0c at the press (0xffffffff outside a quest), and the frames the help
/// stayed open.
pub const DIAG_QUEST_STATE: usize = 8;
pub const DIAG_FRAMES: usize = 9;
/// `NO_HELP` after the help closed.
pub const DIAG_NO_HELP_AFTER: usize = 10;

/// The help screen object, or 0.
fn help_object() -> u32 {
    let cell = word(base() + GUIDE_CELL);
    if cell == 0 { 0 } else { native::ui_object(cell, 0, HELP_OBJECT) }
}
fn help_is_open() -> bool {
    let help = help_object();
    help != 0 && word(help + HELP_MODE_FIELD) != 0xff
}

/// The help button while browsing: open the game's Village/Hub help over the window.
fn press_help() {
    let cell = word(base() + GUIDE_CELL);
    DIAG[DIAG_NO_HELP].store(word(base() + NO_HELP), Ordering::Relaxed);
    DIAG[DIAG_BLOCK].store(if cell == 0 { 0xffff } else { byte(cell + UI_CELL_HELP_BLOCK) as u32 }, Ordering::Relaxed);
    DIAG[DIAG_OPEN_BLOCK].store(if cell == 0 { 0xffff } else { word(cell + UI_CELL_OPEN_BLOCK) }, Ordering::Relaxed);
    if let Some(guide) = guide() {
        DIAG[DIAG_PRESET].store(word(guide + GUIDE_PRESET), Ordering::Relaxed);
        DIAG[DIAG_FLAGS].store(word(guide + GUIDE_FLAGS), Ordering::Relaxed);
    }
    let quest = native::quest_menu();
    DIAG[DIAG_QUEST_STATE].store(if quest == 0 { u32::MAX } else { word(quest + QUEST_MENU_STATE) }, Ordering::Relaxed);
    DIAG[DIAG_FRAMES].store(0, Ordering::Relaxed);
    // The page sets `NO_HELP`; only the opener reads it during this call, so clear it through the
    // game's setter for the call and set it again after, as the page had it.
    let no_help = word(base() + NO_HELP) != 0;
    native::no_help(false);
    native::help_open(DIAGNOSTIC_CATEGORY, 0xffff);
    if no_help {
        native::no_help(true);
    }
    let opened = help_is_open();
    DIAG[DIAG_OPENED].store(opened as u32, Ordering::Relaxed);
    HELP_OPEN_FROM_OPTIONS.store(opened, Ordering::Release);
    EVENTS.push(Event::HelpDiagnostic { stage: 1 });
}

/// The copy's slot 0x4c: ForGame's update, except while the help opened from Mod Options is open,
/// when the window takes no input; once that help has closed, the window redraws and goes on.
extern "C" fn v_update(this: u32) {
    if HELP_OPEN_FROM_OPTIONS.load(Ordering::Acquire) {
        if help_is_open() {
            DIAG[DIAG_FRAMES].fetch_add(1, Ordering::Relaxed);
            return;
        }
        HELP_OPEN_FROM_OPTIONS.store(false, Ordering::Release);
        DIAG[DIAG_NO_HELP_AFTER].store(word(base() + NO_HELP), Ordering::Relaxed);
        if let Some(guide) = guide() {
            DIAG[DIAG_PRESET_AFTER].store(word(guide + GUIDE_PRESET), Ordering::Relaxed);
            DIAG[DIAG_FLAGS_AFTER].store(word(guide + GUIDE_FLAGS), Ordering::Relaxed);
        }
        write_word(this + WINDOW_DIRTY, word(this + WINDOW_DIRTY) | 1);
        EVENTS.push(Event::HelpDiagnostic { stage: 2 });
    }
    native::forgame_update(this);
}

/// Record a long cursor row's value while browsing: the last one before A is the value a cancel
/// restores. Browsing never calls `set`, so it cannot change between that frame and A.
fn remember(page: u32, row: u32) {
    let packed = match row_at(page, row) {
        Some((set, options, index, shape)) if shape.long_at(index as usize) => {
            (set as u32) << 24 | index << 16 | value_of(&options, index, shape)
        }
        _ => u32::MAX,
    };
    BEFORE.store(packed, Ordering::Relaxed);
}

/// A held Left or Right on the edited row: one step on each of the game's repeat bits that is not
/// this frame's press, applied as the base update applies a press (set, redraw bit, step tone).
fn hold(this: u32, page: u32, row: u32, pressed: u32, repeat: u32) {
    let Some((set, options, index, shape)) = row_at(page, row) else { return };
    if shape.action() {
        return;
    }
    if let Step::To(to) = shape.range().repeat(value_of(&options, index, shape), pressed, repeat) {
        (options.set.unwrap())(options.context, index, to);
        changed(set);
        write_word(this + WINDOW_DIRTY, word(this + WINDOW_DIRTY) | 1);
        native::sound(TONE_MOVE);
    }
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
