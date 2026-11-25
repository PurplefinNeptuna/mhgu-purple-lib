//! Row flags: `ROW_LIST` (API version 5) and how it travels in a row's packed shape.
use purple_lib_core::api::{self, OptionRow};

#[test]
fn the_list_flag_is_for_labels_and_text_rows_and_survives_packing() {
    use purple_lib_core::values::*;
    let names = [c"Low".as_ptr(), c"High".as_ptr()];
    let labels = OptionRow { name: c"Level".as_ptr(), labels: names.as_ptr(), label_count: 2, flags: api::ROW_LIST, ..OptionRow::EMPTY };
    assert!(api::row_acceptable(&labels, false, false));
    let text = OptionRow { kind: api::ROW_TEXT, value_count: 24, flags: api::ROW_LIST | api::ROW_NO_WRAP, ..labels };
    assert!(api::row_acceptable(&text, true, false));
    assert!(!api::row_acceptable(&OptionRow { kind: api::ROW_NUMBERS, value_count: 3, step: 1, ..labels }, false, false), "not on numbers rows");
    assert!(!api::row_acceptable(&OptionRow { kind: api::ROW_ACTION, label_count: 0, ..labels }, false, true), "not on action rows");
    assert!(!api::row_acceptable(&OptionRow { flags: 4, ..labels }, false, false), "unknown flags stay refused");
    let shape = Shape::of(&text);
    assert!(shape.list && !shape.wraps);
    assert_eq!(Shape::unpack(shape.pack()), Some(shape));
    assert!(!Shape::of(&OptionRow { flags: 0, ..labels }).list);
}
