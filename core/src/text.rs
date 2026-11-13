//! Purple-lib's own words in the game's seven languages, picked by the session's language byte.
//! "Mod" stays "Mod" in every language. Words the game already has (Options) follow the game's
//! own translation (StartMenuMsg 23 in each language).
use core::ffi::CStr;

pub const LANGUAGES: usize = 7;
/// Index into the tables: English, French, Spanish, German, Italian, Traditional and Simplified
/// Chinese, from the game's language byte (anything unknown is English).
pub const fn language_index(byte: u32) -> usize {
    match byte {
        2 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        7 => 5,
        8 => 6,
        _ => 0,
    }
}

/// The submenu row that opens Mod Options.
pub static MOD_OPTIONS: [&CStr; LANGUAGES] =
    [c"Mod Options", c"Options de Mod", c"Opciones de Mod", c"Mod-Optionen", c"Opzioni Mod", c"Mod選項", c"Mod选项"];

/// Its help-bar line.
pub static MOD_OPTIONS_HELP: [&CStr; LANGUAGES] = [
    c"Change the settings of your installed Mods.",
    c"Modifier les réglages des Mod installés.",
    c"Cambia los ajustes de los Mod instalados.",
    c"Einstellungen installierter Mods ändern.",
    c"Modifica le impostazioni delle Mod installate.",
    c"變更已安裝Mod的設定。",
    c"更改已安装Mod的设置。",
];

/// Button guide labels while Mod Options shows two or more mods: L and R switch between them.
pub static GUIDE_PREVIOUS: [&CStr; LANGUAGES] =
    [c"Prev. Mod", c"Mod préc.", c"Mod ant.", c"Vorh. Mod", c"Mod prec.", c"上一個Mod", c"上一个Mod"];
pub static GUIDE_NEXT: [&CStr; LANGUAGES] =
    [c"Next Mod", c"Mod suiv.", c"Mod sig.", c"Nächst. Mod", c"Mod succ.", c"下一個Mod", c"下一个Mod"];

/// Button guide label while the set on screen has its own help: the help button opens it.
pub static GUIDE_HELP: [&CStr; LANGUAGES] =
    [c"Mod Help", c"Aide Mod", c"Ayuda Mod", c"Mod-Hilfe", c"Guida Mod", c"Mod說明", c"Mod说明"];

/// Display width as the help bar counts it, roughly: a CJK character is two columns.
pub fn columns(text: &str) -> usize {
    text.chars().map(|c| if (c as u32) >= 0x2e80 { 2 } else { 1 }).sum()
}
