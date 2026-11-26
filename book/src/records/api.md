# PurpleLibApi

```cpp
typedef struct {
    uint32_t version;
    bool (*add_options)(const PurpleLibOptions *options);
    bool (*add_help)(const PurpleLibHelp *help);
    void (*hold_input)(void);
    bool (*options_shown)(const PurpleLibOptions *options);
    int32_t (*options_row)(const PurpleLibOptions *options);
    bool (*add_set_help)(const PurpleLibOptions *options, const PurpleLibHelp *help);
    bool (*help_shown)(const PurpleLibOptions *options);
} PurpleLibApi;
```

<!-- check: copy -->
```rust
#[repr(C)]
pub struct Api {
    pub version: u32,
    pub add_options: extern "C" fn(*const Options) -> bool,
    pub add_help: extern "C" fn(*const Help) -> bool,
    pub hold_input: extern "C" fn(),
    pub options_shown: extern "C" fn(*const Options) -> bool,
    pub options_row: extern "C" fn(*const Options) -> i32,
    pub add_set_help: extern "C" fn(*const Options, *const Help) -> bool,
    pub help_shown: extern "C" fn(*const Options) -> bool,
}
```

The table of functions Purple-lib hands your plugin through
[`purplelib_on_register`](../functions/on-register.md). It stays valid for as long as the game
runs, so keep the pointer. It is 32 bytes on the Switch.

In Rust, call the safe functions in `purplelib.rs` instead of the fields: `add_options(api,
&OPTIONS)` calls `api.add_options`.

## Functions

| Function | C++ returns | Rust returns | What it does |
| --- | --- | --- | --- |
| [`add_options`](../functions/add-options.md) | `bool` | `bool` | Adds a Mod Options page. |
| [`add_set_help`](../functions/add-set-help.md) | `bool` | `bool` | Adds a topic to a page's own help. |
| [`add_help`](../functions/add-help.md) | `bool` | `bool` | Adds a topic to one of the game's help screens. |
| [`hold_input`](../functions/hold-input.md) | nothing | nothing | Keeps the controller away from the game while your window is open. |
| [`options_shown`](../functions/options-shown.md) | `bool` | `bool` | Whether your page is on screen. |
| [`options_row`](../functions/options-row.md) | `int32_t` | `Option<u32>` | The cursor's row on your page. |
| [`help_shown`](../functions/help-shown.md) | `bool` | `bool` | Whether your page's own help is open. Version 4 only. |

`version` is the installed Purple-lib's API version: 3 for r17 and r18, 4 for r19 to r22, and 5 from
r34.

## Names

Each entry is also a function Purple-lib exports, named `purplelib_` and the entry's name:
`api->add_options` is `purplelib_add_options`. `version` is what `purplelib_api_version` returns.
Call them through the table, which works without linking against Purple-lib.

A later API version only adds entries at the end of the table, so these keep their places.
