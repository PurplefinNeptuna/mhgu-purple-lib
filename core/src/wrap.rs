//! The help bar's text (`cUIOUnderExpWindow`, UI object 4 of the manager behind `GUIDE_CELL`) and
//! the game's own wrapping of it. Offsets are main-relative, MHGU 1.4.0.
//!
//! The help bar's set-text slot `0x642b6c` writes its line through the UI text setter as instance 1,
//! part 13 (`0x642c30`). That setter (`0x56e808`) passes the object's GUI (+0x24) to `0x547564`,
//! which takes instance 1 from the GUI's table (+0xf8, while 1 is below the count at +0x298) and,
//! for an instance that holds objects, part 13 from the instance's object table (+0xd8). The text
//! object found there is a `cGUIObjMessage` or `cGUIObjText`; a message instance holds the text
//! itself. Both have the DTI properties `AutoWrap` (a 2-bit field) and `AutoScale` (one bit, the
//! squeeze), set through the accessors below.

/// The help bar: UI object 4 of the manager, and its class's vtable.
pub const HELP_BAR_OBJECT: u32 = 4;
pub const HELP_BAR_VTABLE: u32 = 0x1777b48;
/// The help bar's own set-text slot (checked, not called) and the GUI lookup it relies on.
pub const HELP_BAR_SET_TEXT: u32 = 0x642b6c;
pub const GUI_SET_TEXT: u32 = 0x547564;
/// UI object +0x24: its GUI. GUI +0xf8: instance table, entries below the count at +0x298.
/// Instance +0xd8: its object table.
pub const UI_GUI: u32 = 0x24;
pub const GUI_INSTANCES: u32 = 0xf8;
pub const GUI_INSTANCE_COUNT: u32 = 0x298;
pub const INSTANCE_OBJECTS: u32 = 0xd8;
pub const TEXT_INSTANCE: u32 = 1;
pub const TEXT_PART: u32 = 13;

/// DTI vtables (`vft`) of the classes the text may be.
pub const OBJ_MESSAGE_VTABLE: u32 = 0x178f8c8;
pub const OBJ_TEXT_VTABLE: u32 = 0x178f958;
pub const INST_MESSAGE_VTABLE: u32 = 0x178f2ac;
pub const INST_TEXT_VTABLE: u32 = 0x178f348;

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

/// The AutoWrap value Purple-lib sets while Mod Options is open. What 1..=3 mean is not read yet.
pub const WRAP_ON: u32 = 1;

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
