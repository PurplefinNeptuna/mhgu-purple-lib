//! What other mods registered through the C API (see `API.md`): the exports, the table of them
//! handed to each mod's `purplelib_on_register`, and the call that hands it over.
//! The exports only store a copy: they work before Purple-lib's own `forge_onInit` has run.
use crate::native::base;
use crate::platform::{byte, word};
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use purple_lib_core::api::{self, Help, OptionRow, Options, Registry, SetHelp};
use purple_lib_core::nesting::{self, Link, Place, Refusal};
use purple_lib_core::nro::nro_symbol;
use purple_lib_core::pages::MAX_ROWS;
use purple_lib_core::values::Shape;
use purple_lib_core::{menu::*, text};

/// The key of a set is the address of the record its mod passed to `purplelib_add_options`: what
/// `purplelib_options_shown`, `purplelib_options_row` and `purplelib_add_set_help` are asked about.
pub static OPTIONS: Registry<Options, { api::MAX_SETS }> = Registry::new();
pub static HELP: Registry<Help, { api::MAX_TOPICS }> = Registry::new();
pub static SET_HELP: Registry<SetHelp, { api::MAX_SET_TOPICS }> = Registry::new();
/// Per registered set: its help topics so far, for the per-set limit at registration.
static SET_TOPIC_COUNT: [AtomicU8; api::MAX_SETS] = [const { AtomicU8::new(0) }; api::MAX_SETS];
/// Per registered set and row: the row's packed `Shape` from the check, 0 for none (rows past the
/// set's count stay 0).
static SHAPES: [[AtomicU32; MAX_ROWS]; api::MAX_SETS] =
    [const { [const { AtomicU32::new(0) }; MAX_ROWS] }; api::MAX_SETS];
/// Top pages that passed the check, in registration order: their registry indices. The Mod Options
/// list shows these; a child page is reached from its parent's page row instead.
static SHOWN: [AtomicU8; api::MAX_SETS] = [const { AtomicU8::new(0xff) }; api::MAX_SETS];
static SHOWN_COUNT: AtomicU8 = AtomicU8::new(0);
/// Per registered set: its parent's registry index + 1 in bits 8..16 and the parent's row in bits
/// 0..8, or 0 for a top page or a refused set.
static PARENT: [AtomicU32; api::MAX_SETS] = [const { AtomicU32::new(0) }; api::MAX_SETS];
/// Calls refused at registration (closed, full, malformed or a record address used twice), for the
/// start-up log.
static REFUSED_AT_ADD: AtomicU32 = AtomicU32::new(0);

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

fn counted(added: bool) -> bool {
    if !added {
        REFUSED_AT_ADD.fetch_add(1, Ordering::Relaxed);
    }
    added
}

#[unsafe(no_mangle)]
pub extern "C" fn purplelib_api_version() -> u32 {
    api::API_VERSION
}

/// Copies the record. False when registration has closed (after Purple-lib's first update), the
/// registry is full (254 sets), the record is malformed, or a set was already registered from this
/// record's address.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_add_options(options: *const Options) -> bool {
    // SAFETY: the caller passes a record that starts with its own size in bytes.
    let Some(record) = (unsafe { api::read_record(options, api::OPTIONS_MIN_SIZE) }) else {
        return counted(false);
    };
    counted(
        OPTIONS
            .add(record, options as u32, api::options_acceptable(&record))
            .is_ok(),
    )
}

/// Copies the record. False when registration has closed, the registry is full (255 topics) or the
/// record is malformed.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_add_help(help: *const Help) -> bool {
    // SAFETY: as in `purplelib_add_options`.
    let Some(record) = (unsafe { api::read_record(help, api::HELP_MIN_SIZE) }) else {
        return counted(false);
    };
    counted(HELP.add(record, 0, api::help_acceptable(&record)).is_ok())
}

/// Copies the record as a topic of the help screen of the set registered with `options` (the record
/// passed to `purplelib_add_options`), which the help button opens in Mod Options. False when
/// registration has closed, `options` is not a registered set, the set already has 255 topics, the
/// registry is full (255) or the record is malformed (`category` must be 0).
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_add_set_help(options: *const Options, help: *const Help) -> bool {
    // SAFETY: as in `purplelib_add_options`.
    let Some(help) = (unsafe { api::read_record(help, api::HELP_MIN_SIZE) }) else {
        return counted(false);
    };
    let Some(set) = OPTIONS.find(options as u32) else {
        return counted(false);
    };
    if SET_TOPIC_COUNT[set].load(Ordering::Relaxed) as usize >= api::MAX_TOPICS_A_SET {
        return counted(false);
    }
    let added = SET_HELP
        .add(SetHelp { set: set as u32, help }, 0, api::set_help_acceptable(&help))
        .is_ok();
    if added {
        SET_TOPIC_COUNT[set].fetch_add(1, Ordering::Relaxed);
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

pub struct Summary {
    /// Calls refused before the check.
    pub refused_calls: u32,
    pub sets: usize,
    pub refused_sets: usize,
    pub topics: usize,
    pub refused_topics: usize,
    pub set_topics: usize,
    pub refused_set_topics: usize,
    /// Of `sets`, the child pages.
    pub nested: usize,
    /// Per registry index: why a set that passed its own check is not shown (`Own` is counted in
    /// `refused_sets` instead).
    pub placement: [Option<Refusal>; api::MAX_SETS],
}

/// Close registration and check every row and topic once, with the language at that moment. A row
/// whose shape later differs from this check is drawn blank. A text row must name its first and
/// last values.
pub fn freeze() -> Summary {
    OPTIONS.freeze();
    HELP.freeze();
    SET_HELP.freeze();
    let mut summary = Summary {
        refused_calls: REFUSED_AT_ADD.load(Ordering::Relaxed),
        sets: 0,
        refused_sets: 0,
        topics: 0,
        refused_topics: 0,
        set_topics: 0,
        refused_set_topics: 0,
        nested: 0,
        placement: [None; api::MAX_SETS],
    };
    let mut links = [Link {
        key: 0,
        parent: 0,
        parent_row: 0,
        passed: false,
    }; api::MAX_SETS];
    for (i, link) in links.iter_mut().enumerate().take(OPTIONS.len()) {
        let Some(set) = OPTIONS.get(i) else { continue };
        link.key = OPTIONS.key(i);
        link.parent = set.parent as u32;
        link.parent_row = set.parent_row;
        let mut ok = !(set.title.unwrap())(set.context, language()).is_null();
        for r in 0..set.row_count {
            match row(&set, r) {
                Some(row) => {
                    let shape = Shape::of(&row);
                    if !api::labels_present(&row) {
                        ok = false;
                    }
                    if shape.kind == api::ROW_TEXT
                        && [0, shape.count - 1].iter().any(|&v| value_text(&set, r, v).is_null())
                    {
                        ok = false;
                    }
                    SHAPES[i][r as usize].store(shape.pack(), Ordering::Relaxed);
                }
                None => ok = false,
            }
        }
        link.passed = ok;
    }
    let count = OPTIONS.len();
    let page_row = |set: usize, row: u32| shape(set, row as usize).is_some_and(|s| s.page());
    let places: [Option<Place>; api::MAX_SETS] = nesting::place(&links[..count], page_row);
    for (i, place) in places.iter().enumerate().take(count) {
        match place {
            Some(Place::Top) => {
                let n = SHOWN_COUNT.load(Ordering::Relaxed);
                SHOWN[n as usize].store(i as u8, Ordering::Relaxed);
                SHOWN_COUNT.store(n + 1, Ordering::Release);
            }
            Some(Place::Child { parent, row, .. }) => {
                PARENT[i].store((*parent as u32 + 1) << 8 | row & 0xff, Ordering::Relaxed);
                summary.nested += 1;
            }
            Some(Place::Refused(Refusal::Own)) | None => {
                summary.refused_sets += 1;
                continue;
            }
            Some(Place::Refused(why)) => {
                summary.placement[i] = Some(*why);
                continue;
            }
        }
        OPTIONS.pass(i);
        summary.sets += 1;
    }
    for i in 0..HELP.len() {
        let Some(topic) = HELP.get(i) else { continue };
        if topic_passes(&topic) {
            HELP.pass(i);
            summary.topics += 1;
        } else {
            summary.refused_topics += 1;
        }
    }
    for i in 0..SET_HELP.len() {
        let Some(topic) = SET_HELP.get(i) else { continue };
        if topic_passes(&topic.help) {
            SET_HELP.pass(i);
            summary.set_topics += 1;
        } else {
            summary.refused_set_topics += 1;
        }
    }
    summary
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
        .filter(|&i| SET_HELP.passed(i))
        .filter_map(|i| SET_HELP.get(i).map(|t| (i, t)))
        .filter(move |(_, t)| t.set as usize == set)
        .map(|(i, t)| (i, t.help))
}

/// The parent of a child page: its registry index and the row the child opens from.
pub fn parent_of(set: usize) -> Option<(usize, u32)> {
    let word = PARENT.get(set)?.load(Ordering::Relaxed);
    (word != 0).then(|| ((word >> 8) as usize - 1, word & 0xff))
}
/// The child page that row `row` of set `set` opens, when one passed the check.
pub fn child_of(set: usize, row: u32) -> Option<usize> {
    (0..OPTIONS.len()).find(|&i| OPTIONS.passed(i) && parent_of(i) == Some((set, row)))
}
/// The list position of a top page.
pub fn list_position(set: usize) -> Option<usize> {
    (0..shown_sets()).find(|&n| SHOWN[n].load(Ordering::Relaxed) as usize == set)
}
/// Every set that passed the check, top pages and children: registry index and record.
pub fn passed_sets() -> impl Iterator<Item = (usize, Options)> {
    (0..OPTIONS.len())
        .filter(|&i| OPTIONS.passed(i))
        .filter_map(|i| Some((i, OPTIONS.get(i)?)))
}

/// A set's title in the current language, for the log; empty when it has none.
pub fn title(set: usize) -> &'static str {
    let title = OPTIONS
        .get(set)
        .map_or(core::ptr::null(), |o| (o.title.unwrap())(o.context, language()));
    // SAFETY: a mod's title is a NUL-terminated string valid for the process (API.md).
    let text = if title.is_null() {
        c""
    } else {
        unsafe { core::ffi::CStr::from_ptr(title) }
    };
    text.to_str().unwrap_or("")
}

/// Top pages on show, in registration order.
pub fn shown_sets() -> usize {
    SHOWN_COUNT.load(Ordering::Acquire) as usize
}
/// The `n`th set on show: its registry index and record.
pub fn shown(n: usize) -> Option<(usize, Options)> {
    let index = SHOWN.get(n)?.load(Ordering::Relaxed) as usize;
    Some((index, OPTIONS.get(index)?))
}
/// A row's shape from the check, for a registry index and row index.
pub fn shape(set: usize, row: usize) -> Option<Shape> {
    Shape::unpack(SHAPES.get(set)?.get(row)?.load(Ordering::Relaxed))
}
/// Help topics that passed the check, with their registry index.
pub fn topics() -> impl Iterator<Item = (usize, Help)> {
    (0..HELP.len())
        .filter(|&i| HELP.passed(i))
        .filter_map(|i| Some((i, HELP.get(i)?)))
}
