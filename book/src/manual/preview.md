# A preview beside the page

Your plugin can draw something beside its page while the player changes settings, such as a live
preview. Three calls tell you when to draw it and what to show.

1. [When to draw](#when-to-draw)
2. [The row under the cursor](#the-row-under-the-cursor)
3. [Supporting Purple-lib r17 and r18](#supporting-purple-lib-r17-and-r18)

## When to draw

- [`options_shown`](../functions/options-shown.md) is true from the moment the player opens your
  page until B goes back to the list or the window closes.
- [`help_shown`](../functions/help-shown.md) is true while your page's own help covers it.
  `options_shown` stays true then, because the window still shows your page underneath.
- [`options_row`](../functions/options-row.md) is the row under the cursor, counted from 0, while
  the page is shown.

So draw while `options_shown` is true and `help_shown` is false. Ask every frame from your
`forge_onImGuiFreeRender`, and stop drawing as soon as the answer changes: the player has switched
to another mod's page or closed the window.

## The row under the cursor

The example asks all three in one function:

<!-- check: uses g_api OPTIONS -->
```cpp
{{#include ../../../examples/cpp/example.cpp:preview}}

extern "C" void forge_onImGuiFreeRender() {
    const int32_t cursor = preview_row();
    if (cursor == 2) {
        // The cursor is on Volume: draw a volume meter beside the window.
    }
}
```

```rust
{{#include ../../../examples/rust/example.rs:preview}}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn forge_onImGuiFreeRender() {
    if preview_row() == Some(2) {
        // The cursor is on Volume: draw a volume meter beside the window.
    }
}
```

`set` has applied each change by the next frame, so a preview that reads your settings always
matches the page.

A preview only draws and takes no input. So don't call `hold_input` for it, and give its ImGui
window the `NoInputs` and `NoFocusOnAppearing` flags, so it never takes ImGui's focus or input.

## Supporting Purple-lib r17 and r18

Those versions pass a version 3 table, which ends before `help_shown`. Reading that entry there
reads past the table. To support them, register when `version` is 3 or more, and call `help_shown`
only when it is 4 or more:

<!-- check: uses OPTIONS -->
```cpp
bool page_visible(const PurpleLibApi *api) {
    if (!api->options_shown(&OPTIONS)) return false;
    // Version 3 can't tell when the help is open: treat the page as visible.
    return api->version < 4 || !api->help_shown(&OPTIONS);
}
```

```rust
fn page_visible(api: &Api) -> bool {
    if !options_shown(api, &OPTIONS) {
        return false;
    }
    // Version 3 can't tell when the help is open: treat the page as visible.
    api.version < 4 || !help_shown(api, &OPTIONS)
}
```

`keep` in `purplelib.rs` takes version 6 and later only. A Rust plugin that registers with an
earlier version checks the version itself before it keeps the table.

Reference: [`options_shown`](../functions/options-shown.md), [`options_row`](../functions/options-row.md),
[`help_shown`](../functions/help-shown.md), [Versions](../reference/versions.md)
