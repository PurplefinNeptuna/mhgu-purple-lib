//! Helpers shared by the host tests.

/// A byte buffer read as memory from address 0.
pub struct Bytes(pub Vec<u8>);
impl purple_lib_core::nro::Memory for Bytes {
    fn read(&mut self, address: u32, out: &mut [u8]) -> bool {
        let start = address as usize;
        match self.0.get(start..start + out.len()) {
            Some(src) => {
                out.copy_from_slice(src);
                true
            }
            None => false,
        }
    }
}
