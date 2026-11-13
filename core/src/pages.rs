//! Mod Options paging: one set per mod, cycled with L and R. The window pages a set in eights
//! itself; this module only maps the window's (page, row) to a set row.

pub const ROWS_PER_PAGE: u32 = 8;
/// Rows a set may have: Purple-lib's storage (a row index travels as a byte). The window keeps
/// its row and page counts as halfwords (`0x54ee34` writes +20 and +18).
pub const MAX_ROWS: usize = 255;
/// The shared base update `0x5e5840` opens game confirm popups by position, for any subclass,
/// when A confirms an edit: page 2 rows 6 and 7 (set rows 22 and 23) when the value becomes 1 from
/// another, and page 3 row 0 (set row 24) when it becomes anything but 0 or the old value
/// (`0x5e5f74`..`0x5e5ffc`, `0x5e61b0`..`0x5e61cc`). A three-label row's value is always 1, so a
/// labels row on these rows is shown as one (`values::Shape::long_at`).
pub const POPUP_ROWS: [usize; 3] = [22, 23, 24];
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
