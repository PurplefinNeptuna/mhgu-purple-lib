//! Option sets shown in the Mod Options window: one set per mod, cycled with L and R. The window
//! pages a set in eights itself; this module only maps the window's (page, row) to a set row.
use core::ffi::CStr;

pub const ROWS_PER_PAGE: u32 = 8;
/// The shared base update `0x5e5840` opens game confirm popups by position, for any subclass:
/// page 2 rows 6 and 7 and page 3 row 0 (set rows 22, 23 and 24). A set stops before them.
pub const MAX_ROWS: usize = 22;
/// The row record holds sixteen label pointers.
pub const MAX_LABELS: usize = 16;

pub struct Row {
    pub name: &'static CStr,
    pub labels: &'static [&'static CStr],
    /// Help-bar line while the cursor is on the row.
    pub help: &'static CStr,
}

pub struct Set {
    /// Window title: the mod's name.
    pub title: &'static CStr,
    pub rows: &'static [Row],
}

impl Set {
    /// Rows 1..=22, each with 2..=16 labels.
    pub fn valid(&self) -> bool {
        (1..=MAX_ROWS).contains(&self.rows.len())
            && self.rows.iter().all(|row| (2..=MAX_LABELS).contains(&row.labels.len()))
    }
}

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

macro_rules! row {
    ($name:literal, $help:literal, [$($label:literal),+]) => {
        Row { name: $name, help: $help, labels: &[$($label),+] }
    };
}

/// Built-in test sets for the window scaffold. Values live in the plugin and only reach its log.
pub static TEST_SETS: [Set; 2] = [
    Set {
        title: c"Purple-lib test A",
        rows: &[
            row!(c"Two labels", c"A row with two labels.", [c"Off", c"On"]),
            row!(c"Three labels", c"A row with three labels.", [c"Low", c"Medium", c"High"]),
            row!(c"Sixteen labels", c"A row with sixteen labels, the most a row can have.",
                [c"1", c"2", c"3", c"4", c"5", c"6", c"7", c"8", c"9", c"10", c"11", c"12", c"13", c"14", c"15", c"16"]),
            row!(c"Row 4", c"Test row 4.", [c"Off", c"On"]),
            row!(c"Row 5", c"Test row 5.", [c"Off", c"On"]),
            row!(c"Row 6", c"Test row 6.", [c"Off", c"On"]),
            row!(c"Row 7", c"Test row 7.", [c"Off", c"On"]),
            row!(c"Row 8", c"Test row 8, the last on page 1.", [c"Off", c"On"]),
            row!(c"Row 9", c"Test row 9, the first on page 2.", [c"Off", c"On"]),
            row!(c"Row 10", c"Test row 10.", [c"Off", c"On"]),
        ],
    },
    Set {
        title: c"Purple-lib test B",
        rows: &[
            row!(c"Colour", c"Four labels.", [c"Red", c"Green", c"Blue", c"White"]),
            row!(c"Size", c"Two labels.", [c"Small", c"Large"]),
            row!(c"Enabled", c"Two labels.", [c"No", c"Yes"]),
        ],
    },
];
