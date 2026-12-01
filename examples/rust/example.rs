//! Purple-lib example for a Rust Forge plugin (forge-rs).
//! Copyright (c) 2026 PurplefinNeptuna, MIT license.
//!
//! One Mod Options page with six rows and a help topic of its own, a second page its More row
//! opens, and one two-page topic in the village and hub Help. Each function here has the same name,
//! inputs and result as its C++ twin in example.cpp.
//!
//! - `title`, `row`, `value_text`, `value_help`, `get`, `set`, `action` and `closed` are the page's
//!   callbacks; `more_title`, `more_row`, `more_get` and `more_set` are the second page's.
//! - `about_title` and `about_page` are the page's own help topic, `help_page` the Help topic's.
//! - `register_with` checks the table's version, keeps it and registers the four records.
//! - `take_save` says once that the window closed after a change, so your update can save.
//! - `window_open` and `close_window` track the window the Window row opens.
//! - `preview_row` is the row a preview beside the page should show, or `None` for no preview.
//!
//! It also exports `purplelib_on_register`. Put it in your plugin's `src/` beside `purplelib.rs`,
//! with Forge callbacks that use it:
//!
//! ```ignore
//! mod example;
//! mod purplelib;
//!
//! #[unsafe(no_mangle)]
//! pub extern "C" fn forge_onUpdate(_delta: f32) {
//!     if example::take_save() {
//!         // Write your settings file here.
//!     }
//! }
//!
//! // The plugin needs forge-rs's `imgui` feature for this one.
//! #[unsafe(no_mangle)]
//! pub extern "C" fn forge_onImGuiFreeRender() {
//!     if let Some(_cursor) = example::preview_row() {
//!         // Draw the preview here, showing what row `_cursor` changes. It takes no input.
//!     }
//!     if example::window_open() {
//!         // Keep the game from reacting to the buttons while the window is open.
//!         if let Some(api) = purplelib::api() {
//!             purplelib::hold_input(api);
//!         }
//!         // Draw the window here. Read its buttons with `forge::input::Input`, and call
//!         // `example::close_window()` when the player closes it.
//!     }
//! }
//! ```
//!
//! The plugin still loads without Purple-lib, and we recommend that yours does its whole job
//! without it too: keep your settings in your own file and treat the page as an easier way to
//! change them. It builds without `std`.
use crate::purplelib::*;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

// ---- 1. The settings ---------------------------------------------------------------------------

// ANCHOR: settings
// Enabled (Off/On) and Strength (Low/Medium/High) are labels rows. Volume is a numbers row, 0% to
// 100% in steps of 5, so its value runs 0..=20, gray while Enabled is Off. Letter is a text row, an
// index into LETTERS. Row 4, Window, is an action row and row 5, More, a page row: neither has a
// value. Sound (Off/On) is the second page's only row. Purple-lib never stores a value: it asks
// `get` and calls `set`.
static SETTINGS: [AtomicU32; 4] = [
    AtomicU32::new(1),
    AtomicU32::new(2),
    AtomicU32::new(16),
    AtomicU32::new(0),
];
static SOUND: AtomicU32 = AtomicU32::new(1);
static SAVE_PENDING: AtomicBool = AtomicBool::new(false);
static WINDOW_OPEN: AtomicBool = AtomicBool::new(false);
// ANCHOR_END: settings

// ANCHOR: labels
// Every string handed to Purple-lib must stay valid for the whole run, because the game's
// interface keeps the pointers. `c"..."` literals do.
static OFF_ON: Labels<2> = Labels::new([c"Off", c"On"]);
static OFF_ON_FR: Labels<2> = Labels::new([c"Désactivé", c"Activé"]);
static STRENGTH: Labels<3> = Labels::new([c"Low", c"Medium", c"High"]);
static OPEN: Labels<1> = Labels::new([c"Open"]);
static LETTERS: [&CStr; 24] = [
    c"Alpha", c"Beta", c"Gamma", c"Delta", c"Epsilon", c"Zeta", c"Eta", c"Theta", c"Iota", c"Kappa", c"Lambda", c"Mu",
    c"Nu", c"Xi", c"Omicron", c"Pi", c"Rho", c"Sigma", c"Tau", c"Upsilon", c"Phi", c"Chi", c"Psi", c"Omega",
];
// ANCHOR_END: labels

// ---- 2. The page's callbacks -------------------------------------------------------------------

// ANCHOR: title
/// The page's name in the Mod Options list and its window title. The Help topic uses it too.
pub extern "C" fn title(_: *mut c_void, _: u32) -> *const c_char {
    c"Example Mod".as_ptr()
}
// ANCHOR_END: title

// ANCHOR: row
/// Describes one row in the game's language. Purple-lib zeroes `out` first, so a labels row fills
/// only its first four fields. Only the first row has French; the rest is English in every language.
pub extern "C" fn row(_: *mut c_void, language: u32, index: u32, out: *mut OptionRow) -> bool {
    // SAFETY: Purple-lib passes a writable, zeroed row.
    let Some(out) = (unsafe { out.as_mut() }) else {
        return false;
    };
    let french = language == FRENCH;
    match index {
        0 => {
            out.name = if french { c"Activer" } else { c"Enabled" }.as_ptr();
            out.help = if french {
                c"Active ou désactive l'exemple."
            } else {
                c"Turn the example on or off."
            }
            .as_ptr();
            let labels = if french { &OFF_ON_FR } else { &OFF_ON };
            out.labels = labels.as_ptr();
            out.label_count = labels.count();
        }
        // No help-bar line for this row.
        1 => {
            out.name = c"Strength".as_ptr();
            out.labels = STRENGTH.as_ptr();
            out.label_count = STRENGTH.count();
        }
        // 21 values shown as 0 + value * 5, then "%". It stops at both ends, and is gray while
        // Enabled is Off: Purple-lib asks again after every change, so it follows at once.
        2 => {
            out.name = c"Volume".as_ptr();
            out.help = c"Gray while Enabled is Off.".as_ptr();
            out.kind = ROW_NUMBERS;
            out.value_count = 21;
            out.first = 0;
            out.step = 5;
            out.suffix = c"%".as_ptr();
            out.flags = ROW_NO_WRAP;
            if SETTINGS[0].load(Ordering::Relaxed) == 0 {
                out.flags |= ROW_DISABLED;
            }
        }
        // 24 values named by value_text. A shows them as a list to pick from.
        3 => {
            out.name = c"Letter".as_ptr();
            out.kind = ROW_TEXT;
            out.value_count = LETTERS.len() as u32;
            out.flags = ROW_LIST;
        }
        // A calls `action`. "Open" shows on the right.
        4 => {
            out.name = c"Window".as_ptr();
            out.help = c"Opens the example's own window.".as_ptr();
            out.kind = ROW_ACTION;
            out.labels = OPEN.as_ptr();
            out.label_count = OPEN.count();
        }
        // A opens the page whose `parent` and `parent_row` name this row: OPTIONS_MORE.
        5 => {
            out.name = c"More".as_ptr();
            out.help = c"Opens a second page.".as_ptr();
            out.kind = ROW_PAGE;
            out.labels = OPEN.as_ptr();
            out.label_count = OPEN.count();
        }
        _ => return false,
    }
    true
}
// ANCHOR_END: row

// ANCHOR: value_text
/// The text row's value: the Greek letter at that index.
pub extern "C" fn value_text(_: *mut c_void, _: u32, index: u32, value: u32) -> *const c_char {
    match (index, LETTERS.get(value as usize)) {
        (3, Some(letter)) => letter.as_ptr(),
        _ => core::ptr::null(),
    }
}
// ANCHOR_END: value_text

// ANCHOR: value_help
/// The help line for one letter while the Letter list is open. The first and last letters have
/// their own; null shows the row's help line for the rest.
pub extern "C" fn value_help(_: *mut c_void, _: u32, index: u32, value: u32) -> *const c_char {
    match (index, value) {
        (3, 0) => c"Alpha is the first letter.".as_ptr(),
        (3, 23) => c"Omega is the last letter.".as_ptr(),
        _ => core::ptr::null(),
    }
}
// ANCHOR_END: value_help

// ANCHOR: get_set
/// A row's value, below its count.
pub extern "C" fn get(_: *mut c_void, index: u32) -> u32 {
    SETTINGS.get(index as usize).map_or(0, |s| s.load(Ordering::Relaxed))
}

/// Applies a value at once. Purple-lib calls this at every step, held steps included, and with the
/// old value when the player cancels with B. So the mod is always in the state the window shows.
pub extern "C" fn set(_: *mut c_void, index: u32, value: u32) {
    if let Some(setting) = SETTINGS.get(index as usize) {
        setting.store(value, Ordering::Relaxed);
    }
}
// ANCHOR_END: get_set

// ANCHOR: action
/// A on the Window row opens the window your ImGui callback draws.
pub extern "C" fn action(_: *mut c_void, index: u32) {
    if index == 4 {
        WINDOW_OPEN.store(true, Ordering::Release);
    }
}

/// Whether the window is open, and a way to close it.
pub fn window_open() -> bool {
    WINDOW_OPEN.load(Ordering::Acquire)
}
pub fn close_window() {
    WINDOW_OPEN.store(false, Ordering::Release);
}
// ANCHOR_END: action

// ANCHOR: closed
/// The window closed after a change. This runs from Purple-lib's `forge_onUpdate`, so it could save
/// here. The example flags its own `forge_onUpdate` instead, to keep file access in one place.
pub extern "C" fn closed(_: *mut c_void) {
    SAVE_PENDING.store(true, Ordering::Release);
}

/// True once after the window closed with changes.
pub fn take_save() -> bool {
    SAVE_PENDING.swap(false, Ordering::AcqRel)
}
// ANCHOR_END: closed

// ---- The second page --------------------------------------------------------------------------

// ANCHOR: more
/// The page More opens. It is a whole page of its own, with its own title, rows, get and set.
pub extern "C" fn more_title(_: *mut c_void, _: u32) -> *const c_char {
    c"More settings".as_ptr()
}
pub extern "C" fn more_row(_: *mut c_void, _: u32, index: u32, out: *mut OptionRow) -> bool {
    // SAFETY: Purple-lib passes a writable, zeroed row.
    let Some(out) = (unsafe { out.as_mut() }) else {
        return false;
    };
    if index != 0 {
        return false;
    }
    out.name = c"Sound".as_ptr();
    out.labels = OFF_ON.as_ptr();
    out.label_count = OFF_ON.count();
    true
}
pub extern "C" fn more_get(_: *mut c_void, _: u32) -> u32 {
    SOUND.load(Ordering::Relaxed)
}
pub extern "C" fn more_set(_: *mut c_void, _: u32, value: u32) {
    SOUND.store(value, Ordering::Relaxed);
}
// ANCHOR_END: more

// ---- 3. Help topics ----------------------------------------------------------------------------

// ANCHOR: help
/// The Help topic's two pages, or null past the end.
static PAGES: [&CStr; 2] = [
    c"Example Mod adds a page under\r\nOptions > Mod Options.",
    c"Its settings apply as soon as you\r\nchange them.",
];
pub extern "C" fn help_page(_: *mut c_void, _: u32, index: u32) -> *const c_char {
    PAGES.get(index as usize).map_or(core::ptr::null(), |p| p.as_ptr())
}
// ANCHOR_END: help

// ANCHOR: about
/// The page's own help topic.
static ABOUT: [&CStr; 2] = [
    c"Volume runs from 0% to 100% in steps\r\nof 5. Hold Left or Right to keep\r\nstepping.",
    c"Letter picks one of the 24 Greek\r\nletters. A shows them as a list.",
];
pub extern "C" fn about_title(_: *mut c_void, _: u32) -> *const c_char {
    c"About the rows".as_ptr()
}
pub extern "C" fn about_page(_: *mut c_void, _: u32, index: u32) -> *const c_char {
    ABOUT.get(index as usize).map_or(core::ptr::null(), |p| p.as_ptr())
}
// ANCHOR_END: about

// ---- 4. Registration ---------------------------------------------------------------------------

// ANCHOR: records
/// The records Purple-lib copies. The second page names row 5 of `OPTIONS` as its parent row.
/// Category 18 is the village and hub Help, and 0 the page's own help. `open: None` shows the pages.
pub static OPTIONS: Options = Options {
    size: core::mem::size_of::<Options>() as u32,
    context: core::ptr::null_mut(),
    title: Some(title),
    row_count: 6,
    row: Some(row),
    get: Some(get),
    set: Some(set),
    closed: Some(closed),
    value_text: Some(value_text),
    action: Some(action),
    value_help: Some(value_help),
    parent: core::ptr::null(),
    parent_row: 0,
};
pub static OPTIONS_MORE: Options = Options {
    size: core::mem::size_of::<Options>() as u32,
    context: core::ptr::null_mut(),
    title: Some(more_title),
    row_count: 1,
    row: Some(more_row),
    get: Some(more_get),
    set: Some(more_set),
    closed: Some(closed),
    value_text: None,
    action: None,
    value_help: None,
    parent: &OPTIONS,
    parent_row: 5,
};
pub static HELP: Help = Help {
    size: core::mem::size_of::<Help>() as u32,
    context: core::ptr::null_mut(),
    category: 18,
    page_count: 2,
    title: Some(title),
    page: Some(help_page),
    open: None,
};
pub static PAGE_HELP: Help = Help {
    size: core::mem::size_of::<Help>() as u32,
    context: core::ptr::null_mut(),
    category: 0,
    page_count: 2,
    title: Some(about_title),
    page: Some(about_page),
    open: None,
};
// ANCHOR_END: records

// ANCHOR: register
/// `Waiting`: Purple-lib hasn't called yet. After your second `forge_onUpdate`, that means it isn't
/// installed, is older than r17 or refused to start. The mod keeps working without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Registered {
    Waiting,
    OlderVersion,
    Refused,
    Done,
}
static REGISTERED: AtomicU32 = AtomicU32::new(Registered::Waiting as u32);

/// Checks the version, keeps the table and registers the four records. Call it only from
/// `purplelib_on_register`: registration is open during that call alone.
/// # Safety
/// `api` is null or the table Purple-lib passed to `purplelib_on_register`.
pub unsafe fn register_with(api: *const Api) -> Registered {
    // An older Purple-lib lacks what this module uses. A newer one is fine.
    // SAFETY: the caller's contract.
    let Some(api) = (unsafe { keep(api) }) else {
        return Registered::OlderVersion;
    };
    let page = add_options(api, &OPTIONS);
    // The second page may come before or after its parent: Purple-lib links them when
    // registration closes.
    let more = add_options(api, &OPTIONS_MORE);
    // The page's own topic goes after the page.
    let page_help = page && add_set_help(api, &OPTIONS, &PAGE_HELP);
    let help = add_help(api, &HELP);
    if page && more && page_help && help {
        Registered::Done
    } else {
        Registered::Refused
    }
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
// ANCHOR_END: register

// ---- 5. Drawing beside the page ----------------------------------------------------------------

// ANCHOR: preview
/// The row a preview beside the page should show: the cursor's row while the page is on screen and
/// its own help isn't covering it, or `None` for no preview.
pub fn preview_row() -> Option<u32> {
    let api = api()?;
    if !options_shown(api, &OPTIONS) || help_shown(api, &OPTIONS) {
        return None;
    }
    options_row(api, &OPTIONS)
}
// ANCHOR_END: preview

// ---- What the plugin exports -------------------------------------------------------------------

// ANCHOR: exports
/// Purple-lib calls this once, from its first `forge_onUpdate`, with its table. It finds the
/// function by this name in your plugin's symbol table.
/// # Safety
/// `api` is null or Purple-lib's table, which stays valid for as long as the game runs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn purplelib_on_register(api: *const Api) {
    // SAFETY: the caller's contract.
    let result = unsafe { register_with(api) };
    REGISTERED.store(result as u32, Ordering::Release);
    // Log `registered()` with forge-rs's `log` macros.
}
// ANCHOR_END: exports
