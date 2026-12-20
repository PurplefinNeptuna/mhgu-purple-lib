//! The registry's growing slots, and the stack of open pages with their rows.
use purple_lib_core::api::{self, Options, OptionRow, NO_ROW};
use purple_lib_core::registry::{Refusal, Registry, CHANGED, HELPED, MAX_SLOTS, PASSED};
use purple_lib_core::stack::{check, NoRows, Stack};
use purple_lib_core::values::Shape;
use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicU32, Ordering};

extern "C" fn title(_: *mut c_void, _: u32) -> *const c_char {
    c"Test mod".as_ptr()
}
extern "C" fn row(_: *mut c_void, _: u32, _: u32, _: *mut OptionRow) -> bool {
    true
}
extern "C" fn get(_: *mut c_void, _: u32) -> u32 {
    0
}
extern "C" fn set(_: *mut c_void, _: u32, _: u32) {}
static ROWS_NOW: AtomicU32 = AtomicU32::new(0);
static ASKED_FROM: AtomicU32 = AtomicU32::new(0);
extern "C" fn rows(_: *mut c_void, from_row: u32) -> u32 {
    ASKED_FROM.store(from_row, Ordering::Relaxed);
    ROWS_NOW.load(Ordering::Relaxed)
}
fn options(row_count: u32) -> Options {
    Options {
        size: std::mem::size_of::<Options>() as u32,
        context: std::ptr::null_mut(),
        title: Some(title),
        row_count,
        row: Some(row),
        get: Some(get),
        set: Some(set),
        closed: None,
        value_text: None,
        action: None,
        value_help: None,
        parent: std::ptr::null(),
        parent_row: 0,
        rows: None,
    }
}

#[test]
fn a_page_holds_0_to_65535_rows_and_a_dynamic_one_ignores_its_count() {
    for count in [0, 1, 255, 256, 65535] {
        assert!(api::options_acceptable(&options(count)), "{count} rows");
    }
    assert!(!api::options_acceptable(&options(65536)));
    let mut dynamic = options(u32::MAX);
    dynamic.rows = Some(rows);
    assert!(api::options_acceptable(&dynamic));
}

/// Records of versions 2 and 5 end before `rows`, which then reads as null.
#[test]
fn an_earlier_record_has_no_rows_callback() {
    for end in [api::OPTIONS_MIN_SIZE, std::mem::offset_of!(Options, rows)] {
        let mut record = options(3);
        record.rows = Some(rows);
        record.size = end as u32;
        let read = unsafe { api::read_record(&record, api::OPTIONS_MIN_SIZE) }.unwrap();
        assert!(read.rows.is_none() && api::options_acceptable(&read), "{end} bytes");
    }
}

#[test]
fn registration_closes_at_the_freeze_and_holds_65535_sets() {
    let registry: Registry<Options> = Registry::new();
    assert_eq!(registry.add(options(2), 0, true), Ok(0));
    assert!(registry.get(0).is_none(), "nothing is read before the freeze");
    let start = std::time::Instant::now();
    // Records in an array come in rising order; the second half comes in falling order.
    for i in 1..MAX_SLOTS {
        let key = if i < MAX_SLOTS / 2 { i as u32 } else { (2 * MAX_SLOTS - i) as u32 };
        assert_eq!(registry.add(options(i as u32 % 100), key * 64, true), Ok(i));
    }
    println!("{MAX_SLOTS} sets added in {:?}, {} bytes", start.elapsed(), registry.bytes());
    assert!(start.elapsed().as_secs() < 10);
    assert_eq!(registry.add(options(2), 1, true), Err(Refusal::Full));
    assert_eq!(registry.add(options(2), 1, false), Err(Refusal::Invalid));
    registry.freeze();
    assert_eq!(registry.add(options(2), 1, true), Err(Refusal::Closed));
    assert_eq!(registry.len(), MAX_SLOTS);
    assert_eq!(registry.find(300 * 64), Some(300));
    assert_eq!(registry.find((2 * MAX_SLOTS - 65000) as u32 * 64), Some(65000));
    assert_eq!(registry.get(MAX_SLOTS - 1).map(|o| o.row_count), Some((MAX_SLOTS as u32 - 1) % 100));
}

#[test]
fn a_record_address_names_one_set_and_flags_are_its_own() {
    let registry: Registry<Options> = Registry::new();
    assert_eq!(registry.add(options(3), 0x2000, true), Ok(0));
    assert_eq!(registry.add(options(2), 0x1000, true), Ok(1));
    assert_eq!(registry.add(options(3), 0x1000, true), Err(Refusal::Duplicate));
    assert_eq!(registry.add(options(4), 0, true), Ok(2), "key 0 is no key");
    assert_eq!(registry.add(options(4), 0, true), Ok(3));
    let found = [0x1000, 0x2000, 0x3000, 0].map(|key| registry.find(key));
    assert_eq!(found, [Some(1), Some(0), None, None]);
    assert_eq!((registry.key(0), registry.key(2), registry.key(9)), (0x2000, 0, 0));
    registry.freeze();
    registry.mark(1, PASSED);
    registry.mark(1, CHANGED);
    registry.mark(9, PASSED);
    assert_eq!([0, 1, 9].map(|i| registry.marked(i, PASSED)), [false, true, false]);
    assert!(registry.take(1, CHANGED) && !registry.take(1, CHANGED));
    assert!(registry.marked(1, PASSED) && !registry.marked(1, HELPED));
    registry.count_one(1);
    assert_eq!((registry.tally(0), registry.tally(1)), (0, 1));
}

fn shape(count: u32) -> Option<Shape> {
    Some(Shape {
        kind: api::ROW_LABELS,
        count,
        wraps: true,
        list: false,
    })
}

/// What `navigation::open` does with a page that has `rows`.
fn open(stack: &Stack, page: &Options, from: u32) {
    let from_row = if stack.depth() > 0 { from } else { NO_ROW };
    let count = page.rows.map_or(page.row_count, |rows| rows(page.context, from_row));
    stack.open(300, from, check(count, |row| shape(2 + row % 7)).unwrap_or_default());
}

#[test]
fn a_page_s_rows_are_counted_at_each_opening_and_kept_until_it_closes() {
    let stack = Stack::new();
    let mut page = options(1);
    page.rows = Some(rows);
    for count in [3, 0, 300, 2, 65535, 65536] {
        ROWS_NOW.store(count, Ordering::Relaxed);
        open(&stack, &page, 4);
        assert_eq!(ASKED_FROM.load(Ordering::Relaxed), NO_ROW, "from the list");
        let expected = if count > 65535 { 0 } else { count };
        // The mod's count moves on while the page is open.
        ROWS_NOW.store(7, Ordering::Relaxed);
        assert_eq!((stack.row_count(), stack.top()), (expected, Some(300)));
        assert_eq!(stack.shape(expected as usize), None);
        if expected > 0 {
            assert_eq!(stack.shape(expected as usize - 1), shape(2 + (expected - 1) % 7));
        }
        assert_eq!(stack.back(), Some(4), "the list position");
    }
    assert_eq!(stack.bytes(), 0);
}

#[test]
fn a_malformed_row_is_none_and_too_many_rows_are_refused() {
    let rows = check(3, |row| if row == 1 { None } else { shape(5) }).unwrap();
    let stack = Stack::new();
    stack.open(0, 0, rows);
    assert_eq!((stack.shape(0), stack.shape(1), stack.shape(2)), (shape(5), None, shape(5)));
    assert_eq!((stack.malformed(), stack.row_count()), (1, 3));
    assert_eq!(check(65536, |_| shape(2)), Err(NoRows::TooMany));
}

#[test]
fn sixteen_pages_open_go_back_to_their_rows_and_free_everything() {
    let stack = Stack::new();
    for depth in 0..16 {
        assert!(!stack.full());
        stack.open(depth, 1000 + depth as u32, check(300, |_| shape(2)).unwrap());
    }
    assert!(stack.full() && stack.bytes() >= 16 * 300 * 4);
    stack.open(99, 0, Vec::new());
    assert_eq!((stack.depth(), stack.top()), (16, Some(15)), "a full stack stays as it is");
    assert_eq!((stack.back(), stack.back()), (Some(1015), Some(1014)));
    // The one shared page, from rows 2 and 300 of the same parent.
    for from in [2, 300] {
        stack.open(500, from, Vec::new());
        assert_eq!((stack.top(), stack.row_count(), stack.back()), (Some(500), 0, Some(from)));
    }
    assert_eq!((stack.top(), stack.row_count()), (Some(13), 300), "the parent's rows are untouched");
    stack.clear();
    assert_eq!((stack.depth(), stack.bytes(), stack.back(), stack.top()), (0, 0, None, None));
}
