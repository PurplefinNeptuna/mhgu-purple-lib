# PurpleLibOptionRow

```cpp
typedef struct {
    const char *name;
    const char *help;
    const char *const *labels;
    uint32_t label_count;
    uint32_t kind;
    uint32_t value_count;
    int32_t first;
    int32_t step;
    const char *suffix;
    uint32_t flags;
} PurpleLibOptionRow;
```

<!-- check: copy -->
```rust
#[repr(C)]
pub struct OptionRow {
    pub name: *const c_char,
    pub help: *const c_char,
    pub labels: *const *const c_char,
    pub label_count: u32,
    pub kind: u32,
    pub value_count: u32,
    pub first: i32,
    pub step: i32,
    pub suffix: *const c_char,
    pub flags: u32,
}
```

One row of a page, filled by your [`row`](../callbacks/page.md#row) callback. Purple-lib sets every
field to 0 before each call, so you only fill the fields your row's kind uses.

| Field | C++ | Rust | Used by | Description |
| --- | --- | --- | --- | --- |
| `name` | `const char *` | `*const c_char` | Every row | The row's name, on the left. Required. |
| `help` | `const char *` | `*const c_char` | Every row | The line in the help bar while the cursor is on the row, or null for none. |
| `labels` | `const char *const *` | `*const *const c_char` | Labels, action, page | Labels row: one string for each value, none of them null. Action or page row: one string shown on the right, such as "Open", or null when `label_count` is 0. |
| `label_count` | `uint32_t` | `u32` | Labels, action, page | Labels row: 2 to 65535. Action or page row: 0 or 1. |
| `kind` | `uint32_t` | `u32` | Every row | Labels (0, the default), numbers, text, action or page. See [Row kinds](#row-kinds). |
| `value_count` | `uint32_t` | `u32` | Numbers, text | How many values the row has, 2 to 65535. |
| `first` | `int32_t` | `i32` | Numbers | The number shown for value 0. |
| `step` | `int32_t` | `i32` | Numbers | Added for each value. Not 0; a negative step counts down. |
| `suffix` | `const char *` | `*const c_char` | Numbers | Text after the number, such as "%", or null. |
| `flags` | `uint32_t` | `u32` | Any | `PURPLELIB_ROW_NO_WRAP` (`ROW_NO_WRAP` in Rust), `PURPLELIB_ROW_LIST` (`ROW_LIST`, labels and text rows) and `PURPLELIB_ROW_DISABLED` (`ROW_DISABLED`, any row), any of them, or 0. An action or page row takes only `PURPLELIB_ROW_DISABLED`. |

Every string must stay valid for as long as the game runs. Purple-lib refuses a row with any other
`kind`, with a flag bit other than these three, or with `PURPLELIB_ROW_LIST` on a numbers row, and
drops the page it belongs to. Purple-lib r22 and earlier know only `PURPLELIB_ROW_NO_WRAP`, and r31
and earlier don't know `PURPLELIB_ROW_DISABLED`.
In Rust, a [`Labels`](index.md) static fills `labels` and `label_count`.

## Row kinds

| Kind | C++ | Rust | Value `v` shows | Fields to fill |
| --- | --- | --- | --- | --- |
| 0 | `PURPLELIB_ROW_LABELS` | `ROW_LABELS` | `labels[v]` | `labels`, `label_count` |
| 1 | `PURPLELIB_ROW_NUMBERS` | `ROW_NUMBERS` | `first + v * step`, then `suffix` | `value_count`, `first`, `step`, `suffix` |
| 2 | `PURPLELIB_ROW_TEXT` | `ROW_TEXT` | what `value_text` returns for `v` | `value_count`, and the page's `value_text` |
| 3 | `PURPLELIB_ROW_ACTION` | `ROW_ACTION` | the label on the right, if any; no value | `labels` and `label_count` (optional), and the page's `action` |
| 4 | `PURPLELIB_ROW_PAGE` | `ROW_PAGE` | the label on the right, if any; no value | `labels` and `label_count` (optional), and a page whose `parent` names this row |

An action or page row has no value, so `get` and `set` are never called for it, and Left and Right
do nothing on it. A page row (version 5) opens another page: [Pages inside
pages](../manual/pages.md). [Rows](../manual/rows.md) fills one row of each kind.

## Wrapping

By default a row wraps around: Left on the first value goes to the last, and Right on the last
goes to the first. With `PURPLELIB_ROW_NO_WRAP` the row stops at both ends and hides the arrow
there, as the game does with its own rows.

## Picker list

With `PURPLELIB_ROW_LIST` (API version 5), A shows the row's values as a list in the same window,
and A on one sets it. B goes back unchanged. Left and Right never step the row. [Picker
list](../manual/rows.md#picker-list) has the details.

## Disabled

With `PURPLELIB_ROW_DISABLED` (API version 5, Purple-lib r32), the row shows in the game's gray and
A on it plays the game's "can't" sound and does nothing else. It's the one flag that may change
from call to call. [Disabled row](../manual/rows.md#disabled-row) has the details.

## Value width

A number with its suffix, or `value_text`'s string, is cut at 63 bytes. Keep any value to about
11 columns, a Chinese character counting as two: the game's own values are never wider than that,
in any language.
