//! Purple-lib's own words in the game's seven languages and Korean, picked by the session's
//! language byte. "Mod" stays "Mod" in every language. Words the game already has (Options, Help)
//! follow the game's own translation (StartMenuMsg 23 and CommonMsg 113 in each language; Korean's
//! from the MHGU-Korean 1.0.5 patch).
use crate::nro::Memory;
use core::ffi::CStr;

pub const LANGUAGES: usize = 8;
/// The language value Purple-lib passes for Korean. The game has no Korean of its own: a Korean
/// patch replaces the English text, so the session byte reads English, and the game sends byte 6
/// to its English case (`cQuestData::getMessage` 0x37a2e4).
pub const KOREAN: u32 = 6;
/// Index into the tables: English, French, Spanish, German, Italian, Traditional and Simplified
/// Chinese, Korean, from the language value (anything unknown is English).
pub const fn language_index(byte: u32) -> usize {
    match byte {
        2 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        7 => 5,
        8 => 6,
        KOREAN => 7,
        _ => 0,
    }
}

/// Cell holding the item text table (`rGUIMessage`) for the session language. Its one store is
/// 0x193680 in the item setup 0x19355c, which boot state 7 (0xb450, from 0xab58) runs.
pub const ITEM_TEXT_CELL: u32 = 0x18583ac;
/// `rGUIMessage` string count and `char*` array, as `rGUIMessage::getMessage` 0xb84114 reads them.
pub const MESSAGE_COUNT: u32 = 0x88;
pub const MESSAGE_STRINGS: u32 = 0x98;
/// Item text string 2: "Book of Combos 1" in 1.4.0, Hangul under MHGU-Korean 1.0.5.
pub const KOREAN_PROBE: u32 = 2;
/// Bytes of the probe string read at most.
const PROBE_BYTES: u32 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Patch {
    /// The cell is still 0: ask again later.
    NotLoaded,
    /// The probe string holds a Hangul syllable (U+AC00..U+D7A3).
    Korean,
    /// The probe string holds none.
    NotKorean,
    /// The table or its strings are unreadable or too short; treated as not Korean.
    Unreadable,
}

/// Whether the game's item text, from the table `table` (the cell's word), is a Korean patch's.
pub fn korean_patch(m: &mut impl Memory, table: u32) -> Patch {
    if table == 0 {
        return Patch::NotLoaded;
    }
    let Some(count) = m.word(table.wrapping_add(MESSAGE_COUNT)) else {
        return Patch::Unreadable;
    };
    let Some(strings) = m.word(table.wrapping_add(MESSAGE_STRINGS)) else {
        return Patch::Unreadable;
    };
    if count <= KOREAN_PROBE {
        return Patch::Unreadable;
    }
    let Some(text) = m.word(strings.wrapping_add(KOREAN_PROBE * 4)) else {
        return Patch::Unreadable;
    };
    let mut bytes = [0u8; PROBE_BYTES as usize];
    let mut len = 0;
    // A byte at a time: the string may end near the end of a mapping.
    while len < bytes.len() && m.read(text.wrapping_add(len as u32), &mut bytes[len..len + 1]) && bytes[len] != 0 {
        len += 1;
    }
    if len == 0 {
        return Patch::Unreadable;
    }
    // A string cut at PROBE_BYTES keeps its whole characters.
    let valid = core::str::from_utf8(&bytes[..len])
        .unwrap_or_else(|e| core::str::from_utf8(&bytes[..e.valid_up_to()]).unwrap_or_default());
    if valid.chars().any(|c| ('\u{ac00}'..='\u{d7a3}').contains(&c)) {
        Patch::Korean
    } else {
        Patch::NotKorean
    }
}

/// The submenu row that opens Mod Options.
pub static MOD_OPTIONS: [&CStr; LANGUAGES] = [
    c"Mod Options",
    c"Options de Mod",
    c"Opciones de Mod",
    c"Mod-Optionen",
    c"Opzioni Mod",
    c"Mod選項",
    c"Mod选项",
    c"Mod 옵션",
];

/// Its help-bar line.
pub static MOD_OPTIONS_HELP: [&CStr; LANGUAGES] = [
    c"Change the settings of your installed Mods.",
    c"Modifier les réglages des Mod installés.",
    c"Cambia los ajustes de los Mod instalados.",
    c"Einstellungen installierter Mods ändern.",
    c"Modifica le impostazioni delle Mod installate.",
    c"變更已安裝Mod的設定。",
    c"更改已安装Mod的设置。",
    c"설치된 Mod의 설정을 변경합니다.",
];

/// The help-bar line of the grayed Mod Options row when no mod added a set: Purple-lib loaded and
/// its hooks run, so a missing page is the other mod's doing.
pub static NO_MOD_OPTIONS_HELP: [&CStr; LANGUAGES] = [
    c"Purple-lib works. No Mod has added settings.",
    c"Purple-lib marche. Aucun Mod n'a de réglages.",
    c"Purple-lib funciona. Ningún Mod añadió ajustes.",
    c"Purple-lib läuft. Kein Mod hat Einstellungen.",
    c"Purple-lib attivo. Nessuna Mod ha impostazioni.",
    c"Purple-lib運作中。沒有Mod新增設定。",
    c"Purple-lib运行中。没有Mod添加设置。",
    c"Purple-lib 작동 중. 설정을 추가한 Mod 없음.",
];

/// Button guide label while the set on screen has its own help: the help button opens it.
pub static GUIDE_HELP: [&CStr; LANGUAGES] = [
    c"Mod Help",
    c"Aide Mod",
    c"Ayuda Mod",
    c"Mod-Hilfe",
    c"Guida Mod",
    c"Mod說明",
    c"Mod说明",
    c"Mod 도움말",
];

/// The one gray row of a page that has no rows now.
pub static EMPTY: [&CStr; LANGUAGES] = [
    c"Empty",
    c"Vide",
    c"Vacío",
    c"Leer",
    c"Vuoto",
    c"無",
    c"无",
    c"없음",
];

/// Display width as the help bar counts it, roughly: a CJK character is two columns.
pub fn columns(text: &str) -> usize {
    text.chars().map(|c| if (c as u32) >= 0x2e80 { 2 } else { 1 }).sum()
}
