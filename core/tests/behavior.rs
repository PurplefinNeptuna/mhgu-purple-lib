use std::collections::BTreeMap;
use purple_lib_core::events::*;
use purple_lib_core::api::{self, Help, Options, Refusal, Registry, OptionRow};
use purple_lib_core::help as help_topics;
use std::ffi::{c_char, c_void};
use purple_lib_core::install::*;
use purple_lib_core::pages::*;
use purple_lib_core::signatures::SIGNATURES;
use purple_lib_core::{help::*, menu::*, pad::*, signatures::*, window::*};

fn word(window: &[u8; 64], index: usize) -> u32 {
    u32::from_le_bytes(window[index * 4..index * 4 + 4].try_into().unwrap())
}

#[test]
fn the_signature_table_starts_with_the_hook_targets_in_index_order() {
    let targets = [0x792490, 0x6786d0, 0x7918d8, 0x6793d0, 0x66fd7c, 0x674da0, 0x674e7c, 0x5ab7c0, 0x5ababc, 0x5aa968, 0xbaade4, 0x3ddf1c, 0x792728];
    assert_eq!(SIGNATURES[..HOOK_COUNT].iter().map(|w| w.0).collect::<Vec<_>>(), targets);
    for called in [BASE_REDRAW, BASE_UPDATE, CURSOR_LENGTH, CURSOR_MODE, HELP_OPEN, HELP_BUTTON, CAPTION, NO_HELP_SET, NO_HELP_CLEAR, SUBMENU_ROWS, MENU_SOUND, HELP_BAR, TEXT_SET, BODY_SET, HELP_CLOSE] {
        assert!(SIGNATURES.iter().any(|w| w.0 == called), "{called:#x} unchecked");
    }
    assert_eq!(SIGNATURES.last().unwrap().0, 0x172e52c, "build note last");
}

#[test]
fn every_hook_target_displaces_only_relocatable_words() {
    for (offset, bytes) in &SIGNATURES[..HOOK_COUNT] {
        for op in [word(bytes, 0), word(bytes, 1)] {
            assert!(relocatable(op), "{offset:#x}: {op:#010x}");
        }
    }
}

#[test]
fn the_windows_hold_the_instructions_the_contracts_rest_on() {
    let at = |offset: u32| &SIGNATURES.iter().find(|w| w.0 == offset).unwrap().1;
    // Lobby sizer: push {r4, lr}; sub r1, r1, #4; mov r4, #0; cmp r1, #7 (indices 4..11 only).
    assert_eq!(word(at(0x792490), 1), 0xe241_1004);
    assert_eq!(word(at(0x792490), 3), 0xe351_0007);
    // Submenu help reader: mov r1, #268; ldrb r2, [r0, #0x109] (row), the page and rows-per-page reads follow.
    assert_eq!([word(at(0x66fd7c), 0), word(at(0x66fd7c), 1)], [0xe3a0_1f43, 0xe5d0_2109]);
    // Options runner: push {r4, r5, r6, lr}; mov r4, r0; ldr r0, [r4, #0x58] (the page step).
    assert_eq!([word(at(0x674da0), 0), word(at(0x674da0), 1), word(at(0x674da0), 2)], [0xe92d_4070, 0xe1a0_4000, 0xe594_0058]);
    // Close helper: push {r4, lr}; mov r1, #31 (object 31, the Options window).
    assert_eq!([word(at(0x674e7c), 0), word(at(0x674e7c), 1)], [0xe92d_4010, 0xe3a0_101f]);
}

#[test]
fn the_whitelist_takes_the_new_entry_forms_and_still_refuses_pc() {
    assert!(relocatable(0xe5d02109), "ldrb r2, [r0, #0x109]");
    assert!(relocatable(0xe2411004), "sub r1, r1, #4");
    assert!(relocatable(0xe3a01f43), "mov r1, #268");
    assert!(!relocatable(0xe5df2109), "ldrb r2, [pc, #0x109]");
    assert!(!relocatable(0xe28f1004), "add r1, pc, #4");
    assert!(!relocatable(0xe241f004), "sub pc, r1, #4");
    assert!(!relocatable(0xe5b02109), "ldr r2, [r0, #0x109]! writes back");
    assert!(!relocatable(0xe4d02109), "post-indexed ldrb writes back");
    assert!(!relocatable(0xe7d02001), "register offset is not whitelisted");
}

#[test]
fn only_the_options_row_of_a_known_menu_gets_the_submenu() {
    assert_eq!(Menu::from_vtable(LOBBY_MENU_VTABLE), Some(Menu::Lobby));
    assert_eq!(Menu::from_vtable(QUEST_MENU_VTABLE), Some(Menu::Quest));
    assert_eq!(Menu::from_vtable(0x177adac), None, "the base start menu class has no Options row of its own");
    assert!(is_options(Some(Menu::Lobby), 14) && is_options(Some(Menu::Quest), 10));
    assert!(!is_options(Some(Menu::Lobby), 10) && !is_options(Some(Menu::Quest), 14));
    assert!(!is_options(Some(Menu::Lobby), 5), "Hunter's Notes stays WishFinder's");
    assert!(!is_options(None, 14));
}

#[test]
fn the_submenu_needs_room_for_both_rows_in_both_arrays() {
    assert!(submenu_has_room(7, 7) && submenu_has_room(2, 2));
    assert!(!submenu_has_room(1, 7) && !submenu_has_room(7, 1) && !submenu_has_room(0, 0));
    assert_eq!(submenu_index(1, 0, 7), 1);
    assert_eq!(submenu_index(0, 1, 7), 7);
}

#[test]
fn window_positions_map_to_set_rows_in_pages_of_eight() {
    assert_eq!(row_index(0, 0), 0);
    assert_eq!(row_index(0, 7), 7);
    assert_eq!(row_index(1, 0), 8);
    assert_eq!(row_index(1, 1), 9);
    assert_eq!(row_index(0x1_0001, 0x102), 10, "the window passes a halfword page and a byte row");
}

#[test]
fn the_popup_positions_are_the_rows_purple_lib_shows_as_three_labels() {
    // The base update's confirm popups: page 2 rows 6, 7 and page 3 row 0.
    assert_eq!([row_index(2, 6), row_index(2, 7), row_index(3, 0)], POPUP_ROWS);
    assert!(MAX_ROWS > 24 && MAX_ROWS <= 255, "a row index travels as a byte");
}

#[test]
fn the_list_cursor_returns_to_the_set_it_opened() {
    for set in [0, 7, 8, 127] {
        let (page, row) = list_position(set);
        assert_eq!(row_index(page, row), set);
    }
    assert_eq!(list_position(9), (1, 1));
    assert_eq!(shown_value(3, 4), 3);
    assert_eq!(shown_value(4, 4), 0);
}

#[test]
fn events_survive_packing() {
    let all = [
        Event::NoRoom { menu: 0, rows: 1, help: 7 },
        Event::Foreign { menu: 1 },
        Event::Closed { forced: true },
        Event::Closed { forced: false },
        Event::HelpOpen { number: 31 },
        Event::Action { set: 127, row: 21 },
        Event::SetHelpOpen { number: 127 },
        Event::SetHelpRefused,
    ];
    for event in all {
        assert_eq!(Event::unpack(event.pack()), Some(event));
    }
    assert_eq!(Event::unpack(0), None);
}

#[test]
fn a_full_ring_drops_the_newest_and_counts_it() {
    let ring = Ring::new();
    for i in 0..RING + 3 {
        ring.push(Event::Foreign { menu: (i % 2) as u8 });
    }
    assert_eq!(ring.take_dropped(), 3);
    assert_eq!(ring.take_dropped(), 0);
    let mut n = 0;
    while let Some(event) = ring.pop() {
        assert_eq!(event, Event::Foreign { menu: (n % 2) as u8 });
        n += 1;
    }
    assert_eq!(n, RING);
    ring.push(Event::HelpOpen { number: 1 });
    assert_eq!(ring.pop(), Some(Event::HelpOpen { number: 1 }));
}

#[test]
fn the_whitelist_refuses_writes_to_pc_and_pc_relative_loads() {
    assert!(relocatable(0xe3a00000), "mov r0, #0");
    assert!(!relocatable(0xe3a0f000), "mov pc, #0");
    assert!(!relocatable(0xe59f0034), "ldr r0, [pc, #0x34]");
    assert!(!relocatable(0x03a00000), "conditional");
}

#[test]
fn the_trampoline_must_hold_the_displaced_words_and_jump_to_target_plus_8() {
    let original = [0xe92d48f0, 0xe1a04001];
    assert!(trampoline_ok(&[original[0], original[1], LDR_PC, 0x1008], &original, 0x1000));
    assert!(!trampoline_ok(&[original[0], original[1], LDR_PC, 0x1004], &original, 0x1000));
    assert!(!trampoline_ok(&[original[1], original[0], LDR_PC, 0x1008], &original, 0x1000));
}

#[test]
fn only_our_branch_or_the_original_may_be_restored() {
    let original = [0xe92d48f0, 0xe1a04001];
    assert!(may_restore(&original, &original, 0x3000));
    assert!(may_restore(&[LDR_PC, 0x3000], &original, 0x3000));
    assert!(!may_restore(&[LDR_PC, 0x4000], &original, 0x3000));
    assert!(!may_restore(&[0xe3a00000, original[1]], &original, 0x3000));
}

// ---- install ----
const RECIPES: [HookSpec; 3] = [
    HookSpec { target: 0x1000, detour: 0x3000, expected: [0xe92d48f0, 0xe1a04001], chains: false },
    HookSpec { target: 0x1100, detour: 0x3100, expected: [0xe1a02000, 0xe3a00000], chains: false },
    HookSpec { target: 0x1200, detour: 0x3200, expected: [0xe92d4010, 0xe1a04000], chains: false },
];
#[derive(Default)]
struct Fake {
    memory: BTreeMap<u32, u32>,
    plants: u32,
    fail_plant: Option<usize>,
    restore_failure: bool,
    order: Vec<usize>,
}
impl Fake {
    fn new() -> Self {
        let mut f = Self::default();
        for h in RECIPES {
            f.memory.insert(h.target, h.expected[0]);
            f.memory.insert(h.target + 4, h.expected[1]);
        }
        f
    }
    fn baseline(&self) -> bool {
        RECIPES.iter().all(|h| self.memory[&h.target] == h.expected[0] && self.memory[&(h.target + 4)] == h.expected[1])
    }
}
impl Platform for Fake {
    fn read(&self, a: u32) -> u32 {
        self.memory[&a]
    }
    fn plant(&mut self, i: usize, h: &HookSpec) -> bool {
        self.plants += 1;
        self.memory.insert(h.target + 4, h.detour); // A failure can follow a partial write.
        if self.fail_plant == Some(i) {
            return false;
        }
        self.memory.insert(h.target, LDR_PC);
        true
    }
    fn restore(&mut self, i: usize, h: &HookSpec) -> bool {
        self.order.push(i);
        if self.restore_failure {
            return false;
        }
        self.memory.insert(h.target, h.expected[0]);
        self.memory.insert(h.target + 4, h.expected[1]);
        true
    }
}

#[test]
fn every_publication_failure_restores_the_baseline_in_reverse() {
    let mut f = Fake::new();
    assert_eq!(install(&mut f, &RECIPES), Ok(()));
    assert_eq!(f.plants, 3);
    for fail in 0..3 {
        let mut x = Fake::new();
        x.fail_plant = Some(fail);
        assert_eq!(install(&mut x, &RECIPES), Err(InstallError::PublicationFailure));
        assert!(x.baseline());
        assert_eq!(x.order, (0..=fail).rev().collect::<Vec<_>>());
    }
}

#[test]
fn rejection_happens_before_any_write() {
    for scenario in 0..5 {
        let mut x = Fake::new();
        let mut hs = RECIPES;
        match scenario {
            0 => hs[0].target |= 1,
            1 => hs[1].target = hs[0].target + 4,
            2 => hs[0].detour |= 1,
            3 => hs[0].expected[0] ^= 1,
            4 => {
                hs[0].expected[1] = 0xe59f0034;
                x.memory.insert(0x1004, hs[0].expected[1]);
            }
            _ => {}
        }
        assert!(install(&mut x, &hs).is_err(), "scenario {scenario}");
        assert_eq!(x.plants, 0);
    }
}

#[test]
fn a_failed_rollback_is_never_reported_as_vanilla() {
    let mut x = Fake::new();
    x.fail_plant = Some(2);
    x.restore_failure = true;
    assert_eq!(install(&mut x, &RECIPES), Err(InstallError::RestoreFailure));
    assert_eq!(x.order, [2, 1, 0]);
}

#[test]
fn a_chaining_hook_accepts_only_a_foreign_forge_entry_hook() {
    let mut expected = [0u8; 64];
    expected.iter_mut().enumerate().for_each(|(i, b)| *b = i as u8);
    let mut hooked = expected;
    hooked[..4].copy_from_slice(&LDR_PC.to_le_bytes());
    hooked[4..8].copy_from_slice(&0x0320_1000u32.to_le_bytes());
    let check = |w: [u8; 64], chains| window_matches(|i| w[i as usize], &expected, chains);
    assert!(check(expected, true) && check(expected, false));
    assert!(check(hooked, true));
    assert!(!check(hooked, false), "a hook that replaces behaviour stays exact");
    let mut stray = expected;
    stray[0] ^= 1;
    assert!(!check(stray, true));
    let mut later = hooked;
    later[8] ^= 1;
    assert!(!check(later, true), "past the entry hook the bytes stay exact");
}

#[test]
fn a_foreign_entry_hook_passes_the_relocation_check_only_when_chaining() {
    let mut x = Fake::new();
    let mut hs = RECIPES;
    hs[0].expected = [LDR_PC, 0x0320_1000];
    x.memory.insert(hs[0].target, LDR_PC);
    x.memory.insert(hs[0].target + 4, 0x0320_1000);
    assert_eq!(install(&mut x, &hs), Err(InstallError::UnsafeInstruction));
    assert_eq!(x.plants, 0);
    hs[0].chains = true;
    assert_eq!(install(&mut x, &hs), Ok(()));
}

#[test]
fn an_added_topic_names_message_zero_of_the_body_table_and_its_page_count() {
    let record = help_topics::topic_record(4, 3);
    assert_eq!(u16::from_le_bytes([record[0], record[1]]), 4, "title table");
    assert_eq!(u16::from_le_bytes([record[2], record[3]]), 0, "title id");
    assert_eq!(u16::from_le_bytes([record[4], record[5]]), 4, "head table");
    assert_eq!(u16::from_le_bytes([record[8], record[9]]), 0, "first page id");
    assert_eq!(record[10], 3, "page count");
    assert_eq!(u32::from_le_bytes(record[12..16].try_into().unwrap()), 0, "no lock");
}

#[test]
fn the_grid_index_matches_the_games_arithmetic() {
    // Village/Hub: 2 columns x 4 rows, so topic 10 (the first added) is page 1, row 1, column 0.
    assert_eq!(help_topics::grid_topic(0, 0, 0, 2, 4), 0);
    assert_eq!(help_topics::grid_topic(0, 1, 3, 2, 4), 7);
    assert_eq!(help_topics::grid_topic(1, 0, 1, 2, 4), 10);
    assert_eq!(help_topics::panel_topic(1, 2, 2, 4), 10);
    assert_eq!(help_topics::panel_topic(1, 3, 2, 4), 11);
}

#[test]
fn the_help_layout_constants_match_the_research() {
    assert_eq!(HELP_TABLE, 0x176fd0c);
    assert_eq!((HELP_GRID_COLUMNS, HELP_GRID_ROWS, HELP_GRID_PAGE), (0x92, 0x93, 0x94));
    assert_eq!((HELP_TITLE_INSTANCE, HELP_BODY_INSTANCE), (0x11, 0x14));
}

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
    }
}
fn help(category: u32, pages: u32) -> Help {
    Help { size: std::mem::size_of::<Help>() as u32, context: std::ptr::null_mut(), category, page_count: pages, title: Some(title), page: Some(page), open: None }
}

#[test]
fn a_record_must_carry_its_size_callbacks_and_limits() {
    assert!(api::options_acceptable(&options(1)) && api::options_acceptable(&options(22)));
    assert!(api::options_acceptable(&options(255)), "255 rows");
    assert!(!api::options_acceptable(&options(0)) && !api::options_acceptable(&options(256)), "1..=255 rows");
    let mut v1 = options(2);
    v1.size = 32;
    assert!(!api::options_acceptable(&v1), "a version 1 record");
    let mut bad = options(2);
    bad.size += 4;
    assert!(api::options_acceptable(&bad), "a longer record, from a later header");
    let mut short = help(5, 1);
    short.size -= 4;
    assert!(!api::help_acceptable(&short) && !api::set_help_acceptable(&short), "a help record below version 2's size");
    let mut bad = options(2);
    bad.set = None;
    assert!(!api::options_acceptable(&bad));
    assert!(api::help_acceptable(&help(18, 1)) && api::help_acceptable(&help(1, 16)));
    assert!(!api::help_acceptable(&help(0, 1)), "category 0, the touch panels, is refused");
    assert!(!api::help_acceptable(&help(19, 1)) && !api::help_acceptable(&help(5, 0)) && !api::help_acceptable(&help(5, 17)));
}

#[test]
fn a_labels_row_needs_a_name_and_2_to_65535_non_null_labels() {
    let mut out = OptionRow::EMPTY;
    row(std::ptr::null_mut(), 0, 0, &mut out);
    assert!(api::row_acceptable(&out, false, false));
    row(std::ptr::null_mut(), 0, 9, &mut out);
    assert!(!api::row_acceptable(&out, false, false), "one label");
    let nulls = [std::ptr::null::<c_char>(); 2];
    let with_null = OptionRow { name: c"Row".as_ptr(), labels: nulls.as_ptr(), label_count: 2, ..OptionRow::EMPTY };
    assert!(!api::row_acceptable(&with_null, false, false), "a null label");
    // Past 16 labels only the first 16 are checked on every call; the first update checks all.
    let mut many = vec![c"L".as_ptr(); 30];
    let long = OptionRow { name: c"Row".as_ptr(), labels: many.as_ptr(), label_count: 30, ..OptionRow::EMPTY };
    assert!(api::row_acceptable(&long, false, false) && api::labels_present(&long));
    assert!(purple_lib_core::values::Shape::of(&long).long(), "more than 16 labels use the three-label window");
    many[29] = std::ptr::null();
    let late_null = OptionRow { labels: many.as_ptr(), ..long };
    assert!(api::row_acceptable(&late_null, false, false) && !api::labels_present(&late_null));
    assert!(!api::row_acceptable(&OptionRow { label_count: 65536, ..long }, false, false), "past the window's 16-bit max");
    let sixteen = OptionRow { label_count: 16, ..long };
    assert!(!purple_lib_core::values::Shape::of(&sixteen).long(), "16 labels stay in the window's own record");
}

#[test]
fn long_rows_need_a_value_count_and_their_kind_s_fields() {
    let numbers = OptionRow { name: c"Volume".as_ptr(), kind: api::ROW_NUMBERS, value_count: 21, step: 5, ..OptionRow::EMPTY };
    assert!(api::row_acceptable(&numbers, false, false));
    assert_eq!((numbers.values(), numbers.wraps()), (21, true));
    assert!(!api::row_acceptable(&OptionRow { step: 0, ..numbers }, false, false), "a step of 0");
    assert!(!api::row_acceptable(&OptionRow { value_count: 1, ..numbers }, false, false), "one value");
    assert!(api::row_acceptable(&OptionRow { value_count: 65535, ..numbers }, false, false));
    assert!(!api::row_acceptable(&OptionRow { value_count: 65536, ..numbers }, false, false), "past the window's 16-bit max");
    let text = OptionRow { kind: api::ROW_TEXT, flags: api::ROW_NO_WRAP, ..numbers };
    assert!(api::row_acceptable(&text, true, false) && !text.wraps());
    assert!(!api::row_acceptable(&text, false, false), "a text row needs value_text");
    assert!(!api::row_acceptable(&OptionRow { flags: 2, ..text }, true, false), "an unknown flag");
    assert!(!api::row_acceptable(&OptionRow { kind: 3, ..text }, true, false), "an unknown kind");
}

#[test]
fn a_long_row_shows_three_labels_and_steps_through_the_real_value() {
    use purple_lib_core::values::*;
    let stops = Range { count: 21, wraps: false };
    assert_eq!(stops.window(10), Window { labels: [9, 10, 11], min: 0, max: 2 });
    // At a real end the window's min or max is the current slot, so it hides that arrow.
    assert_eq!(stops.window(0), Window { labels: [0, 0, 1], min: 1, max: 2 });
    assert_eq!(stops.window(20), Window { labels: [19, 20, 20], min: 0, max: 1 });
    assert_eq!((stops.step(10, 0), stops.step(10, 2)), (Step::To(9), Step::To(11)));
    assert_eq!((stops.step(0, 0), stops.step(20, 2)), (Step::Ignore, Step::Ignore));
    // The window's cancel passes the value from when A was pressed, always the current slot.
    assert_eq!(stops.step(13, CURRENT), Step::Cancel);
    assert_eq!(stops.step(13, 7), Step::Ignore);
    let wraps = Range { count: 24, wraps: true };
    assert_eq!(wraps.window(0), Window { labels: [23, 0, 1], min: 0, max: 2 });
    assert_eq!((wraps.step(0, 0), wraps.step(23, 2)), (Step::To(23), Step::To(0)));
    let two = Range { count: 2, wraps: true };
    assert_eq!(two.window(0).labels, [1, 0, 1]);
}

#[test]
fn a_row_s_shape_survives_packing_and_marks_long_rows() {
    use purple_lib_core::values::*;
    for shape in [
        Shape { kind: api::ROW_LABELS, count: 16, wraps: true },
        Shape { kind: api::ROW_NUMBERS, count: 65535, wraps: false },
        Shape { kind: api::ROW_TEXT, count: 2, wraps: true },
    ] {
        assert_ne!(shape.pack(), 0);
        assert_eq!(Shape::unpack(shape.pack()), Some(shape));
    }
    assert_eq!(Shape::unpack(0), None, "no row");
    let numbers = OptionRow { name: c"Volume".as_ptr(), kind: api::ROW_NUMBERS, value_count: 21, step: 5, flags: api::ROW_NO_WRAP, ..OptionRow::EMPTY };
    assert_eq!(Shape::of(&numbers), Shape { kind: api::ROW_NUMBERS, count: 21, wraps: false });
    assert!(Shape::of(&numbers).long());
    let mut labels = OptionRow::EMPTY;
    row(std::ptr::null_mut(), 0, 0, &mut labels);
    assert!(!Shape::of(&labels).long());
}

#[test]
fn an_action_row_has_one_value_an_optional_text_and_needs_action() {
    use purple_lib_core::values::*;
    let open = [c"Open".as_ptr()];
    let action = OptionRow { name: c"Window".as_ptr(), kind: api::ROW_ACTION, labels: open.as_ptr(), label_count: 1, ..OptionRow::EMPTY };
    assert!(api::row_acceptable(&action, false, true));
    assert!(!api::row_acceptable(&action, false, false), "the set needs action");
    assert!(api::row_acceptable(&OptionRow { labels: std::ptr::null(), label_count: 0, ..action }, false, true), "no text");
    assert!(!api::row_acceptable(&OptionRow { label_count: 2, ..action }, false, true), "one text at most");
    assert!(!api::row_acceptable(&OptionRow { flags: api::ROW_NO_WRAP, ..action }, false, true), "no flags");
    let shape = Shape::of(&action);
    assert_eq!(shape, Shape { kind: api::ROW_ACTION, count: 1, wraps: false });
    assert!(shape.action() && !shape.long());
    assert_eq!(Shape::unpack(shape.pack()), Some(shape));
    assert_eq!(shape.range().repeat(0, 0, PAD_RIGHT), Step::Ignore, "holding never steps it");
}

#[test]
fn the_input_hold_lasts_while_called_then_until_every_button_is_up() {
    use purple_lib_core::hold::*;
    let hold = Hold::new();
    assert!(!hold.update(true), "no hold until a mod asks");
    hold.hold();
    for _ in 0..HOLD_UPDATES {
        assert!(hold.update(false));
    }
    // The calls stopped: a held button keeps the block, letting go ends it.
    assert!(hold.update(true) && hold.update(true));
    assert!(!hold.update(false) && !hold.blocking());
    hold.hold();
    for _ in 0..HOLD_UPDATES {
        hold.update(true);
    }
    for _ in 0..RELEASE_LIMIT - 1 {
        assert!(hold.update(true));
    }
    assert!(!hold.update(true), "a button held this long ends the block anyway");
    hold.hold();
    assert!(hold.update(true), "a new call holds again");
}

#[test]
fn labels_rows_on_the_popup_rows_use_the_three_label_window() {
    use purple_lib_core::values::*;
    let labels = Shape { kind: api::ROW_LABELS, count: 2, wraps: true };
    for index in [21, 25, 200] {
        assert!(!labels.long_at(index), "row {index} keeps the window's own value");
    }
    for index in purple_lib_core::pages::POPUP_ROWS {
        assert!(labels.long_at(index), "row {index}: its value stays 1, so no confirm popup opens");
    }
    let action = Shape { kind: api::ROW_ACTION, count: 1, wraps: false };
    assert!(!action.long_at(22), "an action row never confirms an edit");
    assert!(Shape { kind: api::ROW_NUMBERS, count: 5, wraps: true }.long_at(0));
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
    assert!(api::MAX_TOPICS_A_SET <= api::MAX_SET_TOPICS && api::MAX_SET_TOPICS <= 255 && api::MAX_TOPICS <= 255, "indices are bytes with 0xff for none");
    assert!(purple_lib_core::help::MAX_TOPICS <= 255, "the game's count is a byte");
}

#[test]
fn holding_left_or_right_steps_on_the_game_s_repeat_bits_but_not_on_the_press() {
    use purple_lib_core::values::*;
    let range = Range { count: 100, wraps: false };
    assert_eq!(range.repeat(50, 0, PAD_LEFT), Step::To(49));
    assert_eq!(range.repeat(50, 0, PAD_RIGHT), Step::To(51));
    assert_eq!(range.repeat(50, PAD_RIGHT, PAD_RIGHT), Step::Ignore, "the window steps on the press");
    assert_eq!(range.repeat(0, 0, PAD_LEFT), Step::Ignore, "a real end");
    assert_eq!(range.repeat(50, 0, 0x10 | 0x40), Step::Ignore, "Up and Down");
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
    assert_eq!(std::str::from_utf8(&out[..n]).unwrap(), (i32::MAX as i64 + 65534 * i32::MAX as i64).to_string());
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
    assert_eq!((api::MAX_SETS, api::MAX_TOPICS, api::MAX_SET_TOPICS, api::MAX_TOPICS_A_SET), (128, 255, 255, 255));
    assert_eq!(registry.get(0).map(|o| o.row_count), None, "nothing is read before the freeze");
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
    assert_eq!(registry.add(options(3), 0x1000, true), Err(Refusal::Duplicate), "one record address, one set");
    assert_eq!(registry.add(options(3), 0x2000, true), Ok(1));
    assert_eq!(registry.add(options(4), 0, true), Ok(2), "key 0 is no key");
    assert_eq!(registry.add(options(4), 0, true), Ok(3));
    assert_eq!((registry.find(0x1000), registry.find(0x2000), registry.find(0x3000), registry.find(0)), (Some(0), Some(1), None, None));
    assert_eq!((registry.key(1), registry.key(2), registry.key(9)), (0x2000, 0, 0));
    registry.freeze();
    assert!(!registry.passed(1));
    registry.pass(1);
    registry.pass(9);
    assert_eq!((registry.passed(0), registry.passed(1), registry.passed(9)), (false, true, false));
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
    let size = core::mem::size_of::<Options>();
    assert_eq!((api::OPTIONS_MIN_SIZE, api::HELP_MIN_SIZE), (size, core::mem::size_of::<Help>()));
    let mut later = Later { record: options(5), added: [usize::MAX; 2] };
    later.record.size = core::mem::size_of::<Later>() as u32;
    let read = unsafe { api::read_record(&later.record, api::OPTIONS_MIN_SIZE) }.unwrap();
    assert_eq!((read.row_count, read.size as usize), (5, core::mem::size_of::<Later>()));
    assert!(api::options_acceptable(&read), "a later, longer record registers");
    let mut short = options(5);
    short.size = size as u32 - 4;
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

/// One list of names in every copy: `api::EXPORTS` is the linker's list; `API.md` names those and
/// `purplelib_on_register`; the C++ header and both examples define `purplelib_on_register` and
/// name nothing else.
#[test]
fn every_copy_of_the_export_list_names_the_same_functions() {
    let file = |path: &str| std::fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let names = |text: &str| {
        let mut found = std::collections::BTreeSet::new();
        for (at, _) in text.match_indices("purplelib_") {
            let name: String = text[at..].chars().take_while(|c| c.is_ascii_lowercase() || *c == '_').collect();
            // The prefix alone, as the rule about the table's entry names writes it.
            if name != "purplelib_" {
                found.insert(name);
            }
        }
        found
    };
    let exports: std::collections::BTreeSet<String> =
        api::EXPORTS.iter().map(|name| String::from_utf8(name.to_vec()).unwrap()).collect();
    assert_eq!(exports.len(), api::EXPORTS.len(), "no name twice");
    assert_eq!(names(&file("link/exported.txt")), exports, "link/exported.txt");
    let client = String::from_utf8(api::CLIENT_EXPORT.to_vec()).unwrap();
    let mut all = exports.clone();
    all.insert(client.clone());
    let doc = file("API.md");
    assert_eq!(names(&doc), all, "API.md");
    let header = &doc[doc.find("```c").unwrap()..];
    let header = &header[..header.find("```\n").unwrap()];
    assert!(header.contains(&format!("void {client}(const PurpleLibApi *api);")), "API.md header");
    assert!(doc.contains(&format!("API version {}", api::API_VERSION)));
    for path in ["examples/cpp/purplelib.h", "examples/cpp/example.cpp", "examples/rust/purple_lib_client.rs"] {
        let found = names(&file(path));
        assert!(found.contains(&client) && found.is_subset(&all), "{path}: {found:?}");
    }
    // The table's entries, in `api::Api`'s order, in the header and in `API.md`'s copy of it.
    let entries = ["version;", "(*add_options)(", "(*add_help)(", "(*hold_input)(", "(*options_shown)(", "(*options_row)(", "(*add_set_help)(", "(*help_shown)("];
    for (path, text) in [("examples/cpp/purplelib.h", file("examples/cpp/purplelib.h")), ("API.md", header.to_string())] {
        let table = &text[..text.find("} PurpleLibApi;").unwrap()];
        let table = &table[table.rfind("typedef struct {").unwrap()..];
        let places: Vec<usize> = entries.iter().map(|e| table.find(e).unwrap_or_else(|| panic!("{path}: {e}"))).collect();
        assert!(places.is_sorted(), "{path}: table order");
        assert_eq!(table.matches("(*").count(), entries.len() - 1, "{path}: table entries");
    }
    let header = file("examples/cpp/purplelib.h");
    assert!(header.contains(&format!("#define PURPLELIB_API_VERSION {}u", api::API_VERSION)));
}

// ---- Text ----
use purple_lib_core::text;

#[test]
fn every_language_maps_from_the_game_byte_and_unknown_is_english() {
    let expected = [(2, 1), (3, 2), (4, 3), (5, 4), (7, 5), (8, 6), (text::KOREAN, 7), (0, 0), (1, 0), (99, 0)];
    for (byte, index) in expected {
        assert_eq!(text::language_index(byte), index, "{byte}");
    }
}

#[test]
fn mod_stays_mod_in_every_language_and_every_string_fits() {
    for language in 0..text::LANGUAGES {
        for word in [text::MOD_OPTIONS[language], text::MOD_OPTIONS_HELP[language], text::GUIDE_HELP[language]] {
            let word = word.to_str().unwrap();
            assert!(word.contains("Mod"), "{word}");
        }
        assert!(text::columns(text::MOD_OPTIONS[language].to_str().unwrap()) <= 16, "submenu row width");
        assert!(text::columns(text::GUIDE_HELP[language].to_str().unwrap()) <= 12, "guide label width");
        assert!(text::columns(text::MOD_OPTIONS_HELP[language].to_str().unwrap()) <= 48, "help bar line");
    }
}

/// An item text table at 0x100 whose string 2 is `probe` (no NUL when `cut`: the mapping ends there).
fn item_text(count: u32, probe: &[u8], cut: bool) -> Bytes {
    let mut image = vec![0u8; 0x300];
    image[0x100 + text::MESSAGE_COUNT as usize..][..4].copy_from_slice(&count.to_le_bytes());
    image[0x100 + text::MESSAGE_STRINGS as usize..][..4].copy_from_slice(&0x200u32.to_le_bytes());
    image[0x200 + 4 * text::KOREAN_PROBE as usize..][..4].copy_from_slice(&0x300u32.to_le_bytes());
    image.extend_from_slice(probe);
    if !cut {
        image.push(0);
    }
    Bytes(image)
}

#[test]
fn a_korean_patch_shows_in_item_text_string_2() {
    // String 2 of itemData_eng in 1.4.0 and in MHGU-Korean 1.0.5.
    assert_eq!(text::korean_patch(&mut item_text(5982, "조합서① 입문편".as_bytes(), false), 0x100), text::Patch::Korean);
    assert_eq!(text::korean_patch(&mut item_text(5982, b"Book of Combos 1", false), 0x100), text::Patch::NotKorean);
    // Other CJK is not Korean.
    assert_eq!(text::korean_patch(&mut item_text(5982, "調合書①入門編".as_bytes(), false), 0x100), text::Patch::NotKorean);
    assert_eq!(text::korean_patch(&mut item_text(5982, b"", false), 0), text::Patch::NotLoaded);
    assert_eq!(text::korean_patch(&mut item_text(2, "조합서".as_bytes(), false), 0x100), text::Patch::Unreadable);
    assert_eq!(text::korean_patch(&mut item_text(5982, b"", false), 0x100), text::Patch::Unreadable);
    assert_eq!(text::korean_patch(&mut item_text(5982, b"", false), 0x10000), text::Patch::Unreadable);
    // Ends at the mapping's end; and a long string cut inside a character keeps the whole ones.
    assert_eq!(text::korean_patch(&mut item_text(5982, "조합서".as_bytes(), true), 0x100), text::Patch::Korean);
    let long = format!("{}조합서", "a".repeat(62));
    assert_eq!(text::korean_patch(&mut item_text(5982, long.as_bytes(), false), 0x100), text::Patch::NotKorean);
    let long = format!("{}조합서", "a".repeat(61));
    assert_eq!(text::korean_patch(&mut item_text(5982, long.as_bytes(), false), 0x100), text::Patch::Korean);
}

// ---- The Rust client example (examples/rust), against the real registry and the real NRO ----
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

struct Bytes(Vec<u8>);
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

/// The symbol reader on this build's own NRO, loaded at base 0 (Forge maps segments at their file
/// offsets): it must find each export where nm puts it, as it must find a mod's
/// `purplelib_on_register`.
#[test]
fn the_symbol_reader_finds_exports_in_the_real_nro() {
    use purple_lib_core::nro::nro_symbol;
    let (Ok(nro), Ok(symbols)) = (std::env::var("PURPLE_NRO"), std::env::var("PURPLE_SYMBOLS")) else {
        panic!("PURPLE_NRO not set: run ./build.sh test after a build");
    };
    let mut memory = Bytes(std::fs::read(nro).unwrap());
    let listing = std::fs::read_to_string(symbols).unwrap();
    for name in api::EXPORTS.iter().map(|name| std::str::from_utf8(name).unwrap()).chain(["forge_onInit"]) {
        let nm = listing
            .lines()
            .find_map(|l| l.strip_suffix(&format!(" T {name}")).map(|a| u32::from_str_radix(a, 16).unwrap()))
            .unwrap_or_else(|| panic!("{name} not in nm"));
        assert_eq!(nro_symbol(&mut memory, 0, name.as_bytes()), Some(nm), "{name}");
    }
    // Purple-lib does not export the mods' function, so it never calls itself.
    assert_eq!(nro_symbol(&mut memory, 0, api::CLIENT_EXPORT), None);
    // Memory that is no NRO: a wrong base, a short image, wild offsets.
    assert_eq!(nro_symbol(&mut memory, 0x1000, b"forge_onInit"), None);
    assert_eq!(nro_symbol(&mut Bytes(vec![0xff; 0x40]), 0, b"forge_onInit"), None);
    let mut wild = Bytes(vec![0; 0x100]);
    wild.0[0x10..0x14].copy_from_slice(b"NRO0");
    wild.0[4..8].copy_from_slice(&0xffff_fff0u32.to_le_bytes());
    assert_eq!(nro_symbol(&mut wild, 0x80, b"forge_onInit"), None);
}
