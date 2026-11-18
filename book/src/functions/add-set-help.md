# add_set_help

```c
bool (*add_set_help)(const PurpleLibOptions *options, const PurpleLibHelp *help);   /* api->add_set_help */
```

Adds a topic to your page's own help screen. While your page is on screen, the button guide shows
**Mod Help** on the game's help button, (−), or (+) if the player swapped the two in the game's
settings. Pressing it opens a help screen titled with your page's `title` that holds only your
page's topics. Closing it returns to your page as it was.

## Parameters

| Name | Type | Description |
| --- | --- | --- |
| `options` | `const PurpleLibOptions *` | The page the topic belongs to. Pass the same address you gave [`add_options`](add-options.md). |
| `help` | `const PurpleLibHelp *` | The topic: its title, pages and optional `open`. Its `category` must be 0. See [PurpleLibHelp](../records/help.md). |

## Returns

`true` when Purple-lib accepted the topic, `false` when it refused it. It refuses when:

- `options` was not added with `add_options` first;
- `help` is `NULL` or not aligned to 4 bytes;
- `help->size` is smaller than `sizeof(PurpleLibHelp)` in this header (28 on the Switch);
- `help->title` or `help->page` is `NULL`;
- `help->category` is not 0;
- `help->page_count` is outside 1 to 16;
- the page already has 255 topics, or all pages together have 255;
- registration has closed.

## When to call

Only inside [`purplelib_on_register`](on-register.md), after `add_options` for the same page.

## Notes

Right after `purplelib_on_register` returns, Purple-lib drops the topic, with a warning in its
log, if `title` or any of its pages returns `NULL`.

Topics appear in the order you add them. Their pages and the optional `open` work as in any help
topic; see [Help callbacks](../callbacks/help.md).

If you draw something beside your page, hide it while this help is open: see
[`help_shown`](help-shown.md).

## Example

<!-- check: uses OPTIONS -->
```c
static const char *about_title(void *ctx, uint32_t language) { return "About the rows"; }

static const char *const ABOUT[] = {
    "Volume runs from 0% to 100% in steps\r\nof 5; hold Left or Right to run it.",
    "Letter picks one of the 24 Greek\r\nletters; it wraps around.",
};

static const char *about_page(void *ctx, uint32_t language, uint32_t index) {
    return index < 2 ? ABOUT[index] : NULL;
}

static const PurpleLibHelp PAGE_HELP = {
    .size = sizeof(PurpleLibHelp),
    .context = NULL,
    .category = 0,          /* 0: the page's own help */
    .page_count = 2,
    .title = about_title,
    .page = about_page,
    .open = NULL,
};

void purplelib_on_register(const PurpleLibApi *api) {
    if (api == NULL || api->version < PURPLELIB_API_VERSION) return;
    if (api->add_options(&OPTIONS) && !api->add_set_help(&OPTIONS, &PAGE_HELP)) {
        /* The page is in, its help topic was refused: log it. */
    }
}
```
