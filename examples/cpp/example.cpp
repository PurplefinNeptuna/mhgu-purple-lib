// Purple-lib example for a C++ Forge plugin.
// Copyright (c) 2026 PurplefinNeptuna, MIT license.
//
// One Mod Options page with six rows and a help topic of its own, a second page its More row
// opens, and one two-page topic in the village and hub Help. Each function here has the same name,
// inputs and result as its Rust twin in example.rs.
//
// - `title`, `row`, `value_text`, `value_help`, `get`, `set`, `action` and `closed` are the page's
//   callbacks; `more_title`, `more_row`, `more_get` and `more_set` are the second page's.
// - `about_title` and `about_page` are the page's own help topic, `help_page` the Help topic's.
// - `register_with` checks the table's version, keeps it and registers the four records.
// - `take_save` says once that the window closed after a change, so your update can save.
// - `window_open` and `close_window` track the window the Window row opens.
// - `preview_row` is the row a preview beside the page should show, or -1 for no preview.
//
// The plugin still loads without Purple-lib, and we recommend that yours does its whole job
// without it too: keep your settings in your own file and treat the page as an easier way to
// change them. It builds like the C++ plugin template: g++ -std=c++17, no exceptions, no RTTI, no
// standard library. Add purplelib_on_register to the symbols your plugin exports (the template's
// src/exports.txt, beside forge_onInit). The Forge callbacks at the bottom use the rest.
#include <stdint.h>
#include "purplelib.h"

// ---- 1. The settings ---------------------------------------------------------------------------

// ANCHOR: settings
// Enabled (Off/On) and Strength (Low/Medium/High) are labels rows. Volume is a numbers row, 0% to
// 100% in steps of 5, so its value runs 0..20, gray while Enabled is Off. Letter is a text row, an
// index into LETTERS. Row 4, Window, is an action row and row 5, More, a page row: neither has a
// value. Sound (Off/On) is the second page's only row. Purple-lib never stores a value: it asks
// `get` and calls `set`.
volatile uint32_t g_settings[4] = {1, 2, 16, 0};
volatile uint32_t g_sound = 1;
volatile bool g_save_pending = false;
volatile bool g_window_open = false;
// Purple-lib's table, kept by register_with. nullptr for the whole run without Purple-lib.
const PurpleLibApi *g_api = nullptr;
// ANCHOR_END: settings

// ANCHOR: labels
// Every string handed to Purple-lib must stay valid for the whole run, because the game's
// interface keeps the pointers. String literals and static arrays do.
const char *const OFF_ON[] = {"Off", "On"};
const char *const OFF_ON_FR[] = {"Désactivé", "Activé"};
const char *const STRENGTH[] = {"Low", "Medium", "High"};
const char *const OPEN[] = {"Open"};
const char *const LETTERS[24] = {
    "Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta", "Theta", "Iota", "Kappa", "Lambda", "Mu",
    "Nu", "Xi", "Omicron", "Pi", "Rho", "Sigma", "Tau", "Upsilon", "Phi", "Chi", "Psi", "Omega",
};
// ANCHOR_END: labels

// ---- 2. The page's callbacks -------------------------------------------------------------------

// ANCHOR: title
// The page's name in the Mod Options list and its window title. The Help topic uses it too.
const char *title(void *, uint32_t) { return "Example Mod"; }
// ANCHOR_END: title

// ANCHOR: row
// Describes one row in the game's language. Purple-lib zeroes `out` first, so a labels row fills
// only its first four fields. Only the first row has French; the rest is English in every language.
bool row(void *, uint32_t language, uint32_t index, PurpleLibOptionRow *out) {
    const bool french = language == PURPLELIB_FRENCH;
    switch (index) {
    case 0:
        out->name = french ? "Activer" : "Enabled";
        out->help = french ? "Active ou désactive l'exemple." : "Turn the example on or off.";
        out->labels = french ? OFF_ON_FR : OFF_ON;
        out->label_count = 2;
        return true;
    case 1:
        // No help-bar line for this row.
        out->name = "Strength";
        out->labels = STRENGTH;
        out->label_count = 3;
        return true;
    case 2:
        // 21 values shown as 0 + value * 5, then "%". It stops at both ends, and is gray while
        // Enabled is Off: Purple-lib asks again after every change, so it follows at once.
        out->name = "Volume";
        out->help = "Gray while Enabled is Off.";
        out->kind = PURPLELIB_ROW_NUMBERS;
        out->value_count = 21;
        out->first = 0;
        out->step = 5;
        out->suffix = "%";
        out->flags = PURPLELIB_ROW_NO_WRAP;
        if (g_settings[0] == 0) {
            out->flags |= PURPLELIB_ROW_DISABLED;
        }
        return true;
    case 3:
        // 24 values named by value_text. A shows them as a list to pick from.
        out->name = "Letter";
        out->kind = PURPLELIB_ROW_TEXT;
        out->value_count = 24;
        out->flags = PURPLELIB_ROW_LIST;
        return true;
    case 4:
        // A calls `action`. "Open" shows on the right.
        out->name = "Window";
        out->help = "Opens the example's own window.";
        out->kind = PURPLELIB_ROW_ACTION;
        out->labels = OPEN;
        out->label_count = 1;
        return true;
    case 5:
        // A opens the page whose `parent` and `parent_row` name this row: OPTIONS_MORE.
        out->name = "More";
        out->help = "Opens a second page.";
        out->kind = PURPLELIB_ROW_PAGE;
        out->labels = OPEN;
        out->label_count = 1;
        return true;
    default:
        return false;
    }
}
// ANCHOR_END: row

// ANCHOR: value_text
// The text row's value: the Greek letter at that index.
const char *value_text(void *, uint32_t, uint32_t index, uint32_t value) {
    return index == 3 && value < 24 ? LETTERS[value] : nullptr;
}
// ANCHOR_END: value_text

// ANCHOR: value_help
// The help line for one letter while the Letter list is open. The first and last letters have
// their own; nullptr shows the row's help line for the rest.
const char *value_help(void *, uint32_t, uint32_t index, uint32_t value) {
    if (index != 3) return nullptr;
    if (value == 0) return "Alpha is the first letter.";
    if (value == 23) return "Omega is the last letter.";
    return nullptr;
}
// ANCHOR_END: value_help

// ANCHOR: get_set
// A row's value, below its count.
uint32_t get(void *, uint32_t index) { return index < 4 ? g_settings[index] : 0; }

// Applies a value at once. Purple-lib calls this at every step, held steps included, and with the
// old value when the player cancels with B. So the mod is always in the state the window shows.
void set(void *, uint32_t index, uint32_t value) {
    if (index < 4) g_settings[index] = value;
}
// ANCHOR_END: get_set

// ANCHOR: action
// A on the Window row opens the window forge_onImGuiFreeRender draws.
void action(void *, uint32_t index) {
    if (index == 4) g_window_open = true;
}

// Whether the window is open, and a way to close it.
bool window_open() { return g_window_open; }
void close_window() { g_window_open = false; }
// ANCHOR_END: action

// ANCHOR: closed
// The window closed after a change. This runs from Purple-lib's forge_onUpdate, so it could save
// here. The example flags its own forge_onUpdate instead, to keep file access in one place.
void closed(void *) { g_save_pending = true; }

// True once after the window closed with changes.
bool take_save() {
    const bool save = g_save_pending;
    g_save_pending = false;
    return save;
}
// ANCHOR_END: closed

// ---- The second page --------------------------------------------------------------------------

// ANCHOR: more
// The page More opens. It is a whole page of its own, with its own title, rows, get and set.
const char *more_title(void *, uint32_t) { return "More settings"; }
bool more_row(void *, uint32_t, uint32_t index, PurpleLibOptionRow *out) {
    if (index != 0) return false;
    out->name = "Sound";
    out->labels = OFF_ON;
    out->label_count = 2;
    return true;
}
uint32_t more_get(void *, uint32_t) { return g_sound; }
void more_set(void *, uint32_t, uint32_t value) { g_sound = value; }
// ANCHOR_END: more

// ---- 3. Help topics ----------------------------------------------------------------------------

// ANCHOR: help
// The Help topic's two pages, or nullptr past the end.
const char *const PAGES[] = {
    "Example Mod adds a page under\r\nOptions > Mod Options.",
    "Its settings apply as soon as you\r\nchange them.",
};
const char *help_page(void *, uint32_t, uint32_t index) { return index < 2 ? PAGES[index] : nullptr; }
// ANCHOR_END: help

// ANCHOR: about
// The page's own help topic.
const char *const ABOUT[] = {
    "Volume runs from 0% to 100% in steps\r\nof 5. Hold Left or Right to keep\r\nstepping.",
    "Letter picks one of the 24 Greek\r\nletters. A shows them as a list.",
};
const char *about_title(void *, uint32_t) { return "About the rows"; }
const char *about_page(void *, uint32_t, uint32_t index) { return index < 2 ? ABOUT[index] : nullptr; }
// ANCHOR_END: about

// ---- 4. Registration ---------------------------------------------------------------------------

// ANCHOR: records
// The records Purple-lib copies. PurpleLibOptions holds, in order: size, context, title, row
// count, row, get, set, closed, value_text, action, value_help, parent, parent row. The second
// page names row 5 of OPTIONS as its parent row. PurpleLibHelp holds size, context, category,
// page count, title, page, open. Category 18 is the village and hub Help, and 0 the page's own
// help. A null `open` shows the pages.
const PurpleLibOptions OPTIONS = {
    sizeof(PurpleLibOptions), nullptr, title, 6, row, get, set, closed, value_text, action, value_help, nullptr, 0,
};
const PurpleLibOptions OPTIONS_MORE = {
    sizeof(PurpleLibOptions), nullptr, more_title, 1, more_row, more_get, more_set, closed, nullptr, nullptr, nullptr,
    &OPTIONS, 5,
};
const PurpleLibHelp HELP = {sizeof(PurpleLibHelp), nullptr, 18, 2, title, help_page, nullptr};
const PurpleLibHelp PAGE_HELP = {sizeof(PurpleLibHelp), nullptr, 0, 2, about_title, about_page, nullptr};
// ANCHOR_END: records

// ANCHOR: register
// Waiting: Purple-lib hasn't called yet. After your second forge_onUpdate, that means it isn't
// installed, is older than r17 or refused to start. The mod keeps working without it.
enum class Registered { Waiting, OlderVersion, Refused, Done };
Registered g_registered = Registered::Waiting;

// Checks the version, keeps the table and registers the four records. Call it only from
// purplelib_on_register: registration is open during that call alone.
Registered register_with(const PurpleLibApi *api) {
    // An older Purple-lib lacks what this header uses. A newer one is fine.
    if (!api || api->version < PURPLELIB_API_VERSION) return Registered::OlderVersion;
    g_api = api;
    const bool page = api->add_options(&OPTIONS);
    // The second page may come before or after its parent: Purple-lib links them when
    // registration closes.
    const bool more = api->add_options(&OPTIONS_MORE);
    // The page's own topic goes after the page.
    const bool page_help = page && api->add_set_help(&OPTIONS, &PAGE_HELP);
    const bool help = api->add_help(&HELP);
    return page && more && page_help && help ? Registered::Done : Registered::Refused;
}

// How the registration went.
Registered registered() { return g_registered; }
// ANCHOR_END: register

// ---- 5. Drawing beside the page ----------------------------------------------------------------

// ANCHOR: preview
// The row a preview beside the page should show: the cursor's row while the page is on screen and
// its own help isn't covering it, or -1 for no preview.
int32_t preview_row() {
    if (!g_api || !g_api->options_shown(&OPTIONS) || g_api->help_shown(&OPTIONS)) return -1;
    return g_api->options_row(&OPTIONS);
}
// ANCHOR_END: preview

// ---- What the plugin exports (the template's plugin.cpp has the rest) ---------------------------

// ANCHOR: exports
// Purple-lib calls this once, from its first forge_onUpdate, with its table. It finds the function
// by this name in your plugin's symbol table.
extern "C" void purplelib_on_register(const PurpleLibApi *api) {
    g_registered = register_with(api);
    // Log registered() with Forge's forge_log_info or forge_log_warn (forge/log.h).
}

extern "C" void forge_onUpdate(float) {
    if (take_save()) {
        // Write your settings file here.
    }
}

extern "C" void forge_onImGuiFreeRender() {
    const int32_t cursor = preview_row();
    if (cursor >= 0) {
        // Draw the preview here with ImGui, showing what row `cursor` changes. It takes no input.
    }
    if (window_open()) {
        // Keep the game from reacting to the buttons while the window is open.
        if (g_api) g_api->hold_input();
        // Draw the window here with ImGui. Read its buttons with forge_input_isDown (forge/input.h),
        // and call close_window() when the player closes it.
    }
}
// ANCHOR_END: exports
