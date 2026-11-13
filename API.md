# Purple-lib API for other mods

Purple-lib exports three C functions. A Forge plugin uses them to put its settings in the
game's Options window, under **Options > Mod Options**, and its help in the game's help screens.
Your mod does not link against Purple-lib. Look each function up by name at run time, so your
mod still loads and works when Purple-lib is missing.

## Header

```c
#include <stdbool.h>
#include <stdint.h>

typedef struct {
    const char *name;            // row name
    const char *help;            // help-bar line while the cursor is on the row, or NULL
    const char *const *labels;   // label_count strings: the row's value is an index into them
    uint32_t label_count;        // 2..16
} PurpleLibOptionRow;

typedef struct {
    uint32_t size;               // sizeof(PurpleLibOptions): 32
    void *context;               // passed back to every callback
    const char *(*title)(void *context, uint32_t language);   // window title, usually your mod's name
    uint32_t row_count;          // 1..22, fixed
    bool (*row)(void *context, uint32_t language, uint32_t index, PurpleLibOptionRow *out);
    uint32_t (*get)(void *context, uint32_t index);
    void (*set)(void *context, uint32_t index, uint32_t value);
    void (*closed)(void *context);                            // optional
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

uint32_t purplelib_api_version(void);                         // returns 1
bool purplelib_add_options(const PurpleLibOptions *options);
bool purplelib_add_help(const PurpleLibHelp *help);
```

Both `add` functions copy the record and return false when they refuse it: a wrong `size`, a
missing required callback, a value outside its range, a full registry (128 option sets, 128 help
topics), or a call after registration closed. A help screen holds 64 topics, the game's own
included: topics past that are left out at the first update, the first registered kept, with a
warning in the log.

## When to call

Call `purplelib_api_version` first and register only when it returns the version you were
built for. Register in your `forge_onInit`. Forge runs every plugin's `forge_onInit` before any
`forge_onUpdate`, and Purple-lib closes registration at its first update. The plugins' load
order does not matter: the exports work before Purple-lib's own `forge_onInit` has run.

At its first update Purple-lib calls `title` and every `row` once. A set whose callback returns
null or false, or whose row is malformed, is dropped with a warning in the log. A row's label
count must stay as it was at that check.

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
Mod Options opens the game's own Options window with your rows, eight to a page. L and R
switch between the registered mods. A row's value is shown as `labels[value]` and changes with
A, then Left and Right, wrapping at both ends.

Every index the callbacks receive counts from 0: row `index` 0 is the first row of the first
page, row 8 the first of the second page, and help page `index` 0 is a topic's first page.
A value is a 0-based index into `labels`.

- `get` returns the row's current value, below its `label_count`.
- `set` is called for every Left or Right while the row is being changed, and again with the
  old value when the player cancels with B. Apply the value at once: there is no confirm step.
- `closed` is called after the window closes, only when `set` ran while it was open. Save your
  settings here.

`get` and `set` run inside the game's update. Keep them short: no file access, no locks, no
logging. `closed`, `title`, `row` and the help callbacks may run in either place; only
`closed` and `open` are guaranteed to run from Purple-lib's `forge_onUpdate`.

## Help topics

Each topic appears after the game's own topics in one help screen. Its pages turn with Left
and Right like the game's. A page holds up to five lines joined with `"\r\n"`, about 40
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
interface keeps the pointers. Use static strings, or strings you allocate once and never free.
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

Two complete, built and tested examples add the same two-row page and two-page help topic:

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
