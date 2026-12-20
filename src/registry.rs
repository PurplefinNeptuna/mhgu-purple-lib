//! What other mods registered through the C API (see `API.md`): the exports, the table of them
//! handed to each mod's `purplelib_on_register`, and the call that hands it over.
//! The exports only store a copy: they work before Purple-lib's own `forge_onInit` has run.
use crate::native::base;
use crate::platform::{byte, word};
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use purple_lib_core::api::{self, Help, OptionRow, Options, SetHelp};
use purple_lib_core::nesting::{self, Child, Link, Place, Placement};
use purple_lib_core::nro::nro_symbol;
use purple_lib_core::registry::{reserve, Once, Refusal, Registry, HELPED, PASSED};
use purple_lib_core::values::Shape;
use purple_lib_core::{menu::*, text};

/// The key of a set is the address of the record its mod passed to `purplelib_add_options`: what
/// `purplelib_options_shown`, `purplelib_options_row` and `purplelib_add_set_help` are asked about.
pub static OPTIONS: Registry<Options> = Registry::new();
pub static HELP: Registry<Help> = Registry::new();
pub static SET_HELP: Registry<SetHelp> = Registry::new();
/// Top pages that passed the check, in registration order: their registry indices. The Mod Options
/// list shows these; a child page is reached from its parent's page row instead.
static SHOWN: Once<Vec<u16>> = Once::new();
/// Every child page in place, for `nesting::child_of`.
static CHILDREN: Once<Vec<Child>> = Once::new();

/// Why a registration call was refused, for the log.
pub const REASONS: [&str; 6] = [
    "malformed",
    "full",
    "after registration closed",
    "record already used",
    "out of memory",
    "page not registered",
];
const UNKNOWN_PAGE: usize = 5;
/// Calls refused since the last `take_refused`, by reason.
static REFUSED: [AtomicU32; REASONS.len()] = [const { AtomicU32::new(0) }; REASONS.len()];

/// The table handed to each mod's `purplelib_on_register`.
static API: api::Api = api::Api {
    version: api::API_VERSION,
    add_options: purplelib_add_options,
    add_help: purplelib_add_help,
    hold_input: crate::input::purplelib_hold_input,
    options_shown: crate::window::purplelib_options_shown,
    options_row: crate::window::purplelib_options_row,
    add_set_help: purplelib_add_set_help,
    help_shown: crate::window::purplelib_help_shown,
};

/// Calls `purplelib_on_register(&API)` in every loaded NRO that exports it and returns how many
/// were called. For Purple-lib's first update, before `freeze`: every plugin is loaded and has run
/// its `forge_onInit` by then, in any load order.
pub fn call_mods() -> u32 {
    let mut called = 0;
    crate::platform::code_mappings(|base| {
        let Some(entry) = nro_symbol(&mut crate::platform::Process, base, api::CLIENT_EXPORT) else {
            return;
        };
        // An ARM function inside mapped code; anything else is not called.
        if entry & 3 != 0 || !crate::platform::executable(entry, 4) {
            return;
        }
        // SAFETY: the plugin exports this name for this call, with this C signature (`API.md`).
        let register = unsafe { core::mem::transmute::<usize, extern "C" fn(*const api::Api)>(entry as usize) };
        register(&API);
        called += 1;
    });
    called
}

fn refuse(reason: usize) -> bool {
    REFUSED[reason].fetch_add(1, Ordering::Relaxed);
    false
}
fn counted(added: Result<usize, Refusal>) -> bool {
    match added {
        Ok(_) => true,
        Err(Refusal::Invalid) => refuse(0),
        Err(Refusal::Full) => refuse(1),
        Err(Refusal::Closed) => refuse(2),
        Err(Refusal::Duplicate) => refuse(3),
        Err(Refusal::NoMemory) => refuse(4),
    }
}
/// Calls refused since the last time, by reason; None when there were none.
pub fn take_refused() -> Option<[u32; REASONS.len()]> {
    let refused = core::array::from_fn(|i| REFUSED[i].swap(0, Ordering::Relaxed));
    (refused != [0; REASONS.len()]).then_some(refused)
}

#[unsafe(no_mangle)]
pub extern "C" fn purplelib_api_version() -> u32 {
    api::API_VERSION
}

/// Copies the record. False when registration has closed (after Purple-lib's first update), the
/// registry is full (65535 pages), there is no memory, the record is malformed,
/// or a set was already registered from this record's address.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_add_options(options: *const Options) -> bool {
    // SAFETY: the caller passes a record that starts with its own size in bytes.
    let Some(record) = (unsafe { api::read_record(options, api::OPTIONS_MIN_SIZE) }) else {
        return refuse(0);
    };
    counted(OPTIONS.add(record, options as u32, api::options_acceptable(&record)))
}

/// Copies the record. False when registration has closed, the registry is full (65535 topics), there
/// is no memory or the record is malformed.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_add_help(help: *const Help) -> bool {
    // SAFETY: as in `purplelib_add_options`.
    let Some(record) = (unsafe { api::read_record(help, api::HELP_MIN_SIZE) }) else {
        return refuse(0);
    };
    counted(HELP.add(record, 0, api::help_acceptable(&record)))
}

/// Copies the record as a topic of the help screen of the set registered with `options` (the record
/// passed to `purplelib_add_options`), which the help button opens in Mod Options. False when
/// registration has closed, `options` is not a registered set, the set already has 255 topics, the
/// registry is full (65535), there is no memory or the record is malformed (`category` must be 0).
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_add_set_help(options: *const Options, help: *const Help) -> bool {
    // SAFETY: as in `purplelib_add_options`.
    let Some(help) = (unsafe { api::read_record(help, api::HELP_MIN_SIZE) }) else {
        return refuse(0);
    };
    let Some(set) = OPTIONS.find(options as u32) else {
        return refuse(UNKNOWN_PAGE);
    };
    if OPTIONS.tally(set) >= api::MAX_TOPICS_A_SET {
        return counted(Err(Refusal::Full));
    }
    let topic = SetHelp { set: set as u32, help };
    let added = SET_HELP.add(topic, 0, api::set_help_acceptable(&help));
    if added.is_ok() {
        OPTIONS.count_one(set);
    }
    counted(added)
}

/// Set by `check_korean` when the game's English text is a Korean patch's.
static KOREAN: AtomicBool = AtomicBool::new(false);
/// Whether `check_korean` has decided (once the item text table is loaded).
static KOREAN_CHECKED: AtomicBool = AtomicBool::new(false);

/// The language value Purple-lib uses and passes to the mods: the session's language byte, 0
/// (English) before the session exists, and `text::KOREAN` (6) instead of English under a Korean
/// patch.
pub fn language() -> u32 {
    let session = word(base() + SESSION_CELL);
    let byte = if session == 0 {
        0
    } else {
        byte(session + SESSION_LANGUAGE) as u32
    };
    if text::language_index(byte) == 0 && KOREAN.load(Ordering::Relaxed) {
        text::KOREAN
    } else {
        byte
    }
}

/// Looks for a Korean patch in the game's item text until that table is loaded, from
/// `forge_onUpdate`. Returns the outcome once, when it is decided, for the log.
pub fn check_korean() -> Option<text::Patch> {
    if KOREAN_CHECKED.load(Ordering::Relaxed) {
        return None;
    }
    let table = word(base() + text::ITEM_TEXT_CELL);
    let patch = text::korean_patch(&mut crate::platform::Process, table);
    if patch == text::Patch::NotLoaded {
        return None;
    }
    KOREAN.store(patch == text::Patch::Korean, Ordering::Relaxed);
    KOREAN_CHECKED.store(true, Ordering::Relaxed);
    Some(patch)
}

/// One row as the set's mod describes it now, checked. The record starts zeroed.
pub fn row(set: &Options, index: u32) -> Option<OptionRow> {
    let mut out = OptionRow::EMPTY;
    let described = (set.row?)(set.context, language(), index, &mut out);
    (described && api::row_acceptable(&out, set.value_text.is_some(), set.action.is_some())).then_some(out)
}

/// A text row's text for `value`, or null.
pub fn value_text(set: &Options, index: u32, value: u32) -> *const core::ffi::c_char {
    set.value_text
        .map_or(core::ptr::null(), |text| text(set.context, language(), index, value))
}

/// Row `index` as the mod describes it now, when it passes every check: the labels are all there, and a
/// text row names its first and last values.
pub fn checked_shape(set: &Options, index: u32) -> Option<Shape> {
    let row = row(set, index)?;
    let shape = Shape::of(&row);
    let named = |value: u32| !value_text(set, index, value).is_null();
    let texts = shape.kind != api::ROW_TEXT || named(0) && named(shape.count - 1);
    (texts && api::labels_present(&row)).then_some(shape)
}

pub struct Summary {
    pub sets: usize,
    pub refused_sets: usize,
    pub topics: usize,
    pub refused_topics: usize,
    pub set_topics: usize,
    pub refused_set_topics: usize,
    /// Of `sets`, the child pages.
    pub nested: usize,
    /// Per registry index: where the set is, or why it is left out. None when there was no memory for
    /// the lists, and then no page shows.
    pub places: Option<Vec<Place>>,
    /// Heap bytes held for pages and topics.
    pub bytes: usize,
}

/// Close registration and check every page and topic once, with the language at that moment. A page
/// with `rows` has no rows yet, so only its title is checked; every page's rows are checked again as it
/// opens.
pub fn freeze() -> Summary {
    OPTIONS.freeze();
    HELP.freeze();
    SET_HELP.freeze();
    let mut summary = Summary {
        sets: 0,
        refused_sets: 0,
        topics: 0,
        refused_topics: 0,
        set_topics: 0,
        refused_set_topics: 0,
        nested: 0,
        places: None,
        bytes: 0,
    };
    if let Some((places, shown, children)) = place_sets() {
        for (i, place) in places.iter().enumerate() {
            match place {
                Place::Top => {}
                Place::Child { .. } => summary.nested += 1,
                Place::Refused(why) => {
                    summary.refused_sets += (*why == nesting::Refusal::Own) as usize;
                    continue;
                }
            }
            OPTIONS.mark(i, PASSED);
            summary.sets += 1;
        }
        summary.bytes += shown.capacity() * core::mem::size_of::<u16>();
        summary.bytes += children.capacity() * core::mem::size_of::<Child>();
        summary.places = Some(places);
        SHOWN.set(shown);
        CHILDREN.set(children);
    }
    for i in 0..HELP.len() {
        let Some(topic) = HELP.get(i) else { continue };
        if topic_passes(&topic) {
            HELP.mark(i, PASSED);
            summary.topics += 1;
        } else {
            summary.refused_topics += 1;
        }
    }
    for i in 0..SET_HELP.len() {
        let Some(topic) = SET_HELP.get(i) else { continue };
        if topic_passes(&topic.help) {
            SET_HELP.mark(i, PASSED);
            OPTIONS.mark(topic.set as usize, HELPED);
            summary.set_topics += 1;
        } else {
            summary.refused_set_topics += 1;
        }
    }
    summary.bytes += OPTIONS.bytes() + HELP.bytes() + SET_HELP.bytes();
    summary
}

/// Every set's place, the top pages in registration order and the child pages. None when the heap has no
/// room for the lists.
fn place_sets() -> Option<(Vec<Place>, Vec<u16>, Vec<Child>)> {
    let count = OPTIONS.len();
    let mut links: Vec<Link> = Vec::new();
    let mut shown: Vec<u16> = Vec::new();
    if !reserve(&mut links, count) {
        return None;
    }
    links.extend((0..count).filter_map(|i| {
        let set = OPTIONS.get(i)?;
        let titled = !(set.title.unwrap())(set.context, language()).is_null();
        let fixed = if set.rows.is_some() { 0 } else { set.row_count };
        Some(Link {
            key: OPTIONS.key(i),
            parent: set.parent as u32,
            parent_row: set.parent_row,
            passed: titled && (0..fixed).all(|r| checked_shape(&set, r).is_some()),
        })
    }));
    // The rows of a page with `rows` are not known yet: such a row is checked as it is drawn and pressed.
    let page_row = |set: usize, index: u32| {
        OPTIONS.get(set).is_some_and(|set| {
            set.rows.is_some()
                || index < set.row_count && checked_shape(&set, index).is_some_and(|shape| shape.page())
        })
    };
    let Placement { places, mut children } = nesting::place(&links, page_row)?;
    let top = |place: &Place| *place == Place::Top;
    if !reserve(&mut shown, places.iter().filter(|p| top(p)).count()) {
        return None;
    }
    shown.extend((0..count).filter(|&i| top(&places[i])).map(|i| i as u16));
    children.shrink_to_fit();
    Some((places, shown, children))
}

/// The check of a help topic: its title and every page are there, in the language at that moment.
fn topic_passes(topic: &Help) -> bool {
    let language = language();
    !(topic.title.unwrap())(topic.context, language).is_null()
        && (0..topic.page_count).all(|p| !(topic.page.unwrap())(topic.context, language, p).is_null())
}

/// The help topics of the set with registry index `set` that passed the check, in registration
/// order, with their set help registry index.
pub fn set_topics(set: usize) -> impl Iterator<Item = (usize, Help)> {
    (0..SET_HELP.len())
        .filter(|&i| SET_HELP.marked(i, PASSED))
        .filter_map(|i| SET_HELP.get(i).map(|t| (i, t)))
        .filter(move |(_, t)| t.set as usize == set)
        .map(|(i, t)| (i, t.help))
}

/// The child page that row `row` of set `set` opens, when one passed the check.
pub fn child_of(set: usize, row: u32) -> Option<usize> {
    nesting::child_of(CHILDREN.get()?, set, row)
}

/// A set's title in the current language, for the log; empty when it has none.
pub fn title(set: usize) -> &'static str {
    let title = OPTIONS
        .get(set)
        .map_or(core::ptr::null(), |o| (o.title.unwrap())(o.context, language()));
    // SAFETY: a mod's title is a NUL-terminated string that stays as it is until its page next opens
    // (API.md), and the caller logs it at once.
    let text = if title.is_null() {
        c""
    } else {
        unsafe { core::ffi::CStr::from_ptr(title) }
    };
    text.to_str().unwrap_or("")
}

/// Top pages on show, in registration order.
pub fn shown_sets() -> usize {
    SHOWN.get().map_or(0, |shown| shown.len())
}
/// The `n`th set on show: its registry index and record.
pub fn shown(n: usize) -> Option<(usize, Options)> {
    let index = *SHOWN.get()?.get(n)? as usize;
    Some((index, OPTIONS.get(index)?))
}
/// Help topics that passed the check, with their registry index.
pub fn topics() -> impl Iterator<Item = (usize, Help)> {
    (0..HELP.len())
        .filter(|&i| HELP.marked(i, PASSED))
        .filter_map(|i| Some((i, HELP.get(i)?)))
}
