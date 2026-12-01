//! Disabled rows (`api::ROW_DISABLED`). The describe slot records which page rows the mod disabled,
//! the redraw colors those rows' name and value in the game's disabled color and puts every other
//! row's own color back, and the wrapped update takes A away from the base update on a disabled row
//! and plays the deny tone. Game thread only, from the window's slots and its open and close.
use crate::native::{self, base};
use crate::platform::{byte, readable, word, write_word};
use crate::{navigation, picker};
use core::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use purple_lib_core::disabled::*;
use purple_lib_core::pad::{PAD_CELL, PAD_PRESSED};
use purple_lib_core::window::{STATE_BROWSING, WINDOW_ROW, WINDOW_STATE};
use purple_lib_core::wrap::{GUI_INSTANCES, GUI_INSTANCE_COUNT, INSTANCE_OBJECTS, UI_GUI};
use purple_lib_core::wrap::{OBJ_MESSAGE_VTABLE, OBJ_TEXT_VTABLE};

const TEXTS: usize = ROWS_ON_PAGE * ROW_TEXT_PARTS.len();
/// The page rows on screen the mod disabled, as `Rows` bits, from the last describe of each row.
static DISABLED: AtomicU8 = AtomicU8::new(0);
/// Each text Purple-lib colored: its holder (0 for none) and its color from before.
static HOLDERS: [AtomicU32; TEXTS] = [const { AtomicU32::new(0) }; TEXTS];
static SAVED: [AtomicU32; TEXTS] = [const { AtomicU32::new(0) }; TEXTS];

fn read(address: u32) -> u32 {
    if address != 0 && readable(address, 4) {
        word(address)
    } else {
        0
    }
}

fn rows() -> Rows {
    Rows(DISABLED.load(Ordering::Relaxed))
}

/// Before the redraw describes the page's rows: none disabled yet.
pub fn clear() {
    DISABLED.store(0, Ordering::Relaxed);
}

/// From the describe slot: page row `row` is disabled or not.
pub fn mark(row: u32, on: bool) {
    DISABLED.store(rows().with(row, on).0, Ordering::Relaxed);
}

/// Part `part` of GUI instance `instance` in the window's GUI, when it is a `cGUIObjMessage` or a
/// `cGUIObjText`: the classes whose color `0x54700c` sets through `COLOR_SET`.
fn text_part(gui: u32, instance: u32, part: u32) -> Option<u32> {
    let table = read(gui + GUI_INSTANCES);
    if gui == 0 || table == 0 || read(gui + GUI_INSTANCE_COUNT) <= instance {
        return None;
    }
    let objects = read(read(table + instance * 4) + INSTANCE_OBJECTS);
    let holder = if objects == 0 { 0 } else { read(objects + part * 4) };
    let vtable = read(holder).wrapping_sub(base());
    (holder != 0 && (vtable == OBJ_MESSAGE_VTABLE || vtable == OBJ_TEXT_VTABLE)).then_some(holder)
}

/// After the base redraw: the disabled rows' texts in the game's disabled color, each one's own
/// color saved first; every other text Purple-lib colored gets its own color back.
pub fn apply(window: u32) {
    let gui = read(window + UI_GUI);
    let gray = read(base() + COLORS + COLOR_DISABLED * 4);
    let disabled = rows();
    for row in 0..ROWS_ON_PAGE {
        let instance = read(base() + ROW_INSTANCES + row as u32 * 4);
        for (i, &part) in ROW_TEXT_PARTS.iter().enumerate() {
            let slot = row * ROW_TEXT_PARTS.len() + i;
            let Some(holder) = text_part(gui, instance, part) else {
                continue;
            };
            let colored = HOLDERS[slot].load(Ordering::Relaxed) == holder;
            if disabled.has(row as u32) && gray != 0 {
                if !colored {
                    SAVED[slot].store(native::text_color(holder), Ordering::Relaxed);
                    HOLDERS[slot].store(holder, Ordering::Relaxed);
                }
                native::set_text_color(holder, gray);
            } else if colored {
                native::set_text_color(holder, SAVED[slot].load(Ordering::Relaxed));
                HOLDERS[slot].store(0, Ordering::Relaxed);
            }
        }
    }
}

/// When the window opens or closes: every text Purple-lib colored gets its own color back.
pub fn restore() {
    clear();
    for slot in 0..TEXTS {
        let holder = HOLDERS[slot].swap(0, Ordering::Relaxed);
        let vtable = read(holder).wrapping_sub(base());
        if holder != 0 && (vtable == OBJ_MESSAGE_VTABLE || vtable == OBJ_TEXT_VTABLE) {
            native::set_text_color(holder, SAVED[slot].load(Ordering::Relaxed));
        }
    }
}

/// Slot 0x4c, ForGame's update wrapped: A on a disabled row while browsing a page plays the deny
/// tone, and the base update runs without that A, so it neither plays the accept tone nor edits.
// shortcut: the row checked is the cursor's before this update, so A pressed together with a D-pad
// move tests the row being left; a cursor move first would need the base update's own order.
pub extern "C" fn update(this: u32) {
    let pad = read(base() + PAD_CELL);
    let pressed = if pad == 0 { 0 } else { word(pad + PAD_PRESSED) };
    let in_page = navigation::in_set() && picker::picking().is_none();
    let browsing = word(this + WINDOW_STATE) == STATE_BROWSING && in_page;
    let block = blocks(browsing, pressed, rows(), byte(this + WINDOW_ROW) as u32);
    if block {
        write_word(pad + PAD_PRESSED, pressed & !BUTTON_A);
        native::sound(TONE_DENY);
    }
    native::forgame_update(this);
    if block {
        write_word(pad + PAD_PRESSED, word(pad + PAD_PRESSED) | pressed & BUTTON_A);
    }
}
