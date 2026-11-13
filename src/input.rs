//! The input hold (`core/src/hold.rs`): `purplelib_hold_input` from a mod whose own window is open,
//! and the hook after `sPad::move` that empties the game's pad records while the hold lasts.
//! Forge fills its own input, which ImGui reads, from `nn::hid` itself, so the mod's window keeps
//! its input.
use crate::hooks::original;
use crate::platform::permissions;
use crate::ACTIVE;
use core::sync::atomic::Ordering;
use forge::input::{Button, Input};
use purple_lib_core::hold::Hold;
use purple_lib_core::{pad::*, signatures::*};

static HOLD: Hold = Hold::new();

/// Call every frame your window is open, from any thread. While the calls keep coming the game
/// gets no controller input; when they stop, input comes back once every button is up.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_hold_input() {
    HOLD.hold();
}

fn any_held() -> bool {
    macro_rules! held {
        ($($button:ident),+) => { false $(|| Input::is_button_down(Button::$button))+ };
    }
    held!(A, B, X, Y, StickL, StickR, L, R, ZL, ZR, Plus, Minus, Left, Up, Right, Down)
}

/// After `sPad::move` (one argument, `sFestaPad`), before `sFestaPad::move` builds the game's
/// gameplay and menu views from the pad records.
pub extern "C" fn pad_move(pad: u32) {
    let original = original(PAD_MOVE);
    // SAFETY: the published Forge trampoline of the signature-checked `sPad::move`.
    unsafe { core::mem::transmute::<u32, unsafe extern "C" fn(u32)>(original)(pad) };
    if !ACTIVE.load(Ordering::Acquire) || !HOLD.update(any_held()) {
        return;
    }
    for i in 0..PAD_RECORDS {
        let Some(at) = pad.checked_add(PAD_FIRST + i * PAD_SIZE + PAD_INPUT) else { return };
        // Read-write (3) for the whole span, so a wrong pointer never faults the game.
        if permissions(at) == Some(3) && permissions(at + PAD_INPUT_BYTES as u32 - 1) == Some(3) {
            // SAFETY: checked writable above; the game's own pad records, rewritten each update.
            unsafe { core::ptr::write_bytes(at as *mut u8, 0, PAD_INPUT_BYTES) };
        }
    }
}
