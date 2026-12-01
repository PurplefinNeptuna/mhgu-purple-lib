use purple_lib_core::api::{self, Help, OptionRow, Options, Refusal, Registry};
use std::ffi::{c_char, c_void};

// ---- API ----
static LABELS: [&std::ffi::CStr; 2] = [c"Off", c"On"];
static LABEL_PTRS: [Ptr; 2] = [Ptr(LABELS[0].as_ptr()), Ptr(LABELS[1].as_ptr())];
#[repr(transparent)]
struct Ptr(*const c_char);
unsafe impl Sync for Ptr {}
extern "C" fn title(_: *mut c_void, _: u32) -> *const c_char {
    c"Test mod".as_ptr()
}
extern "C" fn row(_: *mut c_void, _: u32, index: u32, out: *mut OptionRow) -> bool {
    unsafe {
        (*out).name = c"Row".as_ptr();
        (*out).labels = LABEL_PTRS.as_ptr().cast();
        (*out).label_count = if index == 9 { 1 } else { 2 };
    }
    true
}
extern "C" fn get(_: *mut c_void, _: u32) -> u32 {
    0
}
extern "C" fn set(_: *mut c_void, _: u32, _: u32) {}
extern "C" fn page(_: *mut c_void, _: u32, _: u32) -> *const c_char {
    c"Page".as_ptr()
}

fn options(rows: u32) -> Options {
    Options {
        size: std::mem::size_of::<Options>() as u32,
        context: std::ptr::null_mut(),
        title: Some(title),
        row_count: rows,
        row: Some(row),
        get: Some(get),
        set: Some(set),
        closed: None,
        value_text: None,
        action: None,
        value_help: None,
        parent: std::ptr::null(),
        parent_row: 0,
    }
}
fn help(category: u32, pages: u32) -> Help {
    Help {
        size: std::mem::size_of::<Help>() as u32,
        context: std::ptr::null_mut(),
        category,
        page_count: pages,
        title: Some(title),
        page: Some(page),
        open: None,
    }
}

#[test]
fn a_record_must_carry_its_size_callbacks_and_limits() {
    assert!(api::options_acceptable(&options(1)) && api::options_acceptable(&options(22)));
    assert!(api::options_acceptable(&options(255)), "255 rows");
    assert!(
        !api::options_acceptable(&options(0)) && !api::options_acceptable(&options(256)),
        "1..=255 rows"
    );
    let mut v1 = options(2);
    v1.size = 32;
    assert!(!api::options_acceptable(&v1), "a version 1 record");
    let mut bad = options(2);
    bad.size += 4;
    assert!(api::options_acceptable(&bad), "a longer record, from a later header");
    let mut short = help(5, 1);
    short.size -= 4;
    assert!(
        !api::help_acceptable(&short) && !api::set_help_acceptable(&short),
        "a help record below version 2's size"
    );
    let mut bad = options(2);
    bad.set = None;
    assert!(!api::options_acceptable(&bad));
    assert!(api::help_acceptable(&help(18, 1)) && api::help_acceptable(&help(1, 16)));
    assert!(
        !api::help_acceptable(&help(0, 1)),
        "category 0, the touch panels, is refused"
    );
    assert!(
        !api::help_acceptable(&help(19, 1))
            && !api::help_acceptable(&help(5, 0))
            && !api::help_acceptable(&help(5, 17))
    );
}

#[test]
fn a_labels_row_needs_a_name_and_2_to_65535_non_null_labels() {
    let mut out = OptionRow::EMPTY;
    row(std::ptr::null_mut(), 0, 0, &mut out);
    assert!(api::row_acceptable(&out, false, false));
    row(std::ptr::null_mut(), 0, 9, &mut out);
    assert!(!api::row_acceptable(&out, false, false), "one label");
    let nulls = [std::ptr::null::<c_char>(); 2];
    let with_null = OptionRow {
        name: c"Row".as_ptr(),
        labels: nulls.as_ptr(),
        label_count: 2,
        ..OptionRow::EMPTY
    };
    assert!(!api::row_acceptable(&with_null, false, false), "a null label");
    // Past 16 labels only the first 16 are checked on every call; the first update checks all.
    let mut many = vec![c"L".as_ptr(); 30];
    let long = OptionRow {
        name: c"Row".as_ptr(),
        labels: many.as_ptr(),
        label_count: 30,
        ..OptionRow::EMPTY
    };
    assert!(api::row_acceptable(&long, false, false) && api::labels_present(&long));
    assert!(
        purple_lib_core::values::Shape::of(&long).long(),
        "more than 16 labels use the three-label window"
    );
    many[29] = std::ptr::null();
    let late_null = OptionRow {
        labels: many.as_ptr(),
        ..long
    };
    assert!(api::row_acceptable(&late_null, false, false) && !api::labels_present(&late_null));
    assert!(
        !api::row_acceptable(
            &OptionRow {
                label_count: 65536,
                ..long
            },
            false,
            false
        ),
        "past the window's 16-bit max"
    );
    let sixteen = OptionRow {
        label_count: 16,
        ..long
    };
    assert!(
        !purple_lib_core::values::Shape::of(&sixteen).long(),
        "16 labels stay in the window's own record"
    );
}

#[test]
fn long_rows_need_a_value_count_and_their_kind_s_fields() {
    let numbers = OptionRow {
        name: c"Volume".as_ptr(),
        kind: api::ROW_NUMBERS,
        value_count: 21,
        step: 5,
        ..OptionRow::EMPTY
    };
    assert!(api::row_acceptable(&numbers, false, false));
    assert_eq!((numbers.values(), numbers.wraps()), (21, true));
    assert!(
        !api::row_acceptable(&OptionRow { step: 0, ..numbers }, false, false),
        "a step of 0"
    );
    assert!(
        !api::row_acceptable(
            &OptionRow {
                value_count: 1,
                ..numbers
            },
            false,
            false
        ),
        "one value"
    );
    assert!(api::row_acceptable(
        &OptionRow {
            value_count: 65535,
            ..numbers
        },
        false,
        false
    ));
    assert!(
        !api::row_acceptable(
            &OptionRow {
                value_count: 65536,
                ..numbers
            },
            false,
            false
        ),
        "past the window's 16-bit max"
    );
    let text = OptionRow {
        kind: api::ROW_TEXT,
        flags: api::ROW_NO_WRAP,
        ..numbers
    };
    assert!(api::row_acceptable(&text, true, false) && !text.wraps());
    assert!(!api::row_acceptable(&text, false, false), "a text row needs value_text");
    assert!(
        !api::row_acceptable(&OptionRow { flags: 8, ..text }, true, false),
        "an unknown flag"
    );
    assert!(
        !api::row_acceptable(&OptionRow { kind: 3, ..text }, true, false),
        "an unknown kind"
    );
}

#[test]
fn a_long_row_shows_three_labels_and_steps_through_the_real_value() {
    use purple_lib_core::values::*;
    let stops = Range {
        count: 21,
        wraps: false,
    };
    assert_eq!(
        stops.window(10),
        Window {
            labels: [9, 10, 11],
            min: 0,
            max: 2
        }
    );
    // At a real end the window's min or max is the current slot, so it hides that arrow.
    assert_eq!(
        stops.window(0),
        Window {
            labels: [0, 0, 1],
            min: 1,
            max: 2
        }
    );
    assert_eq!(
        stops.window(20),
        Window {
            labels: [19, 20, 20],
            min: 0,
            max: 1
        }
    );
    assert_eq!((stops.step(10, 0), stops.step(10, 2)), (Step::To(9), Step::To(11)));
    assert_eq!((stops.step(0, 0), stops.step(20, 2)), (Step::Ignore, Step::Ignore));
    // The window's cancel passes the value from when A was pressed, always the current slot.
    assert_eq!(stops.step(13, CURRENT), Step::Cancel);
    assert_eq!(stops.step(13, 7), Step::Ignore);
    let wraps = Range { count: 24, wraps: true };
    assert_eq!(
        wraps.window(0),
        Window {
            labels: [23, 0, 1],
            min: 0,
            max: 2
        }
    );
    assert_eq!((wraps.step(0, 0), wraps.step(23, 2)), (Step::To(23), Step::To(0)));
    let two = Range { count: 2, wraps: true };
    assert_eq!(two.window(0).labels, [1, 0, 1]);
}

#[test]
fn a_row_s_shape_survives_packing_and_marks_long_rows() {
    use purple_lib_core::values::*;
    for shape in [
        Shape {
            kind: api::ROW_LABELS,
            count: 16,
            wraps: true,
            list: false,
        },
        Shape {
            kind: api::ROW_NUMBERS,
            count: 65535,
            wraps: false,
            list: false,
        },
        Shape {
            kind: api::ROW_TEXT,
            count: 2,
            wraps: true,
            list: false,
        },
    ] {
        assert_ne!(shape.pack(), 0);
        assert_eq!(Shape::unpack(shape.pack()), Some(shape));
    }
    assert_eq!(Shape::unpack(0), None, "no row");
    let numbers = OptionRow {
        name: c"Volume".as_ptr(),
        kind: api::ROW_NUMBERS,
        value_count: 21,
        step: 5,
        flags: api::ROW_NO_WRAP,
        ..OptionRow::EMPTY
    };
    assert_eq!(
        Shape::of(&numbers),
        Shape {
            kind: api::ROW_NUMBERS,
            count: 21,
            wraps: false,
            list: false
        }
    );
    assert!(Shape::of(&numbers).long());
    let mut labels = OptionRow::EMPTY;
    row(std::ptr::null_mut(), 0, 0, &mut labels);
    assert!(!Shape::of(&labels).long());
}

#[test]
fn an_action_row_has_one_value_an_optional_text_and_needs_action() {
    use purple_lib_core::values::*;
    let open = [c"Open".as_ptr()];
    let action = OptionRow {
        name: c"Window".as_ptr(),
        kind: api::ROW_ACTION,
        labels: open.as_ptr(),
        label_count: 1,
        ..OptionRow::EMPTY
    };
    assert!(api::row_acceptable(&action, false, true));
    assert!(!api::row_acceptable(&action, false, false), "the set needs action");
    assert!(
        api::row_acceptable(
            &OptionRow {
                labels: std::ptr::null(),
                label_count: 0,
                ..action
            },
            false,
            true
        ),
        "no text"
    );
    assert!(
        !api::row_acceptable(
            &OptionRow {
                label_count: 2,
                ..action
            },
            false,
            true
        ),
        "one text at most"
    );
    assert!(
        !api::row_acceptable(
            &OptionRow {
                flags: api::ROW_NO_WRAP,
                ..action
            },
            false,
            true
        ),
        "no flags"
    );
    let shape = Shape::of(&action);
    assert_eq!(
        shape,
        Shape {
            kind: api::ROW_ACTION,
            count: 1,
            wraps: false,
            list: false
        }
    );
    assert!(shape.action() && !shape.long());
    assert_eq!(Shape::unpack(shape.pack()), Some(shape));
    assert_eq!(
        shape.range().repeat(0, 0, PAD_RIGHT),
        Step::Ignore,
        "holding never steps it"
    );
}

#[test]
fn labels_rows_on_the_popup_rows_use_the_three_label_window() {
    use purple_lib_core::values::*;
    let labels = Shape {
        kind: api::ROW_LABELS,
        count: 2,
        wraps: true,
        list: false,
    };
    for index in [21, 25, 200] {
        assert!(!labels.long_at(index), "row {index} keeps the window's own value");
    }
    for index in purple_lib_core::pages::POPUP_ROWS {
        assert!(
            labels.long_at(index),
            "row {index}: its value stays 1, so no confirm popup opens"
        );
    }
    let action = Shape {
        kind: api::ROW_ACTION,
        count: 1,
        wraps: false,
        list: false,
    };
    assert!(!action.long_at(22), "an action row never confirms an edit");
    assert!(Shape {
        kind: api::ROW_NUMBERS,
        count: 5,
        wraps: true,
        list: false
    }
    .long_at(0));
}

#[test]
fn a_set_help_topic_has_category_0_and_1_to_16_pages() {
    let mut topic = help(0, 3);
    assert!(api::set_help_acceptable(&topic));
    topic.category = 18;
    assert!(!api::set_help_acceptable(&topic), "a set's own help takes no category");
    assert!(!api::set_help_acceptable(&help(0, 0)) && !api::set_help_acceptable(&help(0, 17)));
    let mut no_page = help(0, 1);
    no_page.page = None;
    assert!(!api::set_help_acceptable(&no_page));
    assert!(
        api::MAX_TOPICS_A_SET <= api::MAX_SET_TOPICS && api::MAX_SET_TOPICS <= 255 && api::MAX_TOPICS <= 255,
        "indices are bytes with 0xff for none"
    );
    assert!(purple_lib_core::help::MAX_TOPICS <= 255, "the game's count is a byte");
}

#[test]
fn value_texts_fit_the_buffer_without_splitting_a_character() {
    use purple_lib_core::values::*;
    let mut out = [0xffu8; TEXT_BYTES];
    let n = number_text(0, 5, 20, b"%", &mut out);
    assert_eq!(&out[..=n], b"100%\0");
    let n = number_text(-10, 1, 3, b"", &mut out);
    assert_eq!(&out[..=n], b"-7\0");
    let n = number_text(i32::MIN, -1, 0, b" pts", &mut out);
    assert_eq!(&out[..n], b"-2147483648 pts");
    let n = number_text(i32::MAX, i32::MAX, 65534, b"", &mut out);
    assert_eq!(
        std::str::from_utf8(&out[..n]).unwrap(),
        (i32::MAX as i64 + 65534 * i32::MAX as i64).to_string()
    );
    // 31 two-byte characters fill 62 bytes; the 32nd would straddle the 63-byte cut.
    let long = "é".repeat(40);
    let n = copy_text(long.as_bytes(), &mut out);
    assert_eq!((n, out[n]), (62, 0));
    assert!(std::str::from_utf8(&out[..n]).is_ok());
    let chinese = "縱".repeat(30);
    let n = copy_text(chinese.as_bytes(), &mut out);
    assert_eq!(n, 63);
    assert!(std::str::from_utf8(&out[..n]).is_ok());
}

#[test]
fn registration_closes_at_the_freeze_and_holds_every_set() {
    let registry: Registry<Options, { api::MAX_SETS }> = Registry::new();
    assert_eq!(
        (
            api::MAX_SETS,
            api::MAX_TOPICS,
            api::MAX_SET_TOPICS,
            api::MAX_TOPICS_A_SET
        ),
        (254, 255, 255, 255)
    );
    assert_eq!(
        registry.get(0).map(|o| o.row_count),
        None,
        "nothing is read before the freeze"
    );
    for i in 0..api::MAX_SETS {
        assert_eq!(registry.add(options(2), 0, true), Ok(i));
    }
    assert_eq!(registry.add(options(2), 0, true), Err(Refusal::Full));
    assert_eq!(registry.add(options(0), 0, false), Err(Refusal::Invalid));
    registry.freeze();
    assert_eq!(registry.add(options(2), 0, true), Err(Refusal::Closed));
    assert_eq!(registry.len(), api::MAX_SETS);
    assert_eq!(registry.get(api::MAX_SETS - 1).map(|o| o.row_count), Some(2));
}

#[test]
fn a_record_address_names_one_set_and_marks_survive_the_freeze() {
    let registry: Registry<Options, 4> = Registry::new();
    assert_eq!(registry.add(options(2), 0x1000, true), Ok(0));
    assert_eq!(
        registry.add(options(3), 0x1000, true),
        Err(Refusal::Duplicate),
        "one record address, one set"
    );
    assert_eq!(registry.add(options(3), 0x2000, true), Ok(1));
    assert_eq!(registry.add(options(4), 0, true), Ok(2), "key 0 is no key");
    assert_eq!(registry.add(options(4), 0, true), Ok(3));
    assert_eq!(
        (
            registry.find(0x1000),
            registry.find(0x2000),
            registry.find(0x3000),
            registry.find(0)
        ),
        (Some(0), Some(1), None, None)
    );
    assert_eq!((registry.key(1), registry.key(2), registry.key(9)), (0x2000, 0, 0));
    registry.freeze();
    assert!(!registry.passed(1));
    registry.pass(1);
    registry.pass(9);
    assert_eq!(
        (registry.passed(0), registry.passed(1), registry.passed(9)),
        (false, true, false)
    );
    assert_eq!(registry.find(0x2000), Some(1), "found after the freeze too");
}

/// A record is read by its own `size`: one built for a later header is accepted and read up to the
/// fields this build knows, a shorter one than version 2 is refused, and a pointer that is null or
/// unaligned is refused before anything is read.
#[test]
fn a_record_is_read_by_its_size() {
    #[repr(C)]
    struct Later {
        record: Options,
        added: [usize; 2],
    }
    // Version 5 added fields after version 2's 40 bytes; the least accepted stays at version 2's.
    assert!(api::OPTIONS_MIN_SIZE < core::mem::size_of::<Options>());
    assert_eq!(api::HELP_MIN_SIZE, core::mem::size_of::<Help>());
    let mut later = Later {
        record: options(5),
        added: [usize::MAX; 2],
    };
    later.record.size = core::mem::size_of::<Later>() as u32;
    let read = unsafe { api::read_record(&later.record, api::OPTIONS_MIN_SIZE) }.unwrap();
    assert_eq!((read.row_count, read.size as usize), (5, core::mem::size_of::<Later>()));
    assert!(api::options_acceptable(&read), "a later, longer record registers");
    let mut short = options(5);
    short.size = api::OPTIONS_MIN_SIZE as u32 - 4;
    assert!(unsafe { api::read_record(&short, api::OPTIONS_MIN_SIZE) }.is_none());
    assert!(unsafe { api::read_record(core::ptr::null::<Options>(), api::OPTIONS_MIN_SIZE) }.is_none());
    let unaligned = (&later.record as *const Options as usize + 1) as *const Options;
    assert!(unsafe { api::read_record(unaligned, api::OPTIONS_MIN_SIZE) }.is_none());
    // A build that knows more fields than the caller's record holds reads them as zero.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Wider {
        size: u32,
        known: u32,
        newer: [usize; 3],
    }
    #[repr(C, align(8))]
    struct Caller([u32; 2]);
    let caller = Caller([8, 7]);
    let read = unsafe { api::read_record(caller.0.as_ptr().cast::<Wider>(), 8) }.unwrap();
    assert_eq!((read.size, read.known, read.newer), (8, 7, [0; 3]));
}
