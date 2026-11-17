//! The game's pad: the menu view's words, the pad records the input hold empties, and the
//! functions that answer which bit a button has under the player's settings. Offsets are
//! main-relative; field offsets are from `sFestaPad` or one of its records.
/// The game's help button: menu bit 0x1, (−), or 0x8, (+), when `sUserInfo` +0x446d is set.
pub const HELP_BUTTON: u32 = 0x65f830;
/// `HELP_BUTTON`'s answer when the game's setting makes (+) the help button.
pub const HELP_BUTTON_START: u32 = 8;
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
/// `sFestaPad`'s two views (button objects, `0x3de064` fills each): the gameplay view and the
/// menu view, each with the words cur, prev, pressed (cur & ~prev) and released (prev & ~cur)
/// from +4. After both, `sFestaPad::move` derives the menu view's D-pad repeat (`PAD_REPEAT`) and
/// left-stick repeat from them. A host that rewrites the views (MHGURecomp's game actions, which
/// replace the translators' answers) writes them here too, so emptying them after
/// `sFestaPad::move` leaves the game no buttons whatever the pad records held.
pub const VIEWS: [u32; 2] = [0x6b98, 0x6bf0];
pub const VIEW_CUR: u32 = 4;
pub const VIEW_PREV: u32 = 8;
pub const VIEW_PRESSED: u32 = 0xc;
pub const VIEW_RELEASED: u32 = 0x10;
pub const PAD_STICK_REPEAT: u32 = 0x6c3c;
