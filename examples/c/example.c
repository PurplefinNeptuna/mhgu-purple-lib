/* A C Forge plugin that adds one Mod Options page and one help topic through Purple-lib, and
 * still loads when Purple-lib is missing. Call example_register() from your forge_onInit.
 * Copyright (c) 2026 PurplefinNeptuna, MIT license.
 *
 * Built for the Switch with the workspace's C plugin flags (devkitARM, ARM mode); this file needs
 * only the C headers and purplelib.h. Purple-lib's API.md explains every rule used below.
 */
#include <stddef.h>
#include "purplelib.h"

/* ---- Finding Purple-lib ------------------------------------------------------------------ */

/* svcQueryMemory (svc 0x6) as the kernel fills it, 40 bytes. Forge exports no mapping query, so a
 * plugin carries this small wrapper (the same as libnx's ARM32 svcQueryMemory). */
typedef struct {
    uint64_t address, size;
    uint32_t type, attributes, permissions, ipc_refcount, device_refcount, padding;
} MemoryInfo;

static uint32_t query_memory(MemoryInfo *info, uint64_t address) {
    register uint32_t r0 __asm__("r0") = (uint32_t)(uintptr_t)info;
    register uint32_t r2 __asm__("r2") = (uint32_t)address;
    register uint32_t r3 __asm__("r3") = (uint32_t)(address >> 32);
    register uint32_t r1 __asm__("r1");
    __asm__ volatile("svc 0x6" : "+r"(r0), "=r"(r1) : "r"(r2), "r"(r3) : "memory");
    return r0;
}

/* `bytes` readable at `address`, by the kernel's mapping: never touch unmapped memory. */
static bool readable(uint32_t address, uint32_t bytes) {
    uint64_t at = address, end = (uint64_t)address + bytes;
    while (at < end) {
        MemoryInfo info;
        if (query_memory(&info, at) != 0 || info.type == 0 || !(info.permissions & 1)) return false;
        at = info.address + info.size;
    }
    return true;
}

static uint32_t word(uint32_t address) { return *(volatile const uint32_t *)(uintptr_t)address; }

/* Plugins link with -nostdlib, so no strlen/memcmp. */
static size_t length_of(const char *s) {
    size_t n = 0;
    while (s[n]) n++;
    return n;
}
static bool same(uint32_t address, const char *s, size_t n) {
    const volatile char *at = (const volatile char *)(uintptr_t)address;
    for (size_t i = 0; i < n; i++)
        if (at[i] != s[i]) return false;
    return true;
}

/* A defined symbol of the NRO mapped at `base`. Forge maps an NRO's segments at their file
 * offsets, so the dynamic table (through the header's MOD0 offset) and symbol values are offsets
 * from `base`. Imports have value 0 and are skipped. */
static uint32_t nro_symbol(uint32_t base, const char *name) {
    size_t length = length_of(name);
    if (!readable(base, 0x20) || word(base + 0x10) != 0x304f524eu /* "NRO0" */) return 0;
    uint32_t mod0 = word(base + 4);
    if (!readable(base + mod0, 8) || word(base + mod0) != 0x30444f4du /* "MOD0" */) return 0;
    uint32_t dynamic = mod0 + word(base + mod0 + 4);
    uint32_t hash = 0, strtab = 0, symtab = 0, strsz = 0;
    for (uint32_t i = 0; i < 32; i++) {
        uint32_t at = base + dynamic + i * 8;
        if (!readable(at, 8)) return 0;
        uint32_t tag = word(at), value = word(at + 4);
        if (tag == 0) break;
        if (tag == 4) hash = value;
        if (tag == 5) strtab = value;
        if (tag == 6) symtab = value;
        if (tag == 10) strsz = value;
        if (tag == 11 && value != 16) return 0;
    }
    if (!hash || !strtab || !symtab || !strsz || !readable(base + hash, 8)) return 0;
    uint32_t count = word(base + hash + 4);
    if (count < 2 || count > 4096) return 0;
    for (uint32_t i = 1; i < count; i++) {
        uint32_t at = base + symtab + i * 16;
        if (!readable(at, 8)) return 0;
        uint32_t st_name = word(at), st_value = word(at + 4);
        if (st_value == 0 || st_name >= strsz || !readable(base + strtab + st_name, length + 1)) continue;
        if (same(base + strtab + st_name, name, length + 1)) return base + st_value;
    }
    return 0;
}

/* Purple-lib's mapping: readable and executable, starting with an NRO header, defining
 * purplelib_api_version. */
static uint32_t find_purple_lib(void) {
    uint64_t address = 0;
    for (int i = 0; i < 65536; i++) {
        MemoryInfo info;
        if (query_memory(&info, address) != 0 || info.size == 0 || info.address + info.size >= (1ull << 32)) return 0;
        if ((info.permissions & 5) == 5 && nro_symbol((uint32_t)info.address, "purplelib_api_version")) return (uint32_t)info.address;
        address = info.address + info.size;
    }
    return 0;
}

/* ---- The mod's settings ------------------------------------------------------------------ */

/* Your mod's own state. `set` runs inside the game's update: store the value, nothing more. */
static volatile uint32_t g_enabled = 1, g_strength = 2;
static volatile bool g_save_pending;

/* Every string stays valid for the whole run: the game keeps the pointers. */
static const char *const OFF_ON[] = {"Off", "On"};
static const char *const STRENGTH[] = {"Low", "Medium", "High"};
static const char *const OFF_ON_FR[] = {"Désactivé", "Activé"};

static const char *title(void *context, uint32_t language) {
    (void)context; (void)language;
    return "Example Mod";
}

static bool row(void *context, uint32_t language, uint32_t index, PurpleLibRow *out) {
    (void)context;
    bool french = language == PURPLELIB_FRENCH;   /* untranslated text falls back to English */
    switch (index) {
    case 0:
        out->name = french ? "Activer" : "Enabled";
        out->help = french ? "Active ou désactive l'exemple." : "Turn the example on or off.";
        out->labels = french ? OFF_ON_FR : OFF_ON;
        out->label_count = 2;
        return true;
    case 1:
        out->name = "Strength";
        out->help = NULL;
        out->labels = STRENGTH;
        out->label_count = 3;
        return true;
    default:
        return false;
    }
}

static uint32_t get(void *context, uint32_t index) {
    (void)context;
    return index == 0 ? g_enabled : g_strength;
}

static void set(void *context, uint32_t index, uint32_t value) {
    (void)context;
    if (index == 0) g_enabled = value; else g_strength = value;
}

/* From Purple-lib's forge_onUpdate after the window closed: flag a save for your own code. */
static void closed(void *context) {
    (void)context;
    g_save_pending = true;
}

static const char *help_title(void *context, uint32_t language) {
    (void)context; (void)language;
    return "Example Mod";
}

static const char *help_page(void *context, uint32_t language, uint32_t index) {
    (void)context; (void)language;
    static const char *const PAGES[] = {
        "Example Mod adds a page under\r\nOptions > Mod Options.",
        "Its settings apply as soon as you\r\nchange them.",
    };
    return index < 2 ? PAGES[index] : NULL;
}

static const PurpleLibOptions OPTIONS = {
    sizeof(PurpleLibOptions), NULL, title, 2, row, get, set, closed,
};
static const PurpleLibHelp HELP = {
    sizeof(PurpleLibHelp), NULL, 18 /* Village/Hub */, 2, help_title, help_page, NULL,
};

/* ---- Registration, from forge_onInit ----------------------------------------------------- */

/* 0 registered, 1 Purple-lib missing (fine), 2 other API version, 3 refused. */
int example_register(void) {
    uint32_t base = find_purple_lib();
    if (!base) return 1;
    PurpleLibVersionFn version = (PurpleLibVersionFn)(uintptr_t)nro_symbol(base, "purplelib_api_version");
    PurpleLibAddOptionsFn add_options = (PurpleLibAddOptionsFn)(uintptr_t)nro_symbol(base, "purplelib_add_options");
    PurpleLibAddHelpFn add_help = (PurpleLibAddHelpFn)(uintptr_t)nro_symbol(base, "purplelib_add_help");
    if (!version || !add_options || !add_help) return 1;
    if (version() != PURPLELIB_API_VERSION) return 2;
    bool options = add_options(&OPTIONS);
    bool help = add_help(&HELP);
    return options && help ? 0 : 3;
}

/* Poll from your own forge_onUpdate: true once after Mod Options closed with changes. */
bool example_take_save(void) {
    bool pending = g_save_pending;
    g_save_pending = false;
    return pending;
}
