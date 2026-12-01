//! Purple-lib's extra entries in the start menu's button guide (UI object 5), WishFinder's method.
use crate::native::{self, base};
use crate::platform::{word, write_word};
use core::ffi::c_char;
use purple_lib_core::guide::*;
use purple_lib_core::text::GUIDE_HELP;

/// The button guide, when it exists.
fn guide() -> Option<u32> {
    let cell = word(base() + GUIDE_CELL);
    let guide = if cell == 0 {
        0
    } else {
        native::ui_object(cell, 0, GUIDE_OBJECT)
    };
    (guide != 0).then_some(guide)
}
fn our_label(text: u32) -> bool {
    GUIDE_HELP.iter().any(|l| l.as_ptr() as u32 == text)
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
        let Some(free) = slots.iter_mut().find(|s| s.0 == GUIDE_FREE) else {
            return;
        };
        native::guide_add(icon, label);
        *free = (icon, label as u32);
    }
}
