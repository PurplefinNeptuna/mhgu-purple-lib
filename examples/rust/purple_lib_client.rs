//! A forge-rs plugin module that adds one Mod Options page and one help topic through Purple-lib,
//! and still loads when Purple-lib is missing. Copy this file into your plugin's `src/`, then:
//!
//! ```ignore
//! mod purple_lib_client;
//!
//! #[unsafe(no_mangle)]
//! pub extern "C" fn forge_onInit() {
//!     forge::log::init().expect("Failed to initialize the Forge logger");
//!     match purple_lib_client::register() {
//!         purple_lib_client::Registered::Done => log::info!("[example] added to Purple-lib"),
//!         purple_lib_client::Registered::Missing => {} // Purple-lib not installed: nothing to do
//!         other => log::warn!("[example] Purple-lib: {other:?}"),
//!     }
//! }
//!
//! #[unsafe(no_mangle)]
//! pub extern "C" fn forge_onUpdate(_delta: f32) {
//!     if purple_lib_client::take_save() {
//!         // write your settings file here
//!     }
//! }
//! ```
//!
//! Needs only `core`; on the Switch it carries its own `svcQueryMemory` wrapper, because Forge
//! exports no mapping query. Purple-lib's `API.md` explains every rule used below.
//! Copyright (c) 2026 PurplefinNeptuna, MIT license.
use core::ffi::{CStr, c_char, c_void};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

// ---- The API, version 1 ----

pub const API_VERSION: u32 = 1;

#[repr(C)]
pub struct OptionRow {
    pub name: *const c_char,
    pub help: *const c_char,
    pub labels: *const *const c_char,
    pub label_count: u32,
}

#[repr(C)]
pub struct Options {
    pub size: u32,
    pub context: *mut c_void,
    pub title: Option<extern "C" fn(*mut c_void, u32) -> *const c_char>,
    pub row_count: u32,
    pub row: Option<extern "C" fn(*mut c_void, u32, u32, *mut OptionRow) -> bool>,
    pub get: Option<extern "C" fn(*mut c_void, u32) -> u32>,
    pub set: Option<extern "C" fn(*mut c_void, u32, u32)>,
    pub closed: Option<extern "C" fn(*mut c_void)>,
}

#[repr(C)]
pub struct Help {
    pub size: u32,
    pub context: *mut c_void,
    pub category: u32,
    pub page_count: u32,
    pub title: Option<extern "C" fn(*mut c_void, u32) -> *const c_char>,
    pub page: Option<extern "C" fn(*mut c_void, u32, u32) -> *const c_char>,
    pub open: Option<extern "C" fn(*mut c_void)>,
}

/// The game's language byte for French; untranslated text falls back to English.
const FRENCH: u32 = 2;

// ---- The mod's settings ----

/// Your mod's own state. `set` runs inside the game's update: store the value, nothing more.
static ENABLED: AtomicU32 = AtomicU32::new(1);
static STRENGTH: AtomicU32 = AtomicU32::new(2);
static SAVE: AtomicBool = AtomicBool::new(false);

/// Every string stays valid for the whole run: the game keeps the pointers.
struct Labels([*const c_char; 3]);
// SAFETY: pointers to static strings, never written.
unsafe impl Sync for Labels {}
static OFF_ON: Labels = Labels([c"Off".as_ptr(), c"On".as_ptr(), core::ptr::null()]);
static OFF_ON_FR: Labels = Labels([c"Désactivé".as_ptr(), c"Activé".as_ptr(), core::ptr::null()]);
static LEVELS: Labels = Labels([c"Low".as_ptr(), c"Medium".as_ptr(), c"High".as_ptr()]);

extern "C" fn title(_: *mut c_void, _: u32) -> *const c_char {
    c"Example Mod".as_ptr()
}

extern "C" fn row(_: *mut c_void, language: u32, index: u32, out: *mut OptionRow) -> bool {
    let french = language == FRENCH;
    let (name, help, labels, count): (&CStr, Option<&CStr>, &Labels, u32) = match index {
        0 if french => (c"Activer", Some(c"Active ou désactive l'exemple."), &OFF_ON_FR, 2),
        0 => (c"Enabled", Some(c"Turn the example on or off."), &OFF_ON, 2),
        1 => (c"Strength", None, &LEVELS, 3),
        _ => return false,
    };
    if out.is_null() {
        return false;
    }
    // SAFETY: Purple-lib passes a writable OptionRow.
    unsafe {
        (*out).name = name.as_ptr();
        (*out).help = help.map_or(core::ptr::null(), CStr::as_ptr);
        (*out).labels = labels.0.as_ptr();
        (*out).label_count = count;
    }
    true
}

extern "C" fn get(_: *mut c_void, index: u32) -> u32 {
    if index == 0 { ENABLED.load(Ordering::Relaxed) } else { STRENGTH.load(Ordering::Relaxed) }
}

extern "C" fn set(_: *mut c_void, index: u32, value: u32) {
    if index == 0 { ENABLED.store(value, Ordering::Relaxed) } else { STRENGTH.store(value, Ordering::Relaxed) }
}

/// From Purple-lib's `forge_onUpdate` after the window closed: flag a save for your own code.
extern "C" fn closed(_: *mut c_void) {
    SAVE.store(true, Ordering::Release);
}

/// True once after Mod Options closed with changes.
pub fn take_save() -> bool {
    SAVE.swap(false, Ordering::AcqRel)
}

static PAGES: [&CStr; 2] = [
    c"Example Mod adds a page under\r\nOptions > Mod Options.",
    c"Its settings apply as soon as you\r\nchange them.",
];
extern "C" fn help_page(_: *mut c_void, _: u32, index: u32) -> *const c_char {
    PAGES.get(index as usize).map_or(core::ptr::null(), |p| p.as_ptr())
}

/// Read-only records of static data; the null context is never dereferenced.
pub struct Record<T>(pub T);
// SAFETY: see above.
unsafe impl<T> Sync for Record<T> {}
pub static OPTIONS: Record<Options> = Record(Options {
    size: core::mem::size_of::<Options>() as u32,
    context: core::ptr::null_mut(),
    title: Some(title),
    row_count: 2,
    row: Some(row),
    get: Some(get),
    set: Some(set),
    closed: Some(closed),
});
pub static HELP: Record<Help> = Record(Help {
    size: core::mem::size_of::<Help>() as u32,
    context: core::ptr::null_mut(),
    category: 18, // Village/Hub
    page_count: 2,
    title: Some(title),
    page: Some(help_page),
    open: None,
});

// ---- Finding Purple-lib ----

/// Reads `out.len()` bytes at `address`, or returns false without touching unmapped memory.
pub trait Memory {
    fn read(&mut self, address: u32, out: &mut [u8]) -> bool;
    fn word(&mut self, address: u32) -> Option<u32> {
        let mut bytes = [0; 4];
        self.read(address, &mut bytes).then(|| u32::from_le_bytes(bytes))
    }
}

/// A defined symbol of the NRO mapped at `base`. Forge maps an NRO's segments at their file
/// offsets, so the dynamic table (through the header's MOD0 offset) and symbol values are offsets
/// from `base`. Imports have value 0 and are skipped.
pub fn nro_symbol(m: &mut impl Memory, base: u32, name: &[u8]) -> Option<u32> {
    if name.is_empty() || name.len() > 64 || m.word(base + 0x10)? != u32::from_le_bytes(*b"NRO0") {
        return None;
    }
    let mod0 = m.word(base + 4)?;
    if m.word(base + mod0)? != u32::from_le_bytes(*b"MOD0") {
        return None;
    }
    let dynamic = mod0.wrapping_add(m.word(base + mod0 + 4)?);
    let (mut hash, mut strtab, mut symtab, mut strsz) = (None, None, None, None);
    for i in 0..32 {
        let (tag, value) = (m.word(base + dynamic + i * 8)?, m.word(base + dynamic + i * 8 + 4)?);
        match tag {
            0 => break,
            4 => hash = Some(value),
            5 => strtab = Some(value),
            6 => symtab = Some(value),
            10 => strsz = Some(value),
            11 if value != 16 => return None,
            _ => {}
        }
    }
    let (hash, strtab, symtab, strsz) = (hash?, strtab?, symtab?, strsz?);
    let count = m.word(base + hash + 4)?;
    if !(2..=4096).contains(&count) {
        return None;
    }
    let mut found = [0u8; 65];
    for i in 1..count {
        let (st_name, st_value) = (m.word(base + symtab + i * 16)?, m.word(base + symtab + i * 16 + 4)?);
        if st_value == 0 || st_name >= strsz || !m.read(base + strtab + st_name, &mut found[..=name.len()]) {
            continue;
        }
        if &found[..name.len()] == name && found[name.len()] == 0 {
            return Some(base + st_value);
        }
    }
    None
}

#[derive(Debug)]
pub enum Registered {
    Missing,
    OtherVersion(u32),
    Refused { options: bool, help: bool },
    Done,
}

/// Register with Purple-lib whose NRO is mapped at `base`.
pub fn register_at(m: &mut impl Memory, base: u32) -> Registered {
    let lookup = |m: &mut _, name: &[u8]| nro_symbol(m, base, name);
    let (Some(version), Some(add_options), Some(add_help)) = (
        lookup(m, b"purplelib_api_version"),
        lookup(m, b"purplelib_add_options"),
        lookup(m, b"purplelib_add_help"),
    ) else {
        return Registered::Missing;
    };
    // SAFETY: Purple-lib's exports of these C signatures, at their loaded addresses.
    let version = unsafe { core::mem::transmute::<usize, extern "C" fn() -> u32>(version as usize) }();
    if version != API_VERSION {
        return Registered::OtherVersion(version);
    }
    let add_options = unsafe { core::mem::transmute::<usize, extern "C" fn(*const Options) -> bool>(add_options as usize) };
    let add_help = unsafe { core::mem::transmute::<usize, extern "C" fn(*const Help) -> bool>(add_help as usize) };
    let (options, help) = (add_options(&OPTIONS.0), add_help(&HELP.0));
    if options && help { Registered::Done } else { Registered::Refused { options, help } }
}

#[cfg(target_arch = "arm")]
mod switch {
    //! The process's own memory, through svcQueryMemory (svc 0x6), as libnx's ARM32 wrapper does.
    #[repr(C)]
    #[derive(Default)]
    pub struct MemoryInfo {
        pub address: u64,
        pub size: u64,
        pub kind: u32,
        pub attributes: u32,
        pub permissions: u32,
        pub ipc: u32,
        pub device: u32,
        pub padding: u32,
    }
    pub fn query(address: u64) -> Option<MemoryInfo> {
        let mut info = MemoryInfo::default();
        let result: u32;
        // SAFETY: the kernel writes 40 bytes to `info`; r1 returns the page info, unused.
        unsafe {
            core::arch::asm!("svc 0x6", inlateout("r0") &mut info as *mut MemoryInfo as u32 => result,
                out("r1") _, in("r2") address as u32, in("r3") (address >> 32) as u32, options(nostack));
        }
        (result == 0).then_some(info)
    }
    pub struct Process;
    impl super::Memory for Process {
        fn read(&mut self, address: u32, out: &mut [u8]) -> bool {
            let (mut at, end) = (address as u64, address as u64 + out.len() as u64);
            while at < end {
                match query(at) {
                    Some(i) if i.kind != 0 && i.permissions & 1 != 0 && i.address + i.size > at => at = i.address + i.size,
                    _ => return false,
                }
            }
            for (i, byte) in out.iter_mut().enumerate() {
                // SAFETY: the whole range was found mapped readable above.
                *byte = unsafe { core::ptr::read_volatile((address as usize + i) as *const u8) };
            }
            true
        }
    }
}

/// Find Purple-lib (a readable and executable mapping that starts with an NRO header and defines
/// `purplelib_api_version`) and register. Call from `forge_onInit`.
#[cfg(target_arch = "arm")]
pub fn register() -> Registered {
    let mut address = 0u64;
    for _ in 0..65536 {
        let Some(info) = switch::query(address) else { return Registered::Missing };
        if info.size == 0 || info.address + info.size >= 1 << 32 {
            return Registered::Missing;
        }
        if info.permissions & 5 == 5 && nro_symbol(&mut switch::Process, info.address as u32, b"purplelib_api_version").is_some() {
            return register_at(&mut switch::Process, info.address as u32);
        }
        address = info.address + info.size;
    }
    Registered::Missing
}
