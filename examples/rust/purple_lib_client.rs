//! Purple-lib example for a Rust Forge plugin (forge-rs).
//! Copyright (c) 2026 PurplefinNeptuna, MIT license.
//!
//! This module adds one Mod Options page (five rows, with a help topic of its own) and one help
//! topic (two pages) through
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
//!
//! // Your own window, opened by the "Window" row, and a preview beside the Options window while
//! // your page is on screen. The plugin needs forge-rs's `imgui` feature.
//! #[unsafe(no_mangle)]
//! pub extern "C" fn forge_onImGuiFreeRender() {
//!     if purple_lib_client::page_shown() {
//!         // Draw a preview of your settings; `purple_lib_client::page_row()` is the cursor's row.
//!         // It takes no input, so the Options window keeps working under it.
//!     }
//!     if purple_lib_client::window_open() {
//!         // Keep the game from reacting to the buttons while the window is open.
//!         purple_lib_client::hold_input();
//!         // Draw the window here, reading its buttons with `forge::input::Input` (ImGui's
//!         // controller navigation gets no input on MHGURecomp with its overlay closed); call
//!         // `purple_lib_client::close_window()` when it closes.
//!     }
//! }
//! ```
//!
//! What happens, in order:
//!
//! 1. `forge_onInit` calls `register`.
//! 2. That finds Purple-lib's NRO in memory and looks up its exported functions by name.
//! 3. It checks the API version, then passes `OPTIONS`, `HELP` and `SET_HELP`, which Purple-lib
//!    copies.
//! 4. Purple-lib's first update checks the rows once, then shows them. From then on it calls the
//!    callbacks below: `title`, `row` and `value_text` to draw, `get` and `set` as the player
//!    changes values, `closed` when the window closes after a change, `action` when the player
//!    presses A on the "Window" row.
//! 5. Your `forge_onUpdate` saves when `closed` flagged it, and your ImGui callback draws the
//!    window `action` opened, calling `purplelib_hold_input` every frame it is open.
//!
//! The rules, in short (Purple-lib's API.md has them in full):
//!
//! - Register in `forge_onInit`. Forge runs every plugin's `forge_onInit` before any
//!   `forge_onUpdate`, and Purple-lib closes registration at its first update. Load order does not
//!   matter.
//! - Register only when `purplelib_api_version` returns `API_VERSION` (2): the records of one
//!   version do not fit another, and Purple-lib refuses a record of another size.
//! - The add functions return false when they refuse a record: a wrong `size`, a missing required
//!   callback, a value out of range, a full registry (128 option sets, 128 help topics) or a call
//!   after registration closed.
//! - Every string a callback returns, except `value_text`'s, stays valid for as long as the game
//!   runs: the game's interface keeps the pointers. `value_text`'s string is copied at once.
//!   Strings are UTF-8 and NUL-terminated.
//! - `get` and `set` run inside the game's update: keep them short, with no file access, no locks
//!   and no logging. `closed`, `action` and `open` run from Purple-lib's `forge_onUpdate`.
//! - While your own window is open, call `purplelib_hold_input` every frame: the game then gets no
//!   controller input, and your window, which reads Forge's input, still does. When the calls stop,
//!   the game gets its input back once every button is up.
//! - `purplelib_options_shown(&OPTIONS)` says whether the Options window is showing your page
//!   right now, and `purplelib_options_row(&OPTIONS)` which row the cursor is on (-1 when not
//!   shown). Pass the same record you registered. Ask every frame from your ImGui callback to draw
//!   something beside the page, such as a preview; it goes away by itself when the player switches
//!   to another mod's page or closes the window. Purple-lib r12 and later export them; look them
//!   up like the others and treat a missing one as "not shown".
//! - `purplelib_add_set_help(&OPTIONS, &topic)` gives your page its own help screen: while the page
//!   is on screen, the game's help button, (−) (or (+) if the player swapped them), opens a help
//!   titled with your page's title that holds only your topics. Call it after `purplelib_add_options`,
//!   with `category` 0. Purple-lib r15 and later export it.
//! - Read your own window's buttons with Forge's input (`forge::input::Input`), not with ImGui's
//!   controller navigation: on MHGURecomp, ImGui gets no controller input while its overlay (its
//!   settings or the Forge menu) is closed, and Forge's input works on every host.
//! - Leave Y out of your window's controls. Original Forge (Switch, Eden, Ryujinx) feeds the
//!   controller to ImGui every frame, and Y is ImGui's menu key: a tap toggles the menu layer,
//!   holding it opens ImGui's window switcher, where L and R move the focus to another window.
//!
//! Limits:
//!
//! - Up to 255 rows a set, 8 to a page.
//! - A labels, numbers or text row has 2 to 65535 values.
//! - About 11 columns a value, a Chinese character counting two: the game's own values are at most
//!   that wide. A value's text is cut at 63 bytes.
//! - Help topics go in help screens 1 to 18 (API.md lists them), up to 16 pages each, five lines a
//!   page and about 40 columns a line.
//! - 128 option sets and 128 help topics from all mods together, and 64 topics a help screen with
//!   the game's own. Topics past that are left out, the first registered kept.
//!
//! The module needs only `core`. On the Switch it carries its own `svcQueryMemory` wrapper,
//! because Forge exports no memory query.
use core::ffi::{CStr, c_char, c_void};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

// ---- The API, version 2 ----

/// Register only when Purple-lib reports this version: another lays out the records differently.
pub const API_VERSION: u32 = 2;

/// Row kinds (`OptionRow::kind`). In every kind a value is 0-based, below the row's value count.
/// A labels row shows `labels[value]`; a numbers row shows `first + value * step` and `suffix`; a
/// text row shows what `Options::value_text` returns for the value.
pub const ROW_LABELS: u32 = 0;
pub const ROW_NUMBERS: u32 = 1;
pub const ROW_TEXT: u32 = 2;
/// A row that calls `Options::action` when the player presses A on it; the Options window stays
/// open. It has no value: `get` and `set` are never called for it.
pub const ROW_ACTION: u32 = 3;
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
    /// Labels rows: `label_count` strings, one per value. Action rows: one string, the text on the
    /// right (such as "Open"), or none.
    pub labels: *const *const c_char,
    /// Labels rows: 2..=65535, the same at every call. Action rows: 0 or 1.
    pub label_count: u32,
    /// `ROW_LABELS` (0), `ROW_NUMBERS`, `ROW_TEXT` or `ROW_ACTION`.
    pub kind: u32,
    /// Numbers and text rows: 2..=65535 values, the same at every call.
    pub value_count: u32,
    /// Numbers rows: the number value 0 shows.
    pub first: i32,
    /// Numbers rows: added for each value, not 0 (negative counts down).
    pub step: i32,
    /// Numbers rows: text after the number, such as "%", or null.
    pub suffix: *const c_char,
    /// `ROW_NO_WRAP` or 0, the same at every call; 0 for action rows.
    pub flags: u32,
}

/// Your Mod Options page set. The window shows eight rows a page; L and R switch between the mods
/// that registered one.
#[repr(C)]
pub struct Options {
    /// `size_of::<Options>()`: 40 on the Switch.
    pub size: u32,
    /// Passed back unchanged to every callback.
    pub context: *mut c_void,
    /// The window title, usually your mod's name.
    pub title: Option<extern "C" fn(*mut c_void, u32) -> *const c_char>,
    /// 1..=255 rows, fixed at registration.
    pub row_count: u32,
    /// Describe a row; return false only for an index you do not have.
    pub row: Option<extern "C" fn(*mut c_void, u32, u32, *mut OptionRow) -> bool>,
    /// A row's current value, below its label or value count. Runs inside the game's update.
    pub get: Option<extern "C" fn(*mut c_void, u32) -> u32>,
    /// Apply a value at once: called for every step while the player changes the row, held steps
    /// included, and with the old value when they cancel with B. Runs inside the game's update.
    pub set: Option<extern "C" fn(*mut c_void, u32, u32)>,
    /// Optional: after the window closes, only when `set` ran while it was open. Runs from
    /// Purple-lib's `forge_onUpdate`.
    pub closed: Option<extern "C" fn(*mut c_void)>,
    /// Required when a row is `ROW_TEXT`: the text of `value` in row `index`. Purple-lib copies it
    /// at once, so it need only stay valid until your next call. Purple-lib's first update asks
    /// for each text row's first and last value and drops the set if either is null.
    pub value_text: Option<extern "C" fn(*mut c_void, u32, u32, u32) -> *const c_char>,
    /// Required when a row is `ROW_ACTION`: the player pressed A on row `index`. Runs from
    /// Purple-lib's `forge_onUpdate`.
    pub action: Option<extern "C" fn(*mut c_void, u32)>,
}

/// A help topic, added after the game's own topics in one help screen.
#[repr(C)]
pub struct Help {
    /// `size_of::<Help>()`: 28 on the Switch.
    pub size: u32,
    /// Passed back unchanged to every callback.
    pub context: *mut c_void,
    /// The help screen, 1..=18: 18 is the Help in the village and the hub, 5 the Smithy's, 16 the
    /// Courier's (API.md lists all). 0, the touch panels' own help, is refused; for
    /// `purplelib_add_set_help` it must be 0.
    pub category: u32,
    /// 1..=16 pages.
    pub page_count: u32,
    /// The topic's name in the topic list and the page title.
    pub title: Option<extern "C" fn(*mut c_void, u32) -> *const c_char>,
    /// One page: up to five lines joined with "\r\n", about 40 columns a line.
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
// 24 Greek letters), a text row that wraps. A value is 0-based in every row. A fifth row, Window,
// is an action row that opens the mod's own window. Purple-lib never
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
static WINDOW: AtomicBool = AtomicBool::new(false);
/// `purplelib_hold_input`, `purplelib_options_shown` and `purplelib_options_row`, found at
/// registration; 0 until then, or when this Purple-lib lacks them.
static HOLD_INPUT: AtomicU32 = AtomicU32::new(0);
static OPTIONS_SHOWN: AtomicU32 = AtomicU32::new(0);
static OPTIONS_ROW: AtomicU32 = AtomicU32::new(0);

/// Label pointer arrays. Every string handed to Purple-lib stays valid for the whole run, because
/// the game's interface keeps the pointers: `c"..."` literals in statics are.
struct Labels([*const c_char; 3]);
// SAFETY: pointers to static strings, never written.
unsafe impl Sync for Labels {}
static OFF_ON: Labels = Labels([c"Off".as_ptr(), c"On".as_ptr(), core::ptr::null()]);
static OFF_ON_FR: Labels = Labels([c"Désactivé".as_ptr(), c"Activé".as_ptr(), core::ptr::null()]);
static LEVELS: Labels = Labels([c"Low".as_ptr(), c"Medium".as_ptr(), c"High".as_ptr()]);
static OPEN: Labels = Labels([c"Open".as_ptr(), core::ptr::null(), core::ptr::null()]);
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
        // A opens the mod's own window, through `action`; "Open" shows on the right.
        4 => {
            out.name = c"Window".as_ptr();
            out.help = c"Opens the example's own window.".as_ptr();
            out.kind = ROW_ACTION;
            out.labels = OPEN.0.as_ptr();
            out.label_count = 1;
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

/// A was pressed on the Window row: open the window your ImGui callback draws.
extern "C" fn action(_: *mut c_void, index: u32) {
    if index == 4 {
        WINDOW.store(true, Ordering::Release);
    }
}

/// Whether your window is open; draw it from your ImGui callback while it is.
pub fn window_open() -> bool {
    WINDOW.load(Ordering::Acquire)
}
pub fn close_window() {
    WINDOW.store(false, Ordering::Release);
}

/// Call every frame your window is open, so the game does not react to the buttons it uses.
pub fn hold_input() {
    let hold = HOLD_INPUT.load(Ordering::Acquire);
    if hold != 0 {
        // SAFETY: Purple-lib's `purplelib_hold_input`, found by `register_at`.
        let hold = unsafe { core::mem::transmute::<usize, extern "C" fn()>(hold as usize) };
        hold();
    }
}

/// Whether the Options window shows this example's page now; call it every frame from your ImGui
/// callback.
pub fn page_shown() -> bool {
    let shown = OPTIONS_SHOWN.load(Ordering::Acquire);
    if shown == 0 {
        return false;
    }
    // SAFETY: Purple-lib's `purplelib_options_shown`, found by `register_at`.
    let shown = unsafe { core::mem::transmute::<usize, extern "C" fn(*const Options) -> bool>(shown as usize) };
    shown(&OPTIONS.0)
}

/// The row under the cursor on this example's page, or -1 when the page is not on screen.
pub fn page_row() -> i32 {
    let row = OPTIONS_ROW.load(Ordering::Acquire);
    if row == 0 {
        return -1;
    }
    // SAFETY: Purple-lib's `purplelib_options_row`, found by `register_at`.
    let row = unsafe { core::mem::transmute::<usize, extern "C" fn(*const Options) -> i32>(row as usize) };
    row(&OPTIONS.0)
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
    row_count: 5,
    row: Some(row),
    get: Some(get),
    set: Some(set),
    closed: Some(closed),
    value_text: Some(value_text),
    action: Some(action),
});
static ROW_PAGES: [&CStr; 2] = [
    c"Volume runs from 0% to 100% in steps\r\nof 5; hold Left or Right to run it.",
    c"Letter picks one of the 24 Greek\r\nletters; it wraps around.",
];
/// One page of the page's own help topic, or null past the end.
extern "C" fn row_help_page(_: *mut c_void, _: u32, index: u32) -> *const c_char {
    ROW_PAGES.get(index as usize).map_or(core::ptr::null(), |p| p.as_ptr())
}
extern "C" fn row_help_title(_: *mut c_void, _: u32) -> *const c_char {
    c"About the rows".as_ptr()
}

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
/// A topic of the page's own help screen, which the help button opens while the page is on screen
/// (`purplelib_add_set_help`): category 0.
pub static SET_HELP: Record<Help> = Record(Help {
    size: core::mem::size_of::<Help>() as u32,
    context: core::ptr::null_mut(),
    category: 0,
    page_count: 2,
    title: Some(row_help_title),
    page: Some(row_help_page),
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
    /// Purple-lib refused a record (see the rules above).
    Refused { options: bool, help: bool },
    Done,
}

/// Register with Purple-lib whose NRO is mapped at `base`.
pub fn register_at(m: &mut impl Memory, base: u32) -> Registered {
    let lookup = |m: &mut _, name: &[u8]| nro_symbol(m, base, name);
    let (Some(version), Some(add_options), Some(add_help), Some(hold_input)) = (
        lookup(m, b"purplelib_api_version"),
        lookup(m, b"purplelib_add_options"),
        lookup(m, b"purplelib_add_help"),
        lookup(m, b"purplelib_hold_input"),
    ) else {
        return Registered::Missing;
    };
    // SAFETY: Purple-lib's exports of these C signatures, at their loaded addresses.
    let version = unsafe { core::mem::transmute::<usize, extern "C" fn() -> u32>(version as usize) }();
    if version != API_VERSION {
        return Registered::OtherVersion(version);
    }
    HOLD_INPUT.store(hold_input, Ordering::Release);
    // Optional: a Purple-lib before r12 lacks them, and the page is then never reported shown.
    OPTIONS_SHOWN.store(lookup(m, b"purplelib_options_shown").unwrap_or(0), Ordering::Release);
    OPTIONS_ROW.store(lookup(m, b"purplelib_options_row").unwrap_or(0), Ordering::Release);
    let add_options = unsafe { core::mem::transmute::<usize, extern "C" fn(*const Options) -> bool>(add_options as usize) };
    let add_help = unsafe { core::mem::transmute::<usize, extern "C" fn(*const Help) -> bool>(add_help as usize) };
    let (options, help) = (add_options(&OPTIONS.0), add_help(&HELP.0));
    // Optional: a Purple-lib before r15 has no page help screens. Add its topics after the page.
    if let Some(add_set_help) = lookup(m, b"purplelib_add_set_help") {
        // SAFETY: Purple-lib's `purplelib_add_set_help`, at its loaded address.
        let add_set_help = unsafe {
            core::mem::transmute::<usize, extern "C" fn(*const Options, *const Help) -> bool>(add_set_help as usize)
        };
        if options && !add_set_help(&OPTIONS.0, &SET_HELP.0) {
            return Registered::Refused { options, help: false };
        }
    }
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
