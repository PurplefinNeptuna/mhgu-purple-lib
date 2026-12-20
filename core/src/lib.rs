//! Native layout and portable decisions for Purple-lib. Native calls and memory access stay in the
//! plugin. Offsets are main-relative, MHGU 1.4.0 (build FB08F1D20FD1204F); field offsets are from
//! the object named beside them. One module per native object: `menu`, `window`, `guide`, `pad`
//! and `help`.
#![no_std]
extern crate alloc;

pub mod api;
pub mod disabled;
pub mod events;
pub mod guide;
pub mod help;
pub mod hold;
pub mod install;
pub mod menu;
pub mod nesting;
pub mod nro;
pub mod pad;
pub mod pages;
pub mod registry;
pub mod signatures;
pub mod stack;
pub mod text;
pub mod values;
pub mod window;
pub mod wrap;

/// Every hook runs the original once with its own arguments and only reads or writes around it,
/// so each may stack on another plugin's Forge hook (WishFinder hooks the sizers, fills and help
/// line too).
pub const CHAINS: [bool; signatures::HOOK_COUNT] = [true; signatures::HOOK_COUNT];
