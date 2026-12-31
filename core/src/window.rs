//! The Options window, `cUIOOptionWindowForGame`: the native functions the plugin calls on it,
//! its vtable slots, its fields and the row record. Offsets are main-relative; field offsets are
//! from the window or the record.
use core::sync::atomic::{AtomicU32, Ordering};

/// Native functions the plugin calls, checked by signature window before any hook.
pub const BASE_REDRAW: u32 = 0x5e635c;
/// The base update ForGame's update `0x5e7000` tail-calls.
pub const BASE_UPDATE: u32 = 0x5e5840;
pub const CURSOR_LENGTH: u32 = 0x54ee34;
/// The window cursor's mode (cursor, mode): editing sets 1, leaving editing 0 (`0x5e5cc4`, `0x5e5bcc`).
pub const CURSOR_MODE: u32 = 0x54ecc0;
pub const MENU_SOUND: u32 = 0x54f260;
/// The Options window, start menu object 31, `cUIOOptionWindowForGame`.
pub const OPTION_WINDOW: u32 = 31;
pub const FORGAME_VTABLE: u32 = 0x1772c88;
/// Vtable words the copy holds, from two words before the table (its header) to slot 0xa0.
pub const VTABLE_HEADER_WORDS: usize = 2;
pub const VTABLE_WORDS: usize = 0xa4 / 4;
/// ForGame slots that show `FORGAME_VTABLE` is the class's table: slot, main offset. Only
/// `scripts/verify.py` checks them, against the pinned main: another plugin may change them in game.
/// Slot 0x84, which the copy replaces, is empty in ForGame (`bx lr`).
/// The copy calls `disabled::FORGAME_UPDATE` directly and never reads slot 0x4c, the update.
/// `0x5e7000` tail-calls the base update while byte +0x85 is 0 (open and close write 0; no
/// write of its other mode, 10, is in the window's code) and returns for other values.
pub const FORGAME_SLOTS: [(u32, u32); 5] =
    [(0x14, 0x5e9098), (0x18, 0x5e6f98), (0x60, 0x5e7534), (0x84, 0x5e69cc), (0x90, 0x5e87d0)];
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
/// B while browsing: the cancel tone, state 8 and +0x80 = 2 (`0x5e5eb8`..`0x5e5ed0`), then the
/// redraw and slot 0x94 in the same update; the runner closes the window when +0x80 is not 1
/// (`0x674e48`), and the open (`0x5e5664`) writes 1.
pub const STATE_CLOSING: u32 = 8;
pub const RUNNING_OPEN: u32 = 1;
pub const RUNNING_CLOSING: u32 = 2;
/// Row record built by the window's caller, 0x50 bytes.
pub const RECORD_NAME: u32 = 0x0; // char*
pub const RECORD_KIND: u32 = 0x4; // 8: value shown as label[value]
pub const RECORD_WRAP: u32 = 0x8; // u8
pub const RECORD_MIN: u32 = 0xa; // u16
pub const RECORD_MAX: u32 = 0xc; // u16
pub const RECORD_LABEL_COUNT: u32 = 0xe; // u8
pub const RECORD_LABELS: u32 = 0x10; // 16 char*
pub const KIND_LABELS: u32 = 8;
/// Menu tone for a cursor step, as the window plays for a value change.
pub const TONE_MOVE: u32 = 4;

/// The vtable the Options window had before Purple-lib's copy went on. Another plugin may have given
/// the window its own, so it is never compared, only kept and put back.
pub struct Swap(AtomicU32);

impl Swap {
    pub const fn new() -> Swap {
        Swap(AtomicU32::new(0))
    }
    /// Before the copy `ours` goes on a window that has `current`.
    pub fn on(&self, current: u32, ours: u32) {
        if current != ours {
            self.0.store(current, Ordering::Relaxed);
        }
    }
    /// The vtable to put back on a window that has `current`; None when the copy is not on it.
    pub fn off(&self, current: u32, ours: u32) -> Option<u32> {
        (current == ours).then(|| self.0.load(Ordering::Relaxed))
    }
}
