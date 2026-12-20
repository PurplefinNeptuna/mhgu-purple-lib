//! What mods register: slots that grow with the number of records, filled on the game's main thread
//! until `freeze` and read-only after it. Forge's start-up, its updates and every call of a mod's
//! `purplelib_on_register` run on that thread.
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

/// Slots at most: an index travels in 16 bits, where 0xffff names nothing.
pub const MAX_SLOTS: usize = u16::MAX as usize;

/// Flags of a slot (`mark`, `marked`, `take`). It passed the check at the freeze.
pub const PASSED: u8 = 1;
/// A page whose `set` ran since the window opened.
pub const CHANGED: u8 = 2;
/// A page with a help topic that passed.
pub const HELPED: u8 = 4;

struct Slot<T> {
    value: T,
    /// The address of the record a mod passed, 0 for none.
    key: u32,
    flags: AtomicU8,
    /// A page's help topics so far.
    tally: AtomicU8,
}

struct Slots<T> {
    all: Vec<Slot<T>>,
    /// Every key but 0 with its slot, sorted.
    keys: Vec<(u32, u16)>,
}

pub struct Registry<T> {
    slots: UnsafeCell<Slots<T>>,
    frozen: AtomicBool,
}
// SAFETY: the lists change only before `frozen`, on the main thread; other threads read them only
// once a page or its help is open, which is after the freeze. Flags and tallies are atomics.
unsafe impl<T: Copy> Sync for Registry<T> {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Closed,
    Full,
    Invalid,
    /// Another slot already has this key.
    Duplicate,
    NoMemory,
}

/// Room for `more` items; false when the heap has none.
pub fn reserve<T>(list: &mut Vec<T>, more: usize) -> bool {
    list.try_reserve(more).is_ok()
}

impl<T: Copy> Registry<T> {
    pub const fn new() -> Self {
        Registry {
            slots: UnsafeCell::new(Slots {
                all: Vec::new(),
                keys: Vec::new(),
            }),
            frozen: AtomicBool::new(false),
        }
    }
    fn slots(&self) -> &Slots<T> {
        // SAFETY: `add`, the one writer, holds no reference across a call that could read.
        unsafe { &*self.slots.get() }
    }
    fn slot(&self, index: usize) -> Option<&Slot<T>> {
        self.slots().all.get(index)
    }
    /// Store `value` under `key`, 0 for a value nothing looks up. A key names one slot only.
    pub fn add(&self, value: T, key: u32, acceptable: bool) -> Result<usize, Refusal> {
        if self.frozen() {
            return Err(Refusal::Closed);
        }
        if !acceptable {
            return Err(Refusal::Invalid);
        }
        // SAFETY: not frozen, so only this thread uses the lists, and nothing below calls out.
        let slots = unsafe { &mut *self.slots.get() };
        let place = slots.keys.partition_point(|&(k, _)| k < key);
        if key != 0 && slots.keys.get(place).is_some_and(|&(k, _)| k == key) {
            return Err(Refusal::Duplicate);
        }
        let index = slots.all.len();
        if index >= MAX_SLOTS {
            return Err(Refusal::Full);
        }
        if !reserve(&mut slots.all, 1) || !reserve(&mut slots.keys, 1) {
            return Err(Refusal::NoMemory);
        }
        slots.all.push(Slot {
            value,
            key,
            flags: AtomicU8::new(0),
            tally: AtomicU8::new(0),
        });
        if key != 0 {
            slots.keys.insert(place, (key, index as u16));
        }
        Ok(index)
    }
    /// The slot stored under `key`, before or after the freeze; none for key 0.
    pub fn find(&self, key: u32) -> Option<usize> {
        let keys = &self.slots().keys;
        let place = keys.binary_search_by_key(&key, |&(k, _)| k).ok()?;
        Some(keys[place].1 as usize)
    }
    /// A slot's key, 0 for none.
    pub fn key(&self, index: usize) -> u32 {
        self.slot(index).map_or(0, |slot| slot.key)
    }
    /// Set a flag of a slot.
    pub fn mark(&self, index: usize, flag: u8) {
        if let Some(slot) = self.slot(index) {
            slot.flags.fetch_or(flag, Ordering::AcqRel);
        }
    }
    pub fn marked(&self, index: usize, flag: u8) -> bool {
        self.slot(index)
            .is_some_and(|slot| slot.flags.load(Ordering::Acquire) & flag != 0)
    }
    /// Whether a slot had the flag, cleared as it is read.
    pub fn take(&self, index: usize, flag: u8) -> bool {
        self.slot(index)
            .is_some_and(|slot| slot.flags.fetch_and(!flag, Ordering::AcqRel) & flag != 0)
    }
    pub fn tally(&self, index: usize) -> usize {
        self.slot(index).map_or(0, |slot| slot.tally.load(Ordering::Relaxed) as usize)
    }
    pub fn count_one(&self, index: usize) {
        if let Some(slot) = self.slot(index) {
            slot.tally.fetch_add(1, Ordering::Relaxed);
        }
    }
    /// Close registration; later `add` calls are refused.
    pub fn freeze(&self) {
        self.frozen.store(true, Ordering::Release);
    }
    pub fn frozen(&self) -> bool {
        self.frozen.load(Ordering::Acquire)
    }
    /// A registered value, once frozen.
    pub fn get(&self, index: usize) -> Option<T> {
        if !self.frozen() {
            return None;
        }
        self.slot(index).map(|slot| slot.value)
    }
    pub fn len(&self) -> usize {
        self.slots().all.len()
    }
    /// Heap bytes the lists hold.
    pub fn bytes(&self) -> usize {
        let slots = self.slots();
        let records = slots.all.capacity() * core::mem::size_of::<Slot<T>>();
        records + slots.keys.capacity() * core::mem::size_of::<(u32, u16)>()
    }
}

/// A value the freeze stores once, for any thread to read afterwards.
pub struct Once<T> {
    value: UnsafeCell<Option<T>>,
    ready: AtomicBool,
}
// SAFETY: written once, before `ready`; read only after it.
unsafe impl<T: Sync + Send> Sync for Once<T> {}

impl<T> Once<T> {
    pub const fn new() -> Self {
        Once {
            value: UnsafeCell::new(None),
            ready: AtomicBool::new(false),
        }
    }
    /// Store the value; a second call does nothing. Main thread only.
    pub fn set(&self, value: T) {
        if self.ready.load(Ordering::Acquire) {
            return;
        }
        // SAFETY: not ready, so nothing reads it yet.
        unsafe { *self.value.get() = Some(value) };
        self.ready.store(true, Ordering::Release);
    }
    pub fn get(&self) -> Option<&T> {
        if !self.ready.load(Ordering::Acquire) {
            return None;
        }
        // SAFETY: ready, so it is never written again.
        unsafe { (*self.value.get()).as_ref() }
    }
}
