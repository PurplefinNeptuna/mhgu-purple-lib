//! The help bar's text (`cUIOUnderExpWindow`, UI object 4 of the manager behind `GUIDE_CELL`) and
//! the game's own wrapping of it. Offsets are main-relative, MHGU 1.4.0.
//!
//! The help bar is a `cUIOUnderExpWindow` or its one subclass, `cUIOKaiwaExpWindow`. Each class's
//! set-text slot (0x64) writes the line through the UI text setter: the base class as instance 1,
//! part 13 (`0x642c30`), the subclass as instance 9, part 1 (`0x643280`). That setter (`0x56e808`)
//! passes the object's GUI (+0x24) to `0x547564`, which takes the instance from the GUI's table
//! (+0xf8, while its index is below the count at +0x298) and, for an instance that holds objects,
//! the part from the instance's object table (+0xd8). The text
//! object found there is a `cGUIObjMessage` or `cGUIObjText`; a message instance holds the text
//! itself. Both have the DTI properties `AutoWrap` (a 2-bit field) and `AutoScale` (one bit, the
//! squeeze), set through the accessors below.

/// The help bar: UI object 4 of the manager.
pub const HELP_BAR_OBJECT: u32 = 4;
/// One help bar class: its vtable, its set-text slot 0x64 (checked, not called), and the instance
/// and part that slot writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HelpBar {
    pub vtable: u32,
    pub set_text: u32,
    pub instance: u32,
    pub part: u32,
    pub name: &'static str,
}
pub const HELP_BARS: [HelpBar; 2] = [
    HelpBar { vtable: 0x1777b48, set_text: 0x642b6c, instance: 1, part: 13, name: "cUIOUnderExpWindow" },
    HelpBar { vtable: 0x1777bc0, set_text: 0x6431bc, instance: 9, part: 1, name: "cUIOKaiwaExpWindow" },
];
/// The help bar class with vtable `vtable` (main-relative), if it is one.
pub fn help_bar(vtable: u32) -> Option<HelpBar> {
    HELP_BARS.iter().copied().find(|bar| bar.vtable == vtable)
}
/// The GUI lookup the text setter uses (checked, not called).
pub const GUI_SET_TEXT: u32 = 0x547564;
/// UI object +0x24: its GUI. GUI +0xf8: instance table, entries below the count at +0x298.
/// Instance +0xd8: its object table.
pub const UI_GUI: u32 = 0x24;
pub const GUI_INSTANCES: u32 = 0xf8;
pub const GUI_INSTANCE_COUNT: u32 = 0x298;
pub const INSTANCE_OBJECTS: u32 = 0xd8;

/// Instance vtables of the classes the text may be (the DTI dump's `vft`, which is decimal). `0x547564`
/// accepts exactly these classes: it compares each object's DTI (slot 0x14) against theirs.
pub const OBJ_MESSAGE_VTABLE: u32 = 0x178fdc8;
pub const OBJ_TEXT_VTABLE: u32 = 0x178fe58;
pub const INST_MESSAGE_VTABLE: u32 = 0x178f7ac;
pub const INST_TEXT_VTABLE: u32 = 0x178f848;

/// The DTI accessors of `AutoWrap` and `AutoScale`, for each kind of text holder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accessors {
    pub get_wrap: u32,
    pub set_wrap: u32,
    pub get_scale: u32,
    pub set_scale: u32,
}
/// `cGUIObjMessage` (and `cGUIObjText`, its subclass): AutoWrap is bits 18 and 19 of +0xf8, AutoScale
/// bit 0 of +0xf0.
pub const OBJECT_ACCESSORS: Accessors =
    Accessors { get_wrap: 0xa53318, set_wrap: 0xa53324, get_scale: 0xa5333c, set_scale: 0xa53348 };
/// `cGUIInstMessage` (and `cGUIInstText`): AutoWrap is bits 18 and 19 of +0x118, AutoScale bit 0 of
/// +0x110.
pub const INSTANCE_ACCESSORS: Accessors =
    Accessors { get_wrap: 0xa3d434, set_wrap: 0xa3d440, get_scale: 0xa3d460, set_scale: 0xa3d46c };

/// The AutoWrap value Purple-lib sets while Mod Options is open. 1 breaks a line wherever the row fills,
/// mid-word. The layout (`0xa45914`) treats 2 apart: it looks each character up (`0xba2c28`) and keeps
/// the last one whose flags allow a break.
pub const WRAP_ON: u32 = 2;

/// Which accessors a text holder with vtable `vtable` (main-relative) takes, if it is one.
pub const fn accessors(vtable: u32) -> Option<(Accessors, &'static str)> {
    match vtable {
        OBJ_MESSAGE_VTABLE => Some((OBJECT_ACCESSORS, "cGUIObjMessage")),
        OBJ_TEXT_VTABLE => Some((OBJECT_ACCESSORS, "cGUIObjText")),
        INST_MESSAGE_VTABLE => Some((INSTANCE_ACCESSORS, "cGUIInstMessage")),
        INST_TEXT_VTABLE => Some((INSTANCE_ACCESSORS, "cGUIInstText")),
        _ => None,
    }
}
