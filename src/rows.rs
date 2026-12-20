//! A set's rows as the window shows them: the mod's value, the text of a value, and which sets
//! were changed while the window was open.
use crate::registry;
use core::cell::UnsafeCell;
use core::ffi::CStr;
use purple_lib_core::api::{self, OptionRow, Options};
use purple_lib_core::pages;
use purple_lib_core::registry::CHANGED;
use purple_lib_core::values::{self, Shape, TEXT_BYTES};

/// Set `set` had a value set since the window opened.
pub fn changed(set: usize) {
    registry::OPTIONS.mark(set, CHANGED);
}
pub fn clear_changed() {
    for set in 0..registry::OPTIONS.len() {
        registry::OPTIONS.take(set, CHANGED);
    }
}

/// The mod's value for a row, 0 when it is not below the row's value count.
pub fn value_of(options: &Options, index: u32, shape: Shape) -> u32 {
    let value = (options.get.unwrap())(options.context, index);
    if value < shape.count {
        value
    } else {
        0
    }
}

/// Text for the three labels of a long row on each of the page's eight rows. Only the game's
/// update and redraw write and read them, on the game's thread; the window's text setter copies
/// them at once.
struct Texts(UnsafeCell<[[[u8; TEXT_BYTES]; 3]; pages::ROWS_PER_PAGE as usize]>);
// SAFETY: see above.
unsafe impl Sync for Texts {}
static TEXTS: Texts = Texts(UnsafeCell::new([[[0; TEXT_BYTES]; 3]; pages::ROWS_PER_PAGE as usize]));

/// Write the text of `value` into the buffer of label `slot` on page row `row`; its address.
pub fn value_text(options: &Options, row: &OptionRow, index: u32, value: u32, page_row: u32, slot: usize) -> u32 {
    // SAFETY: game thread only, as `Texts` says; nothing holds a reference across calls.
    let out = unsafe { &mut (*TEXTS.0.get())[page_row as usize % pages::ROWS_PER_PAGE as usize][slot] };
    if row.kind == api::ROW_LABELS {
        // SAFETY: `labels_present` checked every label as the page opened, and `value` is below
        // the row's label count.
        let label = unsafe { *row.labels.add(value as usize) };
        let bytes = if label.is_null() {
            &[][..]
        } else {
            unsafe { CStr::from_ptr(label) }.to_bytes()
        };
        values::copy_text(bytes, out);
    } else if row.kind == api::ROW_NUMBERS {
        let suffix = if row.suffix.is_null() {
            &[][..]
        } else {
            unsafe { CStr::from_ptr(row.suffix) }.to_bytes()
        };
        values::number_text(row.first, row.step, value, suffix, out);
    } else {
        let text = registry::value_text(options, index, value);
        // SAFETY: a NUL-terminated string from the mod, valid until its next call.
        let bytes = if text.is_null() {
            &[][..]
        } else {
            unsafe { CStr::from_ptr(text) }.to_bytes()
        };
        values::copy_text(bytes, out);
    }
    out.as_ptr() as u32
}
