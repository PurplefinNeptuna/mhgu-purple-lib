//! Mod Options paging: one set per mod, cycled with L and R. The window pages a set in eights
//! itself; this module only maps the window's (page, row) to a set row.

pub const ROWS_PER_PAGE: u32 = 8;
/// The shared base update `0x5e5840` opens game confirm popups by position, for any subclass:
/// page 2 rows 6 and 7 and page 3 row 0, all from 0 (set rows 22, 23 and 24; on screen the 3rd
/// page's 7th and 8th rows and the 4th page's 1st). A set stops before them.
pub const MAX_ROWS: usize = 22;
/// The window's row record holds sixteen label pointers: a labels row with more is shown like a
/// text row (`values`).
pub const MAX_LABELS: usize = 16;

/// The window passes the page as a halfword and the row as a byte.
pub const fn row_index(page: u32, row: u32) -> usize {
    ((page & 0xffff) * ROWS_PER_PAGE + (row & 0xff)) as usize
}

/// L steps back, R forward, wrapping; with one set both stay on it.
pub const fn next_set(current: usize, count: usize, forward: bool) -> usize {
    if count == 0 {
        0
    } else if forward {
        (current + 1) % count
    } else {
        (current + count - 1) % count
    }
}

/// A stored value the window may show: below the label count, else the first label.
pub const fn shown_value(value: u8, labels: usize) -> u8 {
    if (value as usize) < labels { value } else { 0 }
}
