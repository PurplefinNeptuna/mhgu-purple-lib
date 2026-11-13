//! What the hooks saw, handed to `forge_onUpdate` for logging: hooks never format text. A fixed
//! ring of packed words; a full ring drops the newest event and counts it.
use core::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The sizer gave Options its two-row submenu (menu 0 lobby, 1 quest).
    Submenu { menu: u8 },
    /// The fill could not write the rows: the arrays hold fewer than two.
    NoRoom { menu: u8, rows: u8, help: u8 },
    /// The Options runner opened the window: row 0 the game's, row 1 Mod Options.
    Opened { menu: u8, row: u8 },
    /// Mod Options: a value set through the window's setter.
    Set { set: u8, row: u8, value: u8 },
    /// Mod Options: L or R moved to another set.
    Switched { set: u8, forward: bool },
    /// Mod Options closed: by its runner (B) or by the start menu's forced close.
    Closed { set: u8, forced: bool },
    /// The game's Options window found with an unknown vtable; nothing was swapped.
    Foreign { menu: u8 },
    /// cUIOHelp opened: category, topic argument (0xffff for the grid), topics in the record.
    Help { category: u8, topic: u16, topics: u8 },
    /// The page view opened on an added topic: category, topic index in the category, and the
    /// topic's number in the plugin's list.
    HelpTopic { category: u8, topic: u8, number: u8 },
    /// An added topic was handed to its window and the help closed.
    HelpWindow { category: u8, topic: u8, number: u8 },
    /// The window a help topic opened was closed.
    WindowClosed,
}

impl Event {
    pub const fn pack(self) -> u32 {
        let (kind, a, b, c): (u32, u32, u32, u32) = match self {
            Event::Submenu { menu } => (1, menu as u32, 0, 0),
            Event::NoRoom { menu, rows, help } => (2, menu as u32, rows as u32, help as u32),
            Event::Opened { menu, row } => (3, menu as u32, row as u32, 0),
            Event::Set { set, row, value } => (4, set as u32, row as u32, value as u32),
            Event::Switched { set, forward } => (5, set as u32, forward as u32, 0),
            Event::Closed { set, forced } => (6, set as u32, forced as u32, 0),
            Event::Foreign { menu } => (7, menu as u32, 0, 0),
            Event::Help { category, topic, topics } => {
                (8, category as u32, topics as u32, topic as u32)
            }
            Event::HelpTopic { category, topic, number } => (9, category as u32, topic as u32, number as u32),
            Event::HelpWindow { category, topic, number } => (10, category as u32, topic as u32, number as u32),
            Event::WindowClosed => (11, 0, 0, 0),
        };
        // kind 4 bits, a 8, b 8, c 12 (a help topic is 0xffff or a small index: 0xfff stands for it)
        let c = if c > 0xfff { 0xfff } else { c };
        kind << 28 | a << 20 | b << 12 | c
    }

    pub const fn unpack(word: u32) -> Option<Event> {
        let (a, b, c) = ((word >> 20) as u8, (word >> 12) as u8, (word & 0xfff) as u16);
        Some(match word >> 28 {
            1 => Event::Submenu { menu: a },
            2 => Event::NoRoom { menu: a, rows: b, help: c as u8 },
            3 => Event::Opened { menu: a, row: b },
            4 => Event::Set { set: a, row: b, value: c as u8 },
            5 => Event::Switched { set: a, forward: b != 0 },
            6 => Event::Closed { set: a, forced: b != 0 },
            7 => Event::Foreign { menu: a },
            8 => Event::Help { category: a, topics: b, topic: if c == 0xfff { 0xffff } else { c } },
            9 => Event::HelpTopic { category: a, topic: b, number: c as u8 },
            10 => Event::HelpWindow { category: a, topic: b, number: c as u8 },
            11 => Event::WindowClosed,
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
