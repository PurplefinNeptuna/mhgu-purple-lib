//! Narrow native boundary. Forge's public API has no mapping query, program-ID query or process
//! cache flush; these libnx-derived SVC wrappers cover that gap. See THIRD_PARTY.md.

// Horizon's pseudo-handle for this process; nothing owns or closes it.
const CURRENT_PROCESS: u32 = 0xffff8001;
const TITLE: u64 = 0x0100770008dd8000;

// Kernel query-memory output, including padding, as the SVC wrapper writes it.
#[repr(C)]
#[derive(Default)]
struct MemoryInfo {
    address: u64,
    size: u64,
    kind: u32,
    attributes: u32,
    permissions: u32,
    ipc: u32,
    device: u32,
    padding: u32,
}
const _: () = assert!(core::mem::size_of::<MemoryInfo>() == 40);

unsafe extern "C" {
    fn purple_svc_query(info: *mut MemoryInfo, page: *mut u32, address: u64) -> u32;
    fn purple_svc_get_info(out: *mut u64, id: u32, handle: u32, sub_id: u64) -> u32;
    fn purple_svc_flush(handle: u32, address: u64, bytes: u64) -> u32;
}
core::arch::global_asm!(include_str!("svc.S"), options(raw));
core::arch::global_asm!(".hidden purple_svc_query\n.hidden purple_svc_get_info\n.hidden purple_svc_flush");

pub fn correct_program() -> bool {
    let mut title = 0;
    // SAFETY: writable output and current-process pseudo-handle match the SVC ABI.
    unsafe { purple_svc_get_info(&mut title, 18, CURRENT_PROCESS, 0) == 0 && title == TITLE }
}

fn mapped(address: u32, bytes: u32, permissions: u32) -> bool {
    if address == 0 || address as u64 + bytes as u64 > 0x1_0000_0000 {
        return false;
    }
    let mut info = MemoryInfo::default();
    let mut page = 0;
    // SAFETY: outputs are initialized structs of the kernel's declared size and alignment.
    unsafe {
        purple_svc_query(&mut info, &mut page, address as u64) == 0
            && info.permissions & permissions == permissions
            && info.address <= address as u64
            && address as u64 + bytes as u64 <= info.address + info.size
    }
}
/// The kernel's permission bits for the page holding `address` (1 read, 2 write, 4 execute).
pub fn permissions(address: u32) -> Option<u32> {
    let mut info = MemoryInfo::default();
    let mut page = 0;
    // SAFETY: as in `mapped`.
    let ok = unsafe { purple_svc_query(&mut info, &mut page, address as u64) == 0 };
    (ok && info.address <= address as u64 && (address as u64) < info.address + info.size).then_some(info.permissions)
}
/// Calls `each` with the start of every readable and executable mapping of the process, lowest
/// first. The kernel reports each mapping, and each free range, as one block, and every step asks
/// again by address, so `each` may change the map.
pub fn code_mappings(mut each: impl FnMut(u32)) {
    let mut address = 0u64;
    for _ in 0..65536 {
        let mut info = MemoryInfo::default();
        let mut page = 0;
        // SAFETY: as in `mapped`.
        let ok = unsafe { purple_svc_query(&mut info, &mut page, address) == 0 };
        let Some(end) = info.address.checked_add(info.size) else {
            return;
        };
        if !ok || info.size == 0 || end >= 1 << 32 {
            return;
        }
        if info.permissions & 5 == 5 {
            each(info.address as u32);
        }
        address = end;
    }
}
/// The process's memory, each read checked readable first: a mapping that is no NRO never faults.
pub struct Process;
impl purple_lib_core::nro::Memory for Process {
    fn read(&mut self, address: u32, out: &mut [u8]) -> bool {
        if !readable(address, out.len() as u32) {
            return false;
        }
        // SAFETY: the whole range is inside one readable mapping.
        unsafe { core::ptr::copy_nonoverlapping(address as *const u8, out.as_mut_ptr(), out.len()) };
        true
    }
}
pub fn readable(address: u32, bytes: u32) -> bool {
    mapped(address, bytes, 1)
}
pub fn executable(address: u32, bytes: u32) -> bool {
    mapped(address, bytes, 5)
}
pub fn sync_code(address: u32, bytes: u32) -> bool {
    // SAFETY: the caller passes a validated code span; the barriers change no memory.
    unsafe {
        let result = purple_svc_flush(CURRENT_PROCESS, address as u64, bytes as u64);
        core::arch::asm!("dsb sy", "isb", options(nostack, preserves_flags));
        result == 0
    }
}
pub fn word(address: u32) -> u32 {
    // SAFETY: every caller checks the mapping first, or holds a native object it was handed.
    unsafe { core::ptr::read_volatile(address as *const u32) }
}
pub fn byte(address: u32) -> u8 {
    // SAFETY: as for `word`.
    unsafe { core::ptr::read_volatile(address as *const u8) }
}
pub fn half(address: u32) -> u16 {
    // SAFETY: as for `word`.
    unsafe { core::ptr::read_volatile(address as *const u16) }
}
// Writes go to fields of live game objects a hook or the game's own virtual call handed over, or
// to rows of arrays those objects own and the caller bounds-checked.
pub fn write_word(address: u32, value: u32) {
    // SAFETY: see above.
    unsafe { core::ptr::write_volatile(address as *mut u32, value) }
}
pub fn write_half(address: u32, value: u16) {
    // SAFETY: see above.
    unsafe { core::ptr::write_volatile(address as *mut u16, value) }
}
pub fn write_byte(address: u32, value: u8) {
    // SAFETY: see above.
    unsafe { core::ptr::write_volatile(address as *mut u8, value) }
}
