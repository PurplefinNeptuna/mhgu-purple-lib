# Rows

Your `row` callback describes one row each time Purple-lib asks: its name, its help line, its kind
and how its values show. Purple-lib sets every field of the row to 0 before the call, so you fill
only the fields your row's kind uses.

1. [The four kinds](#the-four-kinds)
2. [Labels row](#labels-row)
3. [Numbers row](#numbers-row)
4. [Text row](#text-row)
5. [Action row](#action-row)
6. [Wrapping and width](#wrapping-and-width)
7. [What must stay the same](#what-must-stay-the-same)
8. [The example's rows](#the-examples-rows)

## The four kinds

| Kind | Value `v` shows | Fields to fill |
| --- | --- | --- |
| Labels (0, the default) | `labels[v]` | `labels`, `label_count` |
| Numbers | `first + v * step`, then `suffix` | `value_count`, `first`, `step`, `suffix` |
| Text | what `value_text` returns for `v` | `value_count`, and the page's `value_text` |
| Action | the label on the right, if any; no value | `labels` and `label_count` (optional), and the page's `action` |

Every row also needs a `name`. `help` is the line in the help bar while the cursor is on the row,
or null for none.

## Labels row

A fixed list of choices, such as Off/On or Low/Medium/High. A row that sets only `name`, `help`,
`labels` and `label_count` is a labels row, because its `kind` stays 0.

```cpp
const char *const LEVELS[] = {"Low", "Medium", "High"};

void strength_row(PurpleLibOptionRow *out) {
    out->name = "Strength";
    out->labels = LEVELS;
    out->label_count = 3;
}
```

```rust
static LEVELS: Labels<3> = Labels::new([c"Low", c"Medium", c"High"]);

fn strength_row(out: &mut OptionRow) {
    out.name = c"Strength".as_ptr();
    out.labels = LEVELS.as_ptr();
    out.label_count = LEVELS.count();
}
```

Every label must be set; a null label drops the page.

## Numbers row

A range of numbers. This one shows 0% to 100% in steps of 5, which makes 21 values, and stops at
both ends:

```cpp
void volume_row(PurpleLibOptionRow *out) {
    out->name = "Volume";
    out->kind = PURPLELIB_ROW_NUMBERS;
    out->value_count = 21;
    out->first = 0;
    out->step = 5;
    out->suffix = "%";
    out->flags = PURPLELIB_ROW_NO_WRAP;
}
```

```rust
fn volume_row(out: &mut OptionRow) {
    out.name = c"Volume".as_ptr();
    out.kind = ROW_NUMBERS;
    out.value_count = 21;
    out.first = 0;
    out.step = 5;
    out.suffix = c"%".as_ptr();
    out.flags = ROW_NO_WRAP;
}
```

`step` is never 0. A negative step counts down.

## Text row

Values whose text your code makes, through the page's `value_text`. Use it when the values are too
many or too varied for a list of labels. This one has the 24 Greek letters, which A shows as a
[picker list](#picker-list):

```cpp
void letter_row(PurpleLibOptionRow *out) {
    out->name = "Letter";
    out->kind = PURPLELIB_ROW_TEXT;
    out->value_count = 24;
    out->flags = PURPLELIB_ROW_LIST;
}
```

```rust
fn letter_row(out: &mut OptionRow) {
    out.name = c"Letter".as_ptr();
    out.kind = ROW_TEXT;
    out.value_count = 24;
    out.flags = ROW_LIST;
}
```

Purple-lib copies the string `value_text` returns at once. So unlike every other string, it only
has to stay valid until your next call, and a shared buffer you overwrite each time is fine.

## Action row

A row that does something when the player presses A, through the page's `action`. It has no value,
so `get` and `set` are never called for it, and Left and Right do nothing on it. The Options window
stays open, with the cursor on the row.

```cpp
const char *const OPEN_LABEL[] = {"Open"};

void window_row(PurpleLibOptionRow *out) {
    out->name = "Window";
    out->help = "Opens the example's own window.";
    out->kind = PURPLELIB_ROW_ACTION;
    out->labels = OPEN_LABEL;
    out->label_count = 1;
}
```

```rust
static OPEN_LABEL: Labels<1> = Labels::new([c"Open"]);

fn window_row(out: &mut OptionRow) {
    out.name = c"Window".as_ptr();
    out.help = c"Opens the example's own window.".as_ptr();
    out.kind = ROW_ACTION;
    out.labels = OPEN_LABEL.as_ptr();
    out.label_count = OPEN_LABEL.count();
}
```

`label_count` is 0 or 1 on an action row, and `flags` is 0 or `PURPLELIB_ROW_DISABLED`. Use the row to open your own
window, run a command such as "Restore defaults", or anything else that isn't a value. [Your own
window](own-window.md) covers the window.

## Picker list

`PURPLELIB_ROW_LIST` (`ROW_LIST` in Rust, API version 5) works on labels and text rows. A on such a
row shows its values in the same Options window, one value a row, titled with the row's name. The
cursor starts on the current value. Moving the cursor calls `set` with the value under it, so the
player sees each choice at once. A keeps the value and goes back to your page. B calls `set` with
the value from when the list opened, then goes back. Left and Right never step the row, so it
doesn't wrap.

Purple-lib r22 and earlier refuse the flag and drop your page. A mod that registers with version 4
as well sets the flag only when `version` is 5 or more.

While the list is open, the help bar shows the row's `help`. To give each value its own line, set
the page's [`value_help`](../callbacks/values.md#value_help). Purple-lib asks it for the value under
the cursor, and a null shows the row's help for that value. The example has lines for the first and
last letters only:

```cpp
{{#include ../../../examples/cpp/example.cpp:value_help}}
```

```rust
{{#include ../../../examples/rust/example.rs:value_help}}
```

## Disabled row

`PURPLELIB_ROW_DISABLED` (`ROW_DISABLED` in Rust, API version 5) works on every kind
of row. The row shows in the game's gray, the one the start menu uses for an option you can't pick.
A on it plays the game's "can't" sound and does nothing else: no editing, list, action or page.
The cursor still stops on it and the help bar shows its `help`, so use that line to say why it's
off.

Purple-lib calls `row` each time it draws the page, including right after every Left or Right. So
set the flag from your other values, and the row grays or comes back as soon as they change. The
rule can be an on/off row or any value of any row:

```cpp
// "Mode", row 0: 0 is Off. Your set callback keeps it.
static uint32_t g_mode;

// Called from your row callback: "Strength" (row 1) is gray while "Mode" is Off.
static void gray_strength(uint32_t index, PurpleLibOptionRow *out) {
    if (index == 1 && g_mode == 0) {
        out->flags |= PURPLELIB_ROW_DISABLED;
    }
}
```

```rust
// "Mode", row 0: 0 is Off. Your set callback keeps it.
static MODE: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

// Called from your row callback: "Strength" (row 1) is gray while "Mode" is Off.
fn gray_strength(index: u32, out: &mut OptionRow) {
    if index == 1 && MODE.load(core::sync::atomic::Ordering::Relaxed) == 0 {
        out.flags |= ROW_DISABLED;
    }
}
```

> [!WARNING]
> Purple-lib checks your rows right after `purplelib_on_register`, often before your mod has read its
> settings. A row that is gray at that check and later opens a list has changed shape, so Purple-lib
> draws it blank for the rest of the run. Keep `PURPLELIB_ROW_LIST` on the row while it is gray, and
> add or remove only `PURPLELIB_ROW_DISABLED` (see [What must stay the same](#what-must-stay-the-same)).

```cpp
// "Skin", row 2: a list, gray until a skin is picked.
static bool g_skin_picked;

// Called from your row callback.
static void list_while_gray(uint32_t index, PurpleLibOptionRow *out) {
    if (index == 2) {
        out->flags = PURPLELIB_ROW_LIST;
        if (!g_skin_picked) {
            out->flags |= PURPLELIB_ROW_DISABLED;
        }
    }
}
```

```rust
// "Skin", row 2: a list, gray until a skin is picked.
static SKIN_PICKED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

// Called from your row callback.
fn list_while_gray(index: u32, out: &mut OptionRow) {
    if index == 2 {
        out.flags = ROW_LIST;
        if !SKIN_PICKED.load(core::sync::atomic::Ordering::Relaxed) {
            out.flags |= ROW_DISABLED;
        }
    }
}
```

The example plugins gray Volume the same way while Enabled is Off (see [the example's
rows](#the-examples-rows)).

Purple-lib r22 and earlier refuse the flag and drop your page.

## Page row

`PURPLELIB_ROW_PAGE` (`ROW_PAGE` in Rust, API version 5) opens another page, which comes back to
this row with B. [Pages inside pages](pages.md) covers the row and the page it opens.

## Wrapping and width

By default a row wraps around: Left on the first value goes to the last, and Right on the last
goes to the first. With `PURPLELIB_ROW_NO_WRAP` (`ROW_NO_WRAP` in Rust) the row stops at both
ends and hides the arrow there, as the game does with its own rows.

A number with its suffix, or a `value_text` string, is cut at 63 bytes. Keep any value to about 11
columns, a Chinese character counting as two. The game's own values are never wider than that, in
any language.

## What must stay the same

Right after `purplelib_on_register` returns, Purple-lib asks for every row once and checks it.
After that, each row's kind, its label or value count, whether it wraps and whether it has a list
must stay the same for the rest of the run. A row that later comes back different is drawn blank.
The name, the help line, the labels and `PURPLELIB_ROW_DISABLED` may change, for example with the
game's language or another row's value.

Every string except `value_text`'s must stay valid for as long as the game runs, because the
game's interface keeps the pointer. String literals and static arrays do. Strings are UTF-8.

## The example's rows

The example plugins fill all six rows in one callback. Only the first row has French; the
[Languages](languages.md) chapter explains `language`.

```cpp
{{#include ../../../examples/cpp/example.cpp:settings}}

{{#include ../../../examples/cpp/example.cpp:labels}}

{{#include ../../../examples/cpp/example.cpp:row}}

{{#include ../../../examples/cpp/example.cpp:value_text}}
```

```rust
{{#include ../../../examples/rust/example.rs:settings}}

{{#include ../../../examples/rust/example.rs:labels}}

{{#include ../../../examples/rust/example.rs:row}}

{{#include ../../../examples/rust/example.rs:value_text}}
```

Reference: [`PurpleLibOptionRow`](../records/option-row.md), [`row`](../callbacks/page.md#row),
[`value_text`](../callbacks/values.md#value_text), [`action`](../callbacks/page.md#action),
[Limits](../reference/limits.md)
