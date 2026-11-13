//! Purple-lib example for a Rust Forge plugin (forge-rs).
//! Copyright (c) 2026 PurplefinNeptuna, MIT license.
//!
//! This module adds one Mod Options page (four rows) and one help topic (two pages) through
//! Purple-lib, and the plugin still loads when Purple-lib is not installed. Purple-lib puts other
//! mods' settings in the game's own Options window, under Options > Mod Options, and their topics
//! in the game's help screens. Your plugin does not link against it: it finds Purple-lib's
//! exported functions at run time.
//!
//! Copy this file into your plugin's `src/` and call it from your Forge callbacks:
//!
//! ```ignore
//! mod purple_lib_client;
//!
//! #[unsafe(no_mangle)]
//! pub extern "C" fn forge_onInit() {
//!     forge::log::init().expect("Failed to initialize the Forge logger");
//!     // Register while Purple-lib still accepts it: before any forge_onUpdate.
//!     match purple_lib_client::register() {
//!         purple_lib_client::Registered::Done => log::info!("[example] added to Purple-lib"),
//!         // Purple-lib is not installed: the mod keeps working without it.
//!         purple_lib_client::Registered::Missing => {}
//!         other => log::warn!("[example] Purple-lib: {other:?}"),
//!     }
//! }
//!
//! #[unsafe(no_mangle)]
//! pub extern "C" fn forge_onUpdate(_delta: f32) {
//!     // Save after Mod Options closed with changes.
//!     if purple_lib_client::take_save() {
//!         // Write your settings file here.
//!     }
//! }
//! ```
//!
//! What happens, in order:
//!
//! 1. `forge_onInit` calls `register`.
//! 2. That finds Purple-lib's NRO in memory and looks up its exported functions by name.
//! 3. It checks the API version and revision, then passes `OPTIONS` and `HELP`, which Purple-lib
//!    copies.
//! 4. Purple-lib's first update checks the rows once, then shows them. From then on it calls the
//!    callbacks below: `title` and `row` to draw, `get` and `set` as the player changes values,
//!    `closed` when the window closes after a change.
//! 5. Your `forge_onUpdate` saves when `closed` flagged it.
//!
//! The rules, in short (Purple-lib's API.md has them in full):
//!
//! - Register in `forge_onInit`. Forge runs every plugin's `forge_onInit` before any
//!   `forge_onUpdate`, and Purple-lib closes registration at its first update. Load order does not
//!   matter.
//! - Register only when `purplelib_api_version` returns `API_VERSION`. Rows with more than 16
//!   values (number and text rows) need revision 2: `purplelib_api_revision` returns 2 or more. A
//!   Purple-lib without that export is revision 1, and refuses this example's 36-byte record.
//! - The add functions return false when they refuse a record: a wrong `size`, a missing required
//!   callback, a value out of range, a full registry (128 option sets, 128 help topics) or a call
//!   after registration closed.
//! - Every string a callback returns stays valid for as long as the game runs: the game's interface
//!   keeps the pointers. Strings are UTF-8 and NUL-terminated.
//! - `get` and `set` run inside the game's update: keep them short, with no file access, no locks
//!   and no logging. `closed` and `open` run from Purple-lib's `forge_onUpdate`.
//!
//! Limits, and where each comes from. "Game" limits come from the game's own code, which
//! Purple-lib reuses; Purple-lib's own limits are its fixed storage and could grow in a later API
//! version.
//!
//! - 8 rows a page (game): the Options window pages rows in eights itself.
//! - 22 rows a set (game): the window's shared update opens the game's own confirm popups by row
//!   position, for any options page: on screen, the 7th and 8th rows of the 3rd page and the 1st
//!   row of the 4th. Counted from 0, as row indices are everywhere in this API, those are rows 22,
//!   23 and 24. A set stops before them.
//! - 16 labels a row (game): the window's row record holds sixteen label pointers. At least 2 is
//!   Purple-lib's rule: a row with one value cannot change.
//! - 65535 values a number or text row (game, revision 2): the window steps its value between a
//!   16-bit min and max. Purple-lib shows such a row as three labels around the current value, so
//!   the 16-label limit does not apply. Holding Left or Right repeats, at the game's menu speed.
//! - About 11 columns a value (guide): the game's own values are at most that wide in every
//!   language, a Chinese character counting two. Purple-lib copies each value text into 64 bytes,
//!   cut at a character boundary.
//! - Help categories 1..=18 (game): category 0, the touch panels' help, shows a picture per topic
//!   from a table of 24, so an added topic there would show another topic's picture.
//! - 5 lines a help page (game): the page view's layout. About 40 characters a line is a guide for
//!   fitting the text, not a measured limit; a Chinese character takes two.
//! - 16 pages a help topic (Purple-lib): each added page borrows a valid message id 0..15 from the
//!   help screen's own text table, which holds more than 16 in every screen; Purple-lib then draws
//!   your text over it.
//! - 128 option sets and 128 help topics in all (Purple-lib): its registry's fixed size.
//! - 64 help topics a help screen, the game's own included (Purple-lib): its storage per screen.
//!   Topics past that are left out, the first registered kept, and Purple-lib logs a warning.
//!
//! The module needs only `core`. On the Switch it carries its own `svcQueryMemory` wrapper,
//! because Forge exports no memory query.
use core::ffi::{CStr, c_char, c_void};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

// ---- The API, version 1, revision 2 ----

/// Register only when Purple-lib reports this version: another may lay out the records differently.
pub const API_VERSION: u32 = 1;
/// The revision this example needs, for its number and text rows.
pub const API_REVISION: u32 = 2;

/// Row kinds (`OptionRow::kind`). In every kind a value is 0-based, below the row's value count.
/// A labels row shows `labels[value]`; a numbers row shows `first + value * step` and `suffix`; a
/// text row shows what `Options::value_text` returns for the value.
pub const ROW_LABELS: u32 = 0;
pub const ROW_NUMBERS: u32 = 1;
pub const ROW_TEXT: u32 = 2;
/// `OptionRow::flags`: stop at the first and last value instead of wrapping around.
pub const ROW_NO_WRAP: u32 = 1;

/// One row of your Mod Options page, filled by your `row` callback. Purple-lib zeroes it before
/// each call, so fields you leave alone are 0.
#[repr(C)]
pub struct OptionRow {
    /// The row's name, on the left.
    pub name: *const c_char,
    /// The help-bar line while the cursor is on the row, or null for none.
    pub help: *const c_char,
    /// Labels rows: `label_count` strings, one per value.
    pub labels: *const *const c_char,
    /// Labels rows: 2..=16, the same at every call for a given row. 16 is the game's limit (the
    /// window's row record holds sixteen labels); 2 is Purple-lib's.
    pub label_count: u32,
    /// Revision 2 from here. `ROW_LABELS` (0), `ROW_NUMBERS` or `ROW_TEXT`.
    pub kind: u32,
    /// Numbers and text rows: 2..=65535 values, the same at every call.
    pub value_count: u32,
    /// Numbers rows: the number value 0 shows.
    pub first: i32,
    /// Numbers rows: added for each value, not 0 (negative counts down).
    pub step: i32,
    /// Numbers rows: text after the number, such as "%", or null.
    pub suffix: *const c_char,
    /// `ROW_NO_WRAP` or 0.
    pub flags: u32,
}

/// Your Mod Options page set. The window shows eight rows a page; L and R switch between the mods
/// that registered one.
#[repr(C)]
pub struct Options {
    /// `size_of::<Options>()`: 36 on the Switch (32, without `value_text`, is revision 1's).
    pub size: u32,
    /// Passed back unchanged to every callback.
    pub context: *mut c_void,
    /// The window title, usually your mod's name.
    pub title: Option<extern "C" fn(*mut c_void, u32) -> *const c_char>,
    /// 1..=22 rows, fixed at registration. 22 is the game's limit: the window opens its own
    /// confirm popups at rows 22, 23 and 24 (counted from 0).
    pub row_count: u32,
    /// Describe a row; return false only for an index you do not have.
    pub row: Option<extern "C" fn(*mut c_void, u32, u32, *mut OptionRow) -> bool>,
    /// A row's current value, below its label count. Runs inside the game's update.
    pub get: Option<extern "C" fn(*mut c_void, u32) -> u32>,
    /// Apply a value at once: called for every Left or Right while the player changes the row, and
    /// with the old value when they cancel with B. Runs inside the game's update.
    pub set: Option<extern "C" fn(*mut c_void, u32, u32)>,
    /// Optional: after the window closes, only when `set` ran while it was open. Runs from
    /// Purple-lib's `forge_onUpdate`.
    pub closed: Option<extern "C" fn(*mut c_void)>,
    /// Revision 2; required when a row is `ROW_TEXT`. The text of `value` in row `index`.
    /// Purple-lib copies it at once, so it need only stay valid until your next call.
    pub value_text: Option<extern "C" fn(*mut c_void, u32, u32, u32) -> *const c_char>,
}

/// A help topic, added after the game's own topics in one help screen.
#[repr(C)]
pub struct Help {
    /// `size_of::<Help>()`: 28 on the Switch.
    pub size: u32,
    /// Passed back unchanged to every callback.
    pub context: *mut c_void,
    /// The help screen, 1..=18: 18 is the Help in the village and the hub, 5 the Smithy's, 16 the
    /// Courier's (API.md lists all). 0, the touch panels' own help, is refused.
    pub category: u32,
    /// 1..=16 pages, Purple-lib's limit (each page borrows one of the screen's message ids 0..15).
    pub page_count: u32,
    /// The topic's name in the topic list and the page title.
    pub title: Option<extern "C" fn(*mut c_void, u32) -> *const c_char>,
    /// One page: up to five lines joined with "\r\n" (the game's page layout). About 40
    /// characters a line is a guide, not a measured limit; a Chinese character takes two.
    pub page: Option<extern "C" fn(*mut c_void, u32, u32) -> *const c_char>,
    /// Optional: when set, choosing the topic closes the help and calls this instead of showing
    /// pages, for a mod with its own window. Runs from Purple-lib's `forge_onUpdate`.
    pub open: Option<extern "C" fn(*mut c_void)>,
}

/// The game's language byte, as the callbacks receive it: 2 French, 3 Spanish, 4 German,
/// 5 Italian, 7 Traditional and 8 Simplified Chinese, anything else English. Return your English
/// text for any language you do not translate: Purple-lib shows whatever you return.
const FRENCH: u32 = 2;

// ---- The mod's settings ----
//
// This example keeps four settings: Enabled (Off/On) and Strength (Low/Medium/High), two labels
// rows; Volume (0% to 100% in steps of 5), a numbers row that stops at both ends; and Letter (the
// 24 Greek letters), a text row that wraps. A value is 0-based in every row. Purple-lib never
// stores them: it asks `get` when it draws and calls `set` when the player changes one.

/// Your mod's own state. `get` and `set` run inside the game's update, so they only read and
/// store these values.
static ENABLED: AtomicU32 = AtomicU32::new(1);
static STRENGTH: AtomicU32 = AtomicU32::new(2);
/// 0..=20: 0% to 100%.
static VOLUME: AtomicU32 = AtomicU32::new(16);
/// 0..=23, an index into `LETTERS`.
static LETTER: AtomicU32 = AtomicU32::new(0);
static SETTINGS: [&AtomicU32; 4] = [&ENABLED, &STRENGTH, &VOLUME, &LETTER];
static SAVE: AtomicBool = AtomicBool::new(false);

/// Label pointer arrays. Every string handed to Purple-lib stays valid for the whole run, because
/// the game's interface keeps the pointers: `c"..."` literals in statics are.
struct Labels([*const c_char; 3]);
// SAFETY: pointers to static strings, never written.
unsafe impl Sync for Labels {}
static OFF_ON: Labels = Labels([c"Off".as_ptr(), c"On".as_ptr(), core::ptr::null()]);
static OFF_ON_FR: Labels = Labels([c"Désactivé".as_ptr(), c"Activé".as_ptr(), core::ptr::null()]);
static LEVELS: Labels = Labels([c"Low".as_ptr(), c"Medium".as_ptr(), c"High".as_ptr()]);
static LETTERS: [&CStr; 24] = [
    c"Alpha", c"Beta", c"Gamma", c"Delta", c"Epsilon", c"Zeta", c"Eta", c"Theta", c"Iota", c"Kappa", c"Lambda", c"Mu",
    c"Nu", c"Xi", c"Omicron", c"Pi", c"Rho", c"Sigma", c"Tau", c"Upsilon", c"Phi", c"Chi", c"Psi", c"Omega",
];

/// The window title, and here also the help topic's title.
extern "C" fn title(_: *mut c_void, _: u32) -> *const c_char {
    c"Example Mod".as_ptr()
}

/// Describe one row in the game's language. This example translates only the first row into
/// French; everything else returns English, which Purple-lib shows in every language.
extern "C" fn row(_: *mut c_void, language: u32, index: u32, out: *mut OptionRow) -> bool {
    if out.is_null() {
        return false;
    }
    // SAFETY: Purple-lib passes a writable, zeroed OptionRow.
    let out = unsafe { &mut *out };
    let french = language == FRENCH;
    let labels = |out: &mut OptionRow, name: &CStr, help: Option<&CStr>, labels: &Labels, count: u32| {
        out.name = name.as_ptr();
        out.help = help.map_or(core::ptr::null(), CStr::as_ptr);
        out.labels = labels.0.as_ptr();
        out.label_count = count;
    };
    match index {
        0 if french => labels(out, c"Activer", Some(c"Active ou désactive l'exemple."), &OFF_ON_FR, 2),
        0 => labels(out, c"Enabled", Some(c"Turn the example on or off."), &OFF_ON, 2),
        // No help-bar line for this row.
        1 => labels(out, c"Strength", None, &LEVELS, 3),
        // 21 values, shown as 0 + value * 5 and "%": 0% to 100%, stopping at both ends.
        2 => {
            out.name = c"Volume".as_ptr();
            out.kind = ROW_NUMBERS;
            out.value_count = 21;
            out.first = 0;
            out.step = 5;
            out.suffix = c"%".as_ptr();
            out.flags = ROW_NO_WRAP;
        }
        // 24 values, named by `value_text`; Left on Alpha wraps to Omega.
        3 => {
            out.name = c"Letter".as_ptr();
            out.kind = ROW_TEXT;
            out.value_count = LETTERS.len() as u32;
        }
        _ => return false,
    }
    true
}

/// A text row's value: here, the Greek letter at that index.
extern "C" fn value_text(_: *mut c_void, _: u32, index: u32, value: u32) -> *const c_char {
    match (index, LETTERS.get(value as usize)) {
        (3, Some(letter)) => letter.as_ptr(),
        _ => core::ptr::null(),
    }
}

/// The current value of a row, below its value count.
extern "C" fn get(_: *mut c_void, index: u32) -> u32 {
    SETTINGS.get(index as usize).map_or(0, |s| s.load(Ordering::Relaxed))
}

/// Apply a value at once. Purple-lib calls this for every step, held steps included, and with the
/// old value when the player cancels with B, so the mod is always in the state the window shows.
extern "C" fn set(_: *mut c_void, index: u32, value: u32) {
    if let Some(setting) = SETTINGS.get(index as usize) {
        setting.store(value, Ordering::Relaxed);
    }
}

/// The window closed after a change. This runs from Purple-lib's `forge_onUpdate`, so it could
/// save here; this example flags its own `forge_onUpdate` instead, to keep file access in one place.
extern "C" fn closed(_: *mut c_void) {
    SAVE.store(true, Ordering::Release);
}

/// True once after Mod Options closed with changes; call it from your `forge_onUpdate`.
pub fn take_save() -> bool {
    SAVE.swap(false, Ordering::AcqRel)
}

static PAGES: [&CStr; 2] = [
    c"Example Mod adds a page under\r\nOptions > Mod Options.",
    c"Its settings apply as soon as you\r\nchange them.",
];
/// One help page, or null past the end.
extern "C" fn help_page(_: *mut c_void, _: u32, index: u32) -> *const c_char {
    PAGES.get(index as usize).map_or(core::ptr::null(), |p| p.as_ptr())
}

/// Read-only records of static data; the null context is never dereferenced.
pub struct Record<T>(pub T);
// SAFETY: see above.
unsafe impl<T> Sync for Record<T> {}

/// The page set Purple-lib copies.
pub static OPTIONS: Record<Options> = Record(Options {
    size: core::mem::size_of::<Options>() as u32,
    context: core::ptr::null_mut(),
    title: Some(title),
    row_count: 4,
    row: Some(row),
    get: Some(get),
    set: Some(set),
    closed: Some(closed),
    value_text: Some(value_text),
});
/// The help topic Purple-lib copies: in the village and hub Help, showing its pages.
pub static HELP: Record<Help> = Record(Help {
    size: core::mem::size_of::<Help>() as u32,
    context: core::ptr::null_mut(),
    category: 18,
    page_count: 2,
    title: Some(title),
    page: Some(help_page),
    open: None,
});

// ---- Finding Purple-lib ----
//
// `nn::ro::LookupSymbol` finds only the game's own modules, and Forge has no lookup for another
// plugin's symbols. So the plugin walks the process's memory map with svcQueryMemory, looking for
// a readable and executable mapping that starts with an NRO header and defines
// `purplelib_api_version`, then reads the other functions from the same symbol table.

/// Reads `out.len()` bytes at `address`, or returns false without touching unmapped memory. On the
/// Switch it checks every range with svcQueryMemory first (`switch::Process`), so a mapping that is
/// not Purple-lib, or not an NRO at all, can never fault the game.
pub trait Memory {
    fn read(&mut self, address: u32, out: &mut [u8]) -> bool;
    fn word(&mut self, address: u32) -> Option<u32> {
        let mut bytes = [0; 4];
        self.read(address, &mut bytes).then(|| u32::from_le_bytes(bytes))
    }
}

/// The address of a defined symbol of the NRO mapped at `base`.
///
/// Forge maps an NRO's segments at their file offsets, so every offset in its dynamic table is an
/// offset from `base`: the header's word +4 locates MOD0, MOD0's word +4 locates the dynamic table,
/// and its tags give the hash table (4), the string table (5), the symbol table (6) and the string
/// table's size (10). Each 16-byte symbol holds its name's offset and its value; imports have
/// value 0 and are skipped.
pub fn nro_symbol(m: &mut impl Memory, base: u32, name: &[u8]) -> Option<u32> {
    // "NRO0" at +0x10.
    if name.is_empty() || name.len() > 64 || m.word(base + 0x10)? != u32::from_le_bytes(*b"NRO0") {
        return None;
    }
    let mod0 = m.word(base + 4)?;
    if m.word(base + mod0)? != u32::from_le_bytes(*b"MOD0") {
        return None;
    }
    let dynamic = mod0.wrapping_add(m.word(base + mod0 + 4)?);
    let (mut hash, mut strtab, mut symtab, mut strsz) = (None, None, None, None);
    for i in 0..32 {
        let (tag, value) = (m.word(base + dynamic + i * 8)?, m.word(base + dynamic + i * 8 + 4)?);
        match tag {
            0 => break,
            4 => hash = Some(value),
            5 => strtab = Some(value),
            6 => symtab = Some(value),
            10 => strsz = Some(value),
            // Only 16-byte ELF32 symbols.
            11 if value != 16 => return None,
            _ => {}
        }
    }
    let (hash, strtab, symtab, strsz) = (hash?, strtab?, symtab?, strsz?);
    // The hash table's second word is the symbol count.
    let count = m.word(base + hash + 4)?;
    if !(2..=4096).contains(&count) {
        return None;
    }
    let mut found = [0u8; 65];
    for i in 1..count {
        let (st_name, st_value) = (m.word(base + symtab + i * 16)?, m.word(base + symtab + i * 16 + 4)?);
        if st_value == 0 || st_name >= strsz || !m.read(base + strtab + st_name, &mut found[..=name.len()]) {
            continue;
        }
        if &found[..name.len()] == name && found[name.len()] == 0 {
            return Some(base + st_value);
        }
    }
    None
}

#[derive(Debug)]
pub enum Registered {
    /// Purple-lib is not loaded: normal when it is not installed.
    Missing,
    /// Purple-lib has another API version; nothing was registered.
    OtherVersion(u32),
    /// Purple-lib is older than revision 2 (1 when it has no `purplelib_api_revision`): it has
    /// no number or text rows, so nothing was registered.
    OldRevision(u32),
    /// Purple-lib refused a record (see the rules above).
    Refused { options: bool, help: bool },
    Done,
}

/// Register with Purple-lib whose NRO is mapped at `base`.
pub fn register_at(m: &mut impl Memory, base: u32) -> Registered {
    let lookup = |m: &mut _, name: &[u8]| nro_symbol(m, base, name);
    let (Some(version), Some(add_options), Some(add_help)) = (
        lookup(m, b"purplelib_api_version"),
        lookup(m, b"purplelib_add_options"),
        lookup(m, b"purplelib_add_help"),
    ) else {
        return Registered::Missing;
    };
    // SAFETY: Purple-lib's exports of these C signatures, at their loaded addresses.
    let version = unsafe { core::mem::transmute::<usize, extern "C" fn() -> u32>(version as usize) }();
    if version != API_VERSION {
        return Registered::OtherVersion(version);
    }
    // SAFETY: as above; an older Purple-lib lacks the export, which means revision 1.
    let revision = lookup(m, b"purplelib_api_revision")
        .map_or(1, |f| unsafe { core::mem::transmute::<usize, extern "C" fn() -> u32>(f as usize) }());
    if revision < API_REVISION {
        return Registered::OldRevision(revision);
    }
    let add_options = unsafe { core::mem::transmute::<usize, extern "C" fn(*const Options) -> bool>(add_options as usize) };
    let add_help = unsafe { core::mem::transmute::<usize, extern "C" fn(*const Help) -> bool>(add_help as usize) };
    let (options, help) = (add_options(&OPTIONS.0), add_help(&HELP.0));
    if options && help { Registered::Done } else { Registered::Refused { options, help } }
}

#[cfg(target_arch = "arm")]
mod switch {
    //! The process's own memory, through svcQueryMemory (svc 0x6). Forge exports no memory query,
    //! so the module carries the call, with the registers libnx's ARM32 wrapper uses: r0 the
    //! output, r2:r3 the address in; r0 the result, r1 the page info out.

    /// svcQueryMemory's output, 40 bytes, as the kernel fills it.
    #[repr(C)]
    #[derive(Default)]
    pub struct MemoryInfo {
        pub address: u64,
        pub size: u64,
        pub kind: u32,
        pub attributes: u32,
        pub permissions: u32,
        pub ipc: u32,
        pub device: u32,
        pub padding: u32,
    }
    pub fn query(address: u64) -> Option<MemoryInfo> {
        let mut info = MemoryInfo::default();
        let result: u32;
        // SAFETY: the kernel writes 40 bytes to `info`; r1 returns the page info, unused.
        unsafe {
            core::arch::asm!("svc 0x6", inlateout("r0") &mut info as *mut MemoryInfo as u32 => result,
                out("r1") _, in("r2") address as u32, in("r3") (address >> 32) as u32, options(nostack));
        }
        (result == 0).then_some(info)
    }
    pub struct Process;
    impl super::Memory for Process {
        fn read(&mut self, address: u32, out: &mut [u8]) -> bool {
            let (mut at, end) = (address as u64, address as u64 + out.len() as u64);
            while at < end {
                match query(at) {
                    Some(i) if i.kind != 0 && i.permissions & 1 != 0 && i.address + i.size > at => at = i.address + i.size,
                    _ => return false,
                }
            }
            for (i, byte) in out.iter_mut().enumerate() {
                // SAFETY: the whole range was found mapped readable above.
                *byte = unsafe { core::ptr::read_volatile((address as usize + i) as *const u8) };
            }
            true
        }
    }
}

/// Find Purple-lib and register. Call from `forge_onInit`. The kernel reports each mapping, and
/// each free range, as one block, so the walk visits each once.
#[cfg(target_arch = "arm")]
pub fn register() -> Registered {
    let mut address = 0u64;
    for _ in 0..65536 {
        let Some(info) = switch::query(address) else { return Registered::Missing };
        if info.size == 0 || info.address + info.size >= 1 << 32 {
            return Registered::Missing;
        }
        // Read (1) and execute (4): code, where an NRO's header sits.
        if info.permissions & 5 == 5 && nro_symbol(&mut switch::Process, info.address as u32, b"purplelib_api_version").is_some() {
            return register_at(&mut switch::Process, info.address as u32);
        }
        address = info.address + info.size;
    }
    Registered::Missing
}
