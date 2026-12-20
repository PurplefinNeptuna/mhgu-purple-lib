//! What the hooks saw, handed to `forge_onUpdate`: hooks never format text or call a mod's
//! `closed`/`open`. A fixed ring of packed events; a full ring drops the newest event and counts it.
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
    HelpOpen { number: u16 },
    /// A was pressed on an action row: registry index of the set, and the row.
    Action { set: u16, row: u16 },
    /// A topic with an `open` callback was chosen in a set's own help; the help closed. `number`
    /// is its index in the set help registry.
    SetHelpOpen { number: u16 },
    /// The help button in Mod Options found the help refused by the game.
    SetHelpRefused,
    /// A page opened with this many malformed rows, left blank.
    RowsMalformed { set: u16, count: u32 },
    /// A page's `rows` answered more than `pages::MAX_ROWS`; the page shows as empty.
    TooManyRows { set: u16, count: u32 },
    /// No memory for a page's rows; the page shows as empty.
    RowsNoMemory { set: u16, count: u32 },
    /// The rows of the open pages hold this many bytes, more than at any time before.
    RowBytes { bytes: u32 },
}

impl Event {
    /// The kind in bits 24.. and a small field below it, then a 32-bit field.
    pub const fn pack(self) -> [u32; 2] {
        let (kind, small, wide): (u32, u32, u32) = match self {
            Event::NoRoom { menu, rows, help } => (1, menu as u32, (rows as u32) << 8 | help as u32),
            Event::Foreign { menu } => (2, menu as u32, 0),
            Event::Closed { forced } => (3, forced as u32, 0),
            Event::HelpOpen { number } => (4, number as u32, 0),
            Event::Action { set, row } => (5, set as u32, row as u32),
            Event::SetHelpOpen { number } => (6, number as u32, 0),
            Event::SetHelpRefused => (7, 0, 0),
            Event::RowsMalformed { set, count } => (8, set as u32, count),
            Event::TooManyRows { set, count } => (9, set as u32, count),
            Event::RowsNoMemory { set, count } => (10, set as u32, count),
            Event::RowBytes { bytes } => (11, 0, bytes),
        };
        [kind << 24 | small, wide]
    }

    pub const fn unpack([head, wide]: [u32; 2]) -> Option<Event> {
        let small = head as u16;
        Some(match head >> 24 {
            1 => Event::NoRoom {
                menu: small as u8,
                rows: (wide >> 8) as u8,
                help: wide as u8,
            },
            2 => Event::Foreign { menu: small as u8 },
            3 => Event::Closed { forced: small != 0 },
            4 => Event::HelpOpen { number: small },
            5 => Event::Action {
                set: small,
                row: wide as u16,
            },
            6 => Event::SetHelpOpen { number: small },
            7 => Event::SetHelpRefused,
            8 => Event::RowsMalformed { set: small, count: wide },
            9 => Event::TooManyRows { set: small, count: wide },
            10 => Event::RowsNoMemory { set: small, count: wide },
            11 => Event::RowBytes { bytes: wide },
            _ => return None,
        })
    }
}

pub const RING: usize = 64;

/// One producer at a time (the game thread's hooks) and one consumer (`forge_onUpdate`).
pub struct Ring {
    slots: [[AtomicU32; 2]; RING],
    head: AtomicU32,
    tail: AtomicU32,
    dropped: AtomicU32,
}

impl Ring {
    pub const fn new() -> Ring {
        Ring {
            slots: [const { [const { AtomicU32::new(0) }; 2] }; RING],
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
        for (slot, word) in self.slots[head as usize % RING].iter().zip(event.pack()) {
            slot.store(word, Ordering::Relaxed);
        }
        self.head.store(head.wrapping_add(1), Ordering::Release);
    }
    pub fn pop(&self) -> Option<Event> {
        let tail = self.tail.load(Ordering::Relaxed);
        if tail == self.head.load(Ordering::Acquire) {
            return None;
        }
        let [head, wide] = &self.slots[tail as usize % RING];
        let words = [head.load(Ordering::Relaxed), wide.load(Ordering::Relaxed)];
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
        Event::unpack(words)
    }
    /// Events dropped since the last call.
    pub fn take_dropped(&self) -> u32 {
        self.dropped.swap(0, Ordering::Relaxed)
    }
}
