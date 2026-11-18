# Page callbacks

These are the functions you write and put in [PurpleLibOptions](../records/options.md). Purple-lib
calls them to draw your page and change your settings. Every one receives the record's `context`
unchanged as its first argument, so you can point it at your own state, or leave it `NULL` and use
globals.

## title

```c
const char *title(void *context, uint32_t language);
```

Returns the page's title. It shows as the page's row in the Mod Options list and as the window
title while the page is open. Usually this is your mod's name.

| Name | Description |
| --- | --- |
| `context` | The record's `context`. |
| `language` | The game's language. See [Languages](../reference/languages.md). |

Returns a UTF-8 string that stays valid for as long as the game runs. Required. Purple-lib drops
the page if it returns `NULL` at start; a `NULL` later shows an empty title.

## row

```c
bool row(void *context, uint32_t language, uint32_t index, PurpleLibOptionRow *out);
```

Describes one row: its name, its help line, its kind and how its values are shown.

| Name | Description |
| --- | --- |
| `context` | The record's `context`. |
| `language` | The game's language, for the row's name, help line and labels. |
| `index` | The row, from 0 to `row_count - 1`. |
| `out` | The row to fill. Purple-lib sets every field to 0 before the call. |

Return `true` after filling `out`, or `false` only for an index you don't have. Required.

Because `out` starts zeroed, a row that sets only `name`, `help`, `labels` and `label_count` is a
labels row that wraps around. [PurpleLibOptionRow](../records/option-row.md) lists every field and
row kind.

The row's kind, its label or value count and its `PURPLELIB_ROW_NO_WRAP` flag must stay as they
were at the start-up check; a row that comes back different is drawn blank. The name, help line
and labels can change, for example with `language`.

```c
static const char *const OFF_ON[] = {"Off", "On"};

static bool row(void *ctx, uint32_t language, uint32_t index, PurpleLibOptionRow *out) {
    switch (index) {
    case 0:
        out->name = "Enabled";
        out->help = "Turn the example on or off.";
        out->labels = OFF_ON;
        out->label_count = 2;
        return true;
    case 1:
        out->name = "Volume";
        out->kind = PURPLELIB_ROW_NUMBERS;
        out->value_count = 21;          /* 0% to 100% */
        out->first = 0;
        out->step = 5;
        out->suffix = "%";
        out->flags = PURPLELIB_ROW_NO_WRAP;
        return true;
    default:
        return false;
    }
}
```

## get

```c
uint32_t get(void *context, uint32_t index);
```

Returns the current value of row `index`.

| Name | Description |
| --- | --- |
| `context` | The record's `context`. |
| `index` | The row. |

Returns a value from 0 up to, but not including, the row's label count or value count. A value
outside that range shows as the row's first value. Required. It is never called for action rows.

It runs inside the game's update, so keep it short: read your value and return it, without file
access, locks or logging.

```c
static volatile uint32_t g_settings[2] = {1, 20};

static uint32_t get(void *ctx, uint32_t index) {
    return index < 2 ? g_settings[index] : 0;
}
```

## set

```c
void set(void *context, uint32_t index, uint32_t value);
```

Applies a new value to row `index`. Required.

| Name | Description |
| --- | --- |
| `context` | The record's `context`. |
| `index` | The row. |
| `value` | The new value, below the row's label count or value count. |

Purple-lib calls it for every step while the player changes the row, including each step while
Left or Right is held. If the player cancels with B, it calls `set` once more with the old value.
There is no confirm step, so apply the value right away. That way your mod is always in the state
the window shows.

It runs inside the game's update, with the same rules as `get`. Don't save your file here; save in
`closed`.

<!-- check: uses g_settings -->
```c
static void set(void *ctx, uint32_t index, uint32_t value) {
    if (index < 2) g_settings[index] = value;
}
```

## closed

```c
void closed(void *context);
```

Called after the Options window closes, but only if `set` ran for this page while it was open.
Optional: leave it `NULL` if you don't need it.

It runs from Purple-lib's `forge_onUpdate`, so this is the place to save your settings file. You
can also set a flag and save from your own `forge_onUpdate`.

```c
static volatile bool g_save_pending = false;

static void closed(void *ctx) { g_save_pending = true; }
```

## value_text

```c
const char *value_text(void *context, uint32_t language, uint32_t index, uint32_t value);
```

Returns the text for one value of a text row (`PURPLELIB_ROW_TEXT`). Use it when the values are
too many or too varied for a list of labels.

| Name | Description |
| --- | --- |
| `context` | The record's `context`. |
| `language` | The game's language. |
| `index` | The row. |
| `value` | The value to name, from 0 to the row's `value_count - 1`. |

Returns a UTF-8 string. Purple-lib copies it at once, so it only has to stay valid until your next
call: a shared buffer you overwrite each time is fine. The copy is cut at 63 bytes, on a character
boundary. Keep a value to about 11 columns, a Chinese character counting as two; the game's own
values are never wider than that.

Required when the page has a text row. At start Purple-lib asks for each text row's first and
last value, and drops the page if either is `NULL`. A `NULL` for any value after that shows as an
empty value.

```c
static const char *const LETTERS[24] = {
    "Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta", "Theta",
    "Iota", "Kappa", "Lambda", "Mu", "Nu", "Xi", "Omicron", "Pi",
    "Rho", "Sigma", "Tau", "Upsilon", "Phi", "Chi", "Psi", "Omega",
};

static const char *value_text(void *ctx, uint32_t language, uint32_t index, uint32_t value) {
    return index == 3 && value < 24 ? LETTERS[value] : NULL;
}
```

## action

```c
void action(void *context, uint32_t index);
```

Called when the player presses A on an action row (`PURPLELIB_ROW_ACTION`). The Options window
stays open, with the cursor on the row.

| Name | Description |
| --- | --- |
| `context` | The record's `context`. |
| `index` | The action row that was pressed. |

Required when the page has an action row. It runs from Purple-lib's `forge_onUpdate`.

Use it to open your own window, run a command such as "Restore defaults", or anything else that
isn't a value. While a window you opened this way is on screen, call
[`hold_input`](../functions/hold-input.md) every frame.

```c
static volatile bool g_window_open = false;

static void action(void *ctx, uint32_t index) {
    if (index == 4) g_window_open = true;
}
```
