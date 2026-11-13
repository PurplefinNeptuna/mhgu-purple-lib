//! Mod help topics in the game's help. At start-up each category that gets topics is pointed at a
//! plugin copy of its record, whose topic array is the game's topics followed by the added ones;
//! the grid fill and the page view draw then get the added topics' text written over the native
//! text they drew, and A on a topic that opens a window closes the help and shows that window.
use crate::hooks::original;
use crate::native::{self, base};
use crate::platform::{byte, half, permissions, readable, word};
use crate::{ACTIVE, EVENTS};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use purple_lib_core::events::Event;
use purple_lib_core::help::{self, CATEGORIES, MAX_TOPICS, TEST_TOPICS, Topic};
use purple_lib_core::*;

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
/// The added topic whose window is open, as its index in `topics()` + 1; 0 for none.
pub static WINDOW: AtomicU32 = AtomicU32::new(0);

pub fn topics() -> &'static [Topic] {
    &TEST_TOPICS
}

/// The added topic at `index` of `category`'s array, with its index in `topics()`.
fn added(category: u32, index: usize) -> Option<(usize, &'static Topic)> {
    let native = NATIVE.get(category as usize)?.load(Ordering::Acquire);
    if native == 0xff || index < native as usize {
        return None;
    }
    topics().iter().enumerate().filter(|(_, t)| t.category as u32 == category).nth(index - native as usize)
}

/// One result line per category, for the start-up log.
pub struct Installed {
    pub category: u8,
    pub native: u8,
    pub added: u8,
}

/// Point every category that has test topics at its copy. Runs in `forge_onInit` after the hooks,
/// before any help can open (the grid takes its size from the record when it opens).
pub fn install(out: &mut [Option<Installed>; CATEGORIES]) -> Result<(), &'static str> {
    if topics().iter().any(|t| !t.valid()) {
        return Err("a help topic is invalid");
    }
    // SAFETY: nothing points at the storage until the table word below is written.
    let storage = unsafe { &mut *STORAGE.0.get() };
    for category in help::FIRST_CATEGORY as usize..CATEGORIES {
        let added = topics().iter().filter(|t| t.category as usize == category).count();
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
        if native + added > MAX_TOPICS || (native > 0 && (array == 0 || !readable(array, native as u32 * 16))) {
            return Err("a help category has too many or unreadable topics");
        }
        let table = half(record + HELP_RECORD_BODY_TABLE);
        let words = &mut storage.topics[category];
        for i in 0..native * 4 {
            words[i] = word(array + i as u32 * 4);
        }
        for (n, topic) in topics().iter().filter(|t| t.category as usize == category).enumerate() {
            let bytes = help::topic_record(table, topic.pages.len() as u8);
            for w in 0..4 {
                words[(native + n) * 4 + w] = u32::from_le_bytes(bytes[w * 4..w * 4 + 4].try_into().unwrap());
            }
        }
        let copy = &mut storage.records[category];
        for w in 0..3 {
            copy[w] = word(record + w as u32 * 4);
        }
        // The count is the byte at +4: keep its neighbours.
        copy[1] = (copy[1] & !0xff) | (native + added) as u32;
        copy[2] = words.as_ptr() as u32;
        NATIVE[category].store(native as u8, Ordering::Release);
        crate::platform::write_word(slot, copy.as_ptr() as u32);
        out[category] = Some(Installed { category: category as u8, native: native as u8, added: added as u8 });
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
    let (page, columns, rows) = (half(help + HELP_GRID_PAGE), byte(help + HELP_GRID_COLUMNS), byte(help + HELP_GRID_ROWS));
    let shown = (columns as usize * rows as usize).min(8);
    for slot in 0..shown {
        let Some((_, topic)) = added(category, help::panel_topic(page, slot, columns, rows)) else { continue };
        let panel = word(help + HELP_PANELS + slot as u32 * 4);
        if panel != 0 && word(panel + PANEL_STATE) != PANEL_HIDDEN {
            native::text_set(panel, word(panel + PANEL_INSTANCE), word(panel + PANEL_PART), topic.title);
        }
    }
}

/// After the page view draw (mode 1): an added topic's title and current page.
pub extern "C" fn page_draw(help: u32) {
    call_original!(HELP_PAGE, fn(u32), help);
    if !active() {
        return;
    }
    let Some((_, topic)) = added(word(help + HELP_CATEGORY), cursor_topic(help)) else { return };
    let page = half(help + HELP_PAGE_INDEX) as usize;
    native::text_set(help, HELP_TITLE_INSTANCE, HELP_TITLE_PART, topic.title);
    native::body_set(help, HELP_BODY_INSTANCE, topic.pages[page.min(topic.pages.len() - 1)]);
}

/// After a mode switch: entering the page view on an added topic. A window topic closes the help
/// at once (the update returns right after the switch) and opens its window.
pub extern "C" fn mode_switch(help: u32, mode: u32, force: u32) {
    call_original!(HELP_MODE, fn(u32, u32, u32), help, mode, force);
    if !active() || word(help + HELP_MODE_FIELD) != HELP_PAGE_VIEW {
        return;
    }
    let category = word(help + HELP_CATEGORY);
    let index = cursor_topic(help);
    let Some((number, topic)) = added(category, index) else { return };
    let (category, topic_index, number8) = (category as u8, index.min(255) as u8, number as u8);
    if topic.opens_window {
        native::help_close(help);
        WINDOW.store(number as u32 + 1, Ordering::Release);
        EVENTS.push(Event::HelpWindow { category, topic: topic_index, number: number8 });
    } else {
        EVENTS.push(Event::HelpTopic { category, topic: topic_index, number: number8 });
    }
}
