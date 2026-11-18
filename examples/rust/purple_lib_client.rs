//! Purple-lib example for a Rust Forge plugin (forge-rs).
//! Copyright (c) 2026 PurplefinNeptuna, MIT license.
//!
//! This module adds one Mod Options page (five rows, with a help topic of its own) and one help
//! topic (two pages) through Purple-lib. The plugin still loads when Purple-lib is not installed.
//! We recommend that yours does its whole job without it too: keep your settings in your own
//! file and treat the Mod Options page as an easier way to change them.
//! Purple-lib puts other mods' settings in the game's own Options window, under Options > Mod
//! Options, and their topics in the game's help screens. Your plugin does not link against it:
//! it exports `purplelib_on_register`, which Purple-lib calls with a table of its functions.
//!
//! Copy this file into your plugin's `src/`, add `purplelib_on_register` to the symbols your
//! plugin's linker script exports (beside `forge_onInit`), and use it from your Forge callbacks:
//!
//! ```ignore
//! mod purple_lib_client;
//!
//! #[unsafe(no_mangle)]
//! pub extern "C" fn forge_onInit() {
//!     forge::log::init().expect("Failed to initialize the Forge logger");
//!     // Nothing to do for Purple-lib here: it calls `purplelib_on_register` below by itself.
//! }
//!
//! #[unsafe(no_mangle)]
//! pub extern "C" fn forge_onUpdate(_delta: f32) {
//!     // `purple_lib_client::registered()` says how the registration went. It is still `Waiting`
//!     // at your second update when Purple-lib is not installed or is older than API version 3:
//!     // the mod keeps working without it.
//!     // Save after Mod Options closed with changes.
//!     if purple_lib_client::take_save() {
//!         // Write your settings file here.
//!     }
//! }
//!
//! // Your own window, opened by the "Window" row, and a preview beside the Options window while
//! // your page is on screen and its help is not covering it. The plugin needs forge-rs's `imgui`
//! // feature.
//! #[unsafe(no_mangle)]
//! pub extern "C" fn forge_onImGuiFreeRender() {
//!     if purple_lib_client::page_shown() && !purple_lib_client::help_shown() {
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
//! 1. Forge loads every plugin and runs every `forge_onInit`.
//! 2. Purple-lib's first `forge_onUpdate` finds `purplelib_on_register` in your plugin's symbol
//!    table and calls it with its `Api` table.
//! 3. `purplelib_on_register` checks the API version, keeps the table, then passes `OPTIONS`,
//!    `HELP` and `SET_HELP`, which Purple-lib copies.
//! 4. Purple-lib then checks the rows once and shows them. From then on it calls the
//!    callbacks below: `title`, `row` and `value_text` to draw, `get` and `set` as the player
//!    changes values, `closed` when the window closes after a change, `action` when the player
//!    presses A on the "Window" row.
//! 5. Your `forge_onUpdate` saves when `closed` flagged it, and your ImGui callback draws the
//!    window `action` opened, calling `hold_input` every frame it is open.
//!
//! The rules, in short (the Purple-lib book has them in full):
//!
//! - Register inside `purplelib_on_register`, the only time Purple-lib accepts it. It is called
//!   once, from Purple-lib's first `forge_onUpdate`, after every plugin's `forge_onInit`. Load
//!   order does not matter.
//! - Register when the table's `version` is `API_VERSION` (4) or more. A later Purple-lib only
//!   adds entries at the end of the table and fields at the end of a record, and reads your record
//!   by its `size`, so this file keeps working with it.
//! - Each table entry is the Purple-lib function `purplelib_` plus the entry's name: `add_options`
//!   is `purplelib_add_options`, which is the name the rules below and the book use.
//! - The add functions return false when they refuse a record: a `size` below this version's, a
//!   missing required callback, a value out of range, a full registry (128 option sets, 255 help
//!   topics, 255 page help topics), a call after registration closed, or a second set from the
//!   same `Options`.
//! - Give each Mod Options page its own `Options` static: its address is how
//!   `purplelib_options_shown`, `purplelib_options_row` and `purplelib_add_set_help` know the page.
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
//!   something beside the page, such as a preview. Stop drawing it when shown turns false: the
//!   player switched to another mod's page or closed the window. `purplelib_help_shown(&OPTIONS)`
//!   is true while your page's own help screen covers it: hide the preview then too.
//! - `purplelib_add_set_help(&OPTIONS, &topic)` gives your page its own help screen. While the page
//!   is on screen, the game's help button opens it: (−), or (+) if the player swapped the two. It is
//!   titled with your page's title and holds only your topics. Call it after
//!   `purplelib_add_options`, with `category` 0.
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
//! - Help topics go in help screens 1 to 18 (the book lists them), up to 16 pages each, five
//!   lines a page and about 40 columns a line.
//! - 128 option sets, 255 help topics and 255 page help topics from all mods together, and 255
//!   topics a help screen with the game's own. Topics past that are left out, the first registered
//!   kept. Purple-lib r17 holds 128 of each kind of topic and 64 a screen or page.
//!
//! The module needs only `core`.
use core::ffi::{CStr, c_char, c_void};
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering};

// ---- The API, version 4 ----

/// Register when Purple-lib reports this version or a later one, which still reads these records.
pub const API_VERSION: u32 = 4;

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

/// Your Mod Options page set. The window shows eight rows a page; Mod Options lists every
/// registered set by its title, and A on that row opens it.
#[repr(C)]
pub struct Options {
    /// `size_of::<Options>()`: 40 on the Switch.
    pub size: u32,
    /// Passed back unchanged to every callback.
    pub context: *mut c_void,
    /// The window title and the set's row in the list, usually your mod's name.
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

/// A help topic. In one of the game's help screens it comes after the game's own topics.
#[repr(C)]
pub struct Help {
    /// `size_of::<Help>()`: 28 on the Switch.
    pub size: u32,
    /// Passed back unchanged to every callback.
    pub context: *mut c_void,
    /// The help screen, 1..=18: 18 is the Help in the village and the hub, 5 the Smithy's, 16 the
    /// Courier's (the book lists all). 0, the touch panels' own help, is refused; for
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

/// Purple-lib's functions, as it passes them to `purplelib_on_register`. The table stays valid for
/// as long as the game runs. Each entry is the function `purplelib_` plus the entry's name.
#[repr(C)]
pub struct Api {
    /// The API version of the Purple-lib that is installed: 4 or more once you registered.
    pub version: u32,
    /// Copies your page set; false when it refuses the record.
    pub add_options: extern "C" fn(*const Options) -> bool,
    /// Copies a help topic for one of the game's help screens; false when it refuses the record.
    pub add_help: extern "C" fn(*const Help) -> bool,
    /// Call every frame your own window is open.
    pub hold_input: extern "C" fn(),
    /// Whether the Options window shows the page registered with this record now.
    pub options_shown: extern "C" fn(*const Options) -> bool,
    /// The cursor's row on that page, or -1 when it is not on screen.
    pub options_row: extern "C" fn(*const Options) -> i32,
    /// Copies a topic of that page's own help screen; false when it refuses the record.
    pub add_set_help: extern "C" fn(*const Options, *const Help) -> bool,
    /// Version 4: whether that page's own help screen is open now.
    pub help_shown: extern "C" fn(*const Options) -> bool,
}

/// The game's language byte, as the callbacks receive it: 2 French, 3 Spanish, 4 German,
/// 5 Italian, 7 Traditional and 8 Simplified Chinese, 6 Korean (a Korean patch over the English
/// text; Purple-lib r21 and later), anything else English. Return your English
/// text for any language you do not translate: Purple-lib shows whatever you return.
const FRENCH: u32 = 2;

// ---- The mod's settings ----
//
// This example keeps four settings: Enabled (Off/On) and Strength (Low/Medium/High), two labels
// rows; Volume (0% to 100% in steps of 5), a numbers row that stops at both ends; and Letter (the
// 24 Greek letters), a text row that wraps. A value is 0-based in every row. Purple-lib never
// stores them: it asks `get` when it draws and calls `set` when the player changes one. A fifth
// row, Window, is an action row that opens the mod's own window.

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
/// Purple-lib's table, kept by `purplelib_on_register`; null until then, so for the whole run when
/// Purple-lib is missing.
static API: AtomicPtr<Api> = AtomicPtr::new(core::ptr::null_mut());
/// A `Registered`, as `registered` decodes it.
static REGISTERED: AtomicU32 = AtomicU32::new(0);

/// The table, once Purple-lib has passed one of a version this file can use.
fn api() -> Option<&'static Api> {
    // SAFETY: null, or the table `purplelib_on_register` was given, valid for the whole run.
    unsafe { API.load(Ordering::Acquire).as_ref() }
}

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
    if let Some(api) = api() {
        (api.hold_input)();
    }
}

/// Whether the Options window shows this example's page now; call it every frame from your ImGui
/// callback.
pub fn page_shown() -> bool {
    api().is_some_and(|api| (api.options_shown)(&OPTIONS.0))
}

/// Whether this example's page's own help screen is open now, covering the page.
pub fn help_shown() -> bool {
    api().is_some_and(|api| (api.help_shown)(&OPTIONS.0))
}

/// The row under the cursor on this example's page, or -1 when the page is not on screen.
pub fn page_row() -> i32 {
    api().map_or(-1, |api| (api.options_row)(&OPTIONS.0))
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

// ---- Registration ----

#[derive(Debug, PartialEq, Eq)]
pub enum Registered {
    /// Purple-lib has not called yet. After your second update: it is not installed, or is older
    /// than API version 3.
    Waiting,
    /// Purple-lib is older than `API_VERSION`; nothing was registered.
    OlderVersion,
    /// Purple-lib refused a record (see the rules above).
    Refused,
    Done,
}

/// How the registration went.
pub fn registered() -> Registered {
    match REGISTERED.load(Ordering::Acquire) {
        0 => Registered::Waiting,
        1 => Registered::OlderVersion,
        2 => Registered::Refused,
        _ => Registered::Done,
    }
}

/// Purple-lib calls this once, from its first `forge_onUpdate`, with its table of functions. It
/// finds the function by this name in your plugin's symbol table, so the name must be exported.
/// Registration is open only during this call.
///
/// # Safety
/// `api` is null or Purple-lib's table, which stays valid for the whole run.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn purplelib_on_register(api: *const Api) {
    // SAFETY: the caller's contract. `version` is the table's first word in every version.
    let Some(table) = (unsafe { api.as_ref() }) else { return };
    if table.version < API_VERSION {
        REGISTERED.store(1, Ordering::Release);
        return;
    }
    API.store(api.cast_mut(), Ordering::Release);
    let options = (table.add_options)(&OPTIONS.0);
    // The page's help topics go after the page itself.
    let help = (table.add_help)(&HELP.0) && options && (table.add_set_help)(&OPTIONS.0, &SET_HELP.0);
    REGISTERED.store(if options && help { 3 } else { 2 }, Ordering::Release);
}
