//! The open pages: a top page from the Mod Options list first, then each child page above the one it
//! opened from. A page's rows are checked as it opens and kept until it closes, so an open page never
//! changes size.
use crate::nesting::MAX_DEPTH;
use crate::pages::MAX_ROWS;
use crate::registry::reserve;
use crate::values::Shape;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU16, AtomicU32, AtomicUsize, Ordering};

const DEEPEST: usize = MAX_DEPTH as usize;

/// Why a page opens as if it had no rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoRows {
    /// More than `MAX_ROWS`.
    TooMany,
    NoMemory,
}

/// Check `count` rows, each by `row`: its packed `Shape`, or 0 for a malformed row (None).
pub fn check(count: u32, row: impl Fn(u32) -> Option<Shape>) -> Result<Vec<u32>, NoRows> {
    if count > MAX_ROWS as u32 {
        return Err(NoRows::TooMany);
    }
    let mut rows = Vec::new();
    if !reserve(&mut rows, count as usize) {
        return Err(NoRows::NoMemory);
    }
    rows.extend((0..count).map(|index| row(index).map_or(0, Shape::pack)));
    Ok(rows)
}

/// Only the game's thread opens and closes pages and reads rows. Any thread may call `depth` and `top`.
pub struct Stack {
    depth: AtomicUsize,
    /// Registry indices of the open pages. Each entry is written before `depth` grows to cover it, so a
    /// reader that loads `depth` first sees a whole stack.
    sets: [AtomicU16; DEEPEST],
    /// The row each page opened from, a list position for the top page.
    from: [AtomicU32; DEEPEST],
    rows: UnsafeCell<[Vec<u32>; DEEPEST]>,
}
// SAFETY: `rows` is used on the game's thread alone, and no method keeps a reference to it.
unsafe impl Sync for Stack {}

impl Stack {
    pub const fn new() -> Stack {
        Stack {
            depth: AtomicUsize::new(0),
            sets: [const { AtomicU16::new(0) }; DEEPEST],
            from: [const { AtomicU32::new(0) }; DEEPEST],
            rows: UnsafeCell::new([const { Vec::new() }; DEEPEST]),
        }
    }
    fn keep(&self, at: usize, rows: Vec<u32>) {
        // SAFETY: the game's thread alone, as the type says.
        unsafe { (*self.rows.get())[at] = rows };
    }
    fn top_rows(&self) -> &[u32] {
        let top = self.depth().wrapping_sub(1);
        // SAFETY: the game's thread alone; callers copy what they need out at once.
        unsafe { &*self.rows.get() }.get(top).map_or(&[], |rows| rows)
    }
    /// Pages open, 0 while the list is on screen.
    pub fn depth(&self) -> usize {
        self.depth.load(Ordering::Acquire)
    }
    pub fn full(&self) -> bool {
        self.depth() >= DEEPEST
    }
    /// The page on screen.
    pub fn top(&self) -> Option<usize> {
        let at = self.depth().checked_sub(1)?;
        Some(self.sets.get(at)?.load(Ordering::Relaxed) as usize)
    }
    /// Put page `set` on screen, opened from row `from`; nothing when the stack is full.
    pub fn open(&self, set: u16, from: u32, rows: Vec<u32>) {
        if self.full() {
            return;
        }
        let at = self.depth();
        self.keep(at, rows);
        self.sets[at].store(set, Ordering::Relaxed);
        self.from[at].store(from, Ordering::Relaxed);
        self.depth.store(at + 1, Ordering::Release);
    }
    /// Close the page on screen and free its rows: the row it opened from.
    pub fn back(&self) -> Option<u32> {
        let at = self.depth().checked_sub(1)?;
        self.depth.store(at, Ordering::Release);
        self.keep(at, Vec::new());
        Some(self.from[at].load(Ordering::Relaxed))
    }
    /// Close every page.
    pub fn clear(&self) {
        while self.back().is_some() {}
    }
    /// Rows of the page on screen, 0 on the list.
    pub fn row_count(&self) -> u32 {
        self.top_rows().len() as u32
    }
    /// The shape of row `index` of the page on screen; None past its rows and for a malformed row.
    pub fn shape(&self, index: usize) -> Option<Shape> {
        Shape::unpack(*self.top_rows().get(index)?)
    }
    /// Malformed rows of the page on screen.
    pub fn malformed(&self) -> u32 {
        self.top_rows().iter().filter(|&&shape| shape == 0).count() as u32
    }
    /// Heap bytes the open pages' rows hold.
    pub fn bytes(&self) -> u32 {
        // SAFETY: the game's thread alone.
        let all = unsafe { &*self.rows.get() };
        all.iter().map(|rows| rows.capacity() as u32 * 4).sum()
    }
}
