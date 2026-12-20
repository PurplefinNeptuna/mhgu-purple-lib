//! Mod Options in the game's own Options window (start menu object 31, `cUIOOptionWindowForGame`).
//! It opens on a list of the mods' sets, one row each; A opens a set and B in a set goes back to
//! the list. The window is opened through the game's Options runner with its vtable pointer swapped for a
//! copy of ForGame's whose update, count, title, describe, get, set, redraw and per-frame slots are ours;
//! those call the registered mods (`registry`). The shared base update keeps input, paging,
//! editing and B: every Left or Right in editing calls the set slot at once, and B restores the
//! value the row had when A was pressed. Numbers and text rows, and labels rows of more than 16
//! labels, are shown as three labels around the mod's value (`values`). A on a row with
//! `ROW_LIST` shows its values as a list instead (`picker`).
use crate::guide::guide_sync;
use crate::native::{self, base};
use crate::navigation::{self, current, row_at};
use crate::platform::{byte, half, readable, word, write_byte, write_half, write_word};
use crate::rows::{self, changed, value_of, value_text};
use crate::EVENTS;
use crate::{disabled, help, picker, registry};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use purple_lib_core::api::{Options, ROW_DISABLED};
use purple_lib_core::events::Event;
use purple_lib_core::pages;
use purple_lib_core::registry::{CHANGED, PASSED};
use purple_lib_core::text::{self, EMPTY, GUIDE_HELP, MOD_OPTIONS, MOD_OPTIONS_HELP};
use purple_lib_core::values::{self, Shape, Step};
use purple_lib_core::{menu::*, pad::*, window::*};

const WORDS: usize = VTABLE_HEADER_WORDS + VTABLE_WORDS;
struct Table(UnsafeCell<[u32; WORDS]>);
// SAFETY: written once in `build`, before any hook or virtual call can read it.
unsafe impl Sync for Table {}
static TABLE: Table = Table(UnsafeCell::new([0; WORDS]));
static READY: AtomicBool = AtomicBool::new(false);

/// The window is open with the copy (from `prepare` for Mod Options to `restore`), and the cursor's
/// set row there, from `v_frame`: what `purplelib_options_shown` and `purplelib_options_row` answer,
/// from any thread.
static OPEN: AtomicBool = AtomicBool::new(false);
static CURSOR: AtomicU32 = AtomicU32::new(0);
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
    if FORGAME_SLOTS
        .iter()
        .any(|&(slot, offset)| word(forgame() + slot) != base() + offset)
    {
        return Err("Inactive: Options window vtable differs");
    }
    // SAFETY: called before any hook is installed, so nothing reads the table during this write.
    let table = unsafe { &mut *TABLE.0.get() };
    for (i, slot) in table.iter_mut().enumerate() {
        *slot = word(source + i as u32 * 4);
    }
    let replace: [(u32, u32); 9] = [
        (
            purple_lib_core::disabled::SLOT_UPDATE,
            disabled::update as *const () as u32,
        ),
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

/// Whether the window copy is built, so the submenu may offer Mod Options at all.
pub fn ready() -> bool {
    READY.load(Ordering::Acquire)
}

/// Whether Mod Options has anything to show: some mod's set passed the check.
pub fn available() -> bool {
    ready() && registry::shown_sets() > 0
}

/// The start menu's Options window, when its vtable is ForGame's or our copy.
fn window(menu: u32) -> Option<u32> {
    let objects = word(menu + MENU_OBJECTS);
    let window = if objects == 0 {
        0
    } else {
        word(objects + OPTION_WINDOW * 4)
    };
    (window != 0 && [forgame(), ours()].contains(&word(window))).then_some(window)
}

/// Before the runner opens the window: the copy for Mod Options, ForGame's for the game's
/// Options. False when the window is missing or has a vtable this plugin does not know.
pub fn prepare(menu: u32, mods: bool) -> bool {
    let Some(window) = window(menu) else { return false };
    if mods && available() {
        navigation::reset();
        picker::reset();
        rows::clear_changed();
        CURSOR.store(0, Ordering::Relaxed);
        disabled::restore();
        write_word(window, ours());
        OPEN.store(true, Ordering::Release);
        crate::wrap::enable();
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
    navigation::reset();
    picker::reset();
    crate::wrap::restore();
    disabled::restore();
    write_word(window, forgame());
    true
}

/// The registered set whose mod passed `options` is the one on screen.
fn on_screen(options: *const Options) -> bool {
    OPEN.load(Ordering::Acquire) && current().is_some_and(|(set, _)| registry::OPTIONS.key(set) == options as u32)
}

/// True while the Options window is open on the set registered with `options` (the record the mod
/// passed to `purplelib_add_options`): from when A on the list opens it, to when B goes back to the
/// list or the window closes, the forced close included. Any thread.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_options_shown(options: *const Options) -> bool {
    on_screen(options)
}

/// True while the own help screen (`purplelib_add_set_help`) of the set registered with `options`
/// is open over the Options window, until the update after it closes. `purplelib_options_shown`
/// stays true meanwhile: the page is still the one the window shows. Any thread.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_help_shown(options: *const Options) -> bool {
    crate::help::help_set().is_some_and(|set| registry::OPTIONS.key(set) == options as u32)
}

/// The row under the cursor (0-based, across pages) while that set is on screen, else -1; -1 too on a
/// page without rows.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_options_row(options: *const Options) -> i32 {
    if on_screen(options) {
        CURSOR.load(Ordering::Acquire) as i32
    } else {
        -1
    }
}

/// After the window closed (from `forge_onUpdate`): `closed` for every set changed while it was open.
pub fn notify_closed() {
    for set in 0..registry::OPTIONS.len() {
        if registry::OPTIONS.take(set, CHANGED) {
            if let Some((closed, context)) = registry::OPTIONS.get(set).and_then(|o| Some((o.closed?, o.context))) {
                closed(context);
            }
        }
    }
}

// The slots. `this` is the window the base update or redraw calls through.

extern "C" fn v_count(_this: u32) -> u32 {
    if picker::picking().is_some() {
        return picker::count();
    }
    if navigation::in_set() {
        navigation::shown_rows()
    } else {
        registry::shown_sets() as u32
    }
}

/// The game's text setter `strlen`s the title, so a null from the mod becomes an empty title.
extern "C" fn v_title(_this: u32) -> *const u8 {
    if picker::picking().is_some() {
        return picker::title();
    }
    if !navigation::in_set() {
        return MOD_OPTIONS[text::language_index(registry::language())].as_ptr().cast();
    }
    let title = current().map_or(core::ptr::null(), |(_, o)| {
        (o.title.unwrap())(o.context, registry::language())
    });
    if title.is_null() {
        c"".as_ptr().cast()
    } else {
        title.cast()
    }
}

/// Fill the caller's row record, kind 8 (`label[value]`). A labels row of up to 16 labels gives the
/// window its labels and lets it step 0..count-1, wrapping unless the row stops. Any other row
/// shows three labels around the mod's value (`values::Range::window`). A row the mod now describes with
/// another shape than when the page opened is left blank, and A on it is denied as on a disabled row. Only a
/// page's own rows can be disabled.
extern "C" fn v_describe(_this: u32, record: u32, page: u32, row: u32) {
    disabled::mark(row, false);
    // The redraw uses one record for all eight rows and never clears it.
    action_record(record, c"".as_ptr() as u32);
    if picker::picking().is_some() {
        picker::describe(record, page, row);
        return;
    }
    if !navigation::in_set() {
        list_row(record, page, row);
        return;
    }
    if navigation::empty() {
        if pages::row_index(page, row) == 0 {
            disabled::mark(row, true);
            action_record(record, EMPTY[text::language_index(registry::language())].as_ptr() as u32);
        }
        return;
    }
    // Blank until the checks below pass.
    disabled::mark(row, (pages::row_index(page, row) as u32) < navigation::row_count());
    let Some((set, options, index, shape)) = row_at(page, row) else {
        return;
    };
    let Some(described) = registry::row(&options, index) else {
        return;
    };
    // A page row whose child was refused is left blank, as a row whose shape changed.
    if Shape::of(&described) != shape || shape.page() && registry::child_of(set, index).is_none() {
        return;
    }
    disabled::mark(row, described.flags & ROW_DISABLED != 0);
    write_word(record + RECORD_NAME, described.name as u32);
    write_word(record + RECORD_KIND, KIND_LABELS);
    if shape.no_value() {
        // One label, the text on the right, and nothing to step: A never reaches editing.
        let text = if described.label_count == 1 {
            unsafe { *described.labels }
        } else {
            c"".as_ptr()
        };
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

/// A list row: the set's title, drawn as an action row (one empty label, nothing to step).
fn list_row(record: u32, page: u32, row: u32) {
    let Some((_, options)) = registry::shown(pages::row_index(page, row)) else {
        return;
    };
    let title = (options.title.unwrap())(options.context, registry::language());
    action_record(record, if title.is_null() { c"".as_ptr() } else { title } as u32);
}

/// A row named `name`, drawn as an action row: one empty label, nothing to step.
pub(crate) fn action_record(record: u32, name: u32) {
    write_word(record + RECORD_NAME, name);
    write_word(record + RECORD_KIND, KIND_LABELS);
    write_byte(record + RECORD_WRAP, 0);
    write_half(record + RECORD_MIN, 0);
    write_half(record + RECORD_MAX, 0);
    write_byte(record + RECORD_LABEL_COUNT, 1);
    write_word(record + RECORD_LABELS, c"".as_ptr() as u32);
}

/// A labels row's value; a long row is always on its middle label, an action row on its only one.
extern "C" fn v_get(_this: u32, page: u32, row: u32) -> u32 {
    if picker::picking().is_some() {
        return 0;
    }
    let Some((_, options, index, shape)) = row_at(page, row) else {
        return 0;
    };
    if shape.no_value() {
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
    if picker::picking().is_some() {
        return;
    }
    let Some((set, options, index, shape)) = row_at(page, row) else {
        return;
    };
    if shape.no_value() {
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
/// set's `action`. On the list, A opens the set on that row instead. A on a `ROW_LIST` row opens
/// its picker list, and A on that list picks the value.
extern "C" fn v_state(this: u32, page: u32, row: u32, _record: u32) {
    if word(this + WINDOW_STATE) != STATE_EDITING {
        return;
    }
    if picker::picking().is_some() {
        browse(this);
        picker::pick(this, page, row);
        return;
    }
    if !navigation::in_set() {
        browse(this);
        let n = pages::row_index(page, row);
        if let Some((set, _)) = registry::shown(n) {
            navigation::open(this, set, n as u32);
        }
        return;
    }
    let Some((set, options, index, shape)) = row_at(page, row) else {
        browse(this);
        return;
    };
    if shape.list {
        browse(this);
        picker::open(this, &options, index, shape);
        return;
    }
    if shape.page() {
        browse(this);
        // A blank page row (its child refused) does nothing.
        if let Some(child) = registry::child_of(set, index) {
            navigation::open(this, child, index);
        }
        return;
    }
    if !shape.action() {
        return;
    }
    browse(this);
    EVENTS.push(Event::Action {
        set: set as u16,
        row: index as u16,
    });
}

/// Leave editing as `0x5e5bc4`..`0x5e5c00` does: the cursor's browsing mode, state 1, the dirty bit.
fn browse(this: u32) {
    native::cursor_mode(this + WINDOW_CURSOR, 0);
    write_word(this + WINDOW_STATE, STATE_BROWSING);
    write_word(this + WINDOW_DIRTY, word(this + WINDOW_DIRTY) | 1);
}

/// From `forge_onUpdate`: the set's `action` for row `row`.
pub fn action(set: usize, row: u32) {
    if !registry::OPTIONS.marked(set, PASSED) {
        return;
    }
    if let Some((action, context)) = registry::OPTIONS.get(set).and_then(|o| Some((o.action?, o.context))) {
        action(context, row);
    }
}

/// The cursor row while browsing, as set << 16 | row, or u32::MAX for none (both stay below 0xffff), and
/// its value, so a cancel can restore it. Game thread only.
static BEFORE: AtomicU32 = AtomicU32::new(u32::MAX);
static BEFORE_VALUE: AtomicU32 = AtomicU32::new(0);
fn before_editing(set: usize, index: u32) -> Option<u32> {
    let same = BEFORE.load(Ordering::Relaxed) == (set as u32) << 16 | index;
    same.then(|| BEFORE_VALUE.load(Ordering::Relaxed))
}

/// The base redraw, then the disabled rows' color and the cursor row's help line, as ForGame's
/// redraw does with its own.
extern "C" fn v_redraw(this: u32) {
    disabled::clear();
    native::base_redraw(this);
    disabled::apply(this);
    if picker::picking().is_some() {
        let (page, row) = (half(this + WINDOW_PAGE) as u32, byte(this + WINDOW_ROW) as u32);
        picker::follow(page, row);
        picker::help_line(page, row);
        return;
    }
    if !navigation::in_set() {
        native::help_line(MOD_OPTIONS_HELP[text::language_index(registry::language())]);
        return;
    }
    let cursor = row_at(half(this + WINDOW_PAGE) as u32, byte(this + WINDOW_ROW) as u32);
    // The base redraw leaves the bar as it was, so a row with no help line writes an empty one;
    // otherwise the previous row's line would stay.
    match cursor.and_then(|(_, options, index, _)| registry::row(&options, index)) {
        Some(row) if !row.help.is_null() => native::help_line_raw(row.help),
        _ => native::help_line(c""),
    }
}

/// Every update while shown. B in a set: back to the list on its row, instead of the close the
/// base update just asked for (it already played the cancel tone); B in a picker list: back to the
/// set, and nothing else runs while the list is on screen. Browsing a set: remember the
/// cursor row's value for a cancel, and the help button opens the set's own help. Editing: a held
/// Left or Right steps the row, which the base update does only on a press.
extern "C" fn v_frame(this: u32) {
    let state = word(this + WINDOW_STATE);
    let back = state == STATE_CLOSING && word(this + WINDOW_RUNNING) == RUNNING_CLOSING;
    if picker::picking().is_some() {
        if back {
            write_word(this + WINDOW_STATE, STATE_BROWSING);
            write_word(this + WINDOW_RUNNING, RUNNING_OPEN);
            picker::cancel(this);
        }
        guide_sync(&[]);
        return;
    }
    if navigation::in_set() && back {
        write_word(this + WINDOW_STATE, STATE_BROWSING);
        write_word(this + WINDOW_RUNNING, RUNNING_OPEN);
        navigation::back(this);
        guide_sync(&[]);
        return;
    }
    let language = text::language_index(registry::language());
    let has_help = current().is_some_and(|(set, _)| help::set_has_help(set));
    if has_help {
        guide_sync(&[(native::help_icon(), GUIDE_HELP[language].as_ptr())]);
    } else {
        guide_sync(&[]);
    }
    let pad = word(base() + PAD_CELL);
    let (page, row) = (half(this + WINDOW_PAGE) as u32, byte(this + WINDOW_ROW) as u32);
    cursor_at(page, row);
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
    if has_help && pad != 0 && word(pad + PAD_PRESSED) & native::help_button() != 0 {
        if let Some((set, _)) = current() {
            if !help::open_set_help(set) {
                EVENTS.push(Event::SetHelpRefused);
            }
        }
    }
}

/// Keep the cursor's row for `purplelib_options_row`; none on a page without rows.
pub fn cursor_at(page: u32, row: u32) {
    let cursor = if navigation::empty() {
        u32::MAX
    } else {
        pages::row_index(page, row) as u32
    };
    CURSOR.store(cursor, Ordering::Release);
}

/// Record a long cursor row's value while browsing: the last one before A is the value a cancel
/// restores. Browsing never calls `set`, so it cannot change between that frame and A.
fn remember(page: u32, row: u32) {
    let at = match row_at(page, row) {
        Some((set, options, index, shape)) if shape.long_at(index as usize) => {
            BEFORE_VALUE.store(value_of(&options, index, shape), Ordering::Relaxed);
            (set as u32) << 16 | index
        }
        _ => u32::MAX,
    };
    BEFORE.store(at, Ordering::Relaxed);
}

/// A held Left or Right on the edited row: one step on each of the game's repeat bits that is not
/// this frame's press, applied as the base update applies a press (set, redraw bit, step tone).
fn hold(this: u32, page: u32, row: u32, pressed: u32, repeat: u32) {
    let Some((set, options, index, shape)) = row_at(page, row) else {
        return;
    };
    if shape.no_value() {
        return;
    }
    if let Step::To(to) = shape.range().repeat(value_of(&options, index, shape), pressed, repeat) {
        (options.set.unwrap())(options.context, index, to);
        changed(set);
        write_word(this + WINDOW_DIRTY, word(this + WINDOW_DIRTY) | 1);
        native::sound(TONE_MOVE);
    }
}
