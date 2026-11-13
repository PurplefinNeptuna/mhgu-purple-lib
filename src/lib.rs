//! Purple-lib: a Mod Options entry in the game's Options and mod topics in the game's help, for
//! other plugins to attach their settings and help to. This build shows two built-in test sets in
//! the game's own Options window and three built-in test topics in the help (one opens an ImGui
//! window), and logs what it does. No settings, so no Plugin UI panel.
#![no_std]
mod help;
mod hooks;
mod menu;
mod native;
mod platform;
mod window;

use core::ffi::{CStr, c_void};
use core::sync::atomic::{AtomicBool, Ordering};
use forge::sys::imgui::*;
use purple_lib_core::events::{Event, Ring};
use purple_lib_core::*;

/// Hooks act only once every hook is installed and the vtable copy is built.
pub(crate) static ACTIVE: AtomicBool = AtomicBool::new(false);
static STARTED: AtomicBool = AtomicBool::new(false);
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
            version: forge::ForgeVersion { major: 1, minor: 5, patch: 1 },
            name,
        });
    }
}

fn permission_text(permissions: Option<u32>) -> &'static str {
    match permissions {
        Some(1) => "R",
        Some(3) => "RW",
        Some(5) => "RX",
        Some(0) => "none",
        Some(_) => "other",
        None => "query failed",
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
    // Probe for the help phase: whether the help category table and Village/Hub's record are
    // writable after start-up. Read-only.
    let table = platform::permissions(base + HELP_TABLE);
    let record = platform::word(base + HELP_TABLE + 18 * 4);
    let record_page = if record == 0 { None } else { platform::permissions(record) };
    log::info!(
        "{TAG} help category table main+{HELP_TABLE:#x}: {} ({table:?}); Village/Hub record main+{:#x}: {} ({record_page:?})",
        permission_text(table),
        record.wrapping_sub(base),
        permission_text(record_page)
    );
    let mut detours = [0; HOOK_COUNT];
    detours[LOBBY_SIZER] = menu::lobby_sizer as *const () as u32;
    detours[QUEST_SIZER] = menu::quest_sizer as *const () as u32;
    detours[LOBBY_FILL] = menu::lobby_fill as *const () as u32;
    detours[QUEST_FILL] = menu::quest_fill as *const () as u32;
    detours[SUBMENU_HELP] = menu::submenu_help as *const () as u32;
    detours[OPTIONS_RUNNER] = menu::options_runner as *const () as u32;
    detours[OPTIONS_CLOSE] = menu::options_close as *const () as u32;
    detours[HELP_OPEN] = menu::help_open as *const () as u32;
    detours[HELP_FILL] = help::grid_fill as *const () as u32;
    detours[HELP_PAGE] = help::page_draw as *const () as u32;
    detours[HELP_MODE] = help::mode_switch as *const () as u32;
    // The window copy first: a class it does not recognise leaves the game with no hook at all.
    let result = window::build().and_then(|()| hooks::install(base, &detours));
    if let Err(error) = result {
        log::error!("{TAG} {error}");
        return;
    }
    // Hooks are in and still pass through: the help topics go in before anything acts on them.
    let mut installed = [const { None }; purple_lib_core::help::CATEGORIES];
    let help = help::install(&mut installed);
    ACTIVE.store(true, Ordering::Release);
    log::info!(
        "{TAG} {} loaded: {HOOK_COUNT} hooks, Options submenu and {} test option sets ready",
        env!("PURPLE_VERSION"),
        window::sets().len()
    );
    for done in installed.iter().flatten() {
        log::info!(
            "{TAG} help category {} \"{}\": {} game topics + {} added",
            done.category,
            HELP_NAMES[done.category as usize],
            done.native,
            done.added
        );
    }
    if let Err(error) = help {
        log::error!("{TAG} help topics not added: {error}");
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn forge_onImGuiInit(context: *mut c_void, allocate: *mut c_void, release: *mut c_void) {
    if context.is_null() || allocate.is_null() || release.is_null() {
        return;
    }
    // SAFETY: Forge supplies its live context and matching allocator callbacks with these ABI types.
    unsafe {
        igSetCurrentContext(context.cast());
        igSetAllocatorFunctions(
            core::mem::transmute::<*mut c_void, ImGuiMemAllocFunc>(allocate),
            core::mem::transmute::<*mut c_void, ImGuiMemFreeFunc>(release),
            core::ptr::null_mut(),
        );
    }
}

/// The window a help topic opens (test: the topic's own pages). Closes with its button or B.
#[unsafe(no_mangle)]
pub extern "C" fn forge_onImGuiFreeRender() {
    let open = help::WINDOW.load(Ordering::Acquire);
    if open == 0 {
        return;
    }
    let topic = &help::topics()[open as usize - 1];
    let mut keep = !forge::input::Input::is_button_pressed(forge::input::Button::B);
    // SAFETY: the context was set in forge_onImGuiInit; every string is NUL-terminated and Begin is
    // paired with End whatever it returns.
    unsafe {
        igSetNextWindowSize(ImVec2_c { x: 420.0, y: 0.0 }, ImGuiCond::FirstUseEver);
        if igBegin(c"Purple-lib test window###purple_lib_help".as_ptr(), &mut keep, ImGuiWindowFlags::AlwaysAutoResize) {
            igTextUnformatted(topic.title.as_ptr(), core::ptr::null());
            igTextUnformatted(c"A mod's own help window, opened from the game's help.".as_ptr(), core::ptr::null());
            igTextUnformatted(c"Close it with the button below or B.".as_ptr(), core::ptr::null());
            if igButton(c"Close###purple_lib_help_close".as_ptr(), ImVec2_c { x: 0.0, y: 0.0 }) {
                keep = false;
            }
        }
        igEnd();
    }
    if !keep {
        help::WINDOW.store(0, Ordering::Release);
        EVENTS.push(Event::WindowClosed);
    }
}

fn text(c: &CStr) -> &str {
    c.to_str().unwrap_or("?")
}
fn menu_name(code: u8) -> &'static str {
    match code {
        0 => Menu::Lobby.name(),
        1 => Menu::Quest.name(),
        _ => "unknown",
    }
}

/// Values of one set, as "name=label" pairs on one line.
fn log_values(set: usize) {
    let mut line = Line::new();
    for (i, row) in window::sets()[set].rows.iter().enumerate() {
        let value = purple_lib_core::pages::shown_value(window::value(set, i), row.labels.len());
        line.push(text(row.name));
        line.push("=");
        line.push(text(row.labels[value as usize]));
        line.push(if i + 1 < window::sets()[set].rows.len() { ", " } else { "" });
    }
    log::info!("{TAG} \"{}\" values: {}", text(window::title(set)), line.as_str());
}

/// A fixed buffer for one log line; text past its end is cut.
struct Line {
    bytes: [u8; 480],
    len: usize,
}
impl Line {
    fn new() -> Line {
        Line { bytes: [0; 480], len: 0 }
    }
    fn push(&mut self, s: &str) {
        for &b in s.as_bytes() {
            if self.len < self.bytes.len() {
                self.bytes[self.len] = b;
                self.len += 1;
            }
        }
    }
    fn as_str(&self) -> &str {
        // Whole &str pieces only, but a cut can split a character: keep the valid prefix.
        match core::str::from_utf8(&self.bytes[..self.len]) {
            Ok(s) => s,
            Err(e) => core::str::from_utf8(&self.bytes[..e.valid_up_to()]).unwrap_or(""),
        }
    }
}

fn topic_title(number: u8) -> &'static str {
    help::topics().get(number as usize).map_or("?", |t| text(t.title))
}
fn help_name(category: u8) -> &'static str {
    HELP_NAMES.get(category as usize).copied().unwrap_or("unknown")
}

/// Log what the hooks saw since the last update. Hooks never format text.
#[unsafe(no_mangle)]
pub extern "C" fn forge_onUpdate(_delta: f32) {
    while let Some(event) = EVENTS.pop() {
        match event {
            Event::Submenu { menu } => log::info!("{TAG} Options submenu shown ({} start menu)", menu_name(menu)),
            Event::NoRoom { menu, rows, help } => log::warn!(
                "{TAG} Options submenu not added ({} start menu): {rows} rows and {help} help entries, 2 needed",
                menu_name(menu)
            ),
            Event::Opened { menu, row: 0 } => log::info!("{TAG} game Options opened ({} start menu)", menu_name(menu)),
            Event::Opened { menu, .. } => log::info!(
                "{TAG} Mod Options opened ({} start menu): \"{}\"",
                menu_name(menu),
                text(window::title(0))
            ),
            Event::Set { set, row, value } => {
                let (set, row, value) = (set as usize, row as usize, value as usize);
                let entry = &window::sets()[set].rows[row];
                log::info!(
                    "{TAG} set \"{}\" row {} \"{}\" = \"{}\" (value {value})",
                    text(window::title(set)),
                    row + 1,
                    text(entry.name),
                    entry.labels.get(value).map_or("?", |l| text(l))
                );
            }
            Event::Switched { set, forward } => log::info!(
                "{TAG} {} pressed: now \"{}\"",
                if forward { "R" } else { "L" },
                text(window::title(set as usize))
            ),
            Event::Closed { set, forced } => {
                log::info!(
                    "{TAG} Mod Options closed ({}) on \"{}\"",
                    if forced { "forced close" } else { "B" },
                    text(window::title(set as usize))
                );
                for set in 0..window::sets().len() {
                    log_values(set);
                }
            }
            Event::Foreign { menu } => log::warn!(
                "{TAG} the Options window ({} start menu) has an unknown vtable; left as the game's",
                menu_name(menu)
            ),
            Event::HelpTopic { category, topic, number } => log::info!(
                "{TAG} help: topic {} \"{}\" of category {category} \"{}\" opened",
                topic as u32 + 1,
                topic_title(number),
                help_name(category)
            ),
            Event::HelpWindow { category, topic, number } => log::info!(
                "{TAG} help: topic {} \"{}\" of category {category} \"{}\" handed to its window; help closed",
                topic as u32 + 1,
                topic_title(number),
                help_name(category)
            ),
            Event::WindowClosed => log::info!("{TAG} help window closed"),
            Event::Help { category, topic, topics } => {
                let name = HELP_NAMES.get(category as usize).copied().unwrap_or("unknown");
                if topic == 0xffff {
                    log::info!("{TAG} help requested: category {category} \"{name}\", {topics} topics, topic list");
                } else {
                    log::info!("{TAG} help requested: category {category} \"{name}\", {topics} topics, topic {topic}");
                }
            }
        }
    }
    let dropped = EVENTS.take_dropped();
    if dropped != 0 {
        log::warn!("{TAG} {dropped} events dropped from a full log ring");
    }
}
