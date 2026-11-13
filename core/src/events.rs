//! What the hooks saw, handed to `forge_onUpdate`: hooks never format text or call a mod's
//! `closed`/`open`. A fixed ring of packed words; a full ring drops the newest event and counts it.
use core::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The fill could not add the Options submenu: its arrays hold fewer than two rows.
    NoRoom { menu: u8, rows: u8, help: u8 },
    /// The game's Options window had an unknown vtable; it was left as the game's.
    Foreign { menu: u8 },
    /// Mod Options closed, by its runner (B) or the start menu's forced close.
    Closed { forced: bool },
    /// A help topic with an `open` callback was chosen; the help closed. `number` is its index
    /// in the help registry.
    HelpOpen { number: u8 },
    /// A was pressed on an action row: registry index of the set, and the row.
    Action { set: u8, row: u8 },
    /// A topic with an `open` callback was chosen in a set's own help; the help closed. `number`
    /// is its index in the set help registry.
    SetHelpOpen { number: u8 },
    /// The help button in Mod Options found the help refused by the game.
    SetHelpRefused,
}

impl Event {
    pub const fn pack(self) -> u32 {
        let (kind, a, b, c): (u32, u32, u32, u32) = match self {
            Event::NoRoom { menu, rows, help } => (1, menu as u32, rows as u32, help as u32),
            Event::Foreign { menu } => (2, menu as u32, 0, 0),
            Event::Closed { forced } => (3, forced as u32, 0, 0),
            Event::HelpOpen { number } => (4, number as u32, 0, 0),
            Event::Action { set, row } => (5, set as u32, row as u32, 0),
            Event::SetHelpOpen { number } => (6, number as u32, 0, 0),
            Event::SetHelpRefused => (7, 0, 0, 0),
        };
        kind << 28 | a << 20 | b << 12 | c
    }

    pub const fn unpack(word: u32) -> Option<Event> {
        let (a, b, c) = ((word >> 20) as u8, (word >> 12) as u8, (word & 0xfff) as u8);
        Some(match word >> 28 {
            1 => Event::NoRoom { menu: a, rows: b, help: c },
            2 => Event::Foreign { menu: a },
            3 => Event::Closed { forced: a != 0 },
            4 => Event::HelpOpen { number: a },
            5 => Event::Action { set: a, row: b },
            6 => Event::SetHelpOpen { number: a },
            7 => Event::SetHelpRefused,
            _ => return None,
        })
    }
}

pub const RING: usize = 64;

/// One producer at a time (the game thread's hooks) and one consumer (`forge_onUpdate`).
pub struct Ring {
    slots: [AtomicU32; RING],
    head: AtomicU32,
    tail: AtomicU32,
    dropped: AtomicU32,
}

impl Ring {
    pub const fn new() -> Ring {
        Ring {
            slots: [const { AtomicU32::new(0) }; RING],
            head: AtomicU32::new(0),
            tail: AtomicU32::new(0),
            dropped: AtomicU32::new(0),
        }
    }
    pub fn push(&self, event: Event) {
        let head = self.head.load(Ordering::Relaxed);
        if head.wrapping_sub(self.tail.load(Ordering::Acquire)) as usize >= RING {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        self.slots[head as usize % RING].store(event.pack(), Ordering::Relaxed);
        self.head.store(head.wrapping_add(1), Ordering::Release);
    }
    pub fn pop(&self) -> Option<Event> {
        let tail = self.tail.load(Ordering::Relaxed);
        if tail == self.head.load(Ordering::Acquire) {
            return None;
        }
        let word = self.slots[tail as usize % RING].load(Ordering::Relaxed);
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
        Event::unpack(word)
    }
    /// Events dropped since the last call.
    pub fn take_dropped(&self) -> u32 {
        self.dropped.swap(0, Ordering::Relaxed)
    }
}
