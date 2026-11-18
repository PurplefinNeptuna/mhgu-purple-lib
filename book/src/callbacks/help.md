# Help callbacks

These are the functions you put in [PurpleLibHelp](../records/help.md), for a topic added with
[`add_help`](../functions/add-help.md) or [`add_set_help`](../functions/add-set-help.md). Each
receives the record's `context` unchanged. If several topics share the same callbacks, set each
topic's `context` to tell them apart, for example to its number.

## title

```c
const char *title(void *context, uint32_t language);
```

Returns the topic's name. It shows in the help screen's list of topics and as the title of the
topic's pages.

| Name | Description |
| --- | --- |
| `context` | The record's `context`. |
| `language` | The game's language. See [Languages](../reference/languages.md). |

Returns a UTF-8 string that stays valid for as long as the game runs. Required. Purple-lib drops
the topic if it returns `NULL` at start.

## page

```c
const char *page(void *context, uint32_t language, uint32_t index);
```

Returns the text of one page of the topic.

| Name | Description |
| --- | --- |
| `context` | The record's `context`. |
| `language` | The game's language. |
| `index` | The page, from 0 to `page_count - 1`. |

Returns a UTF-8 string that stays valid for as long as the game runs. A page holds up to five lines
of about 40 characters each, joined with `"\r\n"`. Required, even for a topic with `open`. At
start Purple-lib asks for every page once and drops the topic if any of them is `NULL`.

```c
static const char *const PAGES[] = {
    "Example Mod adds a page under\r\nOptions > Mod Options.",
    "Its settings apply as soon as you\r\nchange them.",
};

static const char *page(void *ctx, uint32_t language, uint32_t index) {
    return index < 2 ? PAGES[index] : NULL;
}
```

## open

```c
void open(void *context);
```

Optional. When it is set, choosing the topic closes the help screen and calls `open` instead of
showing the pages. Use it for a topic that opens your own window, such as a list or an editor.

It runs from Purple-lib's `forge_onUpdate`. While the window it opens is on screen, call
[`hold_input`](../functions/hold-input.md) every frame.

<!-- check: uses g_window_open -->
```c
static void open(void *ctx) { g_window_open = true; }
```
