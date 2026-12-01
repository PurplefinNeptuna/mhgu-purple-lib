//! Rows with more than 16 values. The Options window draws `labels[value]` only for values 0..15
//! (`0x5e673c`), so Purple-lib shows such a row as three labels, {previous, current, next}, with
//! the window's own value always 1, and keeps the real value (0-based, below the row's value
//! count) in the mod through `get` and `set`.
//!
//! The window steps its value between the record's min (+0xa) and max (+0xc) and passes the new
//! one to slot 0x74 at once; on cancel it passes the value from when A was pressed, which is
//! always 1 here. So slot 0x74 receives 0 for a step back, 2 for a step forward and 1 only for a
//! cancel.

/// Values a row may have: the window's min and max are 16-bit.
pub const MAX_VALUES: u32 = 65535;
/// The window's value for a long row, and the label slot that shows the current value.
pub const CURRENT: u32 = 1;
/// Bytes of one value text in Purple-lib's buffers, the terminating NUL included.
pub const TEXT_BYTES: usize = 64;
/// Bytes of the copied help line of a picker list value, the terminating NUL included.
pub const HELP_BYTES: usize = 256;
/// Menu-view pad bits (`sFestaPad` +0x6bfc pressed, +0x6c34 repeat): D-pad Left and Right, the
/// bits the window's update steps on (`0x5e5a24`, `0x5e5a2c`).
pub const PAD_LEFT: u32 = 0x80;
pub const PAD_RIGHT: u32 = 0x20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    /// 2..=MAX_VALUES.
    pub count: u32,
    pub wraps: bool,
}

/// What the window is shown for one value: the values its three labels name, and its min and max.
/// The record's wrap byte stays 0: Purple-lib does the wrapping, so at a real end of a row that
/// does not wrap, min or max is 1 and the window hides that arrow and refuses the step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub labels: [u32; 3],
    pub min: u16,
    pub max: u16,
}

/// What a value from the window's slot 0x74 means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The player stepped to this value.
    To(u32),
    /// The player canceled: restore the value from when A was pressed.
    Cancel,
    /// Nothing to do (a step past a real end, or a value the window never sends).
    Ignore,
}

impl Range {
    pub fn previous(self, value: u32) -> Option<u32> {
        if value > 0 {
            Some(value - 1)
        } else if self.wraps {
            Some(self.count - 1)
        } else {
            None
        }
    }

    pub fn next(self, value: u32) -> Option<u32> {
        if value + 1 < self.count {
            Some(value + 1)
        } else if self.wraps {
            Some(0)
        } else {
            None
        }
    }

    pub fn window(self, value: u32) -> Window {
        let (previous, next) = (self.previous(value), self.next(value));
        Window {
            labels: [previous.unwrap_or(value), value, next.unwrap_or(value)],
            min: if previous.is_some() { 0 } else { 1 },
            max: if next.is_some() { 2 } else { 1 },
        }
    }

    /// The window's value at slot 0x74, for a row whose real value is `value`.
    pub fn step(self, value: u32, window: u32) -> Step {
        let to = match window {
            0 => self.previous(value),
            2 => self.next(value),
            CURRENT => return Step::Cancel,
            _ => None,
        };
        to.map_or(Step::Ignore, Step::To)
    }

    /// A held Left or Right: the game's repeat bits that are not this frame's press (the window
    /// steps on the press itself).
    pub fn repeat(self, value: u32, pressed: u32, repeat: u32) -> Step {
        let held = repeat & !pressed;
        let to = if held & PAD_LEFT != 0 {
            self.previous(value)
        } else if held & PAD_RIGHT != 0 {
            self.next(value)
        } else {
            None
        };
        to.map_or(Step::Ignore, Step::To)
    }
}

/// Copy `text` into `out` with a terminating NUL, cut at a UTF-8 character boundary when it does
/// not fit. Returns the bytes written before the NUL.
pub fn copy_text<const N: usize>(text: &[u8], out: &mut [u8; N]) -> usize {
    let mut length = text.len().min(N - 1);
    // A continuation byte (10xxxxxx) at the cut means a character would be split.
    while length > 0 && length < text.len() && text[length] & 0xc0 == 0x80 {
        length -= 1;
    }
    out[..length].copy_from_slice(&text[..length]);
    out[length] = 0;
    length
}

/// The text of a number row's value: `first + value * step` in decimal, then `suffix`.
pub fn number_text(first: i32, step: i32, value: u32, suffix: &[u8], out: &mut [u8; TEXT_BYTES]) -> usize {
    let number = first as i64 + value as i64 * step as i64;
    let mut digits = [0u8; 24];
    let mut at = digits.len();
    let mut rest = number.unsigned_abs();
    loop {
        at -= 1;
        digits[at] = b'0' + (rest % 10) as u8;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    if number < 0 {
        at -= 1;
        digits[at] = b'-';
    }
    let mut text = [0u8; TEXT_BYTES * 2];
    let digits = &digits[at..];
    let suffix = &suffix[..suffix.len().min(TEXT_BYTES)];
    text[..digits.len()].copy_from_slice(digits);
    text[digits.len()..digits.len() + suffix.len()].copy_from_slice(suffix);
    copy_text(&text[..digits.len() + suffix.len()], out)
}

/// A row as checked at the first update: its kind (`api::ROW_*`), how many values it has (1 for an
/// action row), whether it wraps and whether A shows its values as a list (`api::ROW_LIST`). Later
/// calls must describe the same shape, or the row is drawn blank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub kind: u32,
    /// 2..=MAX_VALUES, or 1 for an action or page row.
    pub count: u32,
    pub wraps: bool,
    pub list: bool,
}

impl Shape {
    /// A on the row calls the set's `action`.
    pub fn action(self) -> bool {
        self.kind == crate::api::ROW_ACTION
    }
    /// A on the row opens its child page.
    pub fn page(self) -> bool {
        self.kind == crate::api::ROW_PAGE
    }
    /// The row has no value, so `get` and `set` are never called for it: an action or page row.
    pub fn no_value(self) -> bool {
        self.action() || self.page()
    }
    pub fn of(row: &crate::api::OptionRow) -> Shape {
        Shape {
            kind: row.kind,
            count: row.values(),
            wraps: row.wraps(),
            list: row.flags & crate::api::ROW_LIST != 0,
        }
    }
    /// Labels rows of up to 16 labels keep the window's own value; the others use the three-label
    /// window.
    pub fn long(self) -> bool {
        match self.kind {
            crate::api::ROW_LABELS => self.count > crate::pages::MAX_LABELS as u32,
            crate::api::ROW_ACTION | crate::api::ROW_PAGE => false,
            _ => true,
        }
    }
    /// Whether the row at set row `index` uses the three-label window: a long row, or a labels row
    /// on one of the window's popup rows (`pages::POPUP_ROWS`), where a value the window keeps
    /// would open the game's confirm popups.
    pub fn long_at(self, index: usize) -> bool {
        self.long() || (self.kind == crate::api::ROW_LABELS && crate::pages::POPUP_ROWS.contains(&index))
    }
    pub fn range(self) -> Range {
        Range {
            count: self.count,
            wraps: self.wraps,
        }
    }
    /// One word, never 0 for a real shape: count in bits 0..16, kind in 16..19, wrap in bit 19,
    /// list in bit 20.
    pub fn pack(self) -> u32 {
        self.count | (self.kind & 7) << 16 | (self.wraps as u32) << 19 | (self.list as u32) << 20
    }
    pub fn unpack(word: u32) -> Option<Shape> {
        let kind = word >> 16 & 7;
        let shape = Shape {
            kind,
            count: word & 0xffff,
            wraps: word >> 19 & 1 != 0,
            list: word >> 20 & 1 != 0,
        };
        (shape.count >= 1).then_some(shape)
    }
}
