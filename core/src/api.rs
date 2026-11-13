//! The C API other plugins call (see `API.md`): the records they pass, their checks, and the
//! registry that holds them. Registration is open until Purple-lib's first `forge_onUpdate`;
//! Forge runs every plugin's `forge_onInit` before any update, so a mod registers in its own
//! `forge_onInit`, whatever order the plugins load in.
use core::cell::UnsafeCell;
use core::ffi::{c_char, c_void};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// A mod registers only when `purplelib_api_version` returns the version it was built for; the
/// records of one version do not fit another. Version 2: rows with up to 65535 values, action rows
/// and the input hold.
pub const API_VERSION: u32 = 2;
pub const EXPORT_VERSION: &[u8] = b"purplelib_api_version";
pub const EXPORT_HOLD_INPUT: &[u8] = b"purplelib_hold_input";
pub const EXPORT_OPTIONS_SHOWN: &[u8] = b"purplelib_options_shown";
pub const EXPORT_OPTIONS_ROW: &[u8] = b"purplelib_options_row";
pub const EXPORT_ADD_SET_HELP: &[u8] = b"purplelib_add_set_help";
pub const EXPORT_ADD_OPTIONS: &[u8] = b"purplelib_add_options";
pub const EXPORT_ADD_HELP: &[u8] = b"purplelib_add_help";

/// Row kinds (`OptionRow::kind`). A value is 0-based in every kind.
pub const ROW_LABELS: u32 = 0;
pub const ROW_NUMBERS: u32 = 1;
pub const ROW_TEXT: u32 = 2;
/// A row that calls the set's `action` when the player presses A on it; the window stays open.
pub const ROW_ACTION: u32 = 3;
/// `OptionRow::flags`: the row stops at its ends instead of wrapping.
pub const ROW_NO_WRAP: u32 = 1;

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
    /// `ROW_LABELS`, `ROW_NUMBERS` or `ROW_TEXT`.
    pub kind: u32,
    /// Numbers and text rows: 2..=65535 values.
    pub value_count: u32,
    /// Numbers rows: value v shows `first + v * step`, then `suffix`.
    pub first: i32,
    /// Numbers rows: not 0.
    pub step: i32,
    /// Numbers rows: text after the number, or null.
    pub suffix: *const c_char,
    /// `ROW_NO_WRAP` or 0.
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

    /// How many values the row has.
    /// How many values the row has; an action row has one.
    pub fn values(&self) -> u32 {
        match self.kind {
            ROW_LABELS => self.label_count,
            ROW_ACTION => 1,
            _ => self.value_count,
        }
    }
    pub fn wraps(&self) -> bool {
        self.kind != ROW_ACTION && self.flags & ROW_NO_WRAP == 0
    }
}

/// A mod's Mod Options page set. Every string a callback returns, except `value_text`'s, must stay
/// valid for the whole process: the game's UI keeps the pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Options {
    /// `size_of::<Options>()`: 40 on the Switch.
    pub size: u32,
    pub context: *mut c_void,
    /// Window title, usually the mod's name.
    pub title: Option<extern "C" fn(context: *mut c_void, language: u32) -> *const c_char>,
    /// Rows, 1..=255, fixed at registration; the window pages them in eights.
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
}

/// A help topic added after the game's topics in one help category.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Help {
    /// `size_of::<Help>()`: 28 on the Switch.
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
    core::mem::size_of::<Options>() == 40 && core::mem::size_of::<Help>() == 28 && core::mem::size_of::<OptionRow>() == 40
);

/// Option sets and help topics in all, from every mod: the registry's fixed size.
pub const MAX_SETS: usize = 128;
/// Topics of all sets' own help screens together, and of one set's.
pub const MAX_SET_TOPICS: usize = 128;
pub const MAX_TOPICS_A_SET: usize = 64;
pub const MAX_TOPICS: usize = 128;

/// A record's own fields; its rows are checked at the first update.
pub fn options_acceptable(o: &Options) -> bool {
    o.size as usize == core::mem::size_of::<Options>()
        && o.title.is_some()
        && o.row.is_some()
        && o.get.is_some()
        && o.set.is_some()
        && (1..=crate::pages::MAX_ROWS as u32).contains(&o.row_count)
}

pub fn help_acceptable(h: &Help) -> bool {
    h.size as usize == core::mem::size_of::<Help>()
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
    h.size as usize == core::mem::size_of::<Help>()
        && h.title.is_some()
        && h.page.is_some()
        && h.category == 0
        && (1..=crate::help::MAX_PAGES as u32).contains(&h.page_count)
}

/// A row as the mod described it, checked: a name and known flags, then by kind. Labels: 2..=65535
/// labels, the first 16 non-null (all of them are checked once, by `labels_present`, at the first
/// update). Numbers: 2..=65535 values and a step. Text: 2..=65535 values, and the set has
/// `value_text`. Action: at most one label (the text on the right), no flags, and the set has
/// `action`.
pub fn row_acceptable(row: &OptionRow, has_value_text: bool, has_action: bool) -> bool {
    if row.name.is_null() || row.flags & !ROW_NO_WRAP != 0 {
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
        ROW_ACTION => {
            has_action
                && row.flags == 0
                && (row.label_count == 0 || (row.label_count == 1 && !row.labels.is_null() && !unsafe { *row.labels }.is_null()))
        }
        _ => false,
    }
}

/// Every label of a labels row is non-null. Run once per row at the first update: a long row's
/// labels are too many to check on every draw.
pub fn labels_present(row: &OptionRow) -> bool {
    // SAFETY: the mod promises `label_count` readable pointers at `labels`.
    row.kind != ROW_LABELS || (0..row.label_count as usize).all(|i| !unsafe { *row.labels.add(i) }.is_null())
}

/// Fixed slots filled during registration and read-only after `freeze`. Registration and the
/// freeze both run on the game's main thread (Forge's start-up and update), so slots are claimed
/// with an atomic counter only to keep a reentrant call from overwriting another.
pub struct Registry<T: Copy, const N: usize> {
    slots: [UnsafeCell<Option<T>>; N],
    claimed: AtomicU32,
    frozen: AtomicBool,
}
// SAFETY: see above; a slot is written once before `frozen` and read only after it.
unsafe impl<T: Copy, const N: usize> Sync for Registry<T, N> {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Closed,
    Full,
    Invalid,
}

impl<T: Copy, const N: usize> Registry<T, N> {
    pub const fn new() -> Self {
        Registry { slots: [const { UnsafeCell::new(None) }; N], claimed: AtomicU32::new(0), frozen: AtomicBool::new(false) }
    }
    pub fn add(&self, value: T, acceptable: bool) -> Result<usize, Refusal> {
        if self.frozen.load(Ordering::Acquire) {
            return Err(Refusal::Closed);
        }
        if !acceptable {
            return Err(Refusal::Invalid);
        }
        let index = self.claimed.fetch_add(1, Ordering::AcqRel) as usize;
        if index >= N {
            return Err(Refusal::Full);
        }
        // SAFETY: this index was claimed by this call alone, before the freeze.
        unsafe { *self.slots[index].get() = Some(value) };
        Ok(index)
    }
    /// Close registration; later `add` calls are refused.
    pub fn freeze(&self) {
        self.frozen.store(true, Ordering::Release);
    }
    pub fn frozen(&self) -> bool {
        self.frozen.load(Ordering::Acquire)
    }
    /// Registered values, once frozen.
    pub fn get(&self, index: usize) -> Option<T> {
        if !self.frozen() || index >= N {
            return None;
        }
        // SAFETY: frozen, so no slot is written any more.
        unsafe { *self.slots[index].get() }
    }
    pub fn len(&self) -> usize {
        (self.claimed.load(Ordering::Acquire) as usize).min(N)
    }
}
