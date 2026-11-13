//! What other mods registered through the C API, and the exports they call (see `API.md`).
//! The exports only store a copy: they work before Purple-lib's own `forge_onInit` has run.
use crate::native::base;
use crate::platform::{byte, word};
use core::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use purple_lib_core::api::{self, Help, Options, OptionRow, Registry, SetHelp};
use purple_lib_core::pages::MAX_ROWS;
use purple_lib_core::values::Shape;
use purple_lib_core::*;

pub static OPTIONS: Registry<Options, { api::MAX_SETS }> = Registry::new();
pub static HELP: Registry<Help, { api::MAX_TOPICS }> = Registry::new();
pub static SET_HELP: Registry<SetHelp, { api::MAX_SET_TOPICS }> = Registry::new();
/// Per set help topic: 1 when it passed the check.
static SET_TOPIC_OK: [AtomicU8; api::MAX_SET_TOPICS] = [const { AtomicU8::new(0) }; api::MAX_SET_TOPICS];
/// Per registered set: its help topics so far, for the per-set limit at registration.
static SET_TOPIC_COUNT: [AtomicU8; api::MAX_SETS] = [const { AtomicU8::new(0) }; api::MAX_SETS];
/// Per registered set and row: the row's packed `Shape` from the check, 0 for none (rows past the
/// set's count stay 0).
static SHAPES: [[AtomicU32; MAX_ROWS]; api::MAX_SETS] = [const { [const { AtomicU32::new(0) }; MAX_ROWS] }; api::MAX_SETS];
/// Registered sets that passed the check, in registration order: their registry indices.
static SHOWN: [AtomicU8; api::MAX_SETS] = [const { AtomicU8::new(0xff) }; api::MAX_SETS];
static SHOWN_COUNT: AtomicU8 = AtomicU8::new(0);
/// Calls refused at registration (closed, full or malformed), for the start-up log.
static REFUSED_AT_ADD: AtomicU32 = AtomicU32::new(0);
/// Per help topic: 1 when it passed the check.
static TOPIC_OK: [AtomicU8; api::MAX_TOPICS] = [const { AtomicU8::new(0) }; api::MAX_TOPICS];

#[unsafe(no_mangle)]
pub extern "C" fn purplelib_api_version() -> u32 {
    api::API_VERSION
}

/// Copies the record. False when registration has closed (after Purple-lib's first update), the
/// registry is full (128 sets) or the record is malformed.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_add_options(options: *const Options) -> bool {
    if options.is_null() || options as usize % 4 != 0 {
        return counted(false);
    }
    // SAFETY: the caller passes a readable, aligned record; the size field is checked first.
    let size = unsafe { (*options).size };
    if size as usize != core::mem::size_of::<Options>() {
        return counted(false);
    }
    let address = options as u32;
    // SAFETY: as above, with the size this build reads.
    let options = unsafe { *options };
    let added = OPTIONS.add(options, api::options_acceptable(&options));
    if let Ok(index) = added {
        ADDRESSES[index].store(address, Ordering::Release);
        OPTIONS_ADDED.fetch_max(index as u32 + 1, Ordering::AcqRel);
    }
    counted(added.is_ok())
}

/// Per registered set: the address of the record its mod passed, which `purplelib_options_shown`
/// and `purplelib_options_row` are asked about.
static ADDRESSES: [AtomicU32; api::MAX_SETS] = [const { AtomicU32::new(0) }; api::MAX_SETS];
/// Sets added so far: the registry's slots below this hold an address.
static OPTIONS_ADDED: AtomicU32 = AtomicU32::new(0);
pub fn address(index: usize) -> u32 {
    ADDRESSES.get(index).map_or(0, |a| a.load(Ordering::Acquire))
}
fn counted(added: bool) -> bool {
    if !added {
        REFUSED_AT_ADD.fetch_add(1, Ordering::Relaxed);
    }
    added
}

/// Copies the record. False when registration has closed, the registry is full (128 topics) or the
/// record is malformed.
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_add_help(help: *const Help) -> bool {
    if help.is_null() || help as usize % 4 != 0 {
        return counted(false);
    }
    // SAFETY: as in `purplelib_add_options`.
    let size = unsafe { (*help).size };
    if size as usize != core::mem::size_of::<Help>() {
        return counted(false);
    }
    // SAFETY: as above.
    let help = unsafe { *help };
    counted(HELP.add(help, api::help_acceptable(&help)).is_ok())
}

/// Copies the record as a topic of the help screen of the set registered with `options` (the record
/// passed to `purplelib_add_options`), which the help button opens in Mod Options. False when
/// registration has closed, `options` is not a registered set, the set already has 64 topics, the
/// registry is full (128) or the record is malformed (`category` must be 0).
#[unsafe(no_mangle)]
pub extern "C" fn purplelib_add_set_help(options: *const Options, help: *const Help) -> bool {
    if help.is_null() || help as usize % 4 != 0 || options.is_null() {
        return counted(false);
    }
    // SAFETY: as in `purplelib_add_help`.
    let size = unsafe { (*help).size };
    if size as usize != core::mem::size_of::<Help>() {
        return counted(false);
    }
    // SAFETY: as above.
    let help = unsafe { *help };
    let Some(set) = (0..OPTIONS_ADDED.load(Ordering::Acquire) as usize).find(|&i| address(i) == options as u32) else {
        return counted(false);
    };
    if SET_TOPIC_COUNT[set].load(Ordering::Relaxed) as usize >= api::MAX_TOPICS_A_SET {
        return counted(false);
    }
    let added = SET_HELP.add(SetHelp { set: set as u32, help }, api::set_help_acceptable(&help)).is_ok();
    if added {
        SET_TOPIC_COUNT[set].fetch_add(1, Ordering::Relaxed);
    }
    counted(added)
}

/// The game's language byte as the session holds it; 0 (English) before the session exists.
pub fn language() -> u32 {
    let session = word(base() + SESSION_CELL);
    if session == 0 { 0 } else { byte(session + SESSION_LANGUAGE) as u32 }
}

/// One row as the set's mod describes it now, checked. The record starts zeroed.
pub fn row(set: &Options, index: u32) -> Option<OptionRow> {
    let mut out = OptionRow::EMPTY;
    let described = (set.row?)(set.context, language(), index, &mut out);
    (described && api::row_acceptable(&out, set.value_text.is_some(), set.action.is_some())).then_some(out)
}

/// A text row's text for `value`, or null.
pub fn value_text(set: &Options, index: u32, value: u32) -> *const core::ffi::c_char {
    set.value_text.map_or(core::ptr::null(), |text| text(set.context, language(), index, value))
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
    };
    for i in 0..OPTIONS.len() {
        let Some(set) = OPTIONS.get(i) else { continue };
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
        if ok {
            let n = SHOWN_COUNT.load(Ordering::Relaxed);
            SHOWN[n as usize].store(i as u8, Ordering::Relaxed);
            SHOWN_COUNT.store(n + 1, Ordering::Release);
            summary.sets += 1;
        } else {
            summary.refused_sets += 1;
        }
    }
    for i in 0..HELP.len() {
        let Some(topic) = HELP.get(i) else { continue };
        let language = language();
        let ok = !(topic.title.unwrap())(topic.context, language).is_null()
            && (0..topic.page_count).all(|p| !(topic.page.unwrap())(topic.context, language, p).is_null());
        TOPIC_OK[i].store(ok as u8, Ordering::Release);
        if ok { summary.topics += 1 } else { summary.refused_topics += 1 }
    }
    for i in 0..SET_HELP.len() {
        let Some(SetHelp { help: topic, .. }) = SET_HELP.get(i) else { continue };
        let language = language();
        let ok = !(topic.title.unwrap())(topic.context, language).is_null()
            && (0..topic.page_count).all(|p| !(topic.page.unwrap())(topic.context, language, p).is_null());
        SET_TOPIC_OK[i].store(ok as u8, Ordering::Release);
        if ok { summary.set_topics += 1 } else { summary.refused_set_topics += 1 }
    }
    summary
}

/// The help topics of the set with registry index `set` that passed the check, in registration
/// order, with their set help registry index.
pub fn set_topics(set: usize) -> impl Iterator<Item = (usize, Help)> {
    (0..SET_HELP.len())
        .filter(|&i| SET_TOPIC_OK[i].load(Ordering::Acquire) != 0)
        .filter_map(|i| SET_HELP.get(i).map(|t| (i, t)))
        .filter(move |(_, t)| t.set as usize == set)
        .map(|(i, t)| (i, t.help))
}

/// Sets on show, in registration order.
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
    (0..HELP.len()).filter(|&i| TOPIC_OK[i].load(Ordering::Acquire) != 0).filter_map(|i| Some((i, HELP.get(i)?)))
}
