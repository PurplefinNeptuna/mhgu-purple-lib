# options_shown

<!-- check: copy -->
```cpp
bool (*options_shown)(const PurpleLibOptions *options);   // api->options_shown, purplelib_options_shown
```

<!-- check: copy -->
```rust
pub fn options_shown(api: &Api, options: &Options) -> bool   // purplelib.rs
```

Tells you whether the Options window is showing your page right now. Use it to draw something
beside the page, such as a live preview of your settings.

Used in: [A preview beside the page](../manual/preview.md).

## Parameters

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `options` | `const PurpleLibOptions *` | `&Options` | The page to ask about. Pass the same address you gave [`add_options`](add-options.md). A mod with several pages can ask about each one. |

## Returns

`true` from the moment the player opens your page, with A on the list or on a page row, until B
goes back or the window closes for any reason. `false` at all other times. While a page opened from
yours is on screen, only that page's is `true`.

It stays `true` while your page's own help is open over it, because the window still shows your
page underneath. Check [`help_shown`](help-shown.md) as well if you want to hide your preview then.

## When to call

Every frame you might draw, usually from `forge_onImGuiFreeRender`. It can be called from any
thread.

## Notes

`set` has applied each change by the next frame, so a preview that reads your settings always
matches the page. A preview that only draws takes no input, so don't call
[`hold_input`](hold-input.md) for it.

## Example

<!-- check: uses g_api OPTIONS -->
```cpp
extern "C" void forge_onImGuiFreeRender() {
    if (g_api && g_api->options_shown(&OPTIONS) && !g_api->help_shown(&OPTIONS)) {
        // Draw the preview here.
    }
}
```

```rust
#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn forge_onImGuiFreeRender() {
    let Some(api) = api() else { return };
    if options_shown(api, &OPTIONS) && !help_shown(api, &OPTIONS) {
        // Draw the preview here.
    }
}
```
