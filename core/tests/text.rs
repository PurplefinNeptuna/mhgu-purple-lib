//! Purple-lib's own words: the language index, string widths and the Korean patch check.
mod common;
use common::Bytes;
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
        let words = [
            text::MOD_OPTIONS[language],
            text::MOD_OPTIONS_HELP[language],
            text::NO_MOD_OPTIONS_HELP[language],
            text::GUIDE_HELP[language],
        ];
        for word in words {
            let word = word.to_str().unwrap();
            assert!(word.contains("Mod"), "{word}");
        }
        assert!(text::columns(text::MOD_OPTIONS[language].to_str().unwrap()) <= 16, "submenu row width");
        assert!(text::columns(text::GUIDE_HELP[language].to_str().unwrap()) <= 12, "guide label width");
        for line in [text::MOD_OPTIONS_HELP[language], text::NO_MOD_OPTIONS_HELP[language]] {
            assert!(text::columns(line.to_str().unwrap()) <= 48, "help bar line");
        }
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
