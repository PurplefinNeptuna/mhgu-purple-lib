//! The start menu (`uUIStartMenu`): its vtables, fields and the Options submenu Purple-lib adds,
//! and the session's language byte. Offsets are main-relative; field offsets are from the menu.
/// Size the submenu (menu, rows, 1) and write the help bar's line; both are checked by signature
/// window before any hook.
pub const SUBMENU_ROWS: u32 = 0x670098;
pub const HELP_BAR: u32 = 0x65e5bc;
/// Start menu (`uUIStartMenu`): instance vtables of the village/hub and in-quest classes.
pub const LOBBY_MENU_VTABLE: u32 = 0x177e424;
pub const QUEST_MENU_VTABLE: u32 = 0x177aeb8;
/// Top index of Options: lobby row 14, quest row 10 (both menus run `0x674da0` for it).
pub const LOBBY_OPTIONS: u32 = 14;
pub const QUEST_OPTIONS: u32 = 10;
pub const MENU_OBJECTS: u32 = 0x34; // UI object pointer array
pub const MENU_LEVEL: u32 = 0x48; // 0 top, 1 submenu, 3 page open
pub const MENU_TOP: u32 = 0x4c; // top index
pub const MENU_ROW: u32 = 0x50; // submenu row chosen on A
pub const MENU_STEP: u32 = 0x58; // page step: 0 open, 1 running
pub const TOP_ROWS: u32 = 0xa8; // {u8 enabled, 3 pad, char*} x count +0xac
pub const TOP_COUNT: u32 = 0xac;
pub const TOP_HELP: u32 = 0xc0; // 12-byte help entries, count +0xc4
pub const TOP_HELP_COUNT: u32 = 0xc4;
pub const SUB_ROWS: u32 = 0xb0; // 7 rows from the base constructor
pub const SUB_COUNT: u32 = 0xb4;
pub const SUB_HELP: u32 = 0xc8;
pub const SUB_HELP_COUNT: u32 = 0xcc;
/// Page cursors: row on the page (u8), rows per page (u8), page (u16). `0x66f644` splits a row
/// into page and row by the rows per page; `0x66f8f8` joins them back.
pub const SUB_CURSOR_ROW: u32 = 0x109;
pub const SUB_CURSOR_PER_PAGE: u32 = 0x10a;
pub const SUB_CURSOR_PAGE: u32 = 0x10c;
pub const TOP_CURSOR_ROW: u32 = 0xe5;
pub const TOP_CURSOR_PER_PAGE: u32 = 0xe6;
pub const TOP_CURSOR_PAGE: u32 = 0xe8;
/// Help entry bytes +4..+12: {u8 flag, u8, u16 table, u16 message, u16 0xffff}; flag 0xff makes
/// the reader `0x66fd7c` skip the line.
pub const HELP_NONE: u8 = 0xff;
/// Start menu slots the hooks stand for, by vtable: checked by `scripts/verify.py` only, so the
/// vtable constants above name the classes whose functions are hooked.
pub const MENU_SLOTS: [(u32, u32, u32); 4] = [
    (LOBBY_MENU_VTABLE, 0xb0, 0x792490),
    (QUEST_MENU_VTABLE, 0xb0, 0x6786d0),
    (LOBBY_MENU_VTABLE, 0x9c, 0x7918d8),
    (QUEST_MENU_VTABLE, 0x9c, 0x6793d0),
];
/// Session pointer cell (+0x30 is the local hunter index); its byte +0xa5 is the game language: 2 French,
/// 3 Spanish, 4 German, 5 Italian, 7 Traditional and 8 Simplified Chinese, anything else English.
pub const SESSION_CELL: u32 = 0x188ca48;
pub const SESSION_LANGUAGE: u32 = 0xa5;

/// The even layout line at or above a submenu's y, both as float bits. At 1080p an odd line starts on half a pixel,
/// where the frame's border changes color partway across.
pub fn even_line(y: u32) -> u32 {
    ((f32::from_bits(y) as i32 & !1) as f32).to_bits()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    Lobby = 0,
    Quest = 1,
}

impl Menu {
    /// Which start menu a vtable (main-relative) belongs to.
    pub const fn from_vtable(vtable: u32) -> Option<Menu> {
        match vtable {
            LOBBY_MENU_VTABLE => Some(Menu::Lobby),
            QUEST_MENU_VTABLE => Some(Menu::Quest),
            _ => None,
        }
    }
    pub const fn options_index(self) -> u32 {
        match self {
            Menu::Lobby => LOBBY_OPTIONS,
            Menu::Quest => QUEST_OPTIONS,
        }
    }
    pub const fn name(self) -> &'static str {
        match self {
            Menu::Lobby => "village/hub",
            Menu::Quest => "quest",
        }
    }
}

/// The Options submenu: row 0 is the game's Options, row 1 Mod Options.
pub const SUBMENU_ROWS_SHOWN: u32 = 2;
pub const ROW_GAME_OPTIONS: u32 = 0;
pub const ROW_MOD_OPTIONS: u32 = 1;

/// A page cursor's row index: row + page x rows per page (`0x66fd7c`, `0x66f8f8`).
pub const fn cursor_index(row: u8, per_page: u8, page: u16) -> u32 {
    (page as u32 * per_page as u32 + row as u32) & 0xffff
}

/// The top cursor's place, page and row in one word, to compare before and after another plugin's
/// slot 0x64 ran.
pub const fn top_place(row: u8, page: u16) -> u32 {
    (page as u32) << 8 | row as u32
}

/// Menu state: the base update `0x66ed24` dispatches on it, and state 2 (open) always calls slot
/// 0x64, the start menu update `0x66f0a8` (`0x66ee64`). The slot 0x60 gate that may pause the top
/// list sits inside `0x66f0a8`, so a paused update still runs it.
pub const MENU_STATE: u32 = 0x38;
pub const MENU_OPEN: u32 = 2;

/// An open-state update that never ran `0x66f0a8`: another plugin's slot 0x64 handled it alone.
pub const fn swallowed(state_before: u32, state_after: u32, update_ran: bool) -> bool {
    state_before == MENU_OPEN && state_after == MENU_OPEN && !update_ran
}

/// Another plugin's slot 0x64 moved the top cursor before it ran `0x66f0a8`. In state 2 the base
/// update `0x66ed24` reads the UI manager (`0x55d2b4`, a getter) and calls slot 0x64, writing no
/// cursor, so a place that differs from the one at its entry was written by that plugin. The open
/// call (`opening` 1) runs the open routine first, which may set the cursor, so it is left out.
pub const fn moved_inside(entry_place: u32, place: u32, opening: u32) -> bool {
    opening == 0 && entry_place != place
}

/// The top list input changed the page. Another plugin may show its own page on the next frame
/// without swallowing it, and an A there leaves the game's memory as a real A would, so that A
/// counts as outside.
pub const fn page_turned(page_before: u16, page_after: u16) -> bool {
    page_before != page_after
}

/// Both submenu arrays must hold the two rows before the fill writes them; the help reader indexes
/// its array by cursor row with no bound.
pub const fn submenu_has_room(rows: u32, help: u32) -> bool {
    rows >= SUBMENU_ROWS_SHOWN && help >= SUBMENU_ROWS_SHOWN
}

/// Only the top row this menu shows Options on gets the submenu.
pub const fn is_options(menu: Option<Menu>, top: u32) -> bool {
    match menu {
        Some(menu) => top == menu.options_index(),
        None => false,
    }
}
