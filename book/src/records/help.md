# PurpleLibHelp

```c
typedef struct {
    uint32_t size;
    void *context;
    uint32_t category;
    uint32_t page_count;
    const char *(*title)(void *context, uint32_t language);
    const char *(*page)(void *context, uint32_t language, uint32_t index);
    void (*open)(void *context);
} PurpleLibHelp;
```

One help topic, passed to [`add_help`](../functions/add-help.md) for one of the game's help
screens, or to [`add_set_help`](../functions/add-set-help.md) for your page's own help. Its size
is 28 bytes on the Switch.

| Field | Required | Description |
| --- | --- | --- |
| `size` | Yes | `sizeof(PurpleLibHelp)`. |
| `context` | No | Any pointer. Purple-lib passes it back to every callback and never reads it. |
| `category` | Yes | Which help screen, 1 to 18 for `add_help` (see [Help screens](../reference/help-screens.md)). Must be 0 for `add_set_help`. |
| `page_count` | Yes | How many pages the topic has, 1 to 16. |
| `title` | Yes | [title](../callbacks/help.md#title): the topic's name. |
| `page` | Yes | [page](../callbacks/help.md#page): the text of one page. |
| `open` | No | [open](../callbacks/help.md#open): when set, choosing the topic calls it instead of showing the pages. |

Purple-lib copies the record when you add it.
