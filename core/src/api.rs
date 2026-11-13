//! The C API other plugins call (see `API.md`): the records they pass, their checks, and the
//! registry that holds them. Registration is open until Purple-lib's first `forge_onUpdate`;
//! Forge runs every plugin's `forge_onInit` before any update, so a mod registers in its own
//! `forge_onInit`, whatever order the plugins load in.
use core::cell::UnsafeCell;
use core::ffi::{c_char, c_void};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub const API_VERSION: u32 = 1;
pub const EXPORT_VERSION: &[u8] = b"purplelib_api_version";
pub const EXPORT_ADD_OPTIONS: &[u8] = b"purplelib_add_options";
pub const EXPORT_ADD_HELP: &[u8] = b"purplelib_add_help";

/// One Mod Options row, filled by the mod's `row` callback.
#[repr(C)]
pub struct OptionRow {
    pub name: *const c_char,
    /// Help-bar line while the cursor is on the row, or null.
    pub help: *const c_char,
    pub labels: *const *const c_char,
    /// 2..=16 labels; the row's value is an index into them.
    pub label_count: u32,
}

/// A mod's Mod Options page set. Every string a callback returns must stay valid for the whole
/// process: the game's UI keeps the pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Options {
    /// `size_of::<Options>()`: 32 on the Switch.
    pub size: u32,
    pub context: *mut c_void,
    /// Window title, usually the mod's name.
    pub title: Option<extern "C" fn(context: *mut c_void, language: u32) -> *const c_char>,
    /// Rows, 1..=22, fixed at registration; the window pages them in eights.
    pub row_count: u32,
    pub row: Option<extern "C" fn(context: *mut c_void, language: u32, index: u32, out: *mut OptionRow) -> bool>,
    /// The row's current value, below its label count. Called inside the game's update.
    pub get: Option<extern "C" fn(context: *mut c_void, index: u32) -> u32>,
    /// Apply a value at once: called for every Left/Right while the row is edited, and with the
    /// old value when B cancels. Called inside the game's update: no file access, no locks.
    pub set: Option<extern "C" fn(context: *mut c_void, index: u32, value: u32)>,
    /// Optional: after the window closed, when `set` was called while it was open. Called from
    /// Purple-lib's `forge_onUpdate`; save settings here.
    pub closed: Option<extern "C" fn(context: *mut c_void)>,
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
const _: () = assert!(core::mem::size_of::<Options>() == 32 && core::mem::size_of::<Help>() == 28);

/// Option sets and help topics in all, from every mod: the registry's fixed size.
pub const MAX_SETS: usize = 128;
pub const MAX_TOPICS: usize = 128;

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

/// A row as the mod described it, checked: a name, 2..=16 non-null labels.
pub fn row_acceptable(row: &OptionRow) -> bool {
    if row.name.is_null() || row.labels.is_null() || !(2..=crate::pages::MAX_LABELS as u32).contains(&row.label_count) {
        return false;
    }
    // SAFETY: the mod promises `label_count` readable pointers at `labels`.
    (0..row.label_count as usize).all(|i| !unsafe { *row.labels.add(i) }.is_null())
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
