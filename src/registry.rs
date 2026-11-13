//! What other mods registered through the C API, and the exports they call (see `API.md`).
//! The exports only store a copy: they work before Purple-lib's own `forge_onInit` has run.
use crate::native::base;
use crate::platform::{byte, word};
use core::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use purple_lib_core::api::{self, Help, Options, Registry, OptionRow};
use purple_lib_core::pages::MAX_ROWS;
use purple_lib_core::*;

pub static OPTIONS: Registry<Options, { api::MAX_SETS }> = Registry::new();
pub static HELP: Registry<Help, { api::MAX_TOPICS }> = Registry::new();
/// Per registered set: 0 refused at the check, else each row's label count (rows past the set's
/// count stay 0).
static LABELS: [[AtomicU8; MAX_ROWS]; api::MAX_SETS] = [const { [const { AtomicU8::new(0) }; MAX_ROWS] }; api::MAX_SETS];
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
    // This build draws label rows only, so it takes revision 1 records (no `value_text`).
    if size != api::OPTIONS_V1_SIZE {
        return counted(false);
    }
    // Copy only the caller's `size` bytes: a revision 1 record ends before `value_text`.
    let mut copy = EMPTY_OPTIONS;
    // SAFETY: `size` readable bytes at `options`, no more than `Options` holds.
    unsafe { core::ptr::copy_nonoverlapping(options.cast::<u8>(), (&mut copy as *mut Options).cast::<u8>(), size as usize) };
    counted(OPTIONS.add(copy, api::options_acceptable(&copy)).is_ok())
}
const EMPTY_OPTIONS: Options = Options {
    size: 0,
    context: core::ptr::null_mut(),
    title: None,
    row_count: 0,
    row: None,
    get: None,
    set: None,
    closed: None,
    value_text: None,
};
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

/// The game's language byte as the session holds it; 0 (English) before the session exists.
pub fn language() -> u32 {
    let session = word(base() + SESSION_CELL);
    if session == 0 { 0 } else { byte(session + SESSION_LANGUAGE) as u32 }
}

/// One row as the set's mod describes it now, checked. The record starts zeroed, so a revision 1
/// mod's row is a label row; this build draws label rows only.
pub fn row(set: &Options, index: u32) -> Option<OptionRow> {
    let mut out = OptionRow::EMPTY;
    let described = (set.row?)(set.context, language(), index, &mut out);
    (described && out.kind == api::ROW_LABELS && api::row_acceptable(&out, set.value_text.is_some())).then_some(out)
}

pub struct Summary {
    /// Calls refused before the check.
    pub refused_calls: u32,
    pub sets: usize,
    pub refused_sets: usize,
    pub topics: usize,
    pub refused_topics: usize,
}

/// Close registration and check every row and topic once, with the language at that moment. A row
/// whose label count later differs from this check is not drawn.
pub fn freeze() -> Summary {
    OPTIONS.freeze();
    HELP.freeze();
    let mut summary = Summary { refused_calls: REFUSED_AT_ADD.load(Ordering::Relaxed), sets: 0, refused_sets: 0, topics: 0, refused_topics: 0 };
    for i in 0..OPTIONS.len() {
        let Some(set) = OPTIONS.get(i) else { continue };
        let mut ok = !(set.title.unwrap())(set.context, language()).is_null();
        for r in 0..set.row_count {
            match row(&set, r) {
                Some(row) => LABELS[i][r as usize].store(row.label_count as u8, Ordering::Relaxed),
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
    summary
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
pub fn label_count(set: usize, row: usize) -> usize {
    LABELS[set][row].load(Ordering::Relaxed) as usize
}
/// Help topics that passed the check, with their registry index.
pub fn topics() -> impl Iterator<Item = (usize, Help)> {
    (0..HELP.len()).filter(|&i| TOPIC_OK[i].load(Ordering::Acquire) != 0).filter_map(|i| Some((i, HELP.get(i)?)))
}
