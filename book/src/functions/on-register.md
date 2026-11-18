# purplelib_on_register

```c
void purplelib_on_register(const PurpleLibApi *api);
```

You write this function and export it from your plugin. Purple-lib calls it once at start and
passes its table of functions. This is the only place where you can register pages and help
topics.

## Parameters

| Name | Type | Description |
| --- | --- | --- |
| `api` | `const PurpleLibApi *` | Purple-lib's [table of functions](../records/api.md). It stays valid for as long as the game runs. |

## Returns

Nothing.

## When Purple-lib calls it

Purple-lib calls it once, from its first `forge_onUpdate`. Forge runs every plugin's
`forge_onInit` before any `forge_onUpdate`, so whatever your `forge_onInit` set up is ready, and the
order the plugins load in doesn't matter.

Registration closes when the call returns. A call to `add_options`, `add_help` or `add_set_help`
after that returns false.

If your plugin's second `forge_onUpdate` comes and this function still hasn't been called, then
Purple-lib is not installed, is older than r17, or refused to start. In the last case Purple-lib's
log says why.

## What to do in it

1. Check `api->version`. Register only when it is at least the version your header was built for
   (`PURPLELIB_API_VERSION`, 4 for this book). A later version is fine.
2. Keep the `api` pointer if you will call [`hold_input`](hold-input.md),
   [`options_shown`](options-shown.md), [`options_row`](options-row.md) or
   [`help_shown`](help-shown.md) later.
3. Register: [`add_options`](add-options.md) for your page, then
   [`add_set_help`](add-set-help.md) for the page's own help, and [`add_help`](add-help.md) for
   topics in the game's help screens.
4. Check what each one returns and log the result, so a refusal shows up in your log.

## Exporting it

Add `purplelib_on_register` to the symbols your linker script keeps global, next to
`forge_onInit`. In C++, declare it `extern "C"` (the header does this for you). Purple-lib looks
the name up in your plugin's symbol table, so if the name isn't exported the function is never
called.

## Example

<!-- check: uses OPTIONS PAGE_HELP HELP -->
```c
static const PurpleLibApi *g_api = NULL;

void purplelib_on_register(const PurpleLibApi *api) {
    if (api == NULL || api->version < PURPLELIB_API_VERSION) {
        /* Purple-lib is too old for this header: keep working without it. */
        return;
    }
    g_api = api;
    bool page = api->add_options(&OPTIONS);
    bool page_help = page && api->add_set_help(&OPTIONS, &PAGE_HELP);
    bool topic = api->add_help(&HELP);
    /* Log page, page_help and topic with forge_log_info / forge_log_warn. */
}
```

## Supporting Purple-lib r17 and r18

Those versions pass a version 3 table, which ends before `help_shown`. To support them, register
when `version` is 3 or more, and call `help_shown` only when `version` is 4 or more. See
[help_shown](help-shown.md).
