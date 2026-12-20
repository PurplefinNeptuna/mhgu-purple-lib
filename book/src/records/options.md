# PurpleLibOptions

```cpp
typedef struct PurpleLibOptions {
    uint32_t size;
    void *context;
    const char *(*title)(void *context, uint32_t language);
    uint32_t row_count;
    bool (*row)(void *context, uint32_t language, uint32_t index, PurpleLibOptionRow *out);
    uint32_t (*get)(void *context, uint32_t index);
    void (*set)(void *context, uint32_t index, uint32_t value);
    void (*closed)(void *context);
    const char *(*value_text)(void *context, uint32_t language, uint32_t index, uint32_t value);
    void (*action)(void *context, uint32_t index);
    const char *(*value_help)(void *context, uint32_t language, uint32_t index, uint32_t value);
    const struct PurpleLibOptions *parent;
    uint32_t parent_row;
    uint32_t (*rows)(void *context, uint32_t from_row);
} PurpleLibOptions;
```

<!-- check: copy -->
```rust
#[repr(C)]
pub struct Options {
    pub size: u32,
    pub context: *mut c_void,
    pub title: Option<extern "C" fn(*mut c_void, u32) -> *const c_char>,
    pub row_count: u32,
    pub row: Option<extern "C" fn(*mut c_void, u32, u32, *mut OptionRow) -> bool>,
    pub get: Option<extern "C" fn(*mut c_void, u32) -> u32>,
    pub set: Option<extern "C" fn(*mut c_void, u32, u32)>,
    pub closed: Option<extern "C" fn(*mut c_void)>,
    pub value_text: Option<extern "C" fn(*mut c_void, u32, u32, u32) -> *const c_char>,
    pub action: Option<extern "C" fn(*mut c_void, u32)>,
    pub value_help: Option<extern "C" fn(*mut c_void, u32, u32, u32) -> *const c_char>,
    pub parent: *const Options,
    pub parent_row: u32,
    pub rows: Option<extern "C" fn(*mut c_void, u32) -> u32>,
}
```

One Mod Options page, passed to [`add_options`](../functions/add-options.md). It is 56 bytes on the
Switch. A plugin built for version 5 sends the first 52, and one built for version 4 or earlier 40.

| Field | Required | Description |
| --- | --- | --- |
| `size` | Yes | `sizeof(PurpleLibOptions)`, or `size_of::<Options>()` in Rust. |
| `context` | No | Any pointer. Purple-lib passes it back to every callback and never reads it. |
| `title` | Yes | [title](../callbacks/page.md#title): the page's name. |
| `row_count` | Yes | How many rows the page has, 0 to 65535. Ignored when `rows` is set. |
| `row` | Yes | [row](../callbacks/page.md#row): describes one row. |
| `get` | Yes | [get](../callbacks/page.md#get): a row's current value. |
| `set` | Yes | [set](../callbacks/page.md#set): applies a new value. |
| `closed` | No | [closed](../callbacks/page.md#closed): the window closed after a change. |
| `value_text` | For text rows | [value_text](../callbacks/values.md#value_text): the text of one value. |
| `action` | For action rows | [action](../callbacks/page.md#action): A was pressed on an action row. |
| `value_help` | No | [value_help](../callbacks/values.md#value_help): the help line of one value in an open picker list. Version 5. |
| `parent` | No | The record of the page this page opens from, or null for a page in the Mod Options list. Version 5. |
| `parent_row` | With `parent` | The index of the page row in `parent` that opens this page. Version 5. `PURPLELIB_ANY_ROW` (`ANY_ROW` in Rust) opens it from every page row no other page names. Version 6. |
| `rows` | No | [rows](../callbacks/page.md#rows): how many rows the page has now. Version 6. |

## Keep it at one address

Purple-lib copies the record, but it uses the record's address to know which page you mean in
[`add_set_help`](../functions/add-set-help.md), [`options_shown`](../functions/options-shown.md),
[`options_row`](../functions/options-row.md) and [`help_shown`](../functions/help-shown.md).
Declare it `static` or global, never on the stack, and pass the same address every time. Each page
needs its own record: a second `add_options` with the same address is refused.

In Rust, `Options` may live in a `static`, and `add_options` and `add_set_help` take only a
`&'static Options`.

## Newer versions

Purple-lib reads the record by its `size`. If a later version adds fields at the end, a record
built with this header is shorter, and Purple-lib treats the missing fields as 0 or null. Any such
field is optional, so your plugin keeps working.
