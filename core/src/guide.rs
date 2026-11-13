//! The button guide and the UI manager that owns it. Offsets are main-relative; field offsets
//! are from the guide.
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
pub const GUIDE_EXTRAS: u32 = 0x228;
pub const GUIDE_PRESET: u32 = 0x4c;
pub const GUIDE_FLAGS: u32 = 0x50;
pub const GUIDE_FREE: u32 = u32::MAX;
/// `buttonName` message ids, the glyphs the guide draws: L, R, ZL, ZR.
pub const ICON_L: u32 = 4;
pub const ICON_R: u32 = 5;
pub const ICON_ZL: u32 = 128;
pub const ICON_ZR: u32 = 129;
/// `buttonName` 14 `PAD_START` and 15 `PAD_SELECT`, for the help button's guide entry.
pub const ICON_PLUS: u32 = 14;
pub const ICON_MINUS: u32 = 15;
