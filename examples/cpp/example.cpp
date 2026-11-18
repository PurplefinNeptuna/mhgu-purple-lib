// Purple-lib example for a C++ Forge plugin.
// Copyright (c) 2026 PurplefinNeptuna, MIT license.
//
// This file adds one Mod Options page (five rows, with a help topic of its own) and one help topic
// (two pages) through Purple-lib. The plugin still loads when Purple-lib is not installed, and we
// recommend that yours does its whole job without it too: keep your settings in your own file and
// treat the Mod Options page as an easier way to change them. It builds
// like the C++ plugin template: g++ -std=c++17, no exceptions, no RTTI, no standard library. Copy
// the `purple` namespace into your plugin.cpp, with purplelib_on_register and the Forge callbacks
// at the bottom of this file, and add purplelib_on_register to the symbols your plugin exports
// (the template's src/exports.txt, beside forge_onInit).
//
// What happens, in order:
//
// 1. Forge loads every plugin and runs every forge_onInit.
// 2. Purple-lib's first forge_onUpdate finds purplelib_on_register in your plugin's symbol table
//    and calls it with its table of functions.
// 3. purplelib_on_register checks the API version, keeps the table, then passes OPTIONS, HELP and
//    SET_HELP, which Purple-lib copies.
// 4. Purple-lib then checks the rows once and shows them. From then on it calls the
//    callbacks below: `title`, `row` and `value_text` to draw, `get` and `set` as the player
//    changes values, `closed` when the window closes after a change, `action` when the player
//    presses A on the "Window" row.
// 5. Your forge_onUpdate saves when `closed` flagged it, and your forge_onImGuiFreeRender draws
//    the window `action` opened, calling the table's hold_input every frame it is open.
//
// purplelib.h documents each record field; the Purple-lib book has the full rules.
#include <stdint.h>
#include "purplelib.h"

namespace purple {

// ---- The mod's settings ------------------------------------------------------------------------
//
// This example keeps four settings: Enabled (Off/On) and Strength (Low/Medium/High), two labels
// rows; Volume (0% to 100% in steps of 5), a numbers row that stops at both ends; and Letter (the
// 24 Greek letters), a text row that wraps. A value is 0-based in every row. Purple-lib never
// stores them: it asks `get` when it draws and calls `set` when the player changes one. A fifth
// row, Window, is an action row that opens the mod's own window.

// Your mod's own state. `set` and `get` run inside the game's update, so they only store and read
// these values: no file access, no locks, no logging there.
// Volume is 0..20 (0% to 100%); Letter is an index into LETTERS.
volatile uint32_t g_settings[4] = {1, 2, 16, 0};
volatile bool g_save_pending = false;
volatile bool g_window_open = false;
// Purple-lib's table, kept by purplelib_on_register; nullptr until then, so for the whole run when
// Purple-lib is missing.
const PurpleLibApi *g_api = nullptr;

// Every string handed to Purple-lib stays valid for the whole run, because the game's interface
// keeps the pointers: string literals and static arrays are.
const char *const OFF_ON[] = {"Off", "On"};
const char *const OFF_ON_FR[] = {"Désactivé", "Activé"};
const char *const STRENGTH[] = {"Low", "Medium", "High"};
const char *const OPEN[] = {"Open"};
const char *const LETTERS[24] = {
    "Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta", "Theta", "Iota", "Kappa", "Lambda", "Mu",
    "Nu", "Xi", "Omicron", "Pi", "Rho", "Sigma", "Tau", "Upsilon", "Phi", "Chi", "Psi", "Omega",
};
const char *const PAGES[] = {
    "Example Mod adds a page under\r\nOptions > Mod Options.",
    "Its settings apply as soon as you\r\nchange them.",
};

// The window title, and here also the help topic's title.
const char *title(void *, uint32_t) { return "Example Mod"; }

// Describe one row in the game's language. Purple-lib zeroes `out` first, so a labels row sets
// only the first four fields. This example translates only the first row into French; everything
// else returns English, which Purple-lib shows in every language.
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
        out->name = "Strength";
        // No help-bar line for this row.
        out->help = nullptr;
        out->labels = STRENGTH;
        out->label_count = 3;
        return true;
    case 2:
        // 21 values, shown as 0 + value * 5 and "%": 0% to 100%, stopping at both ends.
        out->name = "Volume";
        out->kind = PURPLELIB_ROW_NUMBERS;
        out->value_count = 21;
        out->first = 0;
        out->step = 5;
        out->suffix = "%";
        out->flags = PURPLELIB_ROW_NO_WRAP;
        return true;
    case 3:
        // 24 values, named by value_text; Left on Alpha wraps to Omega.
        out->name = "Letter";
        out->kind = PURPLELIB_ROW_TEXT;
        out->value_count = 24;
        return true;
    case 4:
        // A opens the mod's own window, through `action`; "Open" shows on the right.
        out->name = "Window";
        out->help = "Opens the example's own window.";
        out->kind = PURPLELIB_ROW_ACTION;
        out->labels = OPEN;
        out->label_count = 1;
        return true;
    default:
        return false;
    }
}

// A text row's value: here, the Greek letter at that index.
const char *value_text(void *, uint32_t, uint32_t index, uint32_t value) {
    return index == 3 && value < 24 ? LETTERS[value] : nullptr;
}

// The current value of a row, below its value count.
uint32_t get(void *, uint32_t index) { return index < 4 ? g_settings[index] : 0; }

// Apply a value at once. Purple-lib calls this for every step, held steps included, and with the
// old value when the player cancels with B, so the mod is always in the state the window shows.
void set(void *, uint32_t index, uint32_t value) {
    if (index < 4) g_settings[index] = value;
}

// A was pressed on the Window row: open the window forge_onImGuiFreeRender draws.
void action(void *, uint32_t index) {
    if (index == 4) g_window_open = true;
}

// The window closed after a change. This runs from Purple-lib's forge_onUpdate, so it could save
// here; this example flags its own forge_onUpdate instead, to keep file access in one place.
void closed(void *) { g_save_pending = true; }

// The page's own help topic: its title and pages.
const char *const ROW_PAGES[] = {
    "Volume runs from 0% to 100% in steps\r\nof 5; hold Left or Right to run it.",
    "Letter picks one of the 24 Greek\r\nletters; it wraps around.",
};
const char *row_help_title(void *, uint32_t) { return "About the rows"; }
const char *row_help_page(void *, uint32_t, uint32_t index) { return index < 2 ? ROW_PAGES[index] : nullptr; }

// One help page, or nullptr past the end.
const char *help_page(void *, uint32_t, uint32_t index) { return index < 2 ? PAGES[index] : nullptr; }

// The records Purple-lib copies. Fields in order: size, context, title, row count, row, get, set,
// closed, value_text, action; then size, context, category (18 is the village and hub Help), page
// count, title, page, open (nullptr: show the pages).
const PurpleLibOptions OPTIONS = {sizeof(PurpleLibOptions), nullptr, title, 5, row, get, set, closed, value_text, action};
const PurpleLibHelp HELP = {sizeof(PurpleLibHelp), nullptr, 18, 2, title, help_page, nullptr};
// A topic of the page's own help screen, which the help button opens: category 0.
const PurpleLibHelp SET_HELP = {sizeof(PurpleLibHelp), nullptr, 0, 2, row_help_title, row_help_page, nullptr};

// ---- Registration ------------------------------------------------------------------------------

// Waiting: Purple-lib has not called yet. After your second forge_onUpdate that means it is not
// installed, or is older than API version 3; the mod keeps working without it.
enum class Registered { Waiting, OlderVersion, Refused, Done };
Registered g_registered = Registered::Waiting;

// Register the three records with Purple-lib's table.
void register_with(const PurpleLibApi *api) {
    // An older Purple-lib lacks what this header uses: do not register. A newer one is fine.
    // `version` is the table's first word in every version.
    if (!api || api->version < PURPLELIB_API_VERSION) {
        g_registered = Registered::OlderVersion;
        return;
    }
    g_api = api;
    const bool options = api->add_options(&OPTIONS);
    // The page's help topics go after the page itself.
    const bool help = api->add_help(&HELP) && options && api->add_set_help(&OPTIONS, &SET_HELP);
    g_registered = options && help ? Registered::Done : Registered::Refused;
}

// End of namespace purple.
}

// ---- What the plugin exports (the template's plugin.cpp has the rest) ---------------------------

// Purple-lib calls this once, from its first forge_onUpdate, with its table of functions. It finds
// the function by this name in your plugin's symbol table. Registration is open only during this
// call.
extern "C" void purplelib_on_register(const PurpleLibApi *api) {
    purple::register_with(api);
    // Log purple::g_registered with Forge's forge_log_info / forge_log_warn (forge/log.h).
}

// Save after Mod Options closed with changes.
extern "C" void forge_onUpdate(float) {
    if (purple::g_save_pending) {
        purple::g_save_pending = false;
        // Write your settings file here.
    }
}

// Your own window, opened by the Window row, and a preview beside the Options window while this
// example's page is on screen and its help is not covering it.
extern "C" void forge_onImGuiFreeRender() {
    if (purple::g_api && purple::g_api->options_shown(&purple::OPTIONS) &&
        !purple::g_api->help_shown(&purple::OPTIONS)) {
        // The cursor's row on the page, for the preview to show what it changes.
        const int32_t row = purple::g_api->options_row(&purple::OPTIONS);
        // Draw the preview here with ImGui; it takes no input, so the Options window keeps working.
        (void)row;
    }
    if (purple::g_window_open) {
        // Keep the game from reacting to the buttons while the window is open.
        if (purple::g_api) purple::g_api->hold_input();
        // Draw the window here with ImGui, reading its buttons with forge_input_isDown
        // (forge/input.h): ImGui's controller navigation gets no input on MHGURecomp with its
        // overlay closed. Set purple::g_window_open = false when it closes.
    }
}
