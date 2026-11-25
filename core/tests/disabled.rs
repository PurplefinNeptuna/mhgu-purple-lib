//! Disabled rows (`ROW_DISABLED`): every kind takes the flag, it leaves the row's shape alone (so a
//! row may switch it on and off after the check), and A is taken away only on a disabled row.
use purple_lib_core::api::{self, OptionRow};
use purple_lib_core::disabled::*;
use purple_lib_core::values::Shape;

#[test]
fn every_kind_takes_the_flag_and_the_shape_ignores_it() {
    let names = [c"Off".as_ptr(), c"On".as_ptr()];
    let labels = OptionRow { name: c"Row".as_ptr(), labels: names.as_ptr(), label_count: 2, ..OptionRow::EMPTY };
    let numbers = OptionRow { kind: api::ROW_NUMBERS, value_count: 10, step: 1, ..labels };
    let text = OptionRow { kind: api::ROW_TEXT, value_count: 5, flags: api::ROW_LIST, ..labels };
    let action = OptionRow { kind: api::ROW_ACTION, label_count: 0, ..labels };
    let page = OptionRow { kind: api::ROW_PAGE, label_count: 0, ..labels };
    for row in [labels, numbers, text, action, page] {
        let off = OptionRow { flags: row.flags | api::ROW_NO_WRAP * u32::from(row.kind < api::ROW_ACTION), ..row };
        let on = OptionRow { flags: off.flags | api::ROW_DISABLED, ..off };
        assert!(api::row_acceptable(&on, true, true), "kind {} takes the flag", row.kind);
        assert_eq!(Shape::of(&on), Shape::of(&off), "kind {}: the flag is not part of the shape", row.kind);
    }
    let both = OptionRow { flags: api::ROW_DISABLED | api::ROW_NO_WRAP, ..action };
    assert!(!api::row_acceptable(&both, false, true), "action rows still take no other flag");
}

#[test]
fn a_is_taken_only_on_a_disabled_row_while_browsing() {
    let rows = Rows::default().with(2, true).with(7, true).with(8, true);
    assert_eq!(rows, Rows(0b1000_0100), "page rows 0..8 only");
    assert!(blocks(true, BUTTON_A, rows, 2));
    assert!(blocks(true, BUTTON_A | 0x10, rows, 7));
    assert!(!blocks(true, BUTTON_A, rows, 3), "an enabled row");
    assert!(!blocks(false, BUTTON_A, rows, 2), "not browsing: editing, the list, a picker list");
    assert!(!blocks(true, 0x4000, rows, 2), "B goes through");
    assert_eq!(rows.with(2, false), Rows(0b1000_0000));
}
