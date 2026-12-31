//! Hook detours: Options becomes a two-row submenu {Options, Mod Options} in the village/hub and
//! quest start menus, and the Options runner opens the window with the vtable its row needs. With no
//! mod's set, Mod Options is still shown, grayed, so the player sees Purple-lib is running. Each
//! detour runs the original once with its own arguments and only reads or writes around it.
use crate::hooks::original;
use crate::native::{self, base};
use crate::platform::{byte, half, word, write_byte, write_word};
use crate::{guide, window, ACTIVE, EVENTS};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use purple_lib_core::events::Event;
use purple_lib_core::{menu::*, signatures::*};

use purple_lib_core::text::{self, MOD_OPTIONS, MOD_OPTIONS_HELP, NO_MOD_OPTIONS_HELP};

fn language() -> usize {
    text::language_index(crate::registry::language())
}

/// The submenu is added once the hooks and the window copy are in place, sets or not.
fn installed() -> bool {
    ACTIVE.load(Ordering::Acquire) && window::ready()
}
/// Mod Options opens only when it has a set to show.
fn active() -> bool {
    installed() && window::available()
}
fn menu_of(menu: u32) -> Option<Menu> {
    Menu::from_vtable(word(menu).wrapping_sub(base()))
}
fn menu_code(menu: Option<Menu>) -> u8 {
    menu.map_or(0xff, |m| m as u8)
}
fn options_menu(menu: u32) -> Option<Menu> {
    let kind = menu_of(menu);
    is_options(kind, word(menu + MENU_TOP)).then_some(kind).flatten()
}

/// The menu whose next top list A counts as outside (0: none), and whether the latest `top_input`
/// call does. A menu is marked when another plugin's slot 0x64 swallowed an update or moved the
/// cursor, or when `top_input` turned the page. Written and read on the game thread only.
static OUTSIDE: AtomicU32 = AtomicU32::new(0);
static MOVED_OUTSIDE: AtomicBool = AtomicBool::new(false);
/// The menu whose base update is running, the top cursor place at its entry, and whether its start
/// menu update ran inside it.
static UPDATING: AtomicU32 = AtomicU32::new(0);
static ENTRY_PLACE: AtomicU32 = AtomicU32::new(0);
static UPDATE_RAN: AtomicBool = AtomicBool::new(false);

fn top_cursor(menu: u32) -> u32 {
    top_place(byte(menu + TOP_CURSOR_ROW), half(menu + TOP_CURSOR_PAGE))
}
/// This A may be another plugin's: the game's Options page must open as it would without
/// Purple-lib, so the Options row gets no submenu this time.
fn moved() -> bool {
    MOVED_OUTSIDE.load(Ordering::Relaxed)
}

macro_rules! call_original {
    ($hook:expr, fn($($arg:ty),*) $(-> $ret:ty)?, $($value:expr),*) => {{
        let original = original($hook);
        // SAFETY: a published Forge trampoline of the signature-checked function of this signature.
        unsafe { core::mem::transmute::<u32, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(original)($($value),*) }
    }};
}

/// Slot 0xb0, "has a submenu" for a top index: Options gets two rows, sized through the game's
/// own `0x670098` as the native sizers size theirs.
fn sizer(hook: usize, menu: u32, index: u32) -> u32 {
    let has = call_original!(hook, fn(u32, u32) -> u32, menu, index);
    if !installed() || has != 0 || moved() {
        return has;
    }
    let kind = menu_of(menu);
    if !is_options(kind, index) {
        return has;
    }
    let (rows, help) = (word(menu + SUB_COUNT), word(menu + SUB_HELP_COUNT));
    if !submenu_has_room(rows, help) {
        EVENTS.push(Event::NoRoom {
            menu: menu_code(kind),
            rows: rows.min(255) as u8,
            help: help.min(255) as u8,
        });
        return has;
    }
    native::submenu_rows(menu, SUBMENU_ROWS_SHOWN);
    1
}
pub extern "C" fn lobby_sizer(menu: u32, index: u32) -> u32 {
    sizer(LOBBY_SIZER, menu, index)
}
pub extern "C" fn quest_sizer(menu: u32, index: u32) -> u32 {
    sizer(QUEST_SIZER, menu, index)
}

/// Slot 0x9c after it copied its default entry over every row: row 0 is the game's Options row as
/// the top list shows it (enabled byte, text, help entry), row 1 Mod Options with help flag 0xff,
/// whose line `submenu_help` writes. Row 1 is enabled only when a set passed the check. A on a
/// disabled row plays tone 3 and never calls the runner: `0x66fc30` asks slot 0x98 `0x66fdf8`, which
/// returns the enabled byte. The submenu draw loop `0x62c4d4` reads the same byte for each row. The top
/// list's help array is written for every top row by the game's fill, so the top count bounds both.
fn fill(hook: usize, menu: u32) {
    call_original!(hook, fn(u32), menu);
    if !installed() || options_menu(menu).is_none() {
        return;
    }
    let (rows, help, top) = (word(menu + SUB_ROWS), word(menu + SUB_HELP), word(menu + MENU_TOP));
    let (top_rows, top_help) = (word(menu + TOP_ROWS), word(menu + TOP_HELP));
    if rows == 0
        || help == 0
        || top_rows == 0
        || top_help == 0
        || top >= word(menu + TOP_COUNT)
        || !submenu_has_room(word(menu + SUB_COUNT), word(menu + SUB_HELP_COUNT))
    {
        return;
    }
    write_byte(rows, byte(top_rows + top * 8));
    write_word(rows + 4, word(top_rows + top * 8 + 4));
    for offset in (4..12).step_by(4) {
        write_word(help + offset, word(top_help + top * 12 + offset));
    }
    write_byte(rows + 8, window::available() as u8);
    write_word(rows + 12, MOD_OPTIONS[language()].as_ptr() as u32);
    write_byte(help + 12 + 4, HELP_NONE);
}
pub extern "C" fn lobby_fill(menu: u32) {
    fill(LOBBY_FILL, menu)
}
pub extern "C" fn quest_fill(menu: u32) {
    fill(QUEST_FILL, menu)
}

/// Slot 0x8c at submenu level: the reader skips row 1's entry (flag 0xff), so write its line.
pub extern "C" fn submenu_help(menu: u32) {
    call_original!(SUBMENU_HELP, fn(u32), menu);
    if !installed() || options_menu(menu).is_none() || word(menu + MENU_LEVEL) != 1 {
        return;
    }
    let index = cursor_index(
        byte(menu + SUB_CURSOR_ROW),
        byte(menu + SUB_CURSOR_PER_PAGE),
        half(menu + SUB_CURSOR_PAGE),
    );
    if index == ROW_MOD_OPTIONS {
        let line = if window::available() {
            MOD_OPTIONS_HELP
        } else {
            NO_MOD_OPTIONS_HELP
        };
        native::help_line(line[language()]);
    }
}

/// The Options runner, both menus. Before its open step the window gets our vtable for Mod Options;
/// when the runner hands back (window closed) the one it had is put back.
pub extern "C" fn options_runner(menu: u32) -> u32 {
    if ACTIVE.load(Ordering::Acquire) && word(menu + MENU_STEP) == 0 {
        // After an outside move the submenu was skipped, so +0x50 still holds an older choice.
        let row = word(menu + MENU_ROW);
        let mods = active() && options_menu(menu).is_some() && row == ROW_MOD_OPTIONS && !moved();
        window::prepare(menu, mods);
    }
    let result = call_original!(OPTIONS_RUNNER, fn(u32) -> u32, menu);
    if result != 0 && ACTIVE.load(Ordering::Acquire) && window::restore(menu) {
        guide::guide_sync(&[]);
        EVENTS.push(Event::Closed { forced: false });
    }
    result
}

/// The top list input `0x66f868`, level 0 of both menus: it moves the top cursor, and on A stores
/// the top index and asks slot 0xb0 (the sizer) for a submenu, all within this call.
pub extern "C" fn top_input(menu: u32) -> u32 {
    MOVED_OUTSIDE.store(OUTSIDE.load(Ordering::Relaxed) == menu, Ordering::Relaxed);
    let page = half(menu + TOP_CURSOR_PAGE);
    let result = call_original!(TOP_INPUT, fn(u32) -> u32, menu);
    let turned = page_turned(page, half(menu + TOP_CURSOR_PAGE));
    OUTSIDE.store(if turned { menu } else { 0 }, Ordering::Relaxed);
    result
}

/// The start menu's base update `0x66ed24` (slot 0x24; the lobby's own slot calls it): an open
/// menu whose start menu update did not run inside it was handled by another plugin alone.
/// It records the top cursor place at entry for `menu_update`.
pub extern "C" fn menu_base_update(menu: u32) -> u32 {
    let before = word(menu + MENU_STATE);
    let outer = UPDATING.swap(menu, Ordering::Relaxed);
    let outer_place = ENTRY_PLACE.swap(top_cursor(menu), Ordering::Relaxed);
    UPDATE_RAN.store(false, Ordering::Relaxed);
    let result = call_original!(MENU_BASE_UPDATE, fn(u32) -> u32, menu);
    if swallowed(before, word(menu + MENU_STATE), UPDATE_RAN.load(Ordering::Relaxed)) {
        OUTSIDE.store(menu, Ordering::Relaxed);
    }
    UPDATING.store(outer, Ordering::Relaxed);
    ENTRY_PLACE.store(outer_place, Ordering::Relaxed);
    result
}

/// The start menu update `0x66f0a8` (slot 0x64): it ran for the menu being updated, whoever called
/// it. When another plugin's slot 0x64 called it, that plugin may have moved the cursor first.
pub extern "C" fn menu_update(menu: u32, opening: u32) -> u32 {
    if UPDATING.load(Ordering::Relaxed) == menu {
        UPDATE_RAN.store(true, Ordering::Relaxed);
        if moved_inside(ENTRY_PLACE.load(Ordering::Relaxed), top_cursor(menu), opening) {
            OUTSIDE.store(menu, Ordering::Relaxed);
        }
    }
    call_original!(MENU_UPDATE, fn(u32, u32) -> u32, menu, opening)
}

core::arch::global_asm!(include_str!("submenu_y.S"), options(raw));
core::arch::global_asm!(".hidden submenu_y_tap\n.hidden submenu_y");
unsafe extern "C" {
    pub fn submenu_y_tap();
}

/// The y a submenu is about to get, as float bits, for `submenu_y.S`: the y to use in the low word and the original
/// setter in the high one.
#[unsafe(no_mangle)]
extern "C" fn submenu_y(y: u32) -> u64 {
    let y = if ACTIVE.load(Ordering::Acquire) { even_line(y) } else { y };
    u64::from(original(SUBMENU_Y)) << 32 | u64::from(y)
}

/// The start menu's forced close of the Options page.
pub extern "C" fn options_close(menu: u32) {
    call_original!(OPTIONS_CLOSE, fn(u32), menu);
    if ACTIVE.load(Ordering::Acquire) && window::restore(menu) {
        guide::guide_sync(&[]);
        EVENTS.push(Event::Closed { forced: true });
    }
}
