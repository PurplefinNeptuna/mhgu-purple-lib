//! Mod help topics appended to a game help category. The game reads a category's topics from a
//! native table; the plugin points the category at a copy with its topics after the game's own.
//! An added topic's native record names valid text ids, and the plugin writes its own title and
//! pages over what the game draws.
use core::ffi::CStr;

/// Category 0 shows a picture per topic (page view mode 2, a table clamped at 24 entries), so an
/// added topic there would show another topic's picture. Categories 1..=18 use page view mode 1.
pub const FIRST_CATEGORY: u8 = 1;
pub const CATEGORIES: usize = 19;
/// Pages per topic: an added topic's native page ids are 0..pages-1 of the category's body table,
/// which holds more than 16 messages in every category.
pub const MAX_PAGES: usize = 16;
/// Topics a category may hold: its native ones plus the added ones (the count is a u8).
pub const MAX_TOPICS: usize = 64;

pub struct Topic {
    pub category: u8,
    pub title: &'static CStr,
    /// Five lines at most, joined with "\r\n" as the game's pages are.
    pub pages: &'static [&'static CStr],
    /// True: A hands the topic to its mod's own window and closes the help.
    pub opens_window: bool,
}

impl Topic {
    pub fn valid(&self) -> bool {
        (FIRST_CATEGORY as usize..CATEGORIES).contains(&(self.category as usize))
            && (1..=MAX_PAGES).contains(&self.pages.len())
    }
}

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

/// Built-in test topics for the help scaffold.
pub static TEST_TOPICS: [Topic; 3] = [
    Topic {
        category: 18,
        title: c"Purple-lib pages",
        pages: &[
            c"This topic comes from Purple-lib, a\r\nlibrary other mods use to add their\r\nown help to the game's.",
            c"Each topic can have up to sixteen\r\npages. Turn them with Left and\r\nRight, as with the game's topics.",
            c"This is the third and last page.\r\nPress B to go back to the topics.",
        ],
        opens_window: false,
    },
    Topic {
        category: 18,
        title: c"Purple-lib window",
        pages: &[c"Opening Purple-lib's window."],
        opens_window: true,
    },
    Topic {
        category: 5,
        title: c"Purple-lib smithy test",
        pages: &[
            c"A Purple-lib topic in the Smithy's\r\nhelp. Mods can add topics to any\r\nhelp screen except the touch panels.",
            c"Second page of the Smithy test.",
        ],
        opens_window: false,
    },
];
