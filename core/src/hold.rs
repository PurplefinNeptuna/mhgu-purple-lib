//! The input hold a mod asks for while its own window is open (`purplelib_hold_input`): the game
//! gets no controller input while the calls keep coming, Forge's ImGui still does. The calls are
//! the only signal, so a mod that closes its window, stops rendering or crashes gives input back
//! on its own.
//!
//! The pad hook asks `Hold::update` once per pad update whether to empty the game's pad records.
//! After the calls stop, the block lasts until every button is up, so the press that closed the
//! window does not reach the game, or until `RELEASE_LIMIT` pad updates have passed.
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// Pad updates one call keeps the hold: the game updates its pad at 30 per second and a mod calls
/// once a rendered frame, so a few missed frames do not end the hold.
pub const HOLD_UPDATES: u32 = 10;
/// Pad updates the block waits, after the calls stop, for every button to be up: six seconds.
pub const RELEASE_LIMIT: u32 = 180;

pub struct Hold {
    left: AtomicU32,
    waiting: AtomicU32,
    blocking: AtomicBool,
}

impl Hold {
    pub const fn new() -> Self {
        Hold { left: AtomicU32::new(0), waiting: AtomicU32::new(0), blocking: AtomicBool::new(false) }
    }

    /// A mod's window is open this frame.
    pub fn hold(&self) {
        self.left.store(HOLD_UPDATES, Ordering::Release);
        self.blocking.store(true, Ordering::Release);
    }

    /// Once per pad update: whether to empty the game's pad records now. `held` is whether any
    /// button is down.
    pub fn update(&self, held: bool) -> bool {
        if !self.blocking.load(Ordering::Acquire) {
            return false;
        }
        let left = self.left.load(Ordering::Acquire);
        if left > 0 {
            self.left.store(left - 1, Ordering::Release);
            self.waiting.store(0, Ordering::Relaxed);
            return true;
        }
        if !held || self.waiting.fetch_add(1, Ordering::Relaxed) + 1 >= RELEASE_LIMIT {
            self.waiting.store(0, Ordering::Relaxed);
            self.blocking.store(false, Ordering::Release);
            return false;
        }
        true
    }

    pub fn blocking(&self) -> bool {
        self.blocking.load(Ordering::Acquire)
    }
}
