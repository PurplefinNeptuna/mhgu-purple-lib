//! A set's rows as the window shows them: the mod's value, the text of a value, and which sets
//! were changed while the window was open.
use crate::registry;
use core::cell::UnsafeCell;
use core::ffi::CStr;
use core::sync::atomic::{AtomicU32, Ordering};
use purple_lib_core::api::{self, OptionRow, Options};
use purple_lib_core::pages;
use purple_lib_core::values::{self, Shape, TEXT_BYTES};

/// Registry indices of the sets whose `set` ran since the window opened (bit per set).
const WORDS: usize = api::MAX_SETS.div_ceil(32);
static CHANGED: [AtomicU32; WORDS] = [const { AtomicU32::new(0) }; WORDS];

pub fn changed(set: usize) {
    CHANGED[set / 32].fetch_or(1 << (set % 32), Ordering::AcqRel);
}
pub fn clear_changed() {
    CHANGED.iter().for_each(|w| w.store(0, Ordering::Relaxed));
}
/// The changed bits, cleared as they are taken.
pub fn take_changed() -> [u32; WORDS] {
    core::array::from_fn(|w| CHANGED[w].swap(0, Ordering::AcqRel))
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
/// update and redraw write and read them, on the game's thread; the window's text setter takes
/// the pointers, and the buffers are never freed.
struct Texts(UnsafeCell<[[[u8; TEXT_BYTES]; 3]; pages::ROWS_PER_PAGE as usize]>);
// SAFETY: see above.
unsafe impl Sync for Texts {}
static TEXTS: Texts = Texts(UnsafeCell::new([[[0; TEXT_BYTES]; 3]; pages::ROWS_PER_PAGE as usize]));

/// Write the text of `value` into the buffer of label `slot` on page row `row`; its address.
pub fn value_text(options: &Options, row: &OptionRow, index: u32, value: u32, page_row: u32, slot: usize) -> u32 {
    // SAFETY: game thread only, as `Texts` says; nothing holds a reference across calls.
    let out = unsafe { &mut (*TEXTS.0.get())[page_row as usize % pages::ROWS_PER_PAGE as usize][slot] };
    if row.kind == api::ROW_LABELS {
        // SAFETY: `labels_present` checked every label at the first update, and `value` is below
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
