# Lists that change

A page's number of rows is either fixed or counted each time the page opens. Use a fixed number for
ordinary settings, and count the rows for a list that grows or shrinks, such as saved sets.

1. [Fixed or counted](#fixed-or-counted)
2. [A list of saved sets](#a-list-of-saved-sets)
3. [What can change, and when](#what-can-change-and-when)
4. [Empty pages and broken rows](#empty-pages-and-broken-rows)
5. [One page for every row](#one-page-for-every-row)
6. [Older Purple-lib](#older-purple-lib)

## Fixed or counted

The two pages below differ in one field. `FIXED` gives a number in `row_count`. `COUNTED` gives a
function in `rows`, and Purple-lib calls it each time the player opens the page.

<!-- check: uses title row get set -->
```cpp
// Always 3 rows.
const PurpleLibOptions FIXED = {
    .size = sizeof(PurpleLibOptions),
    .title = title,
    .row_count = 3,
    .row = row,
    .get = get,
    .set = set,
};

// As many rows as `count_rows` returns.
uint32_t g_row_count = 3;
uint32_t count_rows(void *, uint32_t) { return g_row_count; }

const PurpleLibOptions COUNTED = {
    .size = sizeof(PurpleLibOptions),
    .title = title,
    .row = row,
    .get = get,
    .set = set,
    .rows = count_rows,
};
```

```rust
use core::sync::atomic::{AtomicU32, Ordering};

// The fields these pages leave out.
const UNUSED: Options = Options {
    size: core::mem::size_of::<Options>() as u32,
    context: core::ptr::null_mut(),
    title: None,
    row_count: 0,
    row: None,
    get: None,
    set: None,
    closed: None,
    value_text: None,
    action: None,
    value_help: None,
    parent: core::ptr::null(),
    parent_row: 0,
    rows: None,
};

// Always 3 rows.
static FIXED: Options = Options {
    title: Some(title),
    row_count: 3,
    row: Some(row),
    get: Some(get),
    set: Some(set),
    ..UNUSED
};

// As many rows as `count_rows` returns.
static ROW_COUNT: AtomicU32 = AtomicU32::new(3);
extern "C" fn count_rows(_: *mut c_void, _: u32) -> u32 {
    ROW_COUNT.load(Ordering::Relaxed)
}

static COUNTED: Options = Options {
    title: Some(title),
    row: Some(row),
    get: Some(get),
    set: Some(set),
    rows: Some(count_rows),
    ..UNUSED
};
```

`title`, `row`, `get` and `set` work the same on both pages. Both hold 0 to 65535 rows.

| | Fixed | Counted |
| --- | --- | --- |
| Field | `row_count` | `rows`; `row_count` is ignored |
| Number of rows | The same until the game closes | Can differ each time the page opens |
| A broken row at the start of the game | The whole page is left out | Not checked until the page opens |
| API version | Any | 6, Purple-lib r43 or later |

The C++ code names its fields, as in `.title = title`, and keeps them in the record's order. Fields
left out are 0 or null. This needs C++20, or GCC or Clang with C++17. `-Wextra` warns about the
missing fields, and `-Wno-missing-field-initializers` turns that off.

## A list of saved sets

This page has one Off/On row for each saved set. When your mod saves another set, it raises the
count, and the page has one more row the next time it opens.

```cpp
struct Saved {
    char name[32];
    uint32_t enabled;
};
Saved g_saved[100];
uint32_t g_saved_count;
const char *const OFF_ON[] = {"Off", "On"};

const char *sets_title(void *, uint32_t) { return "Saved sets"; }
uint32_t sets_rows(void *, uint32_t) { return g_saved_count; }
bool sets_row(void *, uint32_t, uint32_t index, PurpleLibOptionRow *out) {
    if (index >= g_saved_count) return false;
    out->name = g_saved[index].name;
    out->labels = OFF_ON;
    out->label_count = 2;
    return true;
}
uint32_t sets_get(void *, uint32_t index) { return g_saved[index].enabled; }
void sets_set(void *, uint32_t index, uint32_t value) { g_saved[index].enabled = value; }

const PurpleLibOptions SETS = {
    .size = sizeof(PurpleLibOptions),
    .title = sets_title,
    .row = sets_row,
    .get = sets_get,
    .set = sets_set,
    .rows = sets_rows,
};
```

```rust
static NAMES: [&CStr; 3] = [c"Great Sword", c"Bow", c"Hammer"];
static ENABLED: [AtomicU32; 3] = [const { AtomicU32::new(1) }; 3];
// Never more than the arrays hold.
static SAVED_COUNT: AtomicU32 = AtomicU32::new(0);
static OFF_ON: Labels<2> = Labels::new([c"Off", c"On"]);

extern "C" fn sets_title(_: *mut c_void, _: u32) -> *const c_char {
    c"Saved sets".as_ptr()
}
extern "C" fn sets_rows(_: *mut c_void, _: u32) -> u32 {
    SAVED_COUNT.load(Ordering::Relaxed)
}
extern "C" fn sets_row(_: *mut c_void, _: u32, index: u32, out: *mut OptionRow) -> bool {
    // SAFETY: Purple-lib passes a writable, zeroed row.
    let Some(out) = (unsafe { out.as_mut() }) else { return false };
    let Some(name) = NAMES.get(index as usize) else { return false };
    out.name = name.as_ptr();
    out.labels = OFF_ON.as_ptr();
    out.label_count = OFF_ON.count();
    true
}
extern "C" fn sets_get(_: *mut c_void, index: u32) -> u32 {
    ENABLED[index as usize].load(Ordering::Relaxed)
}
extern "C" fn sets_set(_: *mut c_void, index: u32, value: u32) {
    ENABLED[index as usize].store(value, Ordering::Relaxed);
}

static SETS: Options = Options {
    title: Some(sets_title),
    row: Some(sets_row),
    get: Some(sets_get),
    set: Some(sets_set),
    rows: Some(sets_rows),
    ..UNUSED
};
```

## What can change, and when

Purple-lib asks for the number of rows, and checks each row, as the page opens. This table is for a
counted page:

| | While the page is open | The next time it opens |
| --- | --- | --- |
| A row's value | Yes | Yes |
| A row's name, help line, value texts and disabled flag | Yes | Yes |
| How many values a row has | No, the row goes blank | Yes |
| A row's kind | No, the row goes blank | Yes |
| The number of rows | No | Yes |

Going back with B from a page inside it doesn't count as opening it, so Purple-lib doesn't call `rows`
then.

Free or overwrite the page's old strings only inside `rows`. Until then the page still uses them.

## Empty pages and broken rows

A page with 0 rows shows one gray row, "Empty", in the game's language. A fixed page with a `row_count`
of 0 does the same.

A page with more than 65535 rows also shows "Empty", with a warning in the log. On a counted page, a
row that breaks a rule is drawn blank and logged, and the other rows still work.

## One page for every row

Pages can't be added after `purplelib_on_register`, so a new set can't bring a new page with it. Add
one shared page instead, and let it show whichever set the player picked.

First, make the list's rows page rows. This `row` replaces `sets_row` in `SETS`:

```cpp
bool sets_page_row(void *, uint32_t, uint32_t index, PurpleLibOptionRow *out) {
    if (index >= g_saved_count) return false;
    out->name = g_saved[index].name;
    out->kind = PURPLELIB_ROW_PAGE;
    return true;
}
```

```rust
extern "C" fn sets_page_row(_: *mut c_void, _: u32, index: u32, out: *mut OptionRow) -> bool {
    // SAFETY: Purple-lib passes a writable, zeroed row.
    let Some(out) = (unsafe { out.as_mut() }) else { return false };
    let Some(name) = NAMES.get(index as usize) else { return false };
    out.name = name.as_ptr();
    out.kind = ROW_PAGE;
    true
}
```

Then add the shared page. `PURPLELIB_ANY_ROW` (`ANY_ROW` in Rust) as its `parent_row` opens it from
every page row of `SETS`. Its `rows` gets the row the player pressed, so keep that number and use it
in the other callbacks:

```cpp
uint32_t g_picked;

uint32_t one_rows(void *, uint32_t from_row) {
    g_picked = from_row;
    return 1;
}
const char *one_title(void *, uint32_t) { return g_saved[g_picked].name; }
bool one_row(void *, uint32_t, uint32_t index, PurpleLibOptionRow *out) {
    if (index != 0) return false;
    out->name = "Enabled";
    out->labels = OFF_ON;
    out->label_count = 2;
    return true;
}
uint32_t one_get(void *, uint32_t) { return g_saved[g_picked].enabled; }
void one_set(void *, uint32_t, uint32_t value) { g_saved[g_picked].enabled = value; }

const PurpleLibOptions ONE_SET = {
    .size = sizeof(PurpleLibOptions),
    .title = one_title,
    .row = one_row,
    .get = one_get,
    .set = one_set,
    .parent = &SETS,
    .parent_row = PURPLELIB_ANY_ROW,
    .rows = one_rows,
};
```

```rust
static PICKED: AtomicU32 = AtomicU32::new(0);

fn picked() -> usize {
    PICKED.load(Ordering::Relaxed) as usize
}
extern "C" fn one_rows(_: *mut c_void, from_row: u32) -> u32 {
    PICKED.store(from_row, Ordering::Relaxed);
    1
}
extern "C" fn one_title(_: *mut c_void, _: u32) -> *const c_char {
    NAMES[picked()].as_ptr()
}
extern "C" fn one_row(_: *mut c_void, _: u32, index: u32, out: *mut OptionRow) -> bool {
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
extern "C" fn one_get(_: *mut c_void, _: u32) -> u32 {
    ENABLED[picked()].load(Ordering::Relaxed)
}
extern "C" fn one_set(_: *mut c_void, _: u32, value: u32) {
    ENABLED[picked()].store(value, Ordering::Relaxed);
}

static ONE_SET: Options = Options {
    title: Some(one_title),
    row: Some(one_row),
    get: Some(one_get),
    set: Some(one_set),
    parent: &SETS,
    parent_row: ANY_ROW,
    rows: Some(one_rows),
    ..UNUSED
};
```

- Purple-lib calls `title` once at the start of the game, before the player has picked a row. It must
  return a string then too.
- A page can have one shared page. A second one is left out.
- A page whose `parent_row` is an exact number wins over the shared page on that row.
- `closed` runs once after the window closes, even when the player changed several sets. Save all of
  them there.

## Older Purple-lib

Purple-lib r40 and earlier ignore `rows`. They refuse `PURPLELIB_ANY_ROW`, and a page with a `row_count`
of 0 or more than 255. Register such pages only when the table's `version` is 6 or more.

Reference: [`rows`](../callbacks/page.md#rows), [`PurpleLibOptions`](../records/options.md),
[Limits](../reference/limits.md), [When callbacks run](../reference/threads.md)
