//! The picker list. A on a set row with `ROW_LIST` shows that row's values in the same Options
//! window, one action-shaped row per value, titled with the row's name, the cursor on the current
//! value. Moving the cursor sets the value under it, as Left and Right do on a set row. A keeps it
//! and goes back to the set on that row; B sets the value from when the list opened again and goes
//! back. Game thread only: the window's slots call it.
use crate::native;
use crate::registry;
use crate::window;
use crate::{navigation, rows};
use core::cell::UnsafeCell;
use core::ffi::CStr;
use core::sync::atomic::{AtomicU32, Ordering};
use purple_lib_core::api::{OptionRow, Options};
use purple_lib_core::pages;
use purple_lib_core::values::{self, Shape, HELP_BYTES};

/// The set row the list is for, plus 1; 0 while no list is on screen.
static PICK: AtomicU32 = AtomicU32::new(0);
/// The row's value when the list opened, which B sets again.
static ORIGINAL: AtomicU32 = AtomicU32::new(0);

/// The set row the list on screen is for.
pub fn picking() -> Option<u32> {
    PICK.load(Ordering::Relaxed).checked_sub(1)
}
pub fn reset() {
    PICK.store(0, Ordering::Relaxed);
}

/// The set on screen, the row picked for, its description now and its shape from the check. None
/// when the mod now describes the row with another shape.
fn picked() -> Option<(usize, Options, u32, OptionRow, Shape)> {
    let index = picking()?;
    let (set, options) = navigation::current()?;
    let shape = registry::shape(set, index as usize)?;
    let row = registry::row(&options, index)?;
    (Shape::of(&row) == shape).then_some((set, options, index, row, shape))
}

pub fn count() -> u32 {
    picked().map_or(0, |(.., shape)| shape.count)
}

/// The row's name; the game's text setter `strlen`s it, so never null.
pub fn title() -> *const u8 {
    picked()
        .map_or(
            c"".as_ptr(),
            |(_, _, _, row, _)| if row.name.is_null() { c"".as_ptr() } else { row.name },
        )
        .cast()
}

/// List row (page, row) is value `row_index(page, row)`, named by that value's text.
pub fn describe(record: u32, page: u32, row: u32) {
    let Some((_, options, index, described, shape)) = picked() else {
        return;
    };
    let value = pages::row_index(page, row) as u32;
    if value < shape.count {
        window::action_record(record, rows::value_text(&options, &described, index, value, row, 0));
    }
}

/// The copied help line of the value under the cursor. The help bar keeps the pointer, so the copy
/// lives here; only the game's redraw writes it, right before handing it to the bar.
struct Line(UnsafeCell<[u8; HELP_BYTES]>);
// SAFETY: see above.
unsafe impl Sync for Line {}
static LINE: Line = Line(UnsafeCell::new([0; HELP_BYTES]));

/// The cursor is on list row (page, row): set that value when it differs, as a step on a set row does.
pub fn follow(page: u32, row: u32) {
    let Some((set, options, index, _, shape)) = picked() else {
        return;
    };
    let value = pages::row_index(page, row) as u32;
    if value < shape.count && value != rows::value_of(&options, index, shape) {
        (options.set.unwrap())(options.context, index, value);
        rows::changed(set);
    }
}

/// The help line for list row (page, row): the set's `value_help` for that value, copied, or the
/// row's own help when there is none.
pub fn help_line(page: u32, row: u32) {
    let Some((_, options, index, described, shape)) = picked() else {
        return;
    };
    let value = pages::row_index(page, row) as u32;
    let help = match options.value_help {
        Some(help) if value < shape.count => help(options.context, registry::language(), index, value),
        _ => core::ptr::null(),
    };
    if !help.is_null() {
        // SAFETY: game thread only, as `Line` says; the mod's string is NUL-terminated and valid
        // until its next call.
        let line = unsafe { &mut *LINE.0.get() };
        values::copy_text(unsafe { CStr::from_ptr(help) }.to_bytes(), line);
        native::help_line_raw(line.as_ptr().cast());
    } else if !described.help.is_null() {
        native::help_line_raw(described.help);
    } else {
        // An empty line, so the previous value's line does not stay in the bar.
        native::help_line(c"");
    }
}

/// A on set row `index`: show its values, the cursor on the current one.
pub fn open(this: u32, options: &Options, index: u32, shape: Shape) {
    PICK.store(index + 1, Ordering::Relaxed);
    let value = rows::value_of(options, index, shape);
    ORIGINAL.store(value, Ordering::Relaxed);
    navigation::show(this, shape.count, pages::list_position(value as usize));
}

/// A on list row (page, row): keep that value, set already unless the cursor never moved there, then
/// back to the set.
pub fn pick(this: u32, page: u32, row: u32) {
    follow(page, row);
    back(this);
}

/// B on the list: set the value from when it opened again, then back to the set.
pub fn cancel(this: u32) {
    if let Some((set, options, index, _, shape)) = picked() {
        let original = ORIGINAL.load(Ordering::Relaxed);
        if original < shape.count && original != rows::value_of(&options, index, shape) {
            (options.set.unwrap())(options.context, index, original);
            rows::changed(set);
        }
    }
    back(this);
}

/// Back to the set, the cursor on the row the list was for.
pub fn back(this: u32) {
    let Some(index) = picking() else { return };
    reset();
    let rows = navigation::current().map_or(0, |(_, options)| options.row_count);
    navigation::show(this, rows, pages::list_position(index as usize));
}
