# Purple-lib API for other mods

Purple-lib gives a Forge plugin C functions that put its settings in the game's Options window,
under **Options > Mod Options**, and its help in the game's help screens. Your mod does not link
against Purple-lib. It exports one function, `purplelib_on_register`, and Purple-lib calls it with
a table of its functions. When Purple-lib is missing nothing calls it, and your mod loads and
works as before.

We recommend keeping Purple-lib optional: your mod should do its whole job without it. Keep
your settings in your own file (an INI, say) and read them at start, and treat the Mod Options
page and help topics as an easier way to change and explain them. Don't make a feature reachable
only through Purple-lib, and don't list it as a requirement of your mod.

This is API version 5, which Purple-lib r34 and later provide. It adds picker lists
(`PURPLELIB_ROW_LIST`) with a help line for each value (`value_help`), pages inside pages
(`PURPLELIB_ROW_PAGE`, `parent`, `parent_row`) and disabled rows (`PURPLELIB_ROW_DISABLED`).
Purple-lib r19 to r22 provide version 4, which has everything else. Version 4 added one entry at the
end of the table, `help_shown`; Purple-lib r17 and r18 provide version 3, which lacks it. Purple-lib
r16 and earlier never call `purplelib_on_register`, so your mod adds nothing with them.

## Header

```c
#include <stdbool.h>
#include <stdint.h>

enum {
    PURPLELIB_ROW_LABELS = 0, PURPLELIB_ROW_NUMBERS = 1, PURPLELIB_ROW_TEXT = 2, PURPLELIB_ROW_ACTION = 3,
    PURPLELIB_ROW_PAGE = 4,
};
enum { PURPLELIB_ROW_NO_WRAP = 1, PURPLELIB_ROW_LIST = 2, PURPLELIB_ROW_DISABLED = 4 };

typedef struct {
    const char *name;            // row name
    const char *help;            // help-bar line while the cursor is on the row, or NULL
    const char *const *labels;   // labels rows: label_count strings; action and page rows: the text on the right
    uint32_t label_count;        // labels rows: 2..65535; action and page rows: 0 or 1
    uint32_t kind;               // PURPLELIB_ROW_LABELS (0), _NUMBERS, _TEXT, _ACTION or _PAGE
    uint32_t value_count;        // numbers and text rows: 2..65535
    int32_t first;               // numbers rows: the number value 0 shows
    int32_t step;                // numbers rows: added per value, not 0
    const char *suffix;          // numbers rows: text after the number, or NULL
    uint32_t flags;              // any of the three PURPLELIB_ROW_ flags above, or 0
} PurpleLibOptionRow;

typedef struct PurpleLibOptions {
    uint32_t size;               // sizeof(PurpleLibOptions): 52
    void *context;               // passed back to every callback
    const char *(*title)(void *context, uint32_t language);   // window title, usually your mod's name
    uint32_t row_count;          // 1..255, fixed
    bool (*row)(void *context, uint32_t language, uint32_t index, PurpleLibOptionRow *out);
    uint32_t (*get)(void *context, uint32_t index);
    void (*set)(void *context, uint32_t index, uint32_t value);
    void (*closed)(void *context);                            // optional
    // required when a row is PURPLELIB_ROW_TEXT
    const char *(*value_text)(void *context, uint32_t language, uint32_t index, uint32_t value);
    // required when a row is PURPLELIB_ROW_ACTION
    void (*action)(void *context, uint32_t index);
    // optional: the help line of one value of an open picker list, or NULL for the row's help
    const char *(*value_help)(void *context, uint32_t language, uint32_t index, uint32_t value);
    // optional: this page opens from row parent_row of parent; NULL for a page in the list
    const struct PurpleLibOptions *parent;
    uint32_t parent_row;
} PurpleLibOptions;

typedef struct {
    uint32_t size;               // sizeof(PurpleLibHelp): 28
    void *context;
    uint32_t category;           // 1..18, see "Help categories"
    uint32_t page_count;         // 1..16
    const char *(*title)(void *context, uint32_t language);
    const char *(*page)(void *context, uint32_t language, uint32_t index);
    void (*open)(void *context);                              // optional
} PurpleLibHelp;

typedef struct {
    uint32_t version;            // the installed Purple-lib's API version: 3 or more
    bool (*add_options)(const PurpleLibOptions *options);
    bool (*add_help)(const PurpleLibHelp *help);
    void (*hold_input)(void);                                 // every frame your own window is open
    bool (*options_shown)(const PurpleLibOptions *options);
    int32_t (*options_row)(const PurpleLibOptions *options);
    bool (*add_set_help)(const PurpleLibOptions *options, const PurpleLibHelp *help);
    bool (*help_shown)(const PurpleLibOptions *options);      // version 4 and later only
} PurpleLibApi;

// Your plugin defines and exports this. Purple-lib calls it.
void purplelib_on_register(const PurpleLibApi *api);
```

Each table entry is the Purple-lib function named `purplelib_` plus the entry's name, and the
rest of this page uses those names: `api->add_options` is `purplelib_add_options`,
`api->add_help` is `purplelib_add_help`, `api->hold_input` is `purplelib_hold_input`,
`api->options_shown` is `purplelib_options_shown`, `api->options_row` is `purplelib_options_row`,
`api->add_set_help` is `purplelib_add_set_help` and `api->help_shown` is `purplelib_help_shown`.
`api->version` is what `purplelib_api_version` returns.

The `add` functions copy the record and return false when they refuse it: a `size` below this
header's, a missing required callback, a value outside its range, a full registry (254 option sets;
255 help topics, 255 page help topics), a call after registration closed, or a second set from the
same `PurpleLibOptions`. A help screen holds 255 topics, the game's own included: topics past that
are left out at the first update, the first registered kept, with a warning in the log.

## When to call

Define `purplelib_on_register` in your plugin and export it, as you export `forge_onInit`: add
the name to the list of symbols your linker script keeps global, the one that already holds
`forge_onInit`. Purple-lib reads the name from your plugin's symbol table, so a function that is
not exported is never called.

Purple-lib calls it once, from its first `forge_onUpdate`. Forge runs every plugin's `forge_onInit`
before any `forge_onUpdate`, so what your `forge_onInit` set up is ready, and the plugins' load
order does not matter. Register inside the call: registration closes when the calls return. Keep the
`api` pointer for the functions you call later. The table stays valid for as long as the game runs.

Register when `api->version` is at least the version you were built for, 5 for this header. A
later version only adds entries at the end of the table and fields at the end of a record.
Purple-lib reads a record by its `size`: the fields your header lacks count as 0 or `NULL`, and
all of those are optional. So a mod built for this header keeps working with a later Purple-lib.

When `purplelib_on_register` has not been called by your second `forge_onUpdate`, Purple-lib is
not installed, is older than r17, or refused to start (its log says why).

Give each Mod Options page its own `PurpleLibOptions`, at an address that does not change (a static, for example).
Purple-lib copies the record, and its address is how `purplelib_options_shown`, `purplelib_options_row` and
`purplelib_add_set_help` know which page you mean. Adding the same address twice is refused.

After the `purplelib_on_register` calls Purple-lib calls `title` and every `row` once. A set whose callback returns
null or false, or whose row is malformed, is dropped with a warning in the log. A row's kind, label
or value count, wrap and `PURPLELIB_ROW_LIST` must stay as at that check, or it is drawn blank; only
`PURPLELIB_ROW_DISABLED` may change, so a list row that starts gray keeps its list flag.

## Mod Options

Purple-lib adds Mod Options beside the game's Options. While no set is registered, the row is
grayed and cannot be opened, and its help line says that no mod added settings.
Mod Options opens the game's own Options window with your rows, eight to a page. Left and Right
turn the pages, and Right on the last page goes back to the first. Mod Options opens on a list of
the registered sets, one row each with the set's `title`, paged the same way; A opens a set and B
in a set goes back to the list. A set with a `parent` is not in the list: it opens from its
parent's page row (see "Pages inside pages"). A row's value changes with A, then Left and Right; it wraps at both ends unless
the row has `PURPLELIB_ROW_NO_WRAP`. On a row with `PURPLELIB_ROW_LIST`, A shows a list of its
values instead (see "Picker lists").

Every index the callbacks receive counts from 0: row `index` 0 is the first row of the first
page, row 8 the first of the second page, and help page `index` 0 is a topic's first page.
A value is 0-based too: an index into `labels`, or 0..`value_count`-1.

- `get` returns the row's current value, below its label or value count.
- `set` is called for every step while the row is being changed or a list's cursor moves, and
  again with the old value when the player cancels with B. Apply it at once: there is no confirm.
- `closed` is called after the window closes, only when `set` ran while it was open. Save your
  settings here.

`get` and `set` run inside the game's update. Keep them short: no file access, no locks, no
logging. `closed`, `title`, `row` and the help callbacks may run in either place; only
`closed`, `action` and `open` are guaranteed to run from Purple-lib's `forge_onUpdate`.

### Row kinds

`row` fills `PurpleLibOptionRow`, which Purple-lib zeroes before each call, so a row that sets
only the first four fields is a labels row that wraps.

| Kind | Fields | Value v shows |
| --- | --- | --- |
| `PURPLELIB_ROW_LABELS` | `labels`, `label_count` 2..65535 | `labels[v]` |
| `PURPLELIB_ROW_NUMBERS` | `value_count` 2..65535, `first`, `step` (not 0), `suffix` | `first + v * step`, then `suffix` |
| `PURPLELIB_ROW_TEXT` | `value_count` 2..65535, the set's `value_text` | `value_text(context, language, index, v)` |
| `PURPLELIB_ROW_ACTION` | `labels` with one string or `label_count` 0, the set's `action` | The string, such as "Open", on the right |
| `PURPLELIB_ROW_PAGE` | `labels` with one string or `label_count` 0, a set whose `parent` names this row | The string on the right |

`PURPLELIB_ROW_NO_WRAP` stops a row at its first and last value, with the arrow hidden there, as
the game does for its own rows; without it Left on the first value goes to the last. Holding Left
or Right keeps stepping.

`PURPLELIB_ROW_DISABLED` (version 5) grays a row of any kind in the game's disabled color. A on it
plays the game's "can't" sound and does nothing else. The cursor still stops on it and its `help`
shows, so say there why it is off. Purple-lib calls `row` each time it draws the page, after every
step too, so you can set the flag from your other values: on/off or any other. An earlier Purple-lib
refuses the flag and drops your page.

A value's text (a numbers row's number and suffix, or `value_text`'s string) is copied at once and
cut at 63 bytes, at a character boundary, so `value_text`'s string need only last until your next
call. Keep a value to about 11 columns, a Chinese character counting two: the game's own values are
at most that wide in every language.

### Picker lists

`PURPLELIB_ROW_LIST` (version 5) gives a labels or text row a list. A on the row shows its values in
the same Options window, eight to a page, titled with the row's name and the cursor on the current
value. Each value the cursor moves to is passed to `set`, as Left and Right do on a row. A keeps it
and goes back to your page, the cursor on the row. B calls `set` with the value from when the list
opened, if it changed, and goes back. `closed` runs after the window closes, as for any change.

Left and Right never step such a row, so `PURPLELIB_ROW_NO_WRAP` changes nothing on it. Numbers
and action rows refuse the flag. While the list is on screen, `purplelib_options_shown` stays true,
`purplelib_options_row` is the row the list is for, and the help bar shows `value_help`'s line.
Purple-lib r22 and earlier refuse the flag, and with it your whole page: a mod that should also
work with r19 to r22 registers at 4 and sets the flag only when `version` is 5 or more.

`value_help` (version 5, optional) gives each value of a list its own help line. Purple-lib calls it
for the value under the cursor while the list is open, from the game's update, so keep it as short
as `get`. It copies the string at once and cuts it at 255 bytes, on a character boundary, so the
string need only last until your next call. Return NULL, or leave `value_help` unset, to show the
row's own `help` for that value. A help line wider than the help bar wraps at a space, about 65
characters a row on MHGURecomp and Eden; keep it to 3 rows, as a 4th draws below the box.
Purple-lib r22 and earlier ignore the field, so it needs no version check.

### Pages inside pages

A `PURPLELIB_ROW_PAGE` row (version 5) opens another page. That page is an ordinary
`PurpleLibOptions`, registered with `purplelib_add_options`, whose `parent` is the record of the
page holding the row and whose `parent_row` is that row's index. It has its own `title`, rows,
`closed`, page help and preview, and it is left out of the Mod Options list. A on the page row opens
it. B on it goes back to the parent page, with the cursor on the page row, and B on a page from the
list goes back to the list. Pages go 16 deep at most, the page in the list counting as one.

A page row has no value, as an action row has none: `get` and `set` are never called for it.
`labels` holds one string shown on the right, such as "Open", or `label_count` is 0, and `flags` is
0 or `PURPLELIB_ROW_DISABLED`. Register the pages in any order: Purple-lib links them when registration closes. It then leaves
out, with a warning in the log, a page whose parent is not registered or was left out, whose parent
row is not a page row, whose row already opens an earlier-registered page, that would be more than
16 deep, or whose parents loop back to it. A page row whose page was left out is drawn blank and
does nothing; the page holding it stays.

Purple-lib r22 and earlier refuse a page row, and with it the page that holds it, and show every
child page in the list, because they don't read `parent`. Register page rows and child pages only
when `version` is 5 or more.

### Action rows and your own window

A on an action row calls the set's `action(context, index)` from Purple-lib's `forge_onUpdate`;
the Options window stays open, with the cursor on the row. Open your own window there (an ImGui
window drawn from your `forge_onImGuiFreeRender`, for example). An action row has no value:
`get` and `set` are never called for it, and holding Left or Right does nothing on it.

While your window is open, call `purplelib_hold_input()` every frame. The game then gets no
controller input, so the Options window and the game behind it stay as they are, while your
window, which reads Forge's input, still gets it. Stop calling when your window closes: the game
gets its input back once every button is up, so the press that closed your window does not reach
the game. Because the calls are the only signal, a window that stops drawing gives the input
back by itself. `purplelib_hold_input` works for any window of yours, not only one an action row
opened, and may be called from any thread.

Read your window's buttons with Forge's input (`forge_input_isDown` in `forge/input.h`, Rust
`forge::input::Input`), not with ImGui's controller navigation. On MHGURecomp, ImGui gets no
controller input while its overlay (its settings or the Forge menu) is closed, so a window that
relies on ImGui's navigation cannot be used there with a controller; Forge's input works on every
host. Keep your own previous-frame state for presses, so a press is neither repeated nor missed
when updates and frames do not line up.

Leave Y out of your window's controls. Original Forge (on the Switch, Eden and Ryujinx) feeds the
controller to ImGui's navigation every frame, menu open or not, and maps Y to ImGui's menu key: a
tap toggles the focused window's menu layer, and holding Y opens ImGui's window switcher, where L
and R move the focus to another window, yours included. The input hold does not stop this,
because ImGui reads Forge's input, not the game's. On MHGURecomp, ImGui gets no controller input
with its overlay closed, so Y does nothing there.

### Drawing beside your page

`purplelib_options_shown(options)` is true while the Options window shows your page: from when A on
the list, or on a page row, opens it, until B goes back or the window closes, the forced close
included. While a child page is on screen, only the child's is true. `purplelib_options_row(options)` is the row under the cursor (0-based, across pages)
while it does, else -1. Pass the same `PurpleLibOptions` you gave `purplelib_add_options`, so a mod
with several sets can tell them apart. Both may be called from any thread.

Ask them every frame from your `forge_onImGuiFreeRender` to draw something beside the page, such
as a preview of your settings. `shown` turns false as soon as the page leaves the screen, and `set`
has already applied each change by the next frame. A preview that only draws takes no input, so do not hold the input for it.

`purplelib_help_shown(options)` (version 4) is true while your page's own help screen (below) is
open over the Options window. `options_shown` stays true then, because the window still shows your
page under the help, so hide a preview while `help_shown` is true. It turns false in Purple-lib's
first update after the help closes. Any thread.

A version 3 table ends before `help_shown`. A mod that should also work with Purple-lib r17 and
r18 registers when `version` is 3 or more and calls `help_shown` only when `version` is 4 or
more; Damage Numbers does this.

### Your page's own help

`purplelib_add_set_help(options, help)` adds a topic to your page's own help screen. Pass the
`PurpleLibOptions` you gave `purplelib_add_options` (call that first) and a `PurpleLibHelp` whose
`category` is 0. While your page is on screen, the button guide shows "Mod Help" on the game's help
button: (−), or (+) if the player swapped the two in the game's settings. Pressing it opens a help
screen titled with your page's `title` that holds only your topics, in registration order. Pages, `open` and the rules are those of any help topic (below). Closing it returns to your
page as it was. Up to 255 topics a page, and 255 across every mod's pages.

## Help topics

Each topic appears after the game's own topics in one help screen. Its pages turn with Left
and Right like the game's, and stop at the first and last page. A page holds up to five lines joined with `"\r\n"`, about 40
characters each.

When `open` is set, choosing the topic closes the help and calls `open` instead of showing
pages, for a mod that has its own window. `page_count` and `page` are still required.

Help categories (`category`): 1 Panel schemes (touch panels), 2 Hunter Search, 3 Item Box, 4
Soaratorium Lab, 5 Smithy, 6 Palico Armory, 7 Palico Board, 8 Felyne Bistro, 9 Melding Pot, 10
Trader, 11 Palico Scout, 12 Palico Dojo, 13 Meownster Hunters, 14 Meownster Hunters (second screen),
15 Hunters for Hire, 16 Courier, 17 World Map, 18 Village/Hub (the Help in the village and the hub).
Category 0, the touch panels' own help, shows a picture per topic and is refused.

## Strings and language

Every string a callback returns is UTF-8 and must stay valid for as long as the game runs: the
game's interface keeps the pointers. The exceptions are `value_text` and `value_help`, copied at
once (see above). Use static strings, or strings you allocate once and never free.

`language` is the game's language byte at the time of the call. Return your English text for any
language you do not translate; Purple-lib shows whatever string you return.

The game has no Korean of its own. A Korean patch replaces the game's English text, so the game's
byte reads English; Purple-lib r21 and later find the patch and pass 6 instead. Earlier versions
pass the English byte, so a mod that translates into Korean shows English with them.

The values: 2 French, 3 Spanish, 4 German, 5 Italian, 6 Korean (a Korean patch over the English
text), 7 Traditional Chinese, 8 Simplified Chinese; anything else is English.

## Examples

Two built and tested examples add the same pages and topics. The first page has two labels rows, a
numbers row (0% to 100% in steps of 5, stopping at the ends, disabled while Enabled is Off), a text
row (24 Greek letters shown as a list, with help lines for the first and last), an action row that
opens a window, and a page row to a one-row page; then a page help topic and a two-page village and
hub Help topic. Each function has a twin of the same name.

- C++: [`examples/cpp/example.cpp`](examples/cpp/example.cpp) and the header
  [`examples/cpp/purplelib.h`](examples/cpp/purplelib.h) (also usable from C), written as the C++
  plugin template is (`g++ -std=c++17`, no exceptions, no RTTI, no standard library). `verify`
  builds it for the Switch with the template's flags and checks that it imports nothing.
- Rust: [`examples/rust/purplelib.rs`](examples/rust/purplelib.rs), the bindings, and
  [`examples/rust/example.rs`](examples/rust/example.rs), the plugin; both go in a forge-rs plugin's
  `src/`. `test` builds them without `std`, and host tests register their records through the real
  checks and the table as Purple-lib builds it.

Four mods use the API and run in game:

- [Purple-lib Tester](../purple-lib-tester) uses all of version 5: every row kind and flag, help for
  each list value, pages 16 deep, action rows with and without the input hold, a preview that hides
  while the page's help is open, page help and help topics with `open`. Its records are in
  `core/src/`, the calls in `src/lib.rs`.
- [Please do Better](../please-do-better) is a small real page: two rows in seven languages, a
  help topic for each, and a save when the window closes (`src/purple_lib.rs`,
  `core/src/purple_lib.rs`).
- [Damage Numbers](../damage-numbers) is a full page with a preview of its numbers. It registers
  at version 3 and, with version 4, hides the preview while its help is open (the same two files).
- [Skin Loader](../skin-loader) opens its skins as a picker list, with "Name by Author" from
  `value_help`, and registers at 4 so older Purple-lib keeps plain rows (`src/options.rs`).
