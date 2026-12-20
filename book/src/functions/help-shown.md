# help_shown

<!-- check: copy -->
```cpp
bool (*help_shown)(const PurpleLibOptions *options);   // api->help_shown, purplelib_help_shown
```

<!-- check: copy -->
```rust
pub fn help_shown(api: &Api, options: &Options) -> bool   // purplelib.rs
```

Tells you whether your page's own help screen, the one [`add_set_help`](add-set-help.md) fills,
is open over the Options window.

Used in: [The page's own help](../manual/page-help.md), [A preview beside the page](../manual/preview.md).

## Parameters

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `options` | `const PurpleLibOptions *` | `&Options` | The page to ask about. Pass the same address you gave [`add_options`](add-options.md). |

## Returns

`true` while the page's help is open. It turns `false` in Purple-lib's first update after the help
closes.

## When to call

Any time, from any thread. Use it together with [`options_shown`](options-shown.md): that one
stays `true` under the help, so a preview beside your page should check both.

## Availability

This entry exists from API version 4, Purple-lib r19. A version 3 table (Purple-lib r17 and r18)
ends before it, so reading it there reads past the table. If your mod also supports version 3, call
it only when `version` is 4 or more. In Rust, `keep` takes version 6 and later only, so a table it
returns always has the entry.

## Example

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
