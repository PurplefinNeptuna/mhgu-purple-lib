//! Mod help topics in the game's help. At the first update each category that got topics is
//! pointed at a plugin copy of its record, whose topic array is the game's topics followed by the
//! added ones; the grid fill and the page view draw then get the added topics' text written over
//! the native text they drew, and A on a topic with an `open` callback closes the help and calls it.
//!
//! A set's own help (`purplelib_add_set_help`), opened by the help button in Mod Options: while it
//! is open, category `SET_HELP_CATEGORY`'s table word points at a record holding only that set's
//! topics, and the caption bar shows the set's title.
use crate::hooks::original;
use crate::native::{self, base};
use crate::platform::{byte, half, permissions, readable, word, write_word};
use crate::{registry, ACTIVE, EVENTS};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use purple_lib_core::api::{Help, MAX_TOPICS_A_SET};
use purple_lib_core::events::Event;
use purple_lib_core::help::{self, CATEGORIES, MAX_TOPICS};
use purple_lib_core::{guide::*, help::*, signatures::*};

/// Per category: the record copy (3 words) and the topic array (16 bytes a topic).
struct Storage {
    records: [[u32; 3]; CATEGORIES],
    topics: [[u32; MAX_TOPICS * 4]; CATEGORIES],
}
struct Shared(UnsafeCell<Storage>);
// SAFETY: written only in `install`, before the table entries point at it; read-only afterwards.
unsafe impl Sync for Shared {}
static STORAGE: Shared = Shared(UnsafeCell::new(Storage {
    records: [[0; 3]; CATEGORIES],
    topics: [[0; MAX_TOPICS * 4]; CATEGORIES],
}));
/// Native topic count per category once its copy is published; 0xff for a category left alone.
static NATIVE: [AtomicU8; CATEGORIES] = [const { AtomicU8::new(0xff) }; CATEGORIES];
/// Per category, the registry index of each added topic in array order.
static ADDED: [[AtomicU8; MAX_TOPICS]; CATEGORIES] =
    [const { [const { AtomicU8::new(0xff) }; MAX_TOPICS] }; CATEGORIES];

/// The record and topic array of the set help that is open. Written only by `open_set_help` before
/// the table word points at it, on the game's thread.
struct SetStorage {
    record: [u32; 3],
    topics: [u32; MAX_TOPICS_A_SET * 4],
}
struct SetShared(UnsafeCell<SetStorage>);
// SAFETY: see above.
unsafe impl Sync for SetShared {}
static SET_STORAGE: SetShared = SetShared(UnsafeCell::new(SetStorage {
    record: [0; 3],
    topics: [0; MAX_TOPICS_A_SET * 4],
}));
/// The set whose help is open: its registry index + 1, or 0; the table word it replaced; and the set
/// help registry index of each topic in array order.
static SET_OPEN: AtomicU32 = AtomicU32::new(0);
static SET_REPLACED: AtomicU32 = AtomicU32::new(0);
static SET_TOPIC: [AtomicU8; MAX_TOPICS_A_SET] = [const { AtomicU8::new(0xff) }; MAX_TOPICS_A_SET];

/// The help screen object, or 0.
fn help_object() -> u32 {
    let cell = word(base() + GUIDE_CELL);
    if cell == 0 {
        0
    } else {
        native::ui_object(cell, 0, HELP_OBJECT)
    }
}
fn help_is_open() -> bool {
    let help = help_object();
    help != 0 && word(help + HELP_MODE_FIELD) != 0xff
}

/// Whether the set with registry index `set` has help topics.
pub fn set_has_help(set: usize) -> bool {
    registry::set_topics(set).next().is_some()
}

/// Open the help of the set with registry index `set` over the Options window: point
/// `SET_HELP_CATEGORY` at a record of its topics, then open that category's grid with the game's
/// opener. The Options page sets the game's no-help flag, which only the opener reads during the
/// call, so it is cleared through the game's setter for the call and set again after (seen on Eden
/// and MHGURecomp). False, with the table as it was, when the game refused.
pub fn open_set_help(set: usize) -> bool {
    if SET_OPEN.load(Ordering::Acquire) != 0 || help_is_open() {
        return false;
    }
    let slot = base() + HELP_TABLE + SET_HELP_CATEGORY * 4;
    let replaced = word(slot);
    if permissions(slot) != Some(3) || replaced == 0 || !readable(replaced, HELP_RECORD_BYTES as u32) {
        return false;
    }
    // SAFETY: game thread; the table word does not point at the storage until written below.
    let storage = unsafe { &mut *SET_STORAGE.0.get() };
    let table = half(replaced + HELP_RECORD_BODY_TABLE);
    let mut count = 0;
    for (n, (number, topic)) in registry::set_topics(set).take(MAX_TOPICS_A_SET).enumerate() {
        let bytes = help::topic_record(table, topic.page_count as u8);
        for w in 0..4 {
            storage.topics[n * 4 + w] = u32::from_le_bytes(bytes[w * 4..w * 4 + 4].try_into().unwrap());
        }
        SET_TOPIC[n].store(number as u8, Ordering::Relaxed);
        count = n + 1;
    }
    if count == 0 {
        return false;
    }
    for w in 0..3 {
        storage.record[w] = word(replaced + w as u32 * 4);
    }
    // The count is the byte at +4: keep its neighbours.
    storage.record[1] = (storage.record[1] & !0xff) | count as u32;
    storage.record[2] = storage.topics.as_ptr() as u32;
    SET_REPLACED.store(replaced, Ordering::Relaxed);
    SET_OPEN.store(set as u32 + 1, Ordering::Release);
    write_word(slot, storage.record.as_ptr() as u32);
    let no_help = word(base() + NO_HELP) != 0;
    native::no_help(false);
    native::help_open(SET_HELP_CATEGORY, 0xffff);
    if no_help {
        native::no_help(true);
    }
    if help_is_open() {
        return true;
    }
    restore_set_help();
    false
}

/// Put the borrowed table word back once the set's help has closed. From `forge_onUpdate` every
/// update, so the help closing by any route, a forced close of the menu included, restores it; true
/// on the update that did.
pub fn set_help_closed() -> bool {
    if SET_OPEN.load(Ordering::Acquire) == 0 || help_is_open() {
        return false;
    }
    restore_set_help();
    true
}
/// The registry index of the set whose own help is open, or None. It turns None in the
/// `forge_onUpdate` after the help closes (`set_help_closed`). Any thread.
pub fn help_set() -> Option<usize> {
    SET_OPEN.load(Ordering::Acquire).checked_sub(1).map(|set| set as usize)
}
fn restore_set_help() {
    write_word(
        base() + HELP_TABLE + SET_HELP_CATEGORY * 4,
        SET_REPLACED.load(Ordering::Relaxed),
    );
    SET_OPEN.store(0, Ordering::Release);
}

/// A topic of the open set help at `index` of `category`'s array: its set help registry index and
/// record.
fn set_added(category: u32, index: usize) -> Option<(usize, Help)> {
    if SET_OPEN.load(Ordering::Acquire) == 0 || category != SET_HELP_CATEGORY {
        return None;
    }
    let number = SET_TOPIC.get(index)?.load(Ordering::Relaxed) as usize;
    Some((number, registry::SET_HELP.get(number)?.help))
}

/// The topic at `index` of `category`'s array, from the open set help or the added topics.
fn any_added(category: u32, index: usize) -> Option<(usize, Help)> {
    set_added(category, index).or_else(|| added(category, index))
}

/// The added topic at `index` of `category`'s array: its registry index and record.
fn added(category: u32, index: usize) -> Option<(usize, Help)> {
    if SET_OPEN.load(Ordering::Acquire) != 0 && category == SET_HELP_CATEGORY {
        return None;
    }
    let native = NATIVE.get(category as usize)?.load(Ordering::Acquire);
    if native == 0xff || index < native as usize {
        return None;
    }
    let number = ADDED[category as usize]
        .get(index - native as usize)?
        .load(Ordering::Relaxed);
    Some((number as usize, registry::HELP.get(number as usize)?))
}

/// One result line per category, for the start-up log.
pub struct Installed {
    pub category: u8,
    pub native: u8,
    pub added: u8,
    /// Topics left out because the screen was full.
    pub dropped: u8,
}

/// Point every category that got topics at its copy. Runs once, at the first update, after the
/// registry's check and before any help can open (the grid takes its size from the record when it
/// opens). Nothing is written for a category whose checks fail.
pub fn install(out: &mut [Option<Installed>; CATEGORIES]) -> Result<(), &'static str> {
    // SAFETY: nothing points at the storage until a table word below is written.
    let storage = unsafe { &mut *STORAGE.0.get() };
    for category in help::FIRST_CATEGORY as usize..CATEGORIES {
        let mine = || registry::topics().filter(move |(_, t)| t.category as usize == category);
        let added = mine().count();
        if added == 0 {
            continue;
        }
        let slot = base() + HELP_TABLE + category as u32 * 4;
        if permissions(slot) != Some(3) {
            return Err("the help category table is not writable");
        }
        let record = word(slot);
        if record == 0 || !readable(record, HELP_RECORD_BYTES as u32) {
            return Err("a help category record is unreadable");
        }
        let native = byte(record + HELP_RECORD_COUNT) as usize;
        let array = word(record + HELP_RECORD_TOPICS);
        if native > MAX_TOPICS || (native > 0 && (array == 0 || !readable(array, native as u32 * 16))) {
            return Err("a help category has too many or unreadable topics");
        }
        // A full screen keeps the topics registered first.
        let dropped = added.saturating_sub(MAX_TOPICS - native);
        let added = added - dropped;
        let table = half(record + HELP_RECORD_BODY_TABLE);
        let words = &mut storage.topics[category];
        for i in 0..native * 4 {
            words[i] = word(array + i as u32 * 4);
        }
        for (n, (number, topic)) in mine().take(added).enumerate() {
            let bytes = help::topic_record(table, topic.page_count as u8);
            for w in 0..4 {
                words[(native + n) * 4 + w] = u32::from_le_bytes(bytes[w * 4..w * 4 + 4].try_into().unwrap());
            }
            ADDED[category][n].store(number as u8, Ordering::Relaxed);
        }
        let copy = &mut storage.records[category];
        for w in 0..3 {
            copy[w] = word(record + w as u32 * 4);
        }
        // The count is the byte at +4: keep its neighbours.
        copy[1] = (copy[1] & !0xff) | (native + added) as u32;
        copy[2] = words.as_ptr() as u32;
        NATIVE[category].store(native as u8, Ordering::Release);
        write_word(slot, copy.as_ptr() as u32);
        out[category] = Some(Installed {
            category: category as u8,
            native: native as u8,
            added: added as u8,
            dropped: dropped as u8,
        });
    }
    Ok(())
}

macro_rules! call_original {
    ($hook:expr, fn($($arg:ty),*), $($value:expr),*) => {{
        // SAFETY: a published Forge trampoline of the signature-checked function of this signature.
        unsafe { core::mem::transmute::<u32, unsafe extern "C" fn($($arg),*)>(original($hook))($($value),*) }
    }};
}

fn active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

/// The topic under the grid cursor, as the game computes it.
fn cursor_topic(help: u32) -> usize {
    help::grid_topic(
        half(help + HELP_GRID_PAGE),
        byte(help + HELP_GRID_COLUMN),
        byte(help + HELP_GRID_ROW),
        byte(help + HELP_GRID_COLUMNS),
        byte(help + HELP_GRID_ROWS),
    )
}

/// After the grid fill: the added topics on this grid page get their titles. The fill sets each
/// shown panel's text from the native record and hides the panels past the last topic.
pub extern "C" fn grid_fill(help: u32) {
    call_original!(HELP_FILL, fn(u32), help);
    if !active() {
        return;
    }
    let category = word(help + HELP_CATEGORY);
    let (page, columns, rows) = (
        half(help + HELP_GRID_PAGE),
        byte(help + HELP_GRID_COLUMNS),
        byte(help + HELP_GRID_ROWS),
    );
    let shown = (columns as usize * rows as usize).min(8);
    for slot in 0..shown {
        let Some((_, topic)) = any_added(category, help::panel_topic(page, slot, columns, rows)) else {
            continue;
        };
        let panel = word(help + HELP_PANELS + slot as u32 * 4);
        let title = (topic.title.unwrap())(topic.context, registry::language());
        if panel != 0 && !title.is_null() && word(panel + PANEL_STATE) != PANEL_HIDDEN {
            native::text_set(panel, word(panel + PANEL_INSTANCE), word(panel + PANEL_PART), title);
        }
    }
}

/// After the page view draw (mode 1): an added topic's title and current page.
pub extern "C" fn page_draw(help: u32) {
    call_original!(HELP_PAGE, fn(u32), help);
    if !active() {
        return;
    }
    let Some((_, topic)) = any_added(word(help + HELP_CATEGORY), cursor_topic(help)) else {
        return;
    };
    let language = registry::language();
    let page = (half(help + HELP_PAGE_INDEX) as u32).min(topic.page_count - 1);
    let (title, body) = (
        (topic.title.unwrap())(topic.context, language),
        (topic.page.unwrap())(topic.context, language, page),
    );
    if !title.is_null() {
        native::text_set(help, HELP_TITLE_INSTANCE, HELP_TITLE_PART, title);
    }
    if !body.is_null() {
        native::body_set(help, HELP_BODY_INSTANCE, body);
    }
}

/// After a mode switch: entering the page view on an added topic with an `open` callback closes
/// the help at once (the update returns right after the switch); `forge_onUpdate` then calls it.
pub extern "C" fn mode_switch(help: u32, mode: u32, force: u32) {
    call_original!(HELP_MODE, fn(u32, u32, u32), help, mode, force);
    if !active() {
        return;
    }
    let category = word(help + HELP_CATEGORY);
    let set = SET_OPEN.load(Ordering::Acquire);
    if set != 0 && category == SET_HELP_CATEGORY {
        // The switch set the caption to the category's name (`0x5ab338`): the set's title instead.
        if let Some((_, options)) = (0..registry::shown_sets())
            .filter_map(registry::shown)
            .find(|&(i, _)| i == set as usize - 1)
        {
            let title = (options.title.unwrap())(options.context, registry::language());
            if !title.is_null() {
                native::caption(title);
            }
        }
    }
    if word(help + HELP_MODE_FIELD) != HELP_PAGE_VIEW {
        return;
    }
    let index = cursor_topic(help);
    if let Some((number, topic)) = set_added(category, index) {
        if topic.open.is_some() {
            native::help_close(help);
            EVENTS.push(Event::SetHelpOpen { number: number as u8 });
        }
    } else if let Some((number, topic)) = added(category, index) {
        if topic.open.is_some() {
            native::help_close(help);
            EVENTS.push(Event::HelpOpen { number: number as u8 });
        }
    }
}

/// From `forge_onUpdate`: a set help topic's `open` callback.
pub fn open_set(number: u8) {
    if let Some(topic) = registry::SET_HELP.get(number as usize) {
        if let Some(open) = topic.help.open {
            open(topic.help.context);
        }
    }
}

/// From `forge_onUpdate`: the topic's `open` callback.
pub fn open(number: u8) {
    if let Some(topic) = registry::HELP.get(number as usize) {
        if let Some(open) = topic.open {
            open(topic.context);
        }
    }
}
