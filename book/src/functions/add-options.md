# add_options

```c
bool (*add_options)(const PurpleLibOptions *options);   /* api->add_options */
```

Adds one page to Mod Options. The page's settings, their names and how they are shown all come
from the callbacks in `options`.

## Parameters

| Name | Type | Description |
| --- | --- | --- |
| `options` | `const PurpleLibOptions *` | Your page: its size, context, row count and callbacks. See [PurpleLibOptions](../records/options.md). |

## Returns

`true` when Purple-lib accepted the page, `false` when it refused it. It refuses when:

- `options` is `NULL` or not aligned to 4 bytes;
- `size` is smaller than `sizeof(PurpleLibOptions)` in this header (40 on the Switch);
- `title`, `row`, `get` or `set` is `NULL`;
- `row_count` is outside 1 to 255;
- 128 pages are already registered, counting every mod;
- registration has closed (you called it outside `purplelib_on_register`);
- a page was already added from the same `options` address.

## When to call

Only inside [`purplelib_on_register`](on-register.md).

## Notes

Purple-lib copies the record, but it also uses its address to tell your pages apart. Keep each
page's `PurpleLibOptions` at an address that doesn't change, such as a `static` or global, and
pass that same address to [`add_set_help`](add-set-help.md), [`options_shown`](options-shown.md),
[`options_row`](options-row.md) and [`help_shown`](help-shown.md). A mod can add several pages,
each with its own record.

Purple-lib checks the page again right after `purplelib_on_register` returns, by calling your
`title` and every `row` once. It drops the page, with a warning in its log, when:

- `title` returns `NULL`;
- `row` returns `false` or describes a row that breaks the rules in
  [PurpleLibOptionRow](../records/option-row.md);
- one of a labels row's labels is `NULL`;
- a text row has no `value_text`, or `value_text` returns `NULL` for the row's first or last value;
- an action row has no `action`.

After that check, each row's kind, its label or value count and whether it wraps must stay the
same for the rest of the run. A row that later comes back different is drawn blank.

## Example

<!-- check: uses title row get set closed -->
```c
static const PurpleLibOptions OPTIONS = {
    .size = sizeof(PurpleLibOptions),
    .context = NULL,
    .title = title,
    .row_count = 3,
    .row = row,
    .get = get,
    .set = set,
    .closed = closed,      /* optional */
    .value_text = NULL,    /* needed only for text rows */
    .action = NULL,        /* needed only for action rows */
};

void purplelib_on_register(const PurpleLibApi *api) {
    if (api == NULL || api->version < PURPLELIB_API_VERSION) return;
    if (!api->add_options(&OPTIONS)) {
        /* Refused: log it. Your mod keeps working with its own settings file. */
    }
}
```
