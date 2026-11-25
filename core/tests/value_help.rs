//! Help lines for each value of a picker list (`Options::value_help`, API version 5).
use purple_lib_core::api::{self, Options};
use purple_lib_core::values::{copy_text, HELP_BYTES};

/// A mod built for an earlier header sends version 2's 40 bytes: its `value_help` reads as none.
#[test]
fn a_record_without_value_help_reads_it_as_none() {
    extern "C" fn help(_: *mut core::ffi::c_void, _: u32, _: u32, _: u32) -> *const core::ffi::c_char {
        c"help".as_ptr()
    }
    let mut record: Options = unsafe { core::mem::zeroed() };
    record.size = api::OPTIONS_MIN_SIZE as u32;
    record.value_help = Some(help);
    let read = unsafe { api::read_record(&record, api::OPTIONS_MIN_SIZE) }.unwrap();
    assert!(read.value_help.is_none(), "the field past the record's size is not read");
    record.size = core::mem::size_of::<Options>() as u32;
    assert!(unsafe { api::read_record(&record, api::OPTIONS_MIN_SIZE) }.unwrap().value_help.is_some());
}

/// The copied line keeps at most 255 bytes and never splits a character.
#[test]
fn a_long_help_line_is_cut_whole() {
    let mut line = [0xffu8; HELP_BYTES];
    let ascii = "x".repeat(300);
    assert_eq!(copy_text(ascii.as_bytes(), &mut line), HELP_BYTES - 1);
    assert_eq!(line[HELP_BYTES - 1], 0);
    // 85 three-byte characters are exactly 255 bytes; an 86th would end past it.
    let chinese = "說".repeat(90);
    let n = copy_text(chinese.as_bytes(), &mut line);
    assert_eq!(n, 255);
    assert!(core::str::from_utf8(&line[..n]).is_ok() && line[n] == 0);
    // One byte of ASCII first moves every character, so the 85th would end at 256: it is left out.
    let mixed = format!("x{chinese}");
    let n = copy_text(mixed.as_bytes(), &mut line);
    assert_eq!(n, 1 + 84 * 3);
    assert!(core::str::from_utf8(&line[..n]).is_ok() && line[n] == 0);
}
