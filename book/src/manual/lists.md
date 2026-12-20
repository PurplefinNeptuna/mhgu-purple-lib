# Lists that change

A page can have a different number of rows each time the player opens it, such as a list of saved
sets. One shared page can then show the details of whichever row the player picked.

This needs API version 6, Purple-lib r43 or later.

1. [Counting the rows](#counting-the-rows)
2. [One page for every row](#one-page-for-every-row)
3. [While the page is open](#while-the-page-is-open)
4. [Empty pages](#empty-pages)
5. [Rows or new pages](#rows-or-new-pages)
6. [Older Purple-lib](#older-purple-lib)

## Counting the rows

Set the record's [`rows`](../callbacks/page.md#rows) callback. Purple-lib calls it each time the
player opens the page, just before the page shows. Update your list there and return how many rows it
has now, from 0 to 65535. Purple-lib then reads every row again, so a row's kind and its number of
values may change too. `row_count` is ignored.

This page lists saved sets, and A on a set opens another page:

```cpp
struct Saved {
    char name[32];
    uint32_t enabled;
};
// Your mod fills these as the player saves sets.
Saved g_saved[100];
uint32_t g_saved_count;

const char *list_title(void *, uint32_t) { return "Saved sets"; }
uint32_t list_rows(void *, uint32_t) { return g_saved_count; }
bool list_row(void *, uint32_t, uint32_t index, PurpleLibOptionRow *out) {
    if (index >= g_saved_count) return false;
    out->name = g_saved[index].name;
    out->kind = PURPLELIB_ROW_PAGE;
    return true;
}
// A page row has no value.
uint32_t list_get(void *, uint32_t) { return 0; }
void list_set(void *, uint32_t, uint32_t) {}

// The last field is `rows`.
const PurpleLibOptions LIST = {
    sizeof(PurpleLibOptions), nullptr, list_title, 0, list_row, list_get, list_set, nullptr,
    nullptr, nullptr, nullptr, nullptr, 0, list_rows,
};
```

```rust
use core::sync::atomic::{AtomicU32, Ordering};

// Your mod raises the count as the player saves sets.
static SAVED: [&CStr; 3] = [c"Great Sword", c"Bow", c"Hammer"];
static SAVED_COUNT: AtomicU32 = AtomicU32::new(0);
static ENABLED: [AtomicU32; 3] = [const { AtomicU32::new(1) }; 3];

extern "C" fn list_title(_: *mut c_void, _: u32) -> *const c_char {
    c"Saved sets".as_ptr()
}
extern "C" fn list_rows(_: *mut c_void, _: u32) -> u32 {
    SAVED_COUNT.load(Ordering::Relaxed)
}
extern "C" fn list_row(_: *mut c_void, _: u32, index: u32, out: *mut OptionRow) -> bool {
    // SAFETY: Purple-lib passes a writable, zeroed row.
    let Some(out) = (unsafe { out.as_mut() }) else { return false };
    let Some(name) = SAVED.get(index as usize) else { return false };
    out.name = name.as_ptr();
    out.kind = ROW_PAGE;
    true
}
// A page row has no value.
extern "C" fn list_get(_: *mut c_void, _: u32) -> u32 {
    0
}
extern "C" fn list_set(_: *mut c_void, _: u32, _: u32) {}

static LIST: Options = Options {
    size: core::mem::size_of::<Options>() as u32,
    context: core::ptr::null_mut(),
    title: Some(list_title),
    row_count: 0,
    row: Some(list_row),
    get: Some(list_get),
    set: Some(list_set),
    closed: None,
    value_text: None,
    action: None,
    value_help: None,
    parent: core::ptr::null(),
    parent_row: 0,
    rows: Some(list_rows),
};
```

## One page for every row

Normally a child page opens from one row. Set its `parent_row` to `PURPLELIB_ANY_ROW` (`ANY_ROW` in
Rust) and it opens from every page row of its parent. The `from_row` that `rows` gets says which row
the player pressed, so keep it and answer the other callbacks for that entry:

```cpp
const char *const OFF_ON[] = {"Off", "On"};
uint32_t g_picked;

const char *details_title(void *, uint32_t) { return g_saved[g_picked].name; }
uint32_t details_rows(void *, uint32_t from_row) {
    g_picked = from_row;
    return 1;
}
bool details_row(void *, uint32_t, uint32_t index, PurpleLibOptionRow *out) {
    if (index != 0) return false;
    out->name = "Enabled";
    out->labels = OFF_ON;
    out->label_count = 2;
    return true;
}
uint32_t details_get(void *, uint32_t) { return g_saved[g_picked].enabled; }
void details_set(void *, uint32_t, uint32_t value) { g_saved[g_picked].enabled = value; }

const PurpleLibOptions DETAILS = {
    sizeof(PurpleLibOptions), nullptr, details_title, 0, details_row, details_get, details_set,
    nullptr, nullptr, nullptr, nullptr, &LIST, PURPLELIB_ANY_ROW, details_rows,
};
```

```rust
static OFF_ON: Labels<2> = Labels::new([c"Off", c"On"]);
static PICKED: AtomicU32 = AtomicU32::new(0);

fn picked() -> usize {
    PICKED.load(Ordering::Relaxed) as usize
}
extern "C" fn details_title(_: *mut c_void, _: u32) -> *const c_char {
    SAVED[picked()].as_ptr()
}
extern "C" fn details_rows(_: *mut c_void, from_row: u32) -> u32 {
    PICKED.store(from_row, Ordering::Relaxed);
    1
}
extern "C" fn details_row(_: *mut c_void, _: u32, index: u32, out: *mut OptionRow) -> bool {
    // SAFETY: Purple-lib passes a writable, zeroed row.
    let Some(out) = (unsafe { out.as_mut() }) else { return false };
    if index != 0 {
        return false;
    }
    out.name = c"Enabled".as_ptr();
    out.labels = OFF_ON.as_ptr();
    out.label_count = OFF_ON.count();
    true
}
extern "C" fn details_get(_: *mut c_void, _: u32) -> u32 {
    ENABLED[picked()].load(Ordering::Relaxed)
}
extern "C" fn details_set(_: *mut c_void, _: u32, value: u32) {
    ENABLED[picked()].store(value, Ordering::Relaxed);
}

static DETAILS: Options = Options {
    size: core::mem::size_of::<Options>() as u32,
    context: core::ptr::null_mut(),
    title: Some(details_title),
    row_count: 0,
    row: Some(details_row),
    get: Some(details_get),
    set: Some(details_set),
    closed: None,
    value_text: None,
    action: None,
    value_help: None,
    parent: &LIST,
    parent_row: ANY_ROW,
    rows: Some(details_rows),
};
```

Purple-lib calls `title` once at the start, before the player has picked a row, so it must return a
string then too.

A page that names an exact row wins over the shared page on that row. A page has one shared child at
most, and a second one is left out. `closed` runs once after the window closes, even when the player
changed several entries, so save all of them there.

## While the page is open

An open page never changes size. `rows` runs only as the page opens, so a list your mod changes
meanwhile shows its new size the next time. A page under an open child page is still open, and going
back to it with B doesn't ask again.

Keep the kind and number of values of each row, and the page's strings, as they were until `rows` runs
again. A row whose kind changes is drawn blank. Values, labels and the disabled flag may change at any
time.

## Empty pages

A page with no rows shows one gray row, "Empty", in the game's language. A page without `rows` may
have a `row_count` of 0 too.

More than 65535 rows also shows as "Empty", with a warning in the log. A malformed row is drawn blank
and logged, and the rest of the page still works.

## Rows or new pages

Pages can't be added after `purplelib_on_register`. For a list that grows, add one page with `rows`
and one shared page for the details, and change what they show.

Memory is shared by the game and every mod. A page takes about 90 bytes for as long as the game runs.
A row takes 4 bytes while its page is open.

## Older Purple-lib

Purple-lib r40 and earlier ignore `rows` and refuse `PURPLELIB_ANY_ROW` as a row that doesn't exist.
They refuse a page with a `row_count` of 0 or more than 255. Register such pages only when the table's
`version` is 6 or more.

Reference: [`rows`](../callbacks/page.md#rows), [`PurpleLibOptions`](../records/options.md),
[Limits](../reference/limits.md), [When callbacks run](../reference/threads.md)
