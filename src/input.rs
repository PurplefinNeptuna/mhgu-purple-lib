//! The input hold (`core/src/hold.rs`): `purplelib_hold_input` from a mod whose own window is open,
//! and the hooks that empty the game's input while the hold lasts: the pad records after
//! `sPad::move`, the two views after `sFestaPad::move`, and the menu view again around the town
//! avatar's controls. Forge fills its own input, which ImGui reads, from `nn::hid` itself, so the
//! mod's window keeps its input.
use crate::hooks::original;
use crate::platform::permissions;
use crate::ACTIVE;
use core::sync::atomic::{AtomicU32, Ordering};
use forge::input::{Button, Input};
use purple_lib_core::hold::Hold;
use purple_lib_core::{pad::*, signatures::*};

static HOLD: Hold = Hold::new();
/// The `sFestaPad` the last pad update ran on (0 before the first).
static PAD: AtomicU32 = AtomicU32::new(0);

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
    PAD.store(pad, Ordering::Release);
    if !ACTIVE.load(Ordering::Acquire) || !HOLD.update(any_held()) {
        return;
    }
    for i in 0..PAD_RECORDS {
        let Some(at) = pad.checked_add(PAD_FIRST + i * PAD_SIZE + PAD_INPUT) else {
            return;
        };
        // Read-write (3) for the whole span, so a wrong pointer never faults the game.
        if permissions(at) == Some(3) && permissions(at + PAD_INPUT_BYTES as u32 - 1) == Some(3) {
            // SAFETY: checked writable above; the game's own pad records, rewritten each update.
            unsafe { core::ptr::write_bytes(at as *mut u8, 0, PAD_INPUT_BYTES) };
        }
    }
}

fn blocking() -> bool {
    ACTIVE.load(Ordering::Acquire) && HOLD.blocking()
}

/// The `sFestaPad` word at `offset`, if the whole word is read-write.
fn pad_word(offset: u32) -> Option<*mut u32> {
    let at = PAD.load(Ordering::Acquire).checked_add(offset)?;
    (at & 3 == 0 && permissions(at) == Some(3) && permissions(at + 3) == Some(3)).then_some(at as *mut u32)
}

/// After `sFestaPad::move` (pad): while the hold lasts, both views hold no button, as if the pad
/// records had been empty, whatever a host put in them.
pub extern "C" fn festa_pad_move(pad: u32) {
    let original = original(FESTA_PAD_MOVE);
    // SAFETY: the published Forge trampoline of the signature-checked `sFestaPad::move`.
    unsafe { core::mem::transmute::<u32, unsafe extern "C" fn(u32)>(original)(pad) };
    crate::menu::tick();
    if PAD.load(Ordering::Acquire) != pad || !blocking() {
        return;
    }
    for view in VIEWS {
        let words = [VIEW_CUR, VIEW_PREV, VIEW_PRESSED, VIEW_RELEASED].map(|w| pad_word(view + w));
        let [Some(cur), Some(prev), Some(pressed), Some(released)] = words else {
            continue;
        };
        // SAFETY: checked read-write above; the game's own view words, rebuilt each update.
        unsafe {
            cur.write(0);
            pressed.write(0);
            released.write(prev.read());
        }
    }
    for offset in [PAD_REPEAT, PAD_STICK_REPEAT] {
        if let Some(word) = pad_word(offset) {
            // SAFETY: checked read-write above.
            unsafe { word.write(0) };
        }
    }
}

/// Around the town avatar's controls (avatar), which read the menu view's pressed word: a host
/// that writes its own menu words for this call only (MHGURecomp's town actions) is emptied here
/// too. The words are put back after, so the menus read what `festa_pad_move` left.
pub extern "C" fn town_pad(avatar: u32) {
    let original = original(TOWN_PAD);
    // SAFETY: the published Forge trampoline of the signature-checked town controls.
    let call = || unsafe { core::mem::transmute::<u32, unsafe extern "C" fn(u32)>(original)(avatar) };
    if !blocking() {
        return call();
    }
    let words = [VIEW_CUR, VIEW_PREV, VIEW_PRESSED, VIEW_RELEASED].map(|w| pad_word(VIEWS[1] + w));
    let [Some(a), Some(b), Some(c), Some(d)] = words else {
        return call();
    };
    let words = [a, b, c, d];
    // SAFETY: each word checked read-write above.
    let saved = words.map(|w| unsafe { w.replace(0) });
    call();
    for (word, value) in words.into_iter().zip(saved) {
        // SAFETY: as above.
        unsafe { word.write(value) };
    }
}
