//! Purple-lib: a Mod Options entry in the game's Options and mod topics in the game's help, for
//! other plugins to attach their settings and help to through a small C API (`API.md`,
//! `registry.rs`). With nothing registered the game's menus stay as they are. No settings, so no
//! Plugin UI panel.
#![no_std]
extern crate alloc;

mod disabled;
mod guide;
mod help;
mod hooks;
mod input;
mod menu;
mod native;
mod navigation;
mod picker;
mod platform;
mod registry;
mod rows;
mod window;
mod wrap;

use core::sync::atomic::{AtomicBool, Ordering};
use purple_lib_core::events::{Event, Ring};
use purple_lib_core::nesting::{Place, Refusal};
use purple_lib_core::*;
use purple_lib_core::{help::*, menu::*, signatures::*};

/// Hooks act only once every hook is installed and the vtable copy is built.
pub(crate) static ACTIVE: AtomicBool = AtomicBool::new(false);
static STARTED: AtomicBool = AtomicBool::new(false);
/// Set at the first update, when registration closes.
static FROZEN: AtomicBool = AtomicBool::new(false);
pub(crate) static EVENTS: Ring = Ring::new();

const TAG: &str = "[purple-lib]";

// forge-rs names only the six-byte version prefix of Forge's 70-byte output record.
#[repr(C)]
struct PluginMetadata {
    version: forge::ForgeVersion,
    name: [u8; 64],
}
const _: () = assert!(
    core::mem::size_of::<*const u8>() == 4
        && core::mem::size_of::<PluginMetadata>() == 70
        && core::mem::offset_of!(PluginMetadata, name) == 6
);

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onLoad(params: *mut forge::PluginInitParams) {
    if params.is_null() {
        return;
    }
    let mut name = [0; 64];
    let label = concat!("Purple-lib ", env!("PURPLE_VERSION")).as_bytes();
    name[..label.len()].copy_from_slice(label);
    // SAFETY: Forge owns the writable native metadata record for this call.
    unsafe {
        params.cast::<PluginMetadata>().write(PluginMetadata {
            version: forge::ForgeVersion {
                major: 1,
                minor: 5,
                patch: 1,
            },
            name,
        });
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onInit() {
    if STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    forge::log::init().expect("Failed to initialize the Forge logger");
    let base = forge::mem::text_addr();
    native::BASE.store(base, Ordering::Relaxed);
    let mut detours = [0; HOOK_COUNT];
    detours[LOBBY_SIZER] = menu::lobby_sizer as *const () as u32;
    detours[QUEST_SIZER] = menu::quest_sizer as *const () as u32;
    detours[LOBBY_FILL] = menu::lobby_fill as *const () as u32;
    detours[QUEST_FILL] = menu::quest_fill as *const () as u32;
    detours[SUBMENU_HELP] = menu::submenu_help as *const () as u32;
    detours[OPTIONS_RUNNER] = menu::options_runner as *const () as u32;
    detours[OPTIONS_CLOSE] = menu::options_close as *const () as u32;
    detours[HELP_FILL] = help::grid_fill as *const () as u32;
    detours[HELP_PAGE] = help::page_draw as *const () as u32;
    detours[HELP_MODE] = help::mode_switch as *const () as u32;
    detours[PAD_MOVE] = input::pad_move as *const () as u32;
    detours[FESTA_PAD_MOVE] = input::festa_pad_move as *const () as u32;
    detours[TOWN_PAD] = input::town_pad as *const () as u32;
    detours[TOP_INPUT] = menu::top_input as *const () as u32;
    detours[MENU_BASE_UPDATE] = menu::menu_base_update as *const () as u32;
    detours[MENU_UPDATE] = menu::menu_update as *const () as u32;
    // The window copy first: a class it does not recognize leaves the game with no hook at all.
    match window::build().and_then(|()| hooks::install(base, &detours)) {
        Ok(()) => {
            ACTIVE.store(true, Ordering::Release);
            log::info!(
                "{TAG} {} loaded: {HOOK_COUNT} hooks; API version {}",
                env!("PURPLE_VERSION"),
                api::API_VERSION
            );
        }
        Err(error) => log::error!("{TAG} {error}"),
    }
}

// The TooDeep text below names the limit.
const _: () = assert!(purple_lib_core::nesting::MAX_DEPTH == 16);

/// Why a set that passed its own check is not shown, for the log.
fn refusal_text(why: Refusal) -> &'static str {
    match why {
        Refusal::Own => "a callback returned null or a row was malformed",
        Refusal::NoParent => "its parent is not a registered set",
        Refusal::ParentRefused => "its parent was left out",
        Refusal::NotAPageRow => "its parent row is not a page row",
        Refusal::SecondChild => "another set already opens from that page row",
        Refusal::SecondShared => "another set is already that page's shared page",
        Refusal::TooDeep => "more than 16 pages deep",
        Refusal::Cycle => "its parents loop back to it",
    }
}

/// One line for the registration calls refused since the last one, the late ones included.
fn log_refused_calls() {
    let Some(refused) = registry::take_refused() else {
        return;
    };
    let total: u32 = refused.iter().sum();
    log::warn!("{TAG} {total} registration calls refused:");
    for (count, reason) in refused.iter().zip(registry::REASONS).filter(|(count, _)| **count != 0) {
        log::warn!("{TAG}   {count} {reason}");
    }
}

/// Hand the API to the mods that ask for it, close registration, check what was registered and
/// publish the help topics. Runs at the first update: every plugin's `forge_onInit` has run by
/// then, and no menu is open yet.
fn freeze() {
    let called = registry::call_mods();
    log::info!("{TAG} purplelib_on_register called in {called} mods");
    let summary = registry::freeze();
    log_refused_calls();
    if summary.refused_sets + summary.refused_topics + summary.refused_set_topics != 0 {
        log::warn!(
            "{TAG} refused at the check: {} Mod Options sets, {} help topics, {} set help topics (a callback returned null or a row was malformed)",
            summary.refused_sets,
            summary.refused_topics,
            summary.refused_set_topics
        );
    }
    log::info!("{TAG} {} bytes of memory for pages and help topics", summary.bytes);
    if summary.places.is_none() {
        log::error!("{TAG} no memory to place {} Mod Options sets: none are shown", registry::OPTIONS.len());
    }
    if summary.sets == 0 {
        log::info!("{TAG} no Mod Options registered; Mod Options shows grayed");
    } else {
        log::info!(
            "{TAG} Mod Options: {} sets ({} opened from page rows), {} topics in their own help",
            summary.sets,
            summary.nested,
            summary.set_topics
        );
    }
    for (set, place) in summary.places.iter().flatten().enumerate() {
        let Place::Refused(why) = *place else { continue };
        // Counted in the line above.
        if why == Refusal::Own {
            continue;
        }
        log::warn!(
            "{TAG} Mod Options set {set} (\"{}\") left out: {}",
            registry::title(set),
            refusal_text(why)
        );
    }
    if summary.topics == 0 {
        return;
    }
    let mut installed = [const { None }; purple_lib_core::help::CATEGORIES];
    match help::install(&mut installed) {
        Ok(()) => {
            for done in installed.iter().flatten() {
                log::info!(
                    "{TAG} help category {} \"{}\": {} game topics + {} added, {} bytes",
                    done.category,
                    HELP_NAMES[done.category as usize],
                    done.native,
                    done.added,
                    done.bytes
                );
                if done.dropped > 0 {
                    log::warn!(
                        "{TAG} help category {}: {} topics left out, a screen holds {} with the game's",
                        done.category,
                        done.dropped,
                        purple_lib_core::help::MAX_TOPICS
                    );
                }
            }
        }
        Err(error) => log::error!("{TAG} help topics not added: {error}"),
    }
}

/// Registration closes here; afterwards the mods' `closed` and `open` callbacks run here, outside
/// the game's hooks.
#[unsafe(no_mangle)]
pub extern "C" fn forge_onUpdate(_delta: f32) {
    if !ACTIVE.load(Ordering::Acquire) {
        return;
    }
    // Before the first freeze, so the mods' first calls already get Korean when the table is loaded.
    match registry::check_korean() {
        Some(text::Patch::Korean) => log::info!(
            "{TAG} Korean patch: the game's English item text is Korean; language {}",
            text::KOREAN
        ),
        Some(text::Patch::NotKorean) => log::info!("{TAG} no Korean patch"),
        Some(text::Patch::Unreadable) => log::warn!("{TAG} item text table unreadable; no Korean patch check"),
        _ => {}
    }
    if !FROZEN.swap(true, Ordering::AcqRel) {
        freeze();
    }
    log_refused_calls();
    help::set_help_closed();
    while let Some(event) = EVENTS.pop() {
        match event {
            Event::NoRoom { menu, rows, help } => log::warn!(
                "{TAG} Options submenu not added ({} start menu): {rows} rows and {help} help entries, 2 needed",
                menu_name(menu)
            ),
            Event::Foreign { menu } => log::warn!(
                "{TAG} the Options window ({} start menu) has an unknown vtable; left as the game's",
                menu_name(menu)
            ),
            Event::Closed { .. } => window::notify_closed(),
            Event::HelpOpen { number } => help::open(number),
            Event::Action { set, row } => window::action(set as usize, row as u32),
            Event::SetHelpOpen { number } => help::open_set(number),
            Event::RowsMalformed { set, count } => log::warn!(
                "{TAG} Mod Options set {set} (\"{}\"): {count} malformed rows left blank",
                registry::title(set as usize)
            ),
            Event::TooManyRows { set, count } => log::warn!(
                "{TAG} Mod Options set {set} (\"{}\"): {count} rows, {} at most; shown as empty",
                registry::title(set as usize),
                pages::MAX_ROWS
            ),
            Event::RowsNoMemory { set, count } => log::error!(
                "{TAG} Mod Options set {set} (\"{}\"): no memory for {count} rows; shown as empty",
                registry::title(set as usize)
            ),
            Event::RowBytes { bytes } => log::info!("{TAG} {bytes} bytes of memory for the open pages' rows"),
            Event::SetHelpRefused => log::warn!("{TAG} the game refused to open a Mod Options help screen"),
        }
    }
    let dropped = EVENTS.take_dropped();
    if dropped != 0 {
        log::warn!("{TAG} {dropped} events dropped from a full ring");
    }
    match wrap::take_report() {
        Some(wrap::Found::Text {
            bar,
            class,
            wrap,
            scale,
        }) => {
            log::info!(
            "{TAG} help bar text: {} in {}, AutoWrap {wrap}, AutoScale {scale}; AutoWrap {} while Mod Options is open",
            wrap::CLASSES.get(class as usize).copied().unwrap_or("?"),
            purple_lib_core::wrap::HELP_BARS.get(bar as usize).map_or("?", |b| b.name),
            purple_lib_core::wrap::WRAP_ON
        )
        }
        Some(wrap::Found::Missing(step)) => log::warn!(
            "{TAG} help bar text not found (step {step}, help bar vtable {:#x}); its wrapping is left as the game's",
            wrap::seen_vtable()
        ),
        None => {}
    }
}

fn menu_name(code: u8) -> &'static str {
    match code {
        0 => Menu::Lobby.name(),
        1 => Menu::Quest.name(),
        _ => "unknown",
    }
}
