# A Mod Options page

A page is one mod's settings in the game's Options window. You describe it with one record and a
few callbacks. Purple-lib asks the callbacks what to show and tells them what the player changed.

1. [What the player sees](#what-the-player-sees)
2. [The page record](#the-page-record)
3. [Values](#values)
4. [Saving when the window closes](#saving-when-the-window-closes)
5. [What Purple-lib calls, and when](#what-purple-lib-calls-and-when)

## What the player sees

Choosing **Options** in the start menu offers two rows: **Options**, the game's own, and **Mod
Options**. While no mod has added a page, Mod Options is grayed and its help line says so. Mod Options opens the game's Options window on a
list of the pages, one row each, named by each page's `title`. A on a row opens that page, and B
on a page goes back to the list.

A page shows eight rows at a time. Left and Right turn to the next eight rows, and Right on the
last ones goes back to the first. To change a value, the player presses A, then Left and Right,
then A to keep it or B to put it back. Holding Left or Right keeps stepping.

## The page record

`PurpleLibOptions` holds the page's row count and its callbacks. Purple-lib copies it when you add
it, and it also uses the record's address to tell your pages apart. So keep it in a `static` or a
global, never on the stack, and pass the same address every time.

The example's page has six rows. `value_text` serves its text row, `action` its action row and
`value_help` the help lines of its text row's list. A page that opens from another page's row also
fills `parent` and `parent_row`: [Pages inside pages](pages.md) shows how. A page in the Mod
Options list leaves them null and 0. `rows` is for [Lists that change](lists.md):

<!-- check: uses title row get set closed value_text action value_help -->
```cpp
// In order: size, context, title, row count, row, get, set, closed, value_text, action,
// value_help, parent, parent row, rows.
const PurpleLibOptions OPTIONS = {
    sizeof(PurpleLibOptions), nullptr, title, 6, row, get, set, closed, value_text, action, value_help, nullptr, 0,
    nullptr,
};

bool add_page(const PurpleLibApi *api) { return api->add_options(&OPTIONS); }
```

```rust
// The callbacks are the example's. add_options takes only a `&'static Options`, so the record
// can't move.
static OPTIONS: Options = Options {
    size: core::mem::size_of::<Options>() as u32,
    context: core::ptr::null_mut(),
    title: Some(title),
    row_count: 6,
    row: Some(row),
    get: Some(get),
    set: Some(set),
    closed: Some(closed),
    value_text: Some(value_text),
    action: Some(action),
    value_help: Some(value_help),
    parent: core::ptr::null(),
    parent_row: 0,
    rows: None,
};

fn add_page(api: &Api) -> bool {
    add_options(api, &OPTIONS)
}
```

`title`, `row`, `get` and `set` are required. `context` is any pointer you like: every callback
receives it back unchanged, and Purple-lib never reads it. [Rows](rows.md) shows how `row`
describes each kind of row.

## Values

Purple-lib never stores your values. It asks `get` whenever it draws a row and calls `set` when the
player changes one, so your plugin always holds the value on screen.

A value counts from 0. For a labels row it is an index into your labels. For a numbers or text row
it runs from 0 to the row's value count minus 1. Rows count from 0 too: row 0 is the first row,
and row 8 is the first of the next eight.

```cpp
{{#include ../../../examples/cpp/example.cpp:settings}}

{{#include ../../../examples/cpp/example.cpp:get_set}}
```

```rust
{{#include ../../../examples/rust/example.rs:settings}}

{{#include ../../../examples/rust/example.rs:get_set}}
```

There is no confirm step, so apply each value as soon as `set` receives it. When the player
cancels with B, `set` comes once more with the old value.

`get` and `set` run inside the game's own update. Keep them short there: store or read the value
and return, with no file access, no locks and no logging.

## Saving when the window closes

`closed` is called after the Options window closes, but only if `set` ran for your page while it
was open. It runs from Purple-lib's `forge_onUpdate`, so it may save a file. The example sets a
flag instead and saves from its own `forge_onUpdate`:

```cpp
{{#include ../../../examples/cpp/example.cpp:closed}}

extern "C" void forge_onUpdate(float) {
    if (take_save()) {
        // Write your settings file here.
    }
}
```

```rust
{{#include ../../../examples/rust/example.rs:closed}}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn forge_onUpdate(_delta: f32) {
    if take_save() {
        // Write your settings file here.
    }
}
```

## What Purple-lib calls, and when

| When | Purple-lib calls |
| --- | --- |
| Once, at start | `purplelib_on_register`, where you register |
| Right after that call | `title`, every `row`, each text row's first and last `value_text`, and each help topic's `title` and pages, once each, to check them |
| While drawing the page | `title`, `row`, `get`, and `value_text` for text rows |
| At each step while the player changes a value | `set` with the new value |
| When the player cancels a change with B | `set` again, with the old value |
| On A on an action row | `action` |
| When the window closes after at least one `set` | `closed` |

If the check right after `purplelib_on_register` fails, Purple-lib drops the page and writes a
warning in its log. [`add_options`](../functions/add-options.md) lists what it checks.

Reference: [`add_options`](../functions/add-options.md), [Page callbacks](../callbacks/page.md),
[`PurpleLibOptions`](../records/options.md), [When callbacks run](../reference/threads.md)
