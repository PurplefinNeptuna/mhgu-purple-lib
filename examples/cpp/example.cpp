// A C++ Forge plugin (the workspace's C++ plugin template: g++ -std=c++17, no exceptions, no RTTI,
// no standard library) that adds one Mod Options page and one help topic through Purple-lib, and
// still loads when Purple-lib is missing. The Forge callbacks at the bottom show where to call it.
// Purple-lib's API.md explains every rule used below.
// Copyright (c) 2026 PurplefinNeptuna, MIT license.
#include <stddef.h>
#include <stdint.h>
#include "purplelib.h"

namespace purple {

// ---- Finding Purple-lib -------------------------------------------------------------------------

// svcQueryMemory (svc 0x6) as the kernel fills it, 40 bytes. Forge exports no mapping query, and a
// plugin built from the template links no libnx code, so it carries this small wrapper (the same
// register use as libnx's ARM32 svcQueryMemory).
struct MemoryInfo {
    uint64_t address, size;
    uint32_t type, attributes, permissions, ipc_refcount, device_refcount, padding;
};
static_assert(sizeof(MemoryInfo) == 40, "kernel MemoryInfo");

uint32_t query_memory(MemoryInfo *info, uint64_t address) {
    register uint32_t r0 __asm__("r0") = static_cast<uint32_t>(reinterpret_cast<uintptr_t>(info));
    register uint32_t r2 __asm__("r2") = static_cast<uint32_t>(address);
    register uint32_t r3 __asm__("r3") = static_cast<uint32_t>(address >> 32);
    register uint32_t r1 __asm__("r1");
    __asm__ volatile("svc 0x6" : "+r"(r0), "=r"(r1) : "r"(r2), "r"(r3) : "memory");
    return r0;
}

// `bytes` readable at `address`, by the kernel's mapping: never touch unmapped memory.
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

// No standard library: the two string helpers the lookup needs.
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

// A defined symbol of the NRO mapped at `base`. Forge maps an NRO's segments at their file offsets,
// so the dynamic table (through the header's MOD0 offset) and symbol values are offsets from
// `base`. Imports have value 0 and are skipped.
uint32_t nro_symbol(uint32_t base, const char *name) {
    const size_t length = length_of(name);
    if (!readable(base, 0x20) || word(base + 0x10) != 0x304f524eu /* "NRO0" */) return 0;
    const uint32_t mod0 = word(base + 4);
    if (!readable(base + mod0, 8) || word(base + mod0) != 0x30444f4du /* "MOD0" */) return 0;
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
        if (tag == 11 && value != 16) return 0;
    }
    if (!hash || !strtab || !symtab || !strsz || !readable(base + hash, 8)) return 0;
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

// Purple-lib's mapping: readable and executable, starting with an NRO header, defining
// purplelib_api_version.
uint32_t find_purple_lib() {
    uint64_t address = 0;
    for (int i = 0; i < 65536; i++) {
        MemoryInfo info;
        if (query_memory(&info, address) != 0 || info.size == 0 || info.address + info.size >= (1ull << 32)) return 0;
        const auto base = static_cast<uint32_t>(info.address);
        if ((info.permissions & 5) == 5 && nro_symbol(base, "purplelib_api_version")) return base;
        address = info.address + info.size;
    }
    return 0;
}

// ---- The mod's settings -------------------------------------------------------------------------

// Your mod's own state. `set` runs inside the game's update: store the value, nothing more.
volatile uint32_t g_enabled = 1, g_strength = 2;
volatile bool g_save_pending = false;

// Every string stays valid for the whole run: the game keeps the pointers.
const char *const OFF_ON[] = {"Off", "On"};
const char *const OFF_ON_FR[] = {"Désactivé", "Activé"};
const char *const STRENGTH[] = {"Low", "Medium", "High"};
const char *const PAGES[] = {
    "Example Mod adds a page under\r\nOptions > Mod Options.",
    "Its settings apply as soon as you\r\nchange them.",
};

const char *title(void *, uint32_t) { return "Example Mod"; }

bool row(void *, uint32_t language, uint32_t index, PurpleLibOptionRow *out) {
    const bool french = language == PURPLELIB_FRENCH;  // untranslated text falls back to English
    switch (index) {
    case 0:
        out->name = french ? "Activer" : "Enabled";
        out->help = french ? "Active ou désactive l'exemple." : "Turn the example on or off.";
        out->labels = french ? OFF_ON_FR : OFF_ON;
        out->label_count = 2;
        return true;
    case 1:
        out->name = "Strength";
        out->help = nullptr;
        out->labels = STRENGTH;
        out->label_count = 3;
        return true;
    default:
        return false;
    }
}

uint32_t get(void *, uint32_t index) { return index == 0 ? g_enabled : g_strength; }

void set(void *, uint32_t index, uint32_t value) {
    if (index == 0) g_enabled = value;
    else g_strength = value;
}

// From Purple-lib's forge_onUpdate after the window closed: flag a save for your own update.
void closed(void *) { g_save_pending = true; }

const char *help_page(void *, uint32_t, uint32_t index) { return index < 2 ? PAGES[index] : nullptr; }

const PurpleLibOptions OPTIONS = {sizeof(PurpleLibOptions), nullptr, title, 2, row, get, set, closed};
const PurpleLibHelp HELP = {sizeof(PurpleLibHelp), nullptr, 18 /* Village/Hub */, 2, title, help_page, nullptr};

// ---- Registration, from forge_onInit ------------------------------------------------------------

enum class Registered { Done, Missing, OtherVersion, Refused };

Registered register_with_purple_lib() {
    const uint32_t base = find_purple_lib();
    if (!base) return Registered::Missing;
    auto version = reinterpret_cast<PurpleLibVersionFn>(nro_symbol(base, "purplelib_api_version"));
    auto add_options = reinterpret_cast<PurpleLibAddOptionsFn>(nro_symbol(base, "purplelib_add_options"));
    auto add_help = reinterpret_cast<PurpleLibAddHelpFn>(nro_symbol(base, "purplelib_add_help"));
    if (!version || !add_options || !add_help) return Registered::Missing;
    if (version() != PURPLELIB_API_VERSION) return Registered::OtherVersion;
    const bool options = add_options(&OPTIONS);
    const bool help = add_help(&HELP);
    return options && help ? Registered::Done : Registered::Refused;
}

}  // namespace purple

// ---- The plugin's Forge callbacks (the template's plugin.cpp has the rest) ----------------------

extern "C" void forge_onInit() {
    // Missing: Purple-lib is not installed; the mod keeps working without it.
    const purple::Registered result = purple::register_with_purple_lib();
    (void)result;  // log it with Forge's forge_log_info / forge_log_warn (forge/log.h)
}

extern "C" void forge_onUpdate(float) {
    if (purple::g_save_pending) {
        purple::g_save_pending = false;
        // write your settings file here
    }
}
