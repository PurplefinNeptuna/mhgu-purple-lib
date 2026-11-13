//! Native layout and portable decisions for Purple-lib. Native calls and memory access stay in the
//! plugin. Offsets are main-relative, MHGU 1.4.0 (build FB08F1D20FD1204F); field offsets are from
//! the object named beside them.
#![no_std]
pub mod api;
pub mod events;
pub mod help;
pub mod hold;
pub mod install;
pub mod pages;
pub mod signatures;
pub mod text;
pub mod values;

/// Hooks, in the order of the first entries of `signatures::SIGNATURES`.
pub const HOOK_COUNT: usize = 11;
pub const LOBBY_SIZER: usize = 0;
pub const QUEST_SIZER: usize = 1;
pub const LOBBY_FILL: usize = 2;
pub const QUEST_FILL: usize = 3;
pub const SUBMENU_HELP: usize = 4;
pub const OPTIONS_RUNNER: usize = 5;
pub const OPTIONS_CLOSE: usize = 6;
pub const HELP_FILL: usize = 7;
pub const HELP_PAGE: usize = 8;
pub const HELP_MODE: usize = 9;
/// `sPad::move` `0xbaade4`, after it: empties the game's pad records while a mod holds the input.
pub const PAD_MOVE: usize = 10;
/// Every hook runs the original once with its own arguments and only reads or writes around it,
/// so each may stack on another plugin's Forge hook (WishFinder hooks the sizers, fills and help
/// line too).
pub const CHAINS: [bool; HOOK_COUNT] = [true; HOOK_COUNT];

/// Native functions the plugin calls, checked by signature window before any hook.
pub const BASE_REDRAW: u32 = 0x5e635c;
/// The base update ForGame's update `0x5e7000` tail-calls.
pub const BASE_UPDATE: u32 = 0x5e5840;
pub const CURSOR_LENGTH: u32 = 0x54ee34;
/// The window cursor's mode (cursor, mode): editing sets 1, leaving editing 0 (`0x5e5cc4`, `0x5e5bcc`).
pub const CURSOR_MODE: u32 = 0x54ecc0;
pub const SUBMENU_ROWS: u32 = 0x670098;
pub const MENU_SOUND: u32 = 0x54f260;
pub const HELP_BAR: u32 = 0x65e5bc;
pub const L_MASK: u32 = 0x65f8c4;
/// UI text setters: (object, instance, part, char*) and (object, instance, char*); both reach
/// `0x547564`, which `strlen`s a plain string.
pub const TEXT_SET: u32 = 0x56e808;
pub const BODY_SET: u32 = 0x56fac8;
/// cUIOHelp close (help, 0), as B on the topic grid closes it.
pub const HELP_CLOSE: u32 = 0x5aaa7c;
/// Button guide: UI object 5 of the manager behind cell `GUIDE_CELL`, reached as every guide
/// wrapper does, `0x65cb3c(0x55d2b4(*cell, 0), 5)`. Its four extra entries at +0x228 are {s32 icon,
/// char* label}, icon -1 when free; `0x65e8cc(icon, label)` adds one in the first free entry and
/// lays the guide out again; no game call drops one, so the plugin frees its own by hand and lays
/// the guide out with its current preset (+0x4c) and flags (+0x50) through `0x6439ec(guide, preset,
/// flags, 1)` (the WishFinder method, `mods/wishfinder/src/native.rs` `guide_sync`).
pub const UI_MANAGER: u32 = 0x55d2b4;
pub const UI_OBJECT: u32 = 0x65cb3c;
pub const GUIDE_ADD: u32 = 0x65e8cc;
pub const GUIDE_LAYOUT: u32 = 0x6439ec;
pub const GUIDE_CELL: u32 = 0x1899458;
pub const GUIDE_OBJECT: u32 = 5;
/// The help screen: UI object 7 of the same manager, opened by `0x65ed60(category, topic)`, which
/// refuses while manager-cell +0x200 is 1, while `NO_HELP` is above 0, or in some session states
/// (`0x3f85fc`, `0x3f8610`); `0x5ab188` also needs manager-cell +0x1a4 at 0.
pub const HELP_OPEN: u32 = 0x65ed60;
pub const HELP_OBJECT: u32 = 7;
/// The game's help button: menu bit 0x1, (−), or 0x8, (+), when `sUserInfo` +0x446d is set.
pub const HELP_BUTTON: u32 = 0x65f830;
/// "No help now", a start-menu page is open: set to 1 by `0x5aab8c` and by the help's own update,
/// to 0 by `0x5ab320`. Read only by the help opener (`0x65eddc`) and the query `0x65ee6c`.
pub const NO_HELP: u32 = 0x176fdf8;
/// The game's setters of `NO_HELP`: 1 and 0.
pub const NO_HELP_SET: u32 = 0x65efc8;
pub const NO_HELP_CLEAR: u32 = 0x65efcc;
/// The caption bar (UI-manager object 6): `0x65ebf0(1, char*, 0, 55)` sets its text, as the help's
/// mode switch does with the category name (`0x5ab3bc`..`0x5ab3cc`).
pub const CAPTION: u32 = 0x65ebf0;
pub const UI_CELL_HELP_BLOCK: u32 = 0x200;
pub const UI_CELL_OPEN_BLOCK: u32 = 0x1a4;
/// The help category whose table word a set's own help borrows while it is open: Village/Hub,
/// which opens only from the start menu's top level, never from a page. Its body table (4) holds
/// more than 16 messages, so every borrowed topic's page ids are valid.
pub const SET_HELP_CATEGORY: u32 = 18;
pub const GUIDE_EXTRAS: u32 = 0x228;
pub const GUIDE_PRESET: u32 = 0x4c;
pub const GUIDE_FLAGS: u32 = 0x50;
pub const GUIDE_FREE: u32 = u32::MAX;
/// Whether the game's L/R setting swaps L and R for ZL and ZR (byte +0x446e of its options).
pub const SHOULDER_SWAP: u32 = 0x65f858;
/// `buttonName` message ids, the glyphs the guide draws: L, R, ZL, ZR.
pub const ICON_L: u32 = 4;
pub const ICON_R: u32 = 5;
pub const ICON_ZL: u32 = 128;
pub const ICON_ZR: u32 = 129;
/// `buttonName` 14 `PAD_START` and 15 `PAD_SELECT`, for the help button's guide entry.
pub const ICON_PLUS: u32 = 14;
pub const ICON_MINUS: u32 = 15;
/// `HELP_BUTTON`'s answer when the game's setting makes (+) the help button.
pub const HELP_BUTTON_START: u32 = 8;
pub const R_MASK: u32 = 0x65f914;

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
pub const SUB_CURSOR_ROW: u32 = 0x109; // u8
pub const SUB_CURSOR_PAGE: u32 = 0x10a; // u8
pub const SUB_CURSOR_PER_PAGE: u32 = 0x10c; // u16
/// Help entry bytes +4..+12: {u8 flag, u8, u16 table, u16 message, u16 0xffff}; flag 0xff makes
/// the reader `0x66fd7c` skip the line.
pub const HELP_NONE: u8 = 0xff;
/// The Options window, start menu object 31, `cUIOOptionWindowForGame`.
pub const OPTION_WINDOW: u32 = 31;
pub const FORGAME_VTABLE: u32 = 0x1772c88;
/// Vtable words the copy holds, from two words before the table (its header) to slot 0xa0.
pub const VTABLE_HEADER_WORDS: usize = 2;
pub const VTABLE_WORDS: usize = 0xa4 / 4;
/// ForGame slots whose values identify the class before the copy is made: slot, main offset.
/// `scripts/verify.py` checks every entry against the pinned main. Slot 0x4c is ForGame's own update
/// `0x5e7000`: it tail-calls the base update while byte +0x85 is 0 (open and close write 0; no
/// write of its other mode, 10, is in the window's code) and returns for other values.
/// Slot 0x84, which the copy replaces, is empty in ForGame (`bx lr`).
pub const FORGAME_SLOTS: [(u32, u32); 6] =
    [(0x14, 0x5e9098), (0x18, 0x5e6f98), (0x4c, 0x5e7000), (0x60, 0x5e7534), (0x84, 0x5e69cc), (0x90, 0x5e87d0)];
/// Start menu slots the hooks stand for, by vtable: checked by `scripts/verify.py` only, so the
/// vtable constants above name the classes whose functions are hooked.
pub const MENU_SLOTS: [(u32, u32, u32); 4] = [
    (LOBBY_MENU_VTABLE, 0xb0, 0x792490),
    (QUEST_MENU_VTABLE, 0xb0, 0x6786d0),
    (LOBBY_MENU_VTABLE, 0x9c, 0x7918d8),
    (QUEST_MENU_VTABLE, 0x9c, 0x6793d0),
];
/// Slots the copy replaces: count, title, describe, get, set, redraw, per-frame.
pub const SLOT_COUNT: u32 = 0x60;
pub const SLOT_TITLE: u32 = 0x64;
pub const SLOT_DESCRIBE: u32 = 0x68;
pub const SLOT_GET: u32 = 0x6c;
pub const SLOT_SET: u32 = 0x74;
/// Called by the base update whenever it stores a new state +0x74 (`0x5e6274`), with (page, row, record).
pub const SLOT_STATE: u32 = 0x84;
pub const SLOT_REDRAW: u32 = 0x90;
pub const SLOT_FRAME: u32 = 0x94;
/// Window fields.
pub const WINDOW_CURSOR: u32 = 0x4c;
pub const WINDOW_ROW: u32 = 0x59; // u8, row on the page
pub const WINDOW_PAGE: u32 = 0x5c; // u16, page from 0
pub const WINDOW_STATE: u32 = 0x74; // 1 browsing, 2 editing
pub const WINDOW_DIRTY: u32 = 0x78; // bit 0: redraw at the end of this update
pub const WINDOW_RUNNING: u32 = 0x80; // 1 open; the runner closes the window otherwise
pub const STATE_BROWSING: u32 = 1;
pub const STATE_EDITING: u32 = 2;
/// Row record built by the window's caller, 0x50 bytes.
pub const RECORD_NAME: u32 = 0x0; // char*
pub const RECORD_KIND: u32 = 0x4; // 8: value shown as label[value]
pub const RECORD_WRAP: u32 = 0x8; // u8
pub const RECORD_MIN: u32 = 0xa; // u16
pub const RECORD_MAX: u32 = 0xc; // u16
pub const RECORD_LABEL_COUNT: u32 = 0xe; // u8
pub const RECORD_LABELS: u32 = 0x10; // 16 char*
pub const KIND_LABELS: u32 = 8;
/// Menu pad (`sFestaPad`): pointer cell, and its menu view's pressed-this-frame word (held &
/// ~previous, `0x3de0d4`) and repeat word (menus repeat a held D-pad with `pressed | (repeat &
/// 0xf0)`, `0x54c168`).
pub const PAD_CELL: u32 = 0x188c670;
pub const PAD_PRESSED: u32 = 0x6bfc;
pub const PAD_REPEAT: u32 = 0x6c34;
/// `sFestaPad`'s `sPad::Pad` records (2896 bytes; eight in `mPad` at +0x40, then `Handheld` at
/// +0x5ac0, DTI): `On`, `Old`, `Trg`, `Rel`, `Chg`, `Rep` (u64) from +400, the sticks (s32) and the
/// triggers (u8), 66 bytes. `sFestaPad::move` builds its gameplay and menu views from them after
/// `sPad::move`, so emptying them there leaves the game no input.
pub const PAD_RECORDS: u32 = 9;
pub const PAD_FIRST: u32 = 0x40;
pub const PAD_SIZE: u32 = 2896;
pub const PAD_INPUT: u32 = 400;
pub const PAD_INPUT_BYTES: usize = 66;
/// Session pointer cell (+0x30 is the local hunter index); its byte +0xa5 is the game language: 2 French,
/// 3 Spanish, 4 German, 5 Italian, 7 Traditional and 8 Simplified Chinese, anything else English.
pub const SESSION_CELL: u32 = 0x188ca48;
pub const SESSION_LANGUAGE: u32 = 0xa5;
/// Menu tone for a cursor step, as the window plays for a value change.
pub const TONE_MOVE: u32 = 4;
/// Help: the category table (19 pointers to 12-byte records {u16 table, u16 name, u8 count, u8,
/// u16 body table, topic*}), in the data segment, RW at run time on Eden, Ryubing and MHGURecomp.
pub const HELP_TABLE: u32 = 0x176fd0c;
pub const HELP_CATEGORIES: u32 = 19;
pub const HELP_RECORD_COUNT: u32 = 4;
pub const HELP_RECORD_BODY_TABLE: u32 = 6;
pub const HELP_RECORD_TOPICS: u32 = 8;
pub const HELP_RECORD_BYTES: usize = 12;
/// cUIOHelp fields.
pub const HELP_MODE_FIELD: u32 = 0x4c; // 0 grid, 1 pages, 2 pages with a picture (category 0), 0xff closed
pub const HELP_CATEGORY: u32 = 0x50;
pub const HELP_PANELS: u32 = 0x54; // 8 cUIOHelpPanel*
pub const HELP_GRID_COLUMN: u32 = 0x90; // u8
pub const HELP_GRID_ROW: u32 = 0x91; // u8
pub const HELP_GRID_COLUMNS: u32 = 0x92; // u8, 2
pub const HELP_GRID_ROWS: u32 = 0x93; // u8, 4
pub const HELP_GRID_PAGE: u32 = 0x94; // u16
pub const HELP_PAGE_INDEX: u32 = 0xb0; // u16, page of the open topic
/// Page view instances: the topic title (part 2) and the body.
pub const HELP_TITLE_INSTANCE: u32 = 0x11;
pub const HELP_TITLE_PART: u32 = 2;
pub const HELP_BODY_INSTANCE: u32 = 0x14;
/// cUIOHelpPanel: instance +0x50, text part +0x8c, state +0x88 (0 shown, 1 locked "???", 2 hidden).
pub const PANEL_INSTANCE: u32 = 0x50;
pub const PANEL_STATE: u32 = 0x88;
pub const PANEL_PART: u32 = 0x8c;
pub const PANEL_HIDDEN: u32 = 2;
pub const HELP_PAGE_VIEW: u32 = 1;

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

/// The submenu reader's row index: cursor row + page x rows per page (`0x66fd7c`).
pub const fn submenu_index(row: u8, page: u8, per_page: u16) -> u32 {
    (page as u32 * per_page as u32 + row as u32) & 0xffff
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

/// Help category names for the log and `API.md`, from each record's name id in LbHelp (2..18).
/// Categories 0 and 1 read CommonHelpMsg and are the touch-panel screens' help (inference).
pub const HELP_NAMES: [&str; HELP_CATEGORIES as usize] = [
    "Touch panels", "Panel schemes", "Hunter Search", "Item Box", "Soaratorium Lab", "Smithy",
    "Palico Armory", "Palico Board", "Felyne Bistro", "Melding Pot", "Trader", "Palico Scout",
    "Palico Dojo", "Meownster Hunters", "Meownster Hunters (2)", "Hunters for Hire", "Courier",
    "World Map", "Village/Hub",
];
