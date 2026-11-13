/* Purple-lib API version 1, revision 2, for C++ (and C) Forge plugins.
 * Copyright (c) 2026 PurplefinNeptuna, MIT license.
 *
 * Purple-lib puts other mods' settings in the game's own Options window, under
 * Options > Mod Options, and adds their topics to the game's help screens. Your plugin does not
 * link against it: it finds Purple-lib's exported functions at run time (example.cpp shows how),
 * so it still loads and works when Purple-lib is not installed.
 *
 * The rules, in short (Purple-lib's API.md has them in full):
 *
 * - Register in your forge_onInit. Forge runs every plugin's forge_onInit before any
 *   forge_onUpdate, and Purple-lib closes registration at its first update. The plugins' load
 *   order does not matter.
 * - Call purplelib_api_version first and register only when it returns PURPLELIB_API_VERSION.
 *   Number and text rows (more than 16 values) need revision 2: purplelib_api_revision returns 2
 *   or more. A Purple-lib without that export is revision 1, and refuses a 36-byte record.
 * - The add functions copy your record. They return false when they refuse it: a wrong `size`,
 *   a missing required callback, a value out of range, a full registry (128 option sets, 128
 *   help topics) or a call after registration closed.
 * - Every string a callback returns must stay valid for as long as the game runs: the game's
 *   interface keeps the pointers. Use string literals or strings you never free. Strings are UTF-8.
 * - `get` and `set` run inside the game's update: keep them short, with no file access, no locks
 *   and no logging. `closed` and `open` run from Purple-lib's forge_onUpdate.
 *
 * Limits, and where each comes from. "Game" limits come from the game's own code, which
 * Purple-lib reuses; Purple-lib's own limits are its fixed storage and could grow in a later
 * API version.
 *
 * - 8 rows a page (game): the Options window pages rows in eights itself.
 * - 22 rows a set (game): the window's shared update opens the game's own confirm popups by row
 *   position, for any options page: on screen, the 7th and 8th rows of the 3rd page and the 1st
 *   row of the 4th. Counted from 0, as row indices are everywhere in this API, those are rows 22,
 *   23 and 24. A set stops before them.
 * - 16 labels a row (game): the window's row record holds sixteen label pointers. At least 2 is
 *   Purple-lib's rule: a row with one value cannot change.
 * - 65535 values a number or text row (game, revision 2): the window steps its value between a
 *   16-bit min and max. Purple-lib shows such a row as three labels around the current value, so
 *   the 16-label limit does not apply. Holding Left or Right repeats, at the game's menu speed.
 * - About 11 columns a value (guide): the game's own values are at most that wide in every
 *   language, a Chinese character counting two. Purple-lib copies each value text into 64 bytes,
 *   cut at a character boundary.
 * - Help categories 1..18 (game): category 0, the touch panels' help, shows a picture per topic
 *   from a table of 24, so an added topic there would show another topic's picture.
 * - 5 lines a help page (game): the page view's layout. About 40 characters a line is a guide
 *   for fitting the text, not a measured limit; a Chinese character takes two.
 * - 16 pages a help topic (Purple-lib): each added page borrows a valid message id 0..15 from the
 *   help screen's own text table, which holds more than 16 in every screen; Purple-lib then draws
 *   your text over it.
 * - 128 option sets and 128 help topics in all (Purple-lib): its registry's fixed size.
 * - 64 help topics a help screen, the game's own included (Purple-lib): its storage per screen.
 *   Topics past that are left out, the first registered kept, and Purple-lib logs a warning.
 */
#ifndef PURPLELIB_H
#define PURPLELIB_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define PURPLELIB_API_VERSION 1u
/* The revision with number and text rows and the 36-byte PurpleLibOptions. */
#define PURPLELIB_API_REVISION 2u

/* Row kinds (PurpleLibOptionRow.kind). In every kind a value is 0-based, below the row's value
 * count. A labels row shows labels[value]; a numbers row shows first + value * step, then suffix;
 * a text row shows what PurpleLibOptions.value_text returns for the value. */
enum {
    PURPLELIB_ROW_LABELS = 0,
    PURPLELIB_ROW_NUMBERS = 1,
    PURPLELIB_ROW_TEXT = 2,
};

/* PurpleLibOptionRow.flags: stop at the first and last value instead of wrapping around. */
enum { PURPLELIB_ROW_NO_WRAP = 1 };

/* The game's language byte, as the callbacks receive it. Any other value is English. Return your
 * English text for any language you do not translate: Purple-lib shows whatever you return. */
enum {
    PURPLELIB_FRENCH = 2,
    PURPLELIB_SPANISH = 3,
    PURPLELIB_GERMAN = 4,
    PURPLELIB_ITALIAN = 5,
    PURPLELIB_CHINESE_TRADITIONAL = 7,
    PURPLELIB_CHINESE_SIMPLIFIED = 8,
};

/* One row of your Mod Options page, filled by your `row` callback. Purple-lib zeroes it before
 * each call, so fields you leave alone are 0: a row that sets only the first four fields is a
 * labels row that wraps. */
typedef struct {
    /* The row's name, on the left. */
    const char *name;
    /* The help-bar line while the cursor is on the row, or NULL for none. */
    const char *help;
    /* Labels rows: label_count strings, one per value. */
    const char *const *labels;
    /* Labels rows: 2..16, the same at every call for a given row. 16 is the game's limit (the
     * window's row record holds sixteen labels); 2 is Purple-lib's. */
    uint32_t label_count;
    /* Revision 2 from here. PURPLELIB_ROW_LABELS (0), PURPLELIB_ROW_NUMBERS or PURPLELIB_ROW_TEXT. */
    uint32_t kind;
    /* Numbers and text rows: 2..65535 values, the same at every call. */
    uint32_t value_count;
    /* Numbers rows: the number value 0 shows. */
    int32_t first;
    /* Numbers rows: added for each value, not 0 (negative counts down). */
    int32_t step;
    /* Numbers rows: text after the number, such as "%", or NULL. */
    const char *suffix;
    /* PURPLELIB_ROW_NO_WRAP or 0. */
    uint32_t flags;
} PurpleLibOptionRow;

/* Your Mod Options page set. The window shows eight rows a page; L and R switch between the mods
 * that registered one. */
typedef struct {
    /* sizeof(PurpleLibOptions): 36 on the Switch (32, without value_text, is revision 1's). */
    uint32_t size;
    /* Passed back unchanged to every callback. */
    void *context;
    /* The window title, usually your mod's name. */
    const char *(*title)(void *context, uint32_t language);
    /* 1..22 rows, fixed at registration. 22 is the game's limit: the window opens its own confirm
     * popups at rows 22, 23 and 24 (counted from 0). */
    uint32_t row_count;
    /* Describe row `index`; return false only for an index you do not have. */
    bool (*row)(void *context, uint32_t language, uint32_t index, PurpleLibOptionRow *out);
    /* The row's current value, below its label_count. Runs inside the game's update. */
    uint32_t (*get)(void *context, uint32_t index);
    /* Apply a value at once. Called for every Left or Right while the player changes the row,
     * and with the old value when they cancel with B; there is no confirm step. Runs inside the
     * game's update. */
    void (*set)(void *context, uint32_t index, uint32_t value);
    /* Optional: called after the window closes, only when `set` ran while it was open. Runs from
     * Purple-lib's forge_onUpdate: save your settings here, or flag your own update to. */
    void (*closed)(void *context);
    /* Revision 2; required when a row is PURPLELIB_ROW_TEXT. The text of `value` in row `index`.
     * Purple-lib copies it at once, so it need only stay valid until your next call. */
    const char *(*value_text)(void *context, uint32_t language, uint32_t index, uint32_t value);
} PurpleLibOptions;

/* A help topic, added after the game's own topics in one help screen. Its pages turn with Left
 * and Right like the game's. */
typedef struct {
    /* sizeof(PurpleLibHelp): 28 on the Switch. */
    uint32_t size;
    /* Passed back unchanged to every callback. */
    void *context;
    /* The help screen, 1..18: 18 is the Help in the village and the hub, 5 the Smithy's, 16 the
     * Courier's (API.md lists all). 0, the touch panels' own help, is refused. */
    uint32_t category;
    /* 1..16 pages, Purple-lib's limit (each page borrows one of the screen's message ids 0..15). */
    uint32_t page_count;
    /* The topic's name in the topic list and the page title. */
    const char *(*title)(void *context, uint32_t language);
    /* One page: up to five lines joined with "\r\n" (the game's page layout). About 40
     * characters a line is a guide, not a measured limit; a Chinese character takes two. */
    const char *(*page)(void *context, uint32_t language, uint32_t index);
    /* Optional: when set, choosing the topic closes the help and calls this instead of showing
     * pages, for a mod with its own window. Runs from Purple-lib's forge_onUpdate. */
    void (*open)(void *context);
} PurpleLibHelp;

/* The records' sizes on the Switch, where pointers are 4 bytes. */
#if defined(__arm__) && defined(__cplusplus)
static_assert(sizeof(PurpleLibOptions) == 36, "Purple-lib API 1 revision 2 record size");
static_assert(sizeof(PurpleLibOptionRow) == 40, "Purple-lib API 1 revision 2 record size");
static_assert(sizeof(PurpleLibHelp) == 28, "Purple-lib API 1 record size");
#elif defined(__arm__)
_Static_assert(sizeof(PurpleLibOptions) == 36, "Purple-lib API 1 revision 2 record size");
_Static_assert(sizeof(PurpleLibOptionRow) == 40, "Purple-lib API 1 revision 2 record size");
_Static_assert(sizeof(PurpleLibHelp) == 28, "Purple-lib API 1 record size");
#endif

/* The exports, looked up by these names in Purple-lib's NRO: purplelib_api_version,
 * purplelib_api_revision (missing before revision 2), purplelib_add_options and
 * purplelib_add_help. */
typedef uint32_t (*PurpleLibVersionFn)(void);
typedef uint32_t (*PurpleLibRevisionFn)(void);
typedef bool (*PurpleLibAddOptionsFn)(const PurpleLibOptions *options);
typedef bool (*PurpleLibAddHelpFn)(const PurpleLibHelp *help);

#ifdef __cplusplus
}
#endif

#endif
