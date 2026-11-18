# options_row

```c
int32_t (*options_row)(const PurpleLibOptions *options);   /* api->options_row */
```

Tells you which row of your page the cursor is on.

## Parameters

| Name | Type | Description |
| --- | --- | --- |
| `options` | `const PurpleLibOptions *` | The page to ask about. Pass the same address you gave [`add_options`](add-options.md). |

## Returns

The index of the row under the cursor while your page is on screen, or `-1` when it isn't. The
index counts from 0 across all pages of rows: 0 is the first row, 8 the first row of the second
page of rows, and so on. It matches the `index` your [`row`](../callbacks/page.md#row) callback
receives.

## When to call

Any time, from any thread. It is most useful next to [`options_shown`](options-shown.md) in your
`forge_onImGuiFreeRender`.

## Example

<!-- check: uses g_api OPTIONS -->
```c
void forge_onImGuiFreeRender(void) {
    if (g_api == NULL) return;
    int32_t row = g_api->options_row(&OPTIONS);
    if (row == 2) {
        /* The cursor is on row 2, Volume: draw a volume meter beside the window. */
    }
}
```
