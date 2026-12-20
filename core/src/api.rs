//! The C API other plugins use (see `API.md`): the records they pass and their
//! checks; `registry` holds them. Registration is open until Purple-lib's first `forge_onUpdate`, which
//! first calls every loaded plugin's `purplelib_on_register` with the `Api` table. Forge runs every
//! plugin's `forge_onInit` before any update, so a mod built for version 2, which finds the exports
//! itself, registers in its own `forge_onInit`. Neither way depends on the plugins' load order.
use core::ffi::{c_char, c_void};

/// A mod registers when the version is at least the one it was built for. A later version only
/// adds exports, entries at the end of `Api` and fields at the end of a record, and a record is
/// read by its `size` (`read_record`), so a mod built for an earlier header keeps working.
/// Version 2: rows with up to 65535 values, action rows and the input hold. Version 3: Purple-lib
/// calls `purplelib_on_register` with the `Api` table. Version 4: `help_shown` at the table's end.
/// Version 5: the `ROW_LIST` and `ROW_DISABLED` flags, page rows and `value_help`.
/// Version 6: `rows`, `ANY_ROW` and pages of 0 or more than 255 rows.
pub const API_VERSION: u32 = 6;
/// `Options::parent_row` (version 6): the page opens from every page row of its parent that no other
/// page names.
pub const ANY_ROW: u32 = u32::MAX;
/// What `Options::rows` gets when the page opens from the Mod Options list (version 6).
pub const NO_ROW: u32 = u32::MAX;
/// What a mod exports to be handed the `Api` table.
pub const CLIENT_EXPORT: &[u8] = b"purplelib_on_register";
pub const EXPORT_VERSION: &[u8] = b"purplelib_api_version";
pub const EXPORT_HOLD_INPUT: &[u8] = b"purplelib_hold_input";
pub const EXPORT_OPTIONS_SHOWN: &[u8] = b"purplelib_options_shown";
pub const EXPORT_OPTIONS_ROW: &[u8] = b"purplelib_options_row";
pub const EXPORT_ADD_SET_HELP: &[u8] = b"purplelib_add_set_help";
pub const EXPORT_ADD_OPTIONS: &[u8] = b"purplelib_add_options";
pub const EXPORT_ADD_HELP: &[u8] = b"purplelib_add_help";
pub const EXPORT_HELP_SHOWN: &[u8] = b"purplelib_help_shown";
/// Every API export. `link/exported.txt` and `API.md` name the same eight (host test).
pub const EXPORTS: [&[u8]; 8] = [
    EXPORT_VERSION,
    EXPORT_ADD_OPTIONS,
    EXPORT_ADD_HELP,
    EXPORT_HOLD_INPUT,
    EXPORT_OPTIONS_SHOWN,
    EXPORT_OPTIONS_ROW,
    EXPORT_ADD_SET_HELP,
    EXPORT_HELP_SHOWN,
];

/// The functions as a table, passed to each mod's `purplelib_on_register`: every entry is the
/// export of that name with `purplelib_` before it. It stays valid for the whole process.
#[repr(C)]
pub struct Api {
    /// `API_VERSION`.
    pub version: u32,
    pub add_options: extern "C" fn(options: *const Options) -> bool,
    pub add_help: extern "C" fn(help: *const Help) -> bool,
    pub hold_input: extern "C" fn(),
    pub options_shown: extern "C" fn(options: *const Options) -> bool,
    pub options_row: extern "C" fn(options: *const Options) -> i32,
    pub add_set_help: extern "C" fn(options: *const Options, help: *const Help) -> bool,
    /// Version 4: whether that page's own help screen is open now. Read it only when `version` is 4
    /// or more; a version 3 table ends before it.
    pub help_shown: extern "C" fn(options: *const Options) -> bool,
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(core::mem::size_of::<Api>() == 32);

/// Row kinds (`OptionRow::kind`). A value is 0-based in every kind.
pub const ROW_LABELS: u32 = 0;
pub const ROW_NUMBERS: u32 = 1;
pub const ROW_TEXT: u32 = 2;
/// A row that calls the set's `action` when the player presses A on it; the window stays open.
pub const ROW_ACTION: u32 = 3;
/// Version 5: a row that opens another page, the set whose `parent` and `parent_row` name it. It has
/// no value, like an action row.
pub const ROW_PAGE: u32 = 4;
/// `OptionRow::flags`: the row stops at its ends instead of wrapping.
pub const ROW_NO_WRAP: u32 = 1;
/// `OptionRow::flags`, labels and text rows only (version 5): A shows the row's values as a list
/// in the same window, and picking one sets it. An earlier Purple-lib refuses the flag.
pub const ROW_LIST: u32 = 2;
/// `OptionRow::flags`, any row (version 5): the row is drawn in the game's disabled color and A on it
/// plays the game's deny tone and does nothing. Read each time the page is drawn, so a mod may set it
/// from other rows' values. An earlier Purple-lib refuses the flag.
pub const ROW_DISABLED: u32 = 4;

/// One Mod Options row, filled by the mod's `row` callback. Purple-lib zeroes it before each call,
/// so a field the mod leaves alone is 0.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionRow {
    pub name: *const c_char,
    /// Help-bar line while the cursor is on the row, or null.
    pub help: *const c_char,
    /// Labels rows: `label_count` labels; the row's value is an index into them.
    pub labels: *const *const c_char,
    /// Labels rows: 2..=65535.
    pub label_count: u32,
    /// `ROW_LABELS`, `ROW_NUMBERS`, `ROW_TEXT`, `ROW_ACTION` or `ROW_PAGE`.
    pub kind: u32,
    /// Numbers and text rows: 2..=65535 values.
    pub value_count: u32,
    /// Numbers rows: value v shows `first + v * step`, then `suffix`.
    pub first: i32,
    /// Numbers rows: not 0.
    pub step: i32,
    /// Numbers rows: text after the number, or null.
    pub suffix: *const c_char,
    /// `ROW_NO_WRAP`, `ROW_LIST` and `ROW_DISABLED`, any of them, or 0.
    pub flags: u32,
}

impl OptionRow {
    pub const EMPTY: OptionRow = OptionRow {
        name: core::ptr::null(),
        help: core::ptr::null(),
        labels: core::ptr::null(),
        label_count: 0,
        kind: ROW_LABELS,
        value_count: 0,
        first: 0,
        step: 0,
        suffix: core::ptr::null(),
        flags: 0,
    };

    /// How many values the row has; an action or page row has one.
    pub fn values(&self) -> u32 {
        match self.kind {
            ROW_LABELS => self.label_count,
            ROW_ACTION | ROW_PAGE => 1,
            _ => self.value_count,
        }
    }
    pub fn wraps(&self) -> bool {
        !matches!(self.kind, ROW_ACTION | ROW_PAGE) && self.flags & ROW_NO_WRAP == 0
    }
}

/// A mod's Mod Options page set. The game copies every string as it draws it. A string a callback
/// returns, except `value_text`'s and `value_help`'s, must stay as it is until the page opens again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Options {
    /// The caller's `size_of::<Options>()`: 40 on the Switch for version 2, the least accepted.
    pub size: u32,
    pub context: *mut c_void,
    /// Window title, usually the mod's name.
    pub title: Option<extern "C" fn(context: *mut c_void, language: u32) -> *const c_char>,
    /// Rows, 0..=65535, fixed at registration and ignored when `rows` is set. The window pages them in
    /// eights and shows a page without rows as one gray row, "Empty".
    pub row_count: u32,
    pub row: Option<extern "C" fn(context: *mut c_void, language: u32, index: u32, out: *mut OptionRow) -> bool>,
    /// The row's current value, below its label or value count. Called inside the game's update.
    pub get: Option<extern "C" fn(context: *mut c_void, index: u32) -> u32>,
    /// Apply a value at once: called for every step while the row is edited, held steps included,
    /// and with the old value when B cancels. Called inside the game's update: no file access, no
    /// locks.
    pub set: Option<extern "C" fn(context: *mut c_void, index: u32, value: u32)>,
    /// Optional: after the window closed, when `set` was called while it was open. Called from
    /// Purple-lib's `forge_onUpdate`; save settings here.
    pub closed: Option<extern "C" fn(context: *mut c_void)>,
    /// Required when a row is `ROW_TEXT`: that row's text for a value, copied at once, so the
    /// string need only last until the next call.
    pub value_text: Option<extern "C" fn(context: *mut c_void, language: u32, index: u32, value: u32) -> *const c_char>,
    /// Required when a row is `ROW_ACTION`: A was pressed on row `index`. Called from Purple-lib's
    /// `forge_onUpdate`.
    pub action: Option<extern "C" fn(context: *mut c_void, index: u32)>,
    /// Version 5, optional: the help line for value `value` of row `index` while that row's picker
    /// list is open, or null for the row's own help. Called inside the game's redraw; copied at
    /// once, so the string need only last until the next call.
    pub value_help: Option<extern "C" fn(context: *mut c_void, language: u32, index: u32, value: u32) -> *const c_char>,
    /// Version 5, optional: this page opens from row `parent_row` of the page registered with
    /// `parent`, a `ROW_PAGE` row, and is left out of the Mod Options list. Null for a top page.
    pub parent: *const Options,
    /// Version 6: `ANY_ROW` shares the page between the parent's page rows.
    pub parent_row: u32,
    /// Version 6, optional: how many rows the page has now, 0..=65535. Called inside the game's update
    /// each time the player opens the page, just before it shows, and at no other time. `from_row` is
    /// the pressed row of the parent page, or `NO_ROW` from the Mod Options list.
    pub rows: Option<extern "C" fn(context: *mut c_void, from_row: u32) -> u32>,
}

/// A help topic added after the game's topics in one help category.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Help {
    /// The caller's `size_of::<Help>()`: 28 on the Switch for version 2, the least accepted.
    pub size: u32,
    pub context: *mut c_void,
    /// 1..=18 (0, the touch panels' help, shows a picture per topic and is refused).
    pub category: u32,
    /// 1..=16 pages.
    pub page_count: u32,
    pub title: Option<extern "C" fn(context: *mut c_void, language: u32) -> *const c_char>,
    /// One page: at most five lines joined with "\r\n", about 40 characters a line.
    pub page: Option<extern "C" fn(context: *mut c_void, language: u32, index: u32) -> *const c_char>,
    /// Optional: when set, choosing the topic closes the help and calls this from Purple-lib's
    /// `forge_onUpdate` instead of showing pages (for a mod's own window).
    pub open: Option<extern "C" fn(context: *mut c_void)>,
}

#[cfg(target_pointer_width = "32")]
const _: () = assert!(
    core::mem::size_of::<Options>() == 56
        && core::mem::size_of::<Help>() == 28
        && core::mem::size_of::<OptionRow>() == 40
);

/// Where a version 2 record ends, the least `size` accepted: 40 and 28 bytes on the Switch. These
/// stay at the version 2 fields when a later version adds fields after them.
pub const OPTIONS_MIN_SIZE: usize = core::mem::offset_of!(Options, action) + core::mem::size_of::<usize>();
pub const HELP_MIN_SIZE: usize = core::mem::offset_of!(Help, open) + core::mem::size_of::<usize>();
#[cfg(target_pointer_width = "32")]
const _: () = assert!(OPTIONS_MIN_SIZE == 40 && HELP_MIN_SIZE == 28);

/// A caller's record, read by the `size` in its first word: `None` when the pointer is null or
/// unaligned or `size` is below `minimum`; otherwise its first `size` bytes, at most this build's
/// record, over zeroes. So the fields a mod built for an earlier header lacks read as 0 or null,
/// and the fields of a later header this build does not know are left unread.
///
/// # Safety
/// `record` is null or points at a `u32` size followed by a record of that many bytes in all.
/// `T` is one of the API records, for which all zeroes is a valid value.
pub unsafe fn read_record<T: Copy>(record: *const T, minimum: usize) -> Option<T> {
    if record.is_null() || record as usize % core::mem::align_of::<T>() != 0 {
        return None;
    }
    // SAFETY: the caller's contract; the size word comes first in every record.
    let size = unsafe { record.cast::<u32>().read() } as usize;
    if size < minimum {
        return None;
    }
    let mut out = core::mem::MaybeUninit::<T>::zeroed();
    // SAFETY: `size` readable bytes at `record`, and no more than `T` is written.
    unsafe {
        core::ptr::copy_nonoverlapping(
            record.cast::<u8>(),
            out.as_mut_ptr().cast::<u8>(),
            size.min(core::mem::size_of::<T>()),
        );
        Some(out.assume_init())
    }
}

/// Pages, help topics and page help topics in all, from every mod.
pub const MAX_SETS: usize = crate::registry::MAX_SLOTS;
pub const MAX_TOPICS: usize = crate::registry::MAX_SLOTS;
pub const MAX_SET_TOPICS: usize = crate::registry::MAX_SLOTS;
/// Topics of one set's own help screen: the game's topic count is a byte.
pub const MAX_TOPICS_A_SET: usize = 255;

/// A record's own fields; its rows are checked at the first update, or each time the page opens when it
/// has `rows`.
pub fn options_acceptable(o: &Options) -> bool {
    o.size as usize >= OPTIONS_MIN_SIZE
        && o.title.is_some()
        && o.row.is_some()
        && o.get.is_some()
        && o.set.is_some()
        && (o.rows.is_some() || o.row_count <= crate::pages::MAX_ROWS as u32)
}

pub fn help_acceptable(h: &Help) -> bool {
    h.size as usize >= HELP_MIN_SIZE
        && h.title.is_some()
        && h.page.is_some()
        && (crate::help::FIRST_CATEGORY as u32..crate::help::CATEGORIES as u32).contains(&h.category)
        && (1..=crate::help::MAX_PAGES as u32).contains(&h.page_count)
}

/// A topic of a set's own help screen (`purplelib_add_set_help`): the `Help` record, whose
/// `category` must be 0, and the registry index of the set it belongs to.
#[derive(Clone, Copy)]
pub struct SetHelp {
    pub set: u32,
    pub help: Help,
}

/// A set help topic's own fields; the set is checked by the caller.
pub fn set_help_acceptable(h: &Help) -> bool {
    h.size as usize >= HELP_MIN_SIZE
        && h.title.is_some()
        && h.page.is_some()
        && h.category == 0
        && (1..=crate::help::MAX_PAGES as u32).contains(&h.page_count)
}

/// A row as the mod described it, checked: a name and known flags, then by kind. Labels: 2..=65535
/// labels, the first 16 non-null (all of them are checked once, by `labels_present`, at the first
/// update). Numbers: 2..=65535 values and a step. Text: 2..=65535 values, and the set has
/// `value_text`. Action: at most one label (the text on the right), and the set has `action`.
/// `ROW_LIST` only on labels and text rows; action and page rows take only `ROW_DISABLED`.
pub fn row_acceptable(row: &OptionRow, has_value_text: bool, has_action: bool) -> bool {
    if row.name.is_null() || row.flags & !(ROW_NO_WRAP | ROW_LIST | ROW_DISABLED) != 0 {
        return false;
    }
    if row.flags & ROW_LIST != 0 && !matches!(row.kind, ROW_LABELS | ROW_TEXT) {
        return false;
    }
    let values = 2..=crate::values::MAX_VALUES;
    match row.kind {
        ROW_LABELS => {
            if row.labels.is_null() || !values.contains(&row.label_count) {
                return false;
            }
            let checked = row.label_count.min(crate::pages::MAX_LABELS as u32);
            // SAFETY: the mod promises `label_count` readable pointers at `labels`.
            (0..checked as usize).all(|i| !unsafe { *row.labels.add(i) }.is_null())
        }
        ROW_NUMBERS => values.contains(&row.value_count) && row.step != 0,
        ROW_TEXT => values.contains(&row.value_count) && has_value_text,
        ROW_ACTION => has_action && row.flags & !ROW_DISABLED == 0 && right_text(row),
        ROW_PAGE => row.flags & !ROW_DISABLED == 0 && right_text(row),
        _ => false,
    }
}

/// An action or page row's text on the right: none, or one non-null string.
fn right_text(row: &OptionRow) -> bool {
    // SAFETY: the mod promises `label_count` readable pointers at `labels`.
    row.label_count == 0 || (row.label_count == 1 && !row.labels.is_null() && !unsafe { *row.labels }.is_null())
}

/// Every label of a labels row is non-null. Run once per row at the first update: a long row's
/// labels are too many to check on every draw.
pub fn labels_present(row: &OptionRow) -> bool {
    // SAFETY: the mod promises `label_count` readable pointers at `labels`.
    row.kind != ROW_LABELS || (0..row.label_count as usize).all(|i| !unsafe { *row.labels.add(i) }.is_null())
}
