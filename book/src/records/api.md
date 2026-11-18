# PurpleLibApi

```c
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

The table of Purple-lib's functions that [`purplelib_on_register`](../functions/on-register.md)
receives. It stays valid for as long as the game runs, so you can keep the pointer and call its
functions later. Its size is 32 bytes on the Switch.

| Field | Description |
| --- | --- |
| `version` | The installed Purple-lib's API version: 3 for r17 and r18, 4 from r19. |
| `add_options` | [add_options](../functions/add-options.md): add a Mod Options page. |
| `add_help` | [add_help](../functions/add-help.md): add a topic to one of the game's help screens. |
| `hold_input` | [hold_input](../functions/hold-input.md): keep the controller away from the game while your window is open. |
| `options_shown` | [options_shown](../functions/options-shown.md): is your page on screen? |
| `options_row` | [options_row](../functions/options-row.md): the cursor's row on your page. |
| `add_set_help` | [add_set_help](../functions/add-set-help.md): add a topic to your page's own help. |
| `help_shown` | [help_shown](../functions/help-shown.md): is your page's own help open? Version 4 only. |

Each entry is also a function exported by Purple-lib, named `purplelib_` followed by the entry's
name: `api->add_options` is `purplelib_add_options`, and `api->version` is what
`purplelib_api_version` returns. Call them through the table, which works without linking against
Purple-lib.

A later API version only adds entries at the end of the table, so the entries above keep their
places.
