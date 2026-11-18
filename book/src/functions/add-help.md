# add_help

```c
bool (*add_help)(const PurpleLibHelp *help);   /* api->add_help */
```

Adds a topic to one of the game's help screens, such as the Help in the village and the hub. The
topic appears after the game's own topics and reads like them: its pages turn with Left and Right
and stop at the first and last page.

## Parameters

| Name | Type | Description |
| --- | --- | --- |
| `help` | `const PurpleLibHelp *` | The topic: which help screen, how many pages, and its callbacks. See [PurpleLibHelp](../records/help.md). |

## Returns

`true` when Purple-lib accepted the topic, `false` when it refused it. It refuses when:

- `help` is `NULL` or not aligned to 4 bytes;
- `size` is smaller than `sizeof(PurpleLibHelp)` in this header (28 on the Switch);
- `title` or `page` is `NULL`;
- `category` is outside 1 to 18 (see [Help screens](../reference/help-screens.md));
- `page_count` is outside 1 to 16;
- 255 topics are already registered, counting every mod;
- registration has closed.

## When to call

Only inside [`purplelib_on_register`](on-register.md).

## Notes

Right after [`purplelib_on_register`](on-register.md) returns, Purple-lib calls `title`, and
`page` for every page from 0 to `page_count - 1`. If any of them returns `NULL`, it drops the
topic with a warning in its log.

A help screen holds 255 topics, the game's own included. If the mods add more than fit, the extra
topics are left out at Purple-lib's first update, with a warning in its log. The topics registered
first are kept.

When `open` is set, choosing the topic closes the help and calls `open` instead of showing pages.
Use this to open your own window from the help. `page_count` and `page` are still required.

## Example

```c
static const char *topic_title(void *ctx, uint32_t language) { return "Example Mod"; }

static const char *const PAGES[] = {
    "Example Mod adds a page under\r\nOptions > Mod Options.",
    "Its settings apply as soon as you\r\nchange them.",
};

static const char *topic_page(void *ctx, uint32_t language, uint32_t index) {
    return index < 2 ? PAGES[index] : NULL;
}

static const PurpleLibHelp HELP = {
    .size = sizeof(PurpleLibHelp),
    .context = NULL,
    .category = 18,         /* the Help in the village and the hub */
    .page_count = 2,
    .title = topic_title,
    .page = topic_page,
    .open = NULL,           /* show the pages */
};

void purplelib_on_register(const PurpleLibApi *api) {
    if (api == NULL || api->version < PURPLELIB_API_VERSION) return;
    if (!api->add_help(&HELP)) {
        /* Refused: log it. */
    }
}
```
