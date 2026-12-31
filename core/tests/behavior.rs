use purple_lib_core::events::*;
use purple_lib_core::help as help_topics;
use purple_lib_core::install::*;
use purple_lib_core::pages::*;
use purple_lib_core::signatures::SIGNATURES;
use purple_lib_core::{help::*, menu::*, pad::*, signatures::*, window::*};

fn word(window: &[u8; 64], index: usize) -> u32 {
    u32::from_le_bytes(window[index * 4..index * 4 + 4].try_into().unwrap())
}

#[test]
fn the_signature_table_starts_with_the_hook_targets_in_index_order() {
    let targets = [
        0x792490, 0x6786d0, 0x7918d8, 0x6793d0, 0x66fd7c, 0x674da0, 0x674e7c, 0x5ab7c0, 0x5ababc, 0x5aa968, 0xbaade4,
        0x3ddf1c, 0x792728, 0x66f868, 0x66ed24, 0x66f0a8, 0x62cb68,
    ];
    assert_eq!(
        SIGNATURES[..HOOK_COUNT].iter().map(|w| w.0).collect::<Vec<_>>(),
        targets
    );
    for called in [
        BASE_REDRAW,
        BASE_UPDATE,
        CURSOR_LENGTH,
        CURSOR_MODE,
        HELP_OPEN,
        HELP_BUTTON,
        CAPTION,
        NO_HELP_SET,
        NO_HELP_CLEAR,
        SUBMENU_ROWS,
        MENU_SOUND,
        HELP_BAR,
        TEXT_SET,
        BODY_SET,
        HELP_CLOSE,
    ] {
        assert!(SIGNATURES.iter().any(|w| w.0 == called), "{called:#x} unchecked");
    }
    // The help bar wrap's accessors and the two functions its lookup copies.
    use purple_lib_core::wrap::*;
    let wrap = [OBJECT_ACCESSORS, INSTANCE_ACCESSORS].map(|a| [a.get_wrap, a.set_wrap, a.get_scale]);
    for called in wrap
        .into_iter()
        .flatten()
        .chain(HELP_BARS.map(|b| b.set_text))
        .chain([GUI_SET_TEXT])
    {
        assert!(SIGNATURES.iter().any(|w| w.0 == called), "{called:#x} unchecked");
    }
    assert_eq!(SIGNATURES.last().unwrap().0, 0x172e52c, "build note last");
}

#[test]
fn a_submenu_sits_on_an_even_line() {
    // Options is at 317 in the village and hub; 1080p draws a line as 1.5 pixels.
    for (y, even) in [(317.0f32, 316.0f32), (316.0, 316.0), (316.5, 316.0), (0.0, 0.0), (-3.0, -4.0)] {
        assert_eq!(f32::from_bits(even_line(y.to_bits())), even, "{y}");
    }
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
    assert_eq!(
        [word(at(0x66fd7c), 0), word(at(0x66fd7c), 1)],
        [0xe3a0_1f43, 0xe5d0_2109]
    );
    // Options runner: push {r4, r5, r6, lr}; mov r4, r0; ldr r0, [r4, #0x58] (the page step).
    assert_eq!(
        [word(at(0x674da0), 0), word(at(0x674da0), 1), word(at(0x674da0), 2)],
        [0xe92d_4070, 0xe1a0_4000, 0xe594_0058]
    );
    // Close helper: push {r4, lr}; mov r1, #31 (object 31, the Options window).
    assert_eq!(
        [word(at(0x674e7c), 0), word(at(0x674e7c), 1)],
        [0xe92d_4010, 0xe3a0_101f]
    );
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
    assert_eq!(
        Menu::from_vtable(0x177adac),
        None,
        "the base start menu class has no Options row of its own"
    );
    assert!(is_options(Some(Menu::Lobby), 14) && is_options(Some(Menu::Quest), 10));
    assert!(!is_options(Some(Menu::Lobby), 10) && !is_options(Some(Menu::Quest), 14));
    assert!(!is_options(Some(Menu::Lobby), 5), "Hunter's Notes stays WishFinder's");
    assert!(!is_options(None, 14));
}

#[test]
fn the_submenu_needs_room_for_both_rows_in_both_arrays() {
    assert!(submenu_has_room(7, 7) && submenu_has_room(2, 2));
    assert!(!submenu_has_room(1, 7) && !submenu_has_room(7, 1) && !submenu_has_room(0, 0));
    assert_eq!(cursor_index(1, 7, 0), 1);
    assert_eq!(cursor_index(0, 7, 1), 7);
}

#[test]
fn a_cursor_move_inside_slot_0x64_or_a_page_turn_counts_as_outside() {
    // Lobby Options: index 14 of 16, 8 rows a page (`0x78f784`).
    let options = top_place(6, 1);
    assert_eq!(cursor_index(6, 8, 1), 14);
    // The cursor kept its place between the base update's entry and the start menu update.
    assert!(!moved_inside(options, options, 0));
    // Another plugin moved it from page 1 row 0 to Options first.
    assert!(moved_inside(top_place(0, 1), options, 0));
    // The open call runs the game's open routine first, so a change there is not counted.
    assert!(!moved_inside(top_place(0, 0), options, 1));
    // Left on page 0 wraps to page 1 and keeps the row; the next A counts as outside.
    assert!(page_turned(0, 1) && page_turned(1, 0));
    assert!(!page_turned(1, 1));
}

#[test]
fn only_an_open_update_without_the_start_menu_update_is_swallowed() {
    assert!(swallowed(MENU_OPEN, MENU_OPEN, false));
    assert!(!swallowed(MENU_OPEN, MENU_OPEN, true));
    // Closed (0, 1), closing on this update, or forced closed (3): no slot 0x64 call is owed.
    assert!(!swallowed(1, 1, false) && !swallowed(MENU_OPEN, 1, false) && !swallowed(MENU_OPEN, 3, false));
}

#[test]
fn window_positions_map_to_set_rows_in_pages_of_eight() {
    assert_eq!(row_index(0, 0), 0);
    assert_eq!(row_index(0, 7), 7);
    assert_eq!(row_index(1, 0), 8);
    assert_eq!(row_index(1, 1), 9);
    assert_eq!(
        row_index(0x1_0001, 0x102),
        10,
        "the window passes a halfword page and a byte row"
    );
}

#[test]
fn the_popup_positions_are_the_rows_purple_lib_shows_as_three_labels() {
    // The base update's confirm popups: page 2 rows 6, 7 and page 3 row 0.
    assert_eq!([row_index(2, 6), row_index(2, 7), row_index(3, 0)], POPUP_ROWS);
    assert_eq!(MAX_ROWS, 65535, "the window counts rows in a halfword");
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
        Event::NoRoom {
            menu: 0,
            rows: 1,
            help: 7,
        },
        Event::Closed { forced: true },
        Event::Closed { forced: false },
        Event::HelpOpen { number: 31 },
        Event::HelpOpen { number: 65534 },
        Event::Action { set: 300, row: 301 },
        Event::Action { set: 65534, row: 65534 },
        Event::SetHelpOpen { number: 300 },
        Event::RowsMalformed { set: 300, count: 65535 },
        Event::TooManyRows {
            set: 300,
            count: u32::MAX,
        },
        Event::RowsNoMemory { set: 300, count: 65535 },
        Event::RowBytes { bytes: 4 << 20 },
        Event::SetHelpRefused,
    ];
    for event in all {
        assert_eq!(Event::unpack(event.pack()), Some(event));
    }
    assert_eq!(Event::unpack([0, 0]), None);
}

#[test]
fn a_full_ring_drops_the_newest_and_counts_it() {
    let ring = Ring::new();
    for i in 0..RING + 3 {
        ring.push(Event::HelpOpen { number: i as u16 });
    }
    assert_eq!(ring.take_dropped(), 3);
    assert_eq!(ring.take_dropped(), 0);
    let mut n = 0;
    while let Some(event) = ring.pop() {
        assert_eq!(event, Event::HelpOpen { number: n as u16 });
        n += 1;
    }
    assert_eq!(n, RING);
    ring.push(Event::HelpOpen { number: 1 });
    assert_eq!(ring.pop(), Some(Event::HelpOpen { number: 1 }));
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
fn holding_left_or_right_steps_on_the_game_s_repeat_bits_but_not_on_the_press() {
    use purple_lib_core::values::*;
    let range = Range {
        count: 100,
        wraps: false,
    };
    assert_eq!(range.repeat(50, 0, PAD_LEFT), Step::To(49));
    assert_eq!(range.repeat(50, 0, PAD_RIGHT), Step::To(51));
    assert_eq!(
        range.repeat(50, PAD_RIGHT, PAD_RIGHT),
        Step::Ignore,
        "the window steps on the press"
    );
    assert_eq!(range.repeat(0, 0, PAD_LEFT), Step::Ignore, "a real end");
    assert_eq!(range.repeat(50, 0, 0x10 | 0x40), Step::Ignore, "Up and Down");
}

#[test]
fn the_window_gets_back_the_vtable_it_had() {
    let (ours, game, other) = (0x5000, 0x1000, 0x2000);
    let swap = Swap::new();
    // The copy is not on the window: nothing to put back.
    assert_eq!(swap.off(other, ours), None);
    for before in [game, other] {
        swap.on(before, ours);
        // A second open without a close in between keeps the first vtable.
        swap.on(ours, ours);
        assert_eq!(swap.off(ours, ours), Some(before));
    }
}
