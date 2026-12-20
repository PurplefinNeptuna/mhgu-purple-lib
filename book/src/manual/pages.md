# Pages inside pages

A row can open another page instead of holding a value. The page it opens is a whole page of its
own, with its own title, rows, `get`, `set`, `closed`, page help and preview. It isn't in the Mod
Options list: the player reaches it from the row, and B takes them back to that row. B on a page
from the list goes back to the list, as before. Pages go 16 deep at most, the page in the list
counting as one.

This needs API version 5, Purple-lib r34 or later.

## The page row

The row that opens the page is a page row, `PURPLELIB_ROW_PAGE` (`ROW_PAGE` in Rust). Like an
action row it has no value, so `get` and `set` are never called for it. It may show one string on
the right, such as "Open", and its `flags` stay 0. The example's sixth row is one:

```cpp
const char *const OPEN_LABEL[] = {"Open"};

void more_row(PurpleLibOptionRow *out) {
    out->name = "More";
    out->help = "Opens a second page.";
    out->kind = PURPLELIB_ROW_PAGE;
    out->labels = OPEN_LABEL;
    out->label_count = 1;
}
```

```rust
static OPEN_LABEL: Labels<1> = Labels::new([c"Open"]);

fn more_row(out: &mut OptionRow) {
    out.name = c"More".as_ptr();
    out.help = c"Opens a second page.".as_ptr();
    out.kind = ROW_PAGE;
    out.labels = OPEN_LABEL.as_ptr();
    out.label_count = OPEN_LABEL.count();
}
```

## The page it opens

The page is an ordinary `PurpleLibOptions`, with its own callbacks. Two fields of the
record link it to the row: `parent` is the record of the page holding the row, and `parent_row`
is that row's index, counting from 0. The example's second page opens from row 5 of `OPTIONS`:

<!-- check: uses OPTIONS closed -->
```cpp
volatile uint32_t g_sound = 1;
const char *const SOUND_LABELS[] = {"Off", "On"};

const char *more_title(void *, uint32_t) { return "More settings"; }
bool more_page_row(void *, uint32_t, uint32_t index, PurpleLibOptionRow *out) {
    if (index != 0) return false;
    out->name = "Sound";
    out->labels = SOUND_LABELS;
    out->label_count = 2;
    return true;
}
uint32_t more_get(void *, uint32_t) { return g_sound; }
void more_set(void *, uint32_t, uint32_t value) { g_sound = value; }

// After value_help: the parent page's record, its page row, and no `rows`.
const PurpleLibOptions OPTIONS_MORE = {
    sizeof(PurpleLibOptions), nullptr, more_title, 1, more_page_row, more_get, more_set, closed,
    nullptr, nullptr, nullptr, &OPTIONS, 5, nullptr,
};
```

```rust
static SOUND: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(1);
static SOUND_LABELS: Labels<2> = Labels::new([c"Off", c"On"]);

extern "C" fn more_title(_: *mut c_void, _: u32) -> *const c_char {
    c"More settings".as_ptr()
}
extern "C" fn more_page_row(_: *mut c_void, _: u32, index: u32, out: *mut OptionRow) -> bool {
    // SAFETY: Purple-lib passes a writable, zeroed row.
    let Some(out) = (unsafe { out.as_mut() }) else { return false };
    if index != 0 {
        return false;
    }
    out.name = c"Sound".as_ptr();
    out.labels = SOUND_LABELS.as_ptr();
    out.label_count = SOUND_LABELS.count();
    true
}
extern "C" fn more_get(_: *mut c_void, _: u32) -> u32 {
    SOUND.load(core::sync::atomic::Ordering::Relaxed)
}
extern "C" fn more_set(_: *mut c_void, _: u32, value: u32) {
    SOUND.store(value, core::sync::atomic::Ordering::Relaxed);
}

// `parent` and `parent_row`: the parent page's record and its page row.
static OPTIONS_MORE: Options = Options {
    size: core::mem::size_of::<Options>() as u32,
    context: core::ptr::null_mut(),
    title: Some(more_title),
    row_count: 1,
    row: Some(more_page_row),
    get: Some(more_get),
    set: Some(more_set),
    closed: Some(closed),
    value_text: None,
    action: None,
    value_help: None,
    parent: &OPTIONS,
    parent_row: 5,
    rows: None,
};
```

A page that opens from a page is the same again: its `parent` is that page's record. Each record
needs its own address, as every page does.

One page can also open from every page row of its parent: see [Lists that change](lists.md).

## Registering both

Add the page with [`add_options`](../functions/add-options.md), before or after its parent:
Purple-lib links the pages when registration closes. Its own help topics go through
[`add_set_help`](../functions/add-set-help.md) with its own record, as on any page.

<!-- check: uses OPTIONS -->
```cpp
extern const PurpleLibOptions OPTIONS_MORE;

bool add_pages(const PurpleLibApi *api) {
    const bool page = api->add_options(&OPTIONS);
    const bool more = api->add_options(&OPTIONS_MORE);
    return page && more;
}
```

```rust
fn add_pages(api: &Api) -> bool {
    let page = add_options(api, &OPTIONS);
    let more = add_options(api, &OPTIONS_MORE);
    page && more
}
```

## When a page is left out

`add_options` copies the record at once, so it can't know yet whether the parent exists. When
registration closes, Purple-lib leaves a page out, with a warning in its log, when:

- no registered page has its `parent` record, or that page was left out;
- the parent's row `parent_row` isn't a page row;
- an earlier-registered page already opens from that row, or is already the parent's shared page;
- it would be more than 16 pages deep;
- its parents lead back to itself.

The page row of a page left out is drawn blank and does nothing. The page that holds the row stays.

## Older Purple-lib

Purple-lib r22 and earlier don't know page rows. They refuse the row, and with it the page holding
it, and they show every child page in the Mod Options list, because they don't read `parent`. So
register page rows and child pages only when the table's `version` is 5 or more. The example
plugins register only with version 6 or later, so they need no extra check.

Reference: [`PurpleLibOptions`](../records/options.md),
[`PurpleLibOptionRow`](../records/option-row.md#row-kinds), [Limits](../reference/limits.md)
