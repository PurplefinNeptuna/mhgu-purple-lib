// Purple-lib example for a C++ Forge plugin.
// Copyright (c) 2026 PurplefinNeptuna, MIT license.
//
// This file adds one Mod Options page (five rows, with a help topic of its own) and one help topic
// (two pages) through
// Purple-lib, and the plugin still loads when Purple-lib is not installed. It is written as the
// workspace's C++ plugin template is: g++ -std=c++17, no exceptions, no RTTI, no standard
// library. Copy the `purple` namespace into your plugin.cpp and call it from your Forge callbacks,
// as the two at the bottom of this file do.
//
// What happens, in order:
//
// 1. forge_onInit calls register_with_purple_lib().
// 2. That finds Purple-lib's NRO in memory and looks up its exported functions by name
//    (find_purple_lib, nro_symbol).
// 3. It checks the API version, then passes OPTIONS, HELP and SET_HELP, which Purple-lib copies.
// 4. Purple-lib's first update checks the rows once, then shows them. From then on it calls the
//    callbacks below: `title`, `row` and `value_text` to draw, `get` and `set` as the player
//    changes values, `closed` when the window closes after a change, `action` when the player
//    presses A on the "Window" row.
// 5. Your forge_onUpdate saves when `closed` flagged it, and your forge_onImGuiFreeRender draws
//    the window `action` opened, calling purplelib_hold_input every frame it is open.
//
// purplelib.h documents each record field; Purple-lib's API.md has the full rules.
#include <stddef.h>
#include <stdint.h>
#include "purplelib.h"

namespace purple {

// ---- Finding Purple-lib ------------------------------------------------------------------------
//
// nn::ro::LookupSymbol finds only the game's own modules, and Forge has no lookup for another
// plugin's symbols. So the plugin walks the process's memory map with svcQueryMemory, looking for
// a readable and executable mapping that starts with an NRO header and defines
// purplelib_api_version, then reads the other functions from the same symbol table.

// svcQueryMemory's output, 40 bytes, as the kernel fills it.
struct MemoryInfo {
    uint64_t address, size;
    uint32_t type, attributes, permissions, ipc_refcount, device_refcount, padding;
};
static_assert(sizeof(MemoryInfo) == 40, "kernel MemoryInfo");

// svcQueryMemory (svc 0x6). Forge exports no memory query, and a plugin built from the template
// compiles against libnx's headers but links none of its code, so the plugin carries this small
// wrapper. It uses the registers as libnx's ARM32 svcQueryMemory does: r0 the output, r2:r3 the
// address in; r0 the result, r1 the page info out.
uint32_t query_memory(MemoryInfo *info, uint64_t address) {
    register uint32_t r0 __asm__("r0") = static_cast<uint32_t>(reinterpret_cast<uintptr_t>(info));
    register uint32_t r2 __asm__("r2") = static_cast<uint32_t>(address);
    register uint32_t r3 __asm__("r3") = static_cast<uint32_t>(address >> 32);
    register uint32_t r1 __asm__("r1");
    __asm__ volatile("svc 0x6" : "+r"(r0), "=r"(r1) : "r"(r2), "r"(r3) : "memory");
    return r0;
}

// Whether `bytes` at `address` are mapped readable. Every read below checks first, so a mapping
// that is not Purple-lib, or not an NRO at all, can never fault the game.
bool readable(uint32_t address, uint32_t bytes) {
    uint64_t at = address;
    const uint64_t end = static_cast<uint64_t>(address) + bytes;
    while (at < end) {
        MemoryInfo info;
        if (query_memory(&info, at) != 0 || info.type == 0 || !(info.permissions & 1)) return false;
        at = info.address + info.size;
    }
    return true;
}

uint32_t word(uint32_t address) { return *reinterpret_cast<volatile const uint32_t *>(address); }

// The plugin links no standard library, so the two string helpers the lookup needs are here.
size_t length_of(const char *s) {
    size_t n = 0;
    while (s[n]) n++;
    return n;
}
bool same(uint32_t address, const char *s, size_t n) {
    auto *at = reinterpret_cast<const volatile char *>(address);
    for (size_t i = 0; i < n; i++)
        if (at[i] != s[i]) return false;
    return true;
}

// The address of a defined symbol of the NRO mapped at `base`, or 0.
//
// Forge maps an NRO's segments at their file offsets, so every offset in its dynamic table is an
// offset from `base`: the header's word +4 locates MOD0, MOD0's word +4 locates the dynamic table,
// and its tags give the hash table (4), the string table (5), the symbol table (6) and the string
// table's size (10). Each 16-byte symbol holds its name's offset and its value; imports have
// value 0 and are skipped.
uint32_t nro_symbol(uint32_t base, const char *name) {
    const size_t length = length_of(name);
    // "NRO0" at +0x10.
    if (!readable(base, 0x20) || word(base + 0x10) != 0x304f524eu) return 0;
    const uint32_t mod0 = word(base + 4);
    // "MOD0", then the offset of the dynamic table from MOD0.
    if (!readable(base + mod0, 8) || word(base + mod0) != 0x30444f4du) return 0;
    const uint32_t dynamic = mod0 + word(base + mod0 + 4);
    uint32_t hash = 0, strtab = 0, symtab = 0, strsz = 0;
    for (uint32_t i = 0; i < 32; i++) {
        const uint32_t at = base + dynamic + i * 8;
        if (!readable(at, 8)) return 0;
        const uint32_t tag = word(at), value = word(at + 4);
        if (tag == 0) break;
        if (tag == 4) hash = value;
        if (tag == 5) strtab = value;
        if (tag == 6) symtab = value;
        if (tag == 10) strsz = value;
        // Only 16-byte ELF32 symbols.
        if (tag == 11 && value != 16) return 0;
    }
    if (!hash || !strtab || !symtab || !strsz || !readable(base + hash, 8)) return 0;
    // The hash table's second word is the symbol count.
    const uint32_t count = word(base + hash + 4);
    if (count < 2 || count > 4096) return 0;
    for (uint32_t i = 1; i < count; i++) {
        const uint32_t at = base + symtab + i * 16;
        if (!readable(at, 8)) return 0;
        const uint32_t st_name = word(at), st_value = word(at + 4);
        if (st_value == 0 || st_name >= strsz || !readable(base + strtab + st_name, length + 1)) continue;
        if (same(base + strtab + st_name, name, length + 1)) return base + st_value;
    }
    return 0;
}

// Purple-lib's mapping, or 0 when it is not loaded. The kernel reports each mapping, and each free
// range, as one block, so the walk visits each once.
uint32_t find_purple_lib() {
    uint64_t address = 0;
    for (int i = 0; i < 65536; i++) {
        MemoryInfo info;
        if (query_memory(&info, address) != 0 || info.size == 0 || info.address + info.size >= (1ull << 32)) return 0;
        const auto base = static_cast<uint32_t>(info.address);
        // Read (1) and execute (4): code, where an NRO's header sits.
        if ((info.permissions & 5) == 5 && nro_symbol(base, "purplelib_api_version")) return base;
        address = info.address + info.size;
    }
    return 0;
}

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
// purplelib_hold_input, found at registration, and purplelib_options_shown and
// purplelib_options_row, which a Purple-lib before r12 lacks (then nullptr).
PurpleLibHoldInputFn g_hold_input = nullptr;
PurpleLibOptionsShownFn g_options_shown = nullptr;
PurpleLibOptionsRowFn g_options_row = nullptr;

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

// ---- Registration, from forge_onInit -----------------------------------------------------------

enum class Registered { Done, Missing, OtherVersion, Refused };

// Find Purple-lib and register both records. Missing is normal when Purple-lib is not installed.
Registered register_with_purple_lib() {
    const uint32_t base = find_purple_lib();
    if (!base) return Registered::Missing;
    auto version = reinterpret_cast<PurpleLibVersionFn>(nro_symbol(base, "purplelib_api_version"));
    auto add_options = reinterpret_cast<PurpleLibAddOptionsFn>(nro_symbol(base, "purplelib_add_options"));
    auto add_help = reinterpret_cast<PurpleLibAddHelpFn>(nro_symbol(base, "purplelib_add_help"));
    auto hold_input = reinterpret_cast<PurpleLibHoldInputFn>(nro_symbol(base, "purplelib_hold_input"));
    if (!version || !add_options || !add_help || !hold_input) return Registered::Missing;
    // Another version lays out the records differently: do not register.
    if (version() != PURPLELIB_API_VERSION) return Registered::OtherVersion;
    g_hold_input = hold_input;
    g_options_shown = reinterpret_cast<PurpleLibOptionsShownFn>(nro_symbol(base, "purplelib_options_shown"));
    g_options_row = reinterpret_cast<PurpleLibOptionsRowFn>(nro_symbol(base, "purplelib_options_row"));
    const bool options = add_options(&OPTIONS);
    bool help = add_help(&HELP);
    // Optional: a Purple-lib before r15 has no page help screens. Add its topics after the page.
    auto add_set_help = reinterpret_cast<PurpleLibAddSetHelpFn>(nro_symbol(base, "purplelib_add_set_help"));
    if (options && add_set_help && !add_set_help(&OPTIONS, &SET_HELP)) help = false;
    return options && help ? Registered::Done : Registered::Refused;
}

// End of namespace purple.
}

// ---- The plugin's Forge callbacks (the template's plugin.cpp has the rest) ---------------------

// Register while Purple-lib still accepts it: in forge_onInit, before any forge_onUpdate.
extern "C" void forge_onInit() {
    const purple::Registered result = purple::register_with_purple_lib();
    // Log the result with Forge's forge_log_info / forge_log_warn (forge/log.h). Missing means
    // Purple-lib is not installed; the mod keeps working without it.
    (void)result;
}

// Save after Mod Options closed with changes.
extern "C" void forge_onUpdate(float) {
    if (purple::g_save_pending) {
        purple::g_save_pending = false;
        // Write your settings file here.
    }
}

// Your own window, opened by the Window row, and a preview beside the Options window while this
// example's page is on screen.
extern "C" void forge_onImGuiFreeRender() {
    if (purple::g_options_shown && purple::g_options_shown(&purple::OPTIONS)) {
        // The cursor's row on the page, for the preview to show what it changes.
        const int32_t row = purple::g_options_row ? purple::g_options_row(&purple::OPTIONS) : -1;
        // Draw the preview here with ImGui; it takes no input, so the Options window keeps working.
        (void)row;
    }
    if (purple::g_window_open) {
        // Keep the game from reacting to the buttons while the window is open.
        if (purple::g_hold_input) purple::g_hold_input();
        // Draw the window here with ImGui, reading its buttons with forge_input_isDown
        // (forge/input.h): ImGui's controller navigation gets no input on MHGURecomp with its
        // overlay closed. Set purple::g_window_open = false when it closes.
    }
}
