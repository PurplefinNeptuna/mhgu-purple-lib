//! Purple-lib's API for a Rust Forge plugin (forge-rs): the Rust side of `purplelib.h`.
//! Copyright (c) 2026 PurplefinNeptuna, MIT license.
//!
//! Copy this file into your plugin's `src/` and declare it in `lib.rs` with `mod purplelib;`.
//! It builds without `std`.
//!
//! Your plugin doesn't link against Purple-lib. It exports `purplelib_on_register`, and Purple-lib
//! r17 and later find that function in your plugin and call it once, on their first
//! `forge_onUpdate`, with the table. Pass the pointer to `keep` first: it checks the version,
//! keeps the table and hands it back. Register inside that call, the only time Purple-lib takes
//! pages and topics. Later, `api()` returns the table, and `None` without Purple-lib.
//!
//! Each table entry has a safe function here with the entry's name, taking the table first:
//! `add_options(api, &OPTIONS)` calls `api.add_options`. `use crate::purplelib::*;` also brings in
//! `CStr`, `c_char` and `c_void`, which the records use.
//!
//! The Purple-lib book (`purple-lib-book/index.html` in the API kit) has the full rules.
//! `example.rs` beside this file uses every call.
pub use core::ffi::{c_char, c_void, CStr};
use core::sync::atomic::{AtomicPtr, Ordering};

/// The table version this module is written for. A later version only adds entries at the end of
/// the table and fields at the end of a record, and Purple-lib reads a record by its `size`.
pub const PURPLELIB_API_VERSION: u32 = 6;

/// `Options::parent_row` (version 6): the page opens from every page row of `parent` that no other page
/// names.
pub const ANY_ROW: u32 = u32::MAX;
/// What `Options::rows` gets when the page opens from the Mod Options list (version 6).
pub const NO_ROW: u32 = u32::MAX;

/// Row kinds, for `OptionRow::kind`. A value counts from 0 in every kind, below the row's count.
/// A labels row shows `labels[value]`.
pub const ROW_LABELS: u32 = 0;
/// Shows `first + value * step`, then `suffix`.
pub const ROW_NUMBERS: u32 = 1;
/// Shows what `Options::value_text` returns for the value.
pub const ROW_TEXT: u32 = 2;
/// Calls `Options::action` when the player presses A on it. It has no value, so `get` and `set`
/// are never called for it.
pub const ROW_ACTION: u32 = 3;
/// Version 5: opens another page, the `Options` whose `parent` and `parent_row` name it. Like an
/// action row it has no value. An earlier Purple-lib refuses the kind and drops your page.
pub const ROW_PAGE: u32 = 4;
/// `OptionRow::flags`: stop at the first and last value instead of wrapping around.
pub const ROW_NO_WRAP: u32 = 1;
/// `OptionRow::flags`, labels and text rows only (version 5): A on the row shows its
/// values as a list in the same window. Moving the cursor sets the value under it, A keeps it and B
/// sets the old value again. An earlier Purple-lib refuses the flag and drops your page, so set it
/// only with version 5.
pub const ROW_LIST: u32 = 2;
/// `OptionRow::flags`, any row (version 5): the row shows grayed, and A on it plays
/// the game's "can't" sound and does nothing. Purple-lib asks for the row each time it draws the
/// page, so you can set the flag from another row's value. An earlier Purple-lib refuses the flag
/// and drops your page, so set it only with version 5.
pub const ROW_DISABLED: u32 = 4;

/// The game's language, as the callbacks receive it. Any other value is English.
pub const FRENCH: u32 = 2;
pub const SPANISH: u32 = 3;
pub const GERMAN: u32 = 4;
pub const ITALIAN: u32 = 5;
/// A Korean patch over the game's English text, from Purple-lib r21 on. Earlier ones pass English.
pub const KOREAN: u32 = 6;
pub const CHINESE_TRADITIONAL: u32 = 7;
pub const CHINESE_SIMPLIFIED: u32 = 8;

/// One row of your page, `PurpleLibOptionRow`, filled by your `row` callback. Purple-lib zeroes it
/// before each call, so a field you leave alone is 0 or null.
#[repr(C)]
pub struct OptionRow {
    /// The row's name, on the left.
    pub name: *const c_char,
    /// The help-bar line while the cursor is on the row, or null for none.
    pub help: *const c_char,
    /// Labels row: one string per value. Action row: the text on the right, such as "Open", or none.
    pub labels: *const *const c_char,
    /// Labels row: 2..=65535. Action row: 0 or 1.
    pub label_count: u32,
    /// `ROW_LABELS` (0), `ROW_NUMBERS`, `ROW_TEXT` or `ROW_ACTION`.
    pub kind: u32,
    /// Numbers and text rows: 2..=65535 values.
    pub value_count: u32,
    /// Numbers row: the number value 0 shows.
    pub first: i32,
    /// Numbers row: added for each value, never 0. A negative step counts down.
    pub step: i32,
    /// Numbers row: text after the number, such as "%", or null.
    pub suffix: *const c_char,
    /// Any of `ROW_NO_WRAP`, `ROW_LIST` and `ROW_DISABLED`, or 0. Action and page rows take only
    /// `ROW_DISABLED`.
    pub flags: u32,
}

/// One Mod Options page, `PurpleLibOptions`. Keep it in a `static`: its address names the page.
#[repr(C)]
pub struct Options {
    /// `size_of::<Options>()`: 56 on the Switch (52 in version 5, 40 before it).
    pub size: u32,
    /// Passed back unchanged to every callback.
    pub context: *mut c_void,
    /// The page's name in the list and its window title.
    pub title: Option<extern "C" fn(*mut c_void, u32) -> *const c_char>,
    /// 0..=65535 rows, fixed at registration. Ignored when `rows` is set.
    pub row_count: u32,
    /// Describes one row. False only for an index you don't have.
    pub row: Option<extern "C" fn(*mut c_void, u32, u32, *mut OptionRow) -> bool>,
    /// A row's value, below its count. Runs inside the game's update.
    pub get: Option<extern "C" fn(*mut c_void, u32) -> u32>,
    /// Applies a value at once. Runs inside the game's update.
    pub set: Option<extern "C" fn(*mut c_void, u32, u32)>,
    /// Optional: the window closed after a `set`. Runs from Purple-lib's `forge_onUpdate`.
    pub closed: Option<extern "C" fn(*mut c_void)>,
    /// Required with a text row: one value's text. Purple-lib copies it at once.
    pub value_text: Option<extern "C" fn(*mut c_void, u32, u32, u32) -> *const c_char>,
    /// Required with an action row: A was pressed on it. Runs from Purple-lib's `forge_onUpdate`.
    pub action: Option<extern "C" fn(*mut c_void, u32)>,
    /// Optional, version 5: the help line for one value while its row's picker list is open, or null
    /// for the row's own help. Purple-lib copies it at once. Runs inside the game's update.
    pub value_help: Option<extern "C" fn(*mut c_void, u32, u32, u32) -> *const c_char>,
    /// Optional, version 5: this page opens from row `parent_row` of `parent`, a `ROW_PAGE` row,
    /// and is left out of the Mod Options list. Null for a top page.
    pub parent: *const Options,
    /// Version 6: `ANY_ROW` shares the page between the page rows of `parent`.
    pub parent_row: u32,
    /// Optional, version 6: how many rows the page has now, 0..=65535. Called each time the player opens
    /// the page, just before it shows, and at no other time: build your rows here. The second argument
    /// is the row pressed on the parent page, or `NO_ROW`. Runs inside the game's update.
    pub rows: Option<extern "C" fn(*mut c_void, u32) -> u32>,
}
// SAFETY: Purple-lib only reads the record. Its pointers are dereferenced only by unsafe code.
unsafe impl Sync for Options {}

/// One help topic, `PurpleLibHelp`.
#[repr(C)]
pub struct Help {
    /// `size_of::<Help>()`: 28 on the Switch.
    pub size: u32,
    /// Passed back unchanged to every callback.
    pub context: *mut c_void,
    /// The help screen, 1..=18, for `add_help`. Always 0 for `add_set_help`.
    pub category: u32,
    /// 1..=16 pages.
    pub page_count: u32,
    /// The topic's name in the topic list and above its pages.
    pub title: Option<extern "C" fn(*mut c_void, u32) -> *const c_char>,
    /// One page: up to five lines joined with "\r\n", about 40 columns each.
    pub page: Option<extern "C" fn(*mut c_void, u32, u32) -> *const c_char>,
    /// Optional: choosing the topic closes the help and calls this instead of showing its pages.
    pub open: Option<extern "C" fn(*mut c_void)>,
}
// SAFETY: as for `Options`.
unsafe impl Sync for Help {}

/// Purple-lib's table, `PurpleLibApi`, in the order of `purplelib.h`. Each entry is the Purple-lib
/// function `purplelib_` plus the entry's name.
#[repr(C)]
pub struct Api {
    pub version: u32,
    pub add_options: extern "C" fn(*const Options) -> bool,
    pub add_help: extern "C" fn(*const Help) -> bool,
    pub hold_input: extern "C" fn(),
    pub options_shown: extern "C" fn(*const Options) -> bool,
    pub options_row: extern "C" fn(*const Options) -> i32,
    pub add_set_help: extern "C" fn(*const Options, *const Help) -> bool,
    pub help_shown: extern "C" fn(*const Options) -> bool,
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(
    core::mem::size_of::<OptionRow>() == 40
        && core::mem::size_of::<Options>() == 56
        && core::mem::size_of::<Help>() == 28
        && core::mem::size_of::<Api>() == 32
);

/// A labels row's strings, in a form a `static` can hold: `static OFF_ON: Labels<2> =
/// Labels::new([c"Off", c"On"]);`.
pub struct Labels<const N: usize>([*const c_char; N]);
// SAFETY: pointers to `'static` strings, never written.
unsafe impl<const N: usize> Sync for Labels<N> {}
impl<const N: usize> Labels<N> {
    pub const fn new(labels: [&'static CStr; N]) -> Self {
        let mut pointers = [core::ptr::null(); N];
        let mut i = 0;
        while i < N {
            pointers[i] = labels[i].as_ptr();
            i += 1;
        }
        Labels(pointers)
    }
    /// For `OptionRow::labels`.
    pub const fn as_ptr(&self) -> *const *const c_char {
        self.0.as_ptr()
    }
    /// For `OptionRow::label_count`.
    pub const fn count(&self) -> u32 {
        N as u32
    }
}

static API: AtomicPtr<Api> = AtomicPtr::new(core::ptr::null_mut());

/// Keeps Purple-lib's table and returns it, when its version is `PURPLELIB_API_VERSION` or later.
/// `None` for null or an older Purple-lib. Call it first in your `purplelib_on_register`.
/// # Safety
/// `api` is null or the table Purple-lib passed to `purplelib_on_register`, which stays valid for
/// as long as the game runs.
pub unsafe fn keep(api: *const Api) -> Option<&'static Api> {
    // SAFETY: the caller's contract. `version` is the table's first word in every version.
    let table = unsafe { api.as_ref() }?;
    if table.version < PURPLELIB_API_VERSION {
        return None;
    }
    API.store(api.cast_mut(), Ordering::Release);
    Some(table)
}

/// Purple-lib's table, once `keep` has kept it.
pub fn api() -> Option<&'static Api> {
    // SAFETY: only Purple-lib's table is ever stored, and it lives for the whole run.
    unsafe { API.load(Ordering::Acquire).as_ref() }
}

// The table's calls. Purple-lib copies each record it is given, and keeps a page record's address
// as well, to tell the pages apart.

/// Adds a Mod Options page. False when Purple-lib refused it. Only inside `purplelib_on_register`.
pub fn add_options(api: &Api, options: &'static Options) -> bool {
    (api.add_options)(options)
}
/// Adds a topic to one of the game's help screens. Only inside `purplelib_on_register`.
pub fn add_help(api: &Api, help: &Help) -> bool {
    (api.add_help)(help)
}
/// Adds a topic to the page's own help screen, after `add_options` for the same page.
pub fn add_set_help(api: &Api, options: &'static Options, help: &Help) -> bool {
    (api.add_set_help)(options, help)
}
/// Keeps the controller away from the game. Call it every frame your own window is open.
pub fn hold_input(api: &Api) {
    (api.hold_input)()
}
/// Whether the Options window shows this page now.
pub fn options_shown(api: &Api, options: &Options) -> bool {
    (api.options_shown)(options)
}
/// The row under the cursor on this page, counted from 0, or `None` when the page isn't shown.
pub fn options_row(api: &Api, options: &Options) -> Option<u32> {
    u32::try_from((api.options_row)(options)).ok()
}
/// Whether this page's own help screen is open over it. `keep` takes version 6 or later, which
/// has this entry.
pub fn help_shown(api: &Api, options: &Options) -> bool {
    (api.help_shown)(options)
}
