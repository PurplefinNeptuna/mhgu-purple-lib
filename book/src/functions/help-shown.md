# help_shown

```c
bool (*help_shown)(const PurpleLibOptions *options);   /* api->help_shown, API version 4 */
```

Tells you whether your page's own help screen, the one [`add_set_help`](add-set-help.md) fills,
is open over the Options window.

## Parameters

| Name | Type | Description |
| --- | --- | --- |
| `options` | `const PurpleLibOptions *` | The page to ask about. Pass the same address you gave [`add_options`](add-options.md). |

## Returns

`true` while the page's help is open. It turns `false` in Purple-lib's first update after the help
closes.

## When to call

Any time, from any thread. Use it together with [`options_shown`](options-shown.md): that one
stays `true` under the help, so a preview beside your page should check both.

## Availability

This entry exists from API version 4, Purple-lib r19. A version 3 table (Purple-lib r17 and r18)
ends before it, so reading it there reads past the table. If your mod also supports version 3,
call it only when `api->version` is 4 or more:

<!-- check: uses g_api OPTIONS -->
```c
static bool page_visible(void) {
    if (g_api == NULL || !g_api->options_shown(&OPTIONS)) return false;
    /* Version 3 can't tell when the help is open: treat the page as visible. */
    return g_api->version < 4 || !g_api->help_shown(&OPTIONS);
}
```

Damage Numbers does this: it registers with version 3 and hides its preview under the help only
when version 4 is available.
