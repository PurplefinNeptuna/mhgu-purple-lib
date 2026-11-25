//! The API examples (`examples/`): the Rust example registers through the real checks, and through
//! a table built as Purple-lib builds its own.
use purple_lib_core::api::{self, Help, OptionRow, Options, Registry};

#[path = "../../examples/rust/purple_lib_client.rs"]
#[allow(dead_code)]
mod client;

/// The example's records, read as Purple-lib reads them (same layout, its own types).
fn client_options() -> Options {
    unsafe { *(&client::OPTIONS.0 as *const client::Options as *const Options) }
}
fn client_help() -> Help {
    unsafe { *(&client::HELP.0 as *const client::Help as *const Help) }
}

#[test]
fn the_rust_example_registers_through_the_real_checks() {
    let (options, help) = (client_options(), client_help());
    assert!(api::options_acceptable(&options) && api::help_acceptable(&help));
    let set_help = unsafe { *(&client::SET_HELP.0 as *const client::Help as *const Help) };
    assert!(api::set_help_acceptable(&set_help), "the page's own help topic");
    let registry: Registry<Options, 16> = Registry::new();
    assert_eq!(registry.add(options, 0x1000, api::options_acceptable(&options)), Ok(0));
    registry.freeze();
    let set = registry.get(0).unwrap();
    for language in [0, 2] {
        for index in 0..set.row_count {
            let mut out = OptionRow::EMPTY;
            assert!((set.row.unwrap())(set.context, language, index, &mut out));
            assert!(api::row_acceptable(&out, set.value_text.is_some(), set.action.is_some()), "row {index}, language {language}");
            let value = (set.get.unwrap())(set.context, index);
            assert!(value < out.values(), "get stays below the row's value count");
            if out.kind == api::ROW_TEXT {
                for v in 0..out.values() {
                    assert!(!(set.value_text.unwrap())(set.context, language, index, v).is_null(), "text for value {v}");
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
static TABLE_SETS: Registry<Options, 4> = Registry::new();
static TABLE_TOPICS: Registry<Help, 4> = Registry::new();
extern "C" fn table_add_options(options: *const Options) -> bool {
    let Some(record) = (unsafe { api::read_record(options, api::OPTIONS_MIN_SIZE) }) else { return false };
    TABLE_SETS.add(record, options as usize as u32, api::options_acceptable(&record)).is_ok()
}
extern "C" fn table_add_help(help: *const Help) -> bool {
    let Some(record) = (unsafe { api::read_record(help, api::HELP_MIN_SIZE) }) else { return false };
    TABLE_TOPICS.add(record, 0, api::help_acceptable(&record)).is_ok()
}
extern "C" fn table_add_set_help(options: *const Options, help: *const Help) -> bool {
    let Some(record) = (unsafe { api::read_record(help, api::HELP_MIN_SIZE) }) else { return false };
    TABLE_SETS.find(options as usize as u32).is_some()
        && TABLE_TOPICS.add(record, 0, api::set_help_acceptable(&record)).is_ok()
}
extern "C" fn table_hold_input() {}
extern "C" fn table_options_shown(options: *const Options) -> bool {
    TABLE_SETS.find(options as usize as u32).is_some()
}
extern "C" fn table_options_row(_: *const Options) -> i32 {
    4
}
extern "C" fn table_help_shown(_: *const Options) -> bool {
    true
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
    assert_eq!(client::registered(), client::Registered::Waiting);
    assert!(!client::page_shown() && client::page_row() == -1, "nothing before the call");
    // An older Purple-lib: nothing registered, nothing kept.
    let (older, current) = (Box::leak(Box::new(table(api::API_VERSION - 1))), Box::leak(Box::new(table(api::API_VERSION))));
    unsafe { client::purplelib_on_register(older as *const api::Api as *const client::Api) };
    assert_eq!(client::registered(), client::Registered::OlderVersion);
    assert_eq!((TABLE_SETS.len(), client::page_shown()), (0, false));
    unsafe { client::purplelib_on_register(current as *const api::Api as *const client::Api) };
    assert_eq!(client::registered(), client::Registered::Done);
    assert_eq!((TABLE_SETS.len(), TABLE_TOPICS.len()), (1, 2), "one page, a help topic and a page help topic");
    assert!(client::page_shown() && client::page_row() == 4, "the kept table answers");
    assert!(client::help_shown(), "a version 4 table answers help_shown");
    client::hold_input();
    assert_eq!(client::API_VERSION, api::API_VERSION);
    assert_eq!(core::mem::size_of::<client::Api>(), core::mem::size_of::<api::Api>());
}
