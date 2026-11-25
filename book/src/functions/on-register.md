# purplelib_on_register

<!-- check: copy -->
```cpp
void purplelib_on_register(const PurpleLibApi *api);
```

<!-- check: copy -->
```rust
pub unsafe extern "C" fn purplelib_on_register(api: *const Api)   // you write this
```

You write and export this function. Purple-lib calls it once at start and hands it its table of
functions. It is the only place where you can register pages and help topics.

Used in: [Getting started](../manual/getting-started.md).

## Parameters

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `api` | `const PurpleLibApi *` | `*const Api` | Purple-lib's table. See [PurpleLibApi](../records/api.md). |

## When it is called

Once, from Purple-lib's first `forge_onUpdate`. Forge runs every plugin's `forge_onInit` before any
`forge_onUpdate`. So whatever your `forge_onInit` set up is ready, in any load order.

Registration closes when the call returns. A call to `add_options`, `add_help` or `add_set_help`
after that returns false.

Purple-lib looks the name up in your plugin's symbol table, so the function must be exported. In
C++, add it to your export list beside `forge_onInit`; the header declares it `extern "C"`. In
Rust, `#[unsafe(no_mangle)] pub unsafe extern "C"` exports it.

## What to do in it

1. Check `version`. Register only when it is at least `PURPLELIB_API_VERSION`, 5 for this book. A
   later version is fine. In Rust, `keep` does this check.
2. Keep the table if you will call [`hold_input`](hold-input.md),
   [`options_shown`](options-shown.md), [`options_row`](options-row.md) or
   [`help_shown`](help-shown.md) later. In Rust, `keep` keeps it, and `api()` returns it.
3. Register: [`add_options`](add-options.md) for your page, then
   [`add_set_help`](add-set-help.md) for the page's own help, and [`add_help`](add-help.md) for
   topics in the game's help screens.
4. Check what each one returns and log the result, so a refusal shows up in your log.

<!-- check: copy -->
```rust
pub unsafe fn keep(api: *const Api) -> Option<&'static Api>   // purplelib.rs
```

`keep` returns the table when its version is 4 or later, and `None` for null or an older
Purple-lib.

## Notes

The table stays valid for as long as the game runs, so you may keep the pointer.

If your second `forge_onUpdate` comes and this function hasn't been called, Purple-lib is missing,
older than r17, or refused to start. In the last case its log says why.

## Example

<!-- check: uses OPTIONS -->
```cpp
extern const PurpleLibHelp HELP;
extern const PurpleLibHelp PAGE_HELP;
const PurpleLibApi *g_api = nullptr;

extern "C" void purplelib_on_register(const PurpleLibApi *api) {
    // Purple-lib is too old for this header: keep working without it.
    if (!api || api->version < PURPLELIB_API_VERSION) return;
    g_api = api;
    const bool page = api->add_options(&OPTIONS);
    const bool page_help = page && api->add_set_help(&OPTIONS, &PAGE_HELP);
    const bool topic = api->add_help(&HELP);
    if (!page_help || !topic) {
        // Log which record was refused, with forge_log_warn.
    }
}
```

```rust
/// # Safety
/// `api` is null or Purple-lib's table.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn purplelib_on_register(api: *const Api) {
    // Purple-lib is too old for this module: keep working without it.
    // SAFETY: the caller's contract.
    let Some(api) = (unsafe { keep(api) }) else { return };
    let page = add_options(api, &OPTIONS);
    let page_help = page && add_set_help(api, &OPTIONS, &PAGE_HELP);
    let topic = add_help(api, &HELP);
    if !page_help || !topic {
        // Log which record was refused, with forge-rs's log macros.
    }
}
```
