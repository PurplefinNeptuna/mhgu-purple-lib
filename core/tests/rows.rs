//! Version 5 rows: the `ROW_LIST` flag and `ROW_PAGE` rows, and how each travels in a row's packed
//! shape.
use purple_lib_core::api::{self, OptionRow};

#[test]
fn the_list_flag_is_for_labels_and_text_rows_and_survives_packing() {
    use purple_lib_core::values::*;
    let names = [c"Low".as_ptr(), c"High".as_ptr()];
    let labels = OptionRow {
        name: c"Level".as_ptr(),
        labels: names.as_ptr(),
        label_count: 2,
        flags: api::ROW_LIST,
        ..OptionRow::EMPTY
    };
    assert!(api::row_acceptable(&labels, false, false));
    let text = OptionRow {
        kind: api::ROW_TEXT,
        value_count: 24,
        flags: api::ROW_LIST | api::ROW_NO_WRAP,
        ..labels
    };
    assert!(api::row_acceptable(&text, true, false));
    assert!(
        !api::row_acceptable(
            &OptionRow {
                kind: api::ROW_NUMBERS,
                value_count: 3,
                step: 1,
                ..labels
            },
            false,
            false
        ),
        "not on numbers rows"
    );
    assert!(
        !api::row_acceptable(
            &OptionRow {
                kind: api::ROW_ACTION,
                label_count: 0,
                ..labels
            },
            false,
            true
        ),
        "not on action rows"
    );
    assert!(
        !api::row_acceptable(&OptionRow { flags: 8, ..labels }, false, false),
        "unknown flags stay refused"
    );
    let shape = Shape::of(&text);
    assert!(shape.list && !shape.wraps);
    assert_eq!(Shape::unpack(shape.pack()), Some(shape));
    assert!(!Shape::of(&OptionRow { flags: 0, ..labels }).list);
}

#[test]
fn a_page_row_has_no_value_an_optional_text_and_no_flags() {
    use purple_lib_core::values::*;
    let open = [c"Open".as_ptr()];
    let page = OptionRow {
        name: c"More".as_ptr(),
        kind: api::ROW_PAGE,
        labels: open.as_ptr(),
        label_count: 1,
        ..OptionRow::EMPTY
    };
    assert!(api::row_acceptable(&page, false, false), "no action callback needed");
    assert!(api::row_acceptable(
        &OptionRow {
            labels: std::ptr::null(),
            label_count: 0,
            ..page
        },
        false,
        false
    ));
    assert!(
        !api::row_acceptable(&OptionRow { label_count: 2, ..page }, false, false),
        "one text at most"
    );
    assert!(
        !api::row_acceptable(
            &OptionRow {
                flags: api::ROW_LIST,
                ..page
            },
            false,
            false
        ),
        "only the disabled flag"
    );
    let shape = Shape::of(&page);
    assert_eq!(
        (shape.count, shape.wraps, shape.page(), shape.no_value()),
        (1, false, true, true)
    );
    assert!(
        !shape.action() && !shape.long_at(22),
        "never edited, so never a confirm popup"
    );
    assert_eq!(
        Shape::unpack(shape.pack()),
        Some(shape),
        "kind 4 needs the third kind bit"
    );
    let list = Shape {
        kind: api::ROW_TEXT,
        count: 65535,
        wraps: true,
        list: true,
    };
    assert_eq!(Shape::unpack(list.pack()), Some(list));
}
