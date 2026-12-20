//! The API examples (`examples/`): the Rust bindings and example register through the real checks,
//! and through a table built as Purple-lib builds its own.
use purple_lib_core::api::{self, Help, OptionRow, Options};
use purple_lib_core::registry::Registry;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

#[path = "../../examples/rust/example.rs"]
#[allow(dead_code)]
mod example;
#[path = "../../examples/rust/purplelib.rs"]
#[allow(dead_code)]
mod purplelib;

/// The example's records, read as Purple-lib reads them (same layout, its own types).
fn read<T: Copy>(record: &impl Sized) -> T {
    unsafe { *(record as *const _ as *const T) }
}
fn client_options() -> Options {
    read(&example::OPTIONS)
}
fn client_help() -> Help {
    read(&example::HELP)
}

#[test]
fn the_rust_example_registers_through_the_real_checks() {
    let (options, help) = (client_options(), client_help());
    assert!(api::options_acceptable(&options) && api::help_acceptable(&help));
    let set_help: Help = read(&example::PAGE_HELP);
    assert!(api::set_help_acceptable(&set_help), "the page's own help topic");
    let registry: Registry<Options> = Registry::new();
    assert_eq!(registry.add(options, 0x1000, api::options_acceptable(&options)), Ok(0));
    registry.freeze();
    let set = registry.get(0).unwrap();
    for language in [0, 2] {
        for index in 0..set.row_count {
            let mut out = OptionRow::EMPTY;
            assert!((set.row.unwrap())(set.context, language, index, &mut out));
            assert!(
                api::row_acceptable(&out, set.value_text.is_some(), set.action.is_some()),
                "row {index}, language {language}"
            );
            let value = (set.get.unwrap())(set.context, index);
            assert!(value < out.values(), "get stays below the row's value count");
            if out.kind == api::ROW_TEXT {
                for v in 0..out.values() {
                    assert!(
                        !(set.value_text.unwrap())(set.context, language, index, v).is_null(),
                        "text for value {v}"
                    );
                }
            }
        }
    }
    for page in 0..help.page_count {
        assert!(!(help.page.unwrap())(help.context, 0, page).is_null());
    }
}

/// What the example's `purplelib_on_register` added, through the table as Purple-lib builds it
/// (`api::Api`) and the real record reader and checks.
static TABLE_SETS: Registry<Options> = Registry::new();
static TABLE_TOPICS: Registry<Help> = Registry::new();
extern "C" fn table_add_options(options: *const Options) -> bool {
    let Some(record) = (unsafe { api::read_record(options, api::OPTIONS_MIN_SIZE) }) else {
        return false;
    };
    TABLE_SETS
        .add(record, options as usize as u32, api::options_acceptable(&record))
        .is_ok()
}
extern "C" fn table_add_help(help: *const Help) -> bool {
    let Some(record) = (unsafe { api::read_record(help, api::HELP_MIN_SIZE) }) else {
        return false;
    };
    TABLE_TOPICS.add(record, 0, api::help_acceptable(&record)).is_ok()
}
extern "C" fn table_add_set_help(options: *const Options, help: *const Help) -> bool {
    let Some(record) = (unsafe { api::read_record(help, api::HELP_MIN_SIZE) }) else {
        return false;
    };
    TABLE_SETS.find(options as usize as u32).is_some()
        && TABLE_TOPICS.add(record, 0, api::set_help_acceptable(&record)).is_ok()
}
/// What the fake table was asked: how many `hold_input` calls, and whether the page's help is open.
static HOLDS: AtomicU32 = AtomicU32::new(0);
static HELP_OPEN: AtomicBool = AtomicBool::new(false);
extern "C" fn table_hold_input() {
    HOLDS.fetch_add(1, Ordering::Relaxed);
}
extern "C" fn table_options_shown(options: *const Options) -> bool {
    TABLE_SETS.find(options as usize as u32).is_some()
}
extern "C" fn table_options_row(options: *const Options) -> i32 {
    if TABLE_SETS.find(options as usize as u32).is_some() {
        4
    } else {
        -1
    }
}
extern "C" fn table_help_shown(_: *const Options) -> bool {
    HELP_OPEN.load(Ordering::Relaxed)
}

#[test]
fn the_rust_example_registers_when_called_with_the_table() {
    let table = |version| api::Api {
        version,
        add_options: table_add_options,
        add_help: table_add_help,
        hold_input: table_hold_input,
        options_shown: table_options_shown,
        options_row: table_options_row,
        add_set_help: table_add_set_help,
        help_shown: table_help_shown,
    };
    let as_client = |table: &'static api::Api| table as *const api::Api as *const purplelib::Api;
    assert_eq!(example::registered(), example::Registered::Waiting);
    assert!(
        purplelib::api().is_none() && example::preview_row().is_none(),
        "nothing before the call"
    );
    // An older Purple-lib or none: nothing registered, nothing kept.
    let (older, current) = (
        Box::leak(Box::new(table(api::API_VERSION - 1))),
        Box::leak(Box::new(table(api::API_VERSION))),
    );
    unsafe { example::purplelib_on_register(core::ptr::null()) };
    assert_eq!(example::registered(), example::Registered::OlderVersion);
    unsafe { example::purplelib_on_register(as_client(older)) };
    assert_eq!(example::registered(), example::Registered::OlderVersion);
    assert_eq!((TABLE_SETS.len(), purplelib::api().is_none()), (0, true));
    unsafe { example::purplelib_on_register(as_client(current)) };
    assert_eq!(example::registered(), example::Registered::Done);
    let counts = (TABLE_SETS.len(), TABLE_TOPICS.len());
    assert_eq!(counts, (2, 2), "two pages, a help topic and a page help topic");
    // The kept table answers through the bindings, and the preview hides under the page's help.
    let api = purplelib::api().expect("kept");
    assert_eq!(example::preview_row(), Some(4));
    HELP_OPEN.store(true, Ordering::Relaxed);
    assert!(purplelib::help_shown(api, &example::OPTIONS) && example::preview_row().is_none());
    purplelib::hold_input(api);
    assert_eq!(HOLDS.load(Ordering::Relaxed), 1);
    assert_eq!(purplelib::PURPLELIB_API_VERSION, api::API_VERSION);
    assert_eq!(core::mem::size_of::<purplelib::Api>(), core::mem::size_of::<api::Api>());
}

/// The window and save flags the callbacks set, as the Forge callbacks read them.
#[test]
fn the_rust_example_flags_its_window_and_its_save() {
    let options = client_options();
    assert!(!example::window_open() && !example::take_save());
    (options.action.unwrap())(options.context, 3);
    assert!(!example::window_open(), "only the Window row opens it");
    (options.action.unwrap())(options.context, 4);
    assert!(example::window_open());
    example::close_window();
    assert!(!example::window_open());
    (options.closed.unwrap())(options.context);
    assert!(example::take_save() && !example::take_save(), "once per close");
}

/// The second page opens from the More row, by the real nesting check over the example's records,
/// and the Letter list has its own help for its first and last letters only.
#[test]
fn the_rust_example_s_second_page_and_value_help() {
    use purple_lib_core::nesting::{place, Link, Place};
    let (main, more): (Options, Options) = (read(&example::OPTIONS), read(&example::OPTIONS_MORE));
    assert!(api::options_acceptable(&more));
    let mut out = OptionRow::EMPTY;
    assert!((more.row.unwrap())(more.context, 0, 0, &mut out) && api::row_acceptable(&out, false, false));
    // A record's key is its address, as Purple-lib's registry keys it; `parent` holds the same.
    let main_key = &example::OPTIONS as *const purplelib::Options as usize as u32;
    let more_key = &example::OPTIONS_MORE as *const purplelib::Options as usize as u32;
    let parent = more.parent as usize as u32;
    let links = [
        Link {
            key: main_key,
            parent: 0,
            parent_row: 0,
            passed: true,
        },
        Link {
            key: more_key,
            parent,
            parent_row: more.parent_row,
            passed: true,
        },
    ];
    let page_row = |set: usize, row: u32| {
        let mut out = OptionRow::EMPTY;
        set == 0 && (main.row.unwrap())(main.context, 0, row, &mut out) && out.kind == api::ROW_PAGE
    };
    let places = place(&links, page_row).unwrap().places;
    assert_eq!(
        places[1],
        Place::Child {
            parent: 0,
            row: 5,
            depth: 2
        }
    );
    let help = main.value_help.unwrap();
    assert!(!help(main.context, 0, 3, 0).is_null() && !help(main.context, 0, 3, 23).is_null());
    assert!(
        help(main.context, 0, 3, 5).is_null() && help(main.context, 0, 0, 0).is_null(),
        "the row's help"
    );
}

/// Volume (row 2) is disabled while Enabled (row 0) is Off, and takes the flag on the next call.
#[test]
fn the_rust_example_grays_volume_while_enabled_is_off() {
    let options = client_options();
    let volume = || {
        let mut out = OptionRow::EMPTY;
        assert!((options.row.unwrap())(options.context, 0, 2, &mut out));
        assert!(api::row_acceptable(&out, true, true), "the flag passes the real check");
        out.flags
    };
    let set = options.set.unwrap();
    set(options.context, 0, 0);
    assert_eq!(volume(), api::ROW_NO_WRAP | api::ROW_DISABLED);
    set(options.context, 0, 1);
    assert_eq!(volume(), api::ROW_NO_WRAP);
}
