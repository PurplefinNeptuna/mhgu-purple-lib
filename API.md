# Purple-lib API for other mods

Purple-lib exports C functions that a Forge plugin uses to put its settings in the game's
Options window, under **Options > Mod Options**, and its help in the game's help screens. Your
mod does not link against Purple-lib. Look each function up by name at run time, so your mod
still loads and works when Purple-lib is missing.

This is API version 2, which Purple-lib r15 and later provide: up to 255 rows a set, rows of up to 65535 values,
action rows that open a mod's own window, and an input hold for that window. A mod built
for version 1 does not register, because its records are shorter.

## Header

```c
#include <stdbool.h>
#include <stdint.h>

enum { PURPLELIB_ROW_LABELS = 0, PURPLELIB_ROW_NUMBERS = 1, PURPLELIB_ROW_TEXT = 2, PURPLELIB_ROW_ACTION = 3 };
enum { PURPLELIB_ROW_NO_WRAP = 1 };

typedef struct {
    const char *name;            // row name
    const char *help;            // help-bar line while the cursor is on the row, or NULL
    const char *const *labels;   // labels rows: label_count strings; action rows: the text on the right
    uint32_t label_count;        // labels rows: 2..65535; action rows: 0 or 1
    uint32_t kind;               // PURPLELIB_ROW_LABELS (0), _NUMBERS, _TEXT or _ACTION
    uint32_t value_count;        // numbers and text rows: 2..65535
    int32_t first;               // numbers rows: the number value 0 shows
    int32_t step;                // numbers rows: added per value, not 0
    const char *suffix;          // numbers rows: text after the number, or NULL
    uint32_t flags;              // PURPLELIB_ROW_NO_WRAP or 0
} PurpleLibOptionRow;

typedef struct {
    uint32_t size;               // sizeof(PurpleLibOptions): 40 in version 2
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
} PurpleLibOptions;

typedef struct {
    uint32_t size;               // sizeof(PurpleLibHelp): 28 in version 2
    void *context;
    uint32_t category;           // 1..18, see "Help categories"
    uint32_t page_count;         // 1..16
    const char *(*title)(void *context, uint32_t language);
    const char *(*page)(void *context, uint32_t language, uint32_t index);
    void (*open)(void *context);                              // optional
} PurpleLibHelp;

uint32_t purplelib_api_version(void);                         // returns 2
bool purplelib_add_options(const PurpleLibOptions *options);
bool purplelib_add_help(const PurpleLibHelp *help);
void purplelib_hold_input(void);                              // every frame your own window is open
bool purplelib_options_shown(const PurpleLibOptions *options);
int32_t purplelib_options_row(const PurpleLibOptions *options);
bool purplelib_add_set_help(const PurpleLibOptions *options,
                            const PurpleLibHelp *help);
```

The `add` functions copy the record and return false when they refuse it: a `size` below
version 2's, a missing required callback, a value outside its range, a full registry (128 option
sets, 128 help topics), a call after registration closed, or a second set from the same
`PurpleLibOptions`. A help screen holds 64 topics, the game's own
included: topics past that are left out at the first update, the first registered kept, with a
warning in the log.

## When to call

Call `purplelib_api_version` first and register when it returns at least the version you were
built for, 2 for this header. A later version only adds functions and adds fields at the end of a
record. Purple-lib reads a record by its `size`: the fields your header lacks count as 0 or
`NULL`, and all of those are optional. So a mod built for this header keeps working with a later
Purple-lib. Purple-lib r15 accepts only a `size` of exactly 40 and 28, which this header's
records have.

Register in your `forge_onInit`. Forge runs every plugin's `forge_onInit` before any
`forge_onUpdate`, and Purple-lib closes registration at its first update. The plugins' load
order does not matter: the exports work before Purple-lib's own `forge_onInit` has run.

Give each Mod Options page its own `PurpleLibOptions`, at an address that does not change (a
static, for example). Purple-lib copies the record, and its address is how
`purplelib_options_shown`, `purplelib_options_row` and `purplelib_add_set_help` know which page
you mean. A second `purplelib_add_options` call with the same address is refused.

At its first update Purple-lib calls `title` and every `row` once. A set whose callback returns
null or false, or whose row is malformed, is dropped with a warning in the log. A row's kind and
its label or value count must stay as they were at that check.

## Finding the functions

`nn::ro::LookupSymbol` resolves only the game's own modules, and Forge has no plugin symbol
lookup. Read the names from Purple-lib's NRO symbol table instead. Walk the process's memory
with `svcQueryMemory` for a readable and executable mapping that starts with an NRO header
(`NRO0` at +0x10) and whose dynamic symbol table holds `purplelib_api_version`. Forge maps an
NRO's segments at their file offsets, so a symbol's value is an offset from that mapping's
start. Please do Better's `core/src/purple_lib.rs` (`nro_symbol`) and `src/purple_lib.rs`
(`find`) do this in Rust.

## Mod Options

Purple-lib adds Mod Options beside the game's Options once at least one set is registered.
Mod Options opens the game's own Options window with your rows, eight to a page. Left and Right
turn the pages, and Right on the last page goes back to the first. L and R switch between the
registered mods. A row's value changes with A, then Left and Right; it wraps at both ends unless
the row has `PURPLELIB_ROW_NO_WRAP`.

Every index the callbacks receive counts from 0: row `index` 0 is the first row of the first
page, row 8 the first of the second page, and help page `index` 0 is a topic's first page.
A value is 0-based too: an index into `labels`, or 0..`value_count`-1.

- `get` returns the row's current value, below its label or value count.
- `set` is called for every step while the row is being changed, and again with the old value
  when the player cancels with B. Apply the value at once: there is no confirm step.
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

`PURPLELIB_ROW_NO_WRAP` stops a row at its first and last value, with the arrow hidden there, as
the game does for its own rows; without it Left on the first value goes to the last. Holding Left
or Right keeps stepping.

A value's text (a numbers row's number and suffix, or `value_text`'s string) is copied at once
and cut at 63 bytes, at a character boundary, so `value_text`'s string need only last until your
next call. Keep a value
to about 11 columns, a Chinese character counting two: the game's own values are at most that
wide in every language.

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

`purplelib_options_shown(options)` is true while the Options window shows your page: from when it
opens on it or L and R reach it, until L and R leave it or the window closes, the forced close
included. `purplelib_options_row(options)` is the row under the cursor (0-based, across pages)
while it does, else -1. Pass the same `PurpleLibOptions` you gave `purplelib_add_options`, so a mod
with several sets can tell them apart. Both may be called from any thread.

Ask them every frame from your `forge_onImGuiFreeRender` to draw something beside the page, such
as a preview of your settings. `shown` turns false as soon as the page leaves the screen, and `set`
has already applied each change by the next frame. A preview that only draws takes no input, so do not hold the input for it.

### Your page's own help

`purplelib_add_set_help(options, help)` adds a topic to your page's own help screen. Pass the
`PurpleLibOptions` you gave `purplelib_add_options` (call that first) and a `PurpleLibHelp` whose
`category` is 0. While your page is on screen, the button guide shows "Mod Help" on the game's help
button: (−), or (+) if the player swapped the two in the game's settings. Pressing it opens a help
screen titled with your page's `title` that holds only your topics, in registration order. Pages, `open` and the rules are those of any help topic (below). Closing it returns to your
page as it was. Up to 64 topics a page; 128 in all.

## Help topics

Each topic appears after the game's own topics in one help screen. Its pages turn with Left
and Right like the game's, and stop at the first and last page. A page holds up to five lines joined with `"\r\n"`, about 40
characters each.

When `open` is set, choosing the topic closes the help and calls `open` instead of showing
pages, for a mod that has its own window. `page_count` and `page` are still required.

### Help categories

| Category | Help screen |
| --- | --- |
| 1 | Panel schemes (touch panels) |
| 2 | Hunter Search |
| 3 | Item Box |
| 4 | Soaratorium Lab |
| 5 | Smithy |
| 6 | Palico Armory |
| 7 | Palico Board |
| 8 | Felyne Bistro |
| 9 | Melding Pot |
| 10 | Trader |
| 11 | Palico Scout |
| 12 | Palico Dojo |
| 13 | Meownster Hunters |
| 14 | Meownster Hunters (second screen) |
| 15 | Hunters for Hire |
| 16 | Courier |
| 17 | World Map |
| 18 | Village/Hub (the Help in the village and the hub) |

Category 0, the touch panels' own help, shows a picture per topic and is refused.

## Strings and language

Every string a callback returns must stay valid for as long as the game runs: the game's
interface keeps the pointers. The exception is `value_text`, copied at once (see above). Use static strings, or strings you allocate once and never free.
Strings are UTF-8.

`language` is the game's language byte at the time of the call. Return your English text for any
language you do not translate; Purple-lib shows whatever string you return.

| Value | Language |
| --- | --- |
| 2 | French |
| 3 | Spanish |
| 4 | German |
| 5 | Italian |
| 7 | Traditional Chinese |
| 8 | Simplified Chinese |
| anything else | English |

## Examples

Two complete, built and tested examples add the same page and help topic: two labels rows, a
numbers row (0% to 100% in steps of 5, stopping at the ends) and a text row (the 24 Greek letters,
wrapping), and a two-page topic:

- C++: [`examples/cpp/example.cpp`](examples/cpp/example.cpp) with the header
  [`examples/cpp/purplelib.h`](examples/cpp/purplelib.h) (also usable from C). It is written as the
  workspace's C++ plugin template is (`g++ -std=c++17`, no exceptions, no RTTI, no standard
  library) and ends with the `forge_onInit` that registers and the `forge_onUpdate` that saves.
  Purple-lib's `verify` builds it for the Switch with the template's flags and checks it imports
  nothing.
- Rust with forge-rs: [`examples/rust/purple_lib_client.rs`](examples/rust/purple_lib_client.rs).
  Copy it into your plugin's `src/`; its header comment shows the `forge_onInit` and
  `forge_onUpdate` that use it. Purple-lib's host tests register its records through the real
  checks and run its symbol lookup on Purple-lib's own built NRO.

Both carry their own `svcQueryMemory` wrapper, because Forge exports no memory query and a C++
plugin built from the workspace template compiles against libnx's headers but links none of its
code.
