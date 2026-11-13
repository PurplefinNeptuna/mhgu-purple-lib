//! Mod help topics appended to a game help category. The game reads a category's topics from a
//! native table; the plugin points the category at a copy with its topics after the game's own.
//! An added topic's native record names valid text ids, and the plugin writes its own title and
//! pages over what the game draws.
/// Category 0 shows a picture per topic (page view mode 2, a table clamped at 24 entries), so an
/// added topic there would show another topic's picture. Categories 1..=18 use page view mode 1.
pub const FIRST_CATEGORY: u8 = 1;
pub const CATEGORIES: usize = 19;
/// Pages per topic: an added topic's native page ids are 0..pages-1 of the category's body table,
/// which holds more than 16 messages in every category.
pub const MAX_PAGES: usize = 16;
/// Topics one help screen may hold, its native ones plus the added ones: Purple-lib's storage per
/// screen (the game's count is a byte, so up to 255). Added topics past it are left out.
pub const MAX_TOPICS: usize = 64;

/// The 16-byte native topic record for an added topic: title and head both message 0 of the
/// category's body table, pages 0..count-1 of it, no lock.
pub const fn topic_record(body_table: u16, pages: u8) -> [u8; 16] {
    let t = body_table.to_le_bytes();
    [t[0], t[1], 0, 0, t[0], t[1], 0, 0, 0, 0, pages, 0, 0, 0, 0, 0]
}

/// The topic under the grid cursor as the game computes it: page x (columns x rows) + row x
/// columns + column, each product in 16 bits and the in-page part in 8 (`0x5aa968`, `0x5ababc`).
pub const fn grid_topic(page: u16, column: u8, row: u8, columns: u8, rows: u8) -> usize {
    let per_page = (columns as u16).wrapping_mul(rows as u16);
    let in_page = ((columns as u16).wrapping_mul(row as u16).wrapping_add(column as u16)) & 0xff;
    (page.wrapping_mul(per_page).wrapping_add(in_page)) as usize
}

/// The topic panel `slot` (0..8) shows on grid page `page`.
pub const fn panel_topic(page: u16, slot: usize, columns: u8, rows: u8) -> usize {
    page as usize * columns as usize * rows as usize + slot
}

// ---- The game's help screen (cUIOHelp): native functions, fields and tables ----
/// UI text setters: (object, instance, part, char*) and (object, instance, char*); both reach
/// `0x547564`, which `strlen`s a plain string.
pub const TEXT_SET: u32 = 0x56e808;
pub const BODY_SET: u32 = 0x56fac8;
/// cUIOHelp close (help, 0), as B on the topic grid closes it.
pub const HELP_CLOSE: u32 = 0x5aaa7c;
/// The help screen: UI object 7 of the same manager, opened by `0x65ed60(category, topic)`, which
/// refuses while manager-cell +0x200 is 1, while `NO_HELP` is above 0, or in some session states
/// (`0x3f85fc`, `0x3f8610`); `0x5ab188` also needs manager-cell +0x1a4 at 0.
pub const HELP_OPEN: u32 = 0x65ed60;
pub const HELP_OBJECT: u32 = 7;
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

/// Help category names for the log and `API.md`, from each record's name id in LbHelp (2..18).
/// Categories 0 and 1 read CommonHelpMsg and are the touch-panel screens' help (inference).
pub const HELP_NAMES: [&str; HELP_CATEGORIES as usize] = [
    "Touch panels", "Panel schemes", "Hunter Search", "Item Box", "Soaratorium Lab", "Smithy",
    "Palico Armory", "Palico Board", "Felyne Bistro", "Melding Pot", "Trader", "Palico Scout",
    "Palico Dojo", "Meownster Hunters", "Meownster Hunters (2)", "Hunters for Hire", "Courier",
    "World Map", "Village/Hub",
];
