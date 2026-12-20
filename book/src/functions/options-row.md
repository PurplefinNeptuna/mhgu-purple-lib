# options_row

<!-- check: copy -->
```cpp
int32_t (*options_row)(const PurpleLibOptions *options);   // api->options_row, purplelib_options_row
```

<!-- check: copy -->
```rust
pub fn options_row(api: &Api, options: &Options) -> Option<u32>   // purplelib.rs
```

Tells you which row of your page the cursor is on.

Used in: [A preview beside the page](../manual/preview.md).

## Parameters

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `options` | `const PurpleLibOptions *` | `&Options` | The page to ask about. Pass the same address you gave [`add_options`](add-options.md). |

## Returns

The index of the row under the cursor while your page is on screen. When it isn't, or the
page is empty, C++ gets `-1` and Rust gets `None`.

The index counts from 0 across all the page's rows: 0 is the first row, 8 the first of the next
eight, and so on. It matches the `index` your [`row`](../callbacks/page.md#row) callback receives.

## When to call

Any time, from any thread. It is most useful next to [`options_shown`](options-shown.md) in your
`forge_onImGuiFreeRender`.

## Example

<!-- check: uses g_api OPTIONS -->
```cpp
extern "C" void forge_onImGuiFreeRender() {
    if (!g_api) return;
    if (g_api->options_row(&OPTIONS) == 2) {
        // The cursor is on row 2, Volume: draw a volume meter beside the window.
    }
}
```

```rust
#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn forge_onImGuiFreeRender() {
    let Some(api) = api() else { return };
    if options_row(api, &OPTIONS) == Some(2) {
        // The cursor is on row 2, Volume: draw a volume meter beside the window.
    }
}
```
