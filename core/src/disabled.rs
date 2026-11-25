//! Disabled rows (`api::ROW_DISABLED`) in the Options window. The window has no disabled state of
//! its own: A always enters editing (`0x5e5920` -> `0x5e5cb0`, the accept tone first), and the redraw
//! never colours a row. So Purple-lib colours a disabled row's texts as the start menu colours its
//! disabled rows, and takes A away from the base update on one. Offsets are main-relative.

/// The page rows' GUI instances, in page-row order: the redraw's table (`0x5e6474`), 8 words,
/// `[3, 4, 5, 6, 9, 10, 11, 12]`. Each row's name is part 1 and its value part 2 (`0x5e662c`,
/// `0x5e67ac`, through `0x56e808`).
pub const ROW_INSTANCES: u32 = 0x16256bc;
pub const ROWS_ON_PAGE: usize = 8;
pub const ROW_TEXT_PARTS: [u32; 2] = [1, 2];

/// The game's text colours, filled at run time: `0x560e90(_, id)` reads word `id` here (its GOT word
/// `0x183f1bc`). The start menu's submenu (`0x62c4d4`) gives a disabled row colour id 11
/// (`0x550354`) and writes it to the row's text with `0x56e6fc` -> `0x54700c`.
pub const COLOURS: u32 = 0x18993e4;
pub const COLOUR_DISABLED: u32 = 11;

/// `cGUIObjMessage`'s DTI `Color` accessors, the setter `0x54700c` calls for a `cGUIObjMessage` or
/// `cGUIObjText` part: getter (out, holder), setter (holder, &colour). The colour is the u32 at
/// holder +0xbc; the setter stores it and asks the object to redraw (vtable +0x50).
pub const COLOUR_GET: u32 = 0xa530b0;
pub const COLOUR_SET: u32 = 0xa530bc;

/// ForGame's update (slot 0x4c), which the copy wraps. The base update tests A in the menu view's
/// pressed word (`pad::PAD_PRESSED`) while browsing (`0x5e5920`).
pub const SLOT_UPDATE: u32 = 0x4c;
pub const FORGAME_UPDATE: u32 = 0x5e7000;
pub const BUTTON_A: u32 = 0x2000;
/// The deny tone the start menu plays for A on a disabled row (`0x66fc30`).
pub const TONE_DENY: u32 = 3;

/// Page rows as bits, bit n for page row n.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Rows(pub u8);
impl Rows {
    pub fn has(self, row: u32) -> bool {
        row < ROWS_ON_PAGE as u32 && self.0 & 1 << row != 0
    }
    pub fn with(self, row: u32, on: bool) -> Rows {
        if row >= ROWS_ON_PAGE as u32 {
            return self;
        }
        Rows(if on { self.0 | 1 << row } else { self.0 & !(1 << row) })
    }
}

/// Whether a press takes A away from the base update: browsing a page (no picker list), A pressed
/// this frame, and the cursor's page row disabled.
pub fn blocks(browsing: bool, pressed: u32, disabled: Rows, row: u32) -> bool {
    browsing && pressed & BUTTON_A != 0 && disabled.has(row)
}
