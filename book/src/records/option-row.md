# PurpleLibOptionRow

```c
typedef struct {
    const char *name;
    const char *help;
    const char *const *labels;
    uint32_t label_count;
    uint32_t kind;
    uint32_t value_count;
    int32_t first;
    int32_t step;
    const char *suffix;
    uint32_t flags;
} PurpleLibOptionRow;
```

One row of a page, filled by your [`row`](../callbacks/page.md#row) callback. Purple-lib sets every
field to 0 before each call, so you only fill the fields your row's kind uses.

| Field | Used by | Description |
| --- | --- | --- |
| `name` | Every row | The row's name, on the left. Required. |
| `help` | Every row | The line in the help bar while the cursor is on the row, or `NULL` for none. |
| `labels` | Labels, action | Labels row: one string for each value, none of them `NULL`. Action row: one string shown on the right, such as "Open", or `NULL` when `label_count` is 0. |
| `label_count` | Labels, action | Labels row: 2 to 65535. Action row: 0 or 1. |
| `kind` | Every row | `PURPLELIB_ROW_LABELS` (0, the default), `_NUMBERS`, `_TEXT` or `_ACTION`. |
| `value_count` | Numbers, text | How many values the row has, 2 to 65535. |
| `first` | Numbers | The number shown for value 0. |
| `step` | Numbers | Added for each value. Not 0; a negative step counts down. |
| `suffix` | Numbers | Text after the number, such as "%", or `NULL`. |
| `flags` | Labels, numbers, text | `PURPLELIB_ROW_NO_WRAP` or 0. Must be 0 on an action row. |

Every string must stay valid for as long as the game runs. Purple-lib refuses a row with any other
`kind`, or with a flag bit other than `PURPLELIB_ROW_NO_WRAP`, and drops the page it belongs to.

## Row kinds

| Kind | Value `v` shows | Fields to fill |
| --- | --- | --- |
| `PURPLELIB_ROW_LABELS` | `labels[v]` | `labels`, `label_count` |
| `PURPLELIB_ROW_NUMBERS` | `first + v * step`, then `suffix` | `value_count`, `first`, `step`, `suffix` |
| `PURPLELIB_ROW_TEXT` | what `value_text` returns for `v` | `value_count`, and the page's `value_text` |
| `PURPLELIB_ROW_ACTION` | the label on the right, if any; no value | `labels` and `label_count` (optional), and the page's `action` |

### Labels row

A fixed list of choices, such as Off/On or Low/Medium/High.

<!-- check: in-row -->
```c
static const char *const STRENGTH[] = {"Low", "Medium", "High"};

out->name = "Strength";
out->labels = STRENGTH;
out->label_count = 3;
```

### Numbers row

A range of numbers. This one shows 0% to 100% in steps of 5 (21 values) and stops at both ends:

<!-- check: in-row -->
```c
out->name = "Volume";
out->kind = PURPLELIB_ROW_NUMBERS;
out->value_count = 21;
out->first = 0;
out->step = 5;
out->suffix = "%";
out->flags = PURPLELIB_ROW_NO_WRAP;
```

### Text row

Values whose text your code makes, through the page's
[`value_text`](../callbacks/page.md#value_text). This one has the 24 Greek letters and wraps
around:

<!-- check: in-row -->
```c
out->name = "Letter";
out->kind = PURPLELIB_ROW_TEXT;
out->value_count = 24;
```

### Action row

A row that does something when the player presses A, through the page's
[`action`](../callbacks/page.md#action). It has no value, so `get` and `set` are never called for
it, and Left and Right do nothing on it.

<!-- check: in-row -->
```c
static const char *const OPEN[] = {"Open"};

out->name = "Window";
out->help = "Opens the example's own window.";
out->kind = PURPLELIB_ROW_ACTION;
out->labels = OPEN;
out->label_count = 1;
```

## Wrapping

By default a row wraps around: Left on the first value goes to the last, and Right on the last
goes to the first. With `PURPLELIB_ROW_NO_WRAP` the row stops at both ends and hides the arrow
there, as the game does with its own rows.

## Value width

A number with its suffix, or `value_text`'s string, is cut at 63 bytes. Keep any value to about
11 columns, a Chinese character counting as two: the game's own values are never wider than that,
in any language.
