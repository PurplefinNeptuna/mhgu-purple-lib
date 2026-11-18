# Getting started

Purple-lib lets your Forge plugin add a page of settings to the game's Options window, under
**Options > Mod Options**, and add topics to the game's help screens.

Signatures and examples here are in C. They also compile as C++20; with an older C++ standard,
fill the records' fields in order instead of by name, as the [C++ plugin](../examples-code/cpp.md)
does. The [Rust plugin](../examples-code/rust.md) has the same records for forge-rs.

## How your plugin talks to Purple-lib

Your plugin does not link against Purple-lib. Instead:

1. Your plugin defines and exports one function, [`purplelib_on_register`](../functions/on-register.md).
2. When the game starts, Purple-lib finds that function by name and calls it once, passing a
   table of its own functions ([`PurpleLibApi`](../records/api.md)).
3. Inside that call you register your page and help topics with the functions in the table, such
   as [`add_options`](../functions/add-options.md).
4. From then on Purple-lib calls your callbacks to draw the page and change your settings.

If Purple-lib is not installed, nothing ever calls `purplelib_on_register`, and your plugin loads
and runs as usual.

## Keep Purple-lib optional

Your mod should do its whole job without Purple-lib. Keep your settings in your own file (an INI,
for example), read them at start, and treat the Mod Options page as an easier way to change them.
Don't make a feature reachable only through Purple-lib, and don't list Purple-lib as a requirement
of your mod.

## Setup

1. Copy [`purplelib.h`](../examples-code/header.md) into your plugin. It works from C and C++.
2. Add `purplelib_on_register` to the symbols your linker script exports, the list that already
   holds `forge_onInit`. Purple-lib reads the name from your plugin's symbol table, so a function
   that is not exported is never called.
3. Write the function and register your records in it.

## The smallest page

One page with one On/Off setting, saved when the player closes the window:

```c
#include <stddef.h>
#include "purplelib.h"

static uint32_t g_enabled = 1;
static volatile bool g_save = false;

static const char *const OFF_ON[] = {"Off", "On"};

static const char *title(void *ctx, uint32_t language) { return "My Mod"; }

static bool row(void *ctx, uint32_t language, uint32_t index, PurpleLibOptionRow *out) {
    if (index != 0) return false;
    out->name = "Enabled";
    out->labels = OFF_ON;
    out->label_count = 2;
    return true;
}

static uint32_t get(void *ctx, uint32_t index) { return g_enabled; }
static void set(void *ctx, uint32_t index, uint32_t value) { g_enabled = value; }
static void closed(void *ctx) { g_save = true; }

static const PurpleLibOptions OPTIONS = {
    sizeof(PurpleLibOptions), NULL, title, 1, row, get, set, closed, NULL, NULL,
};

void purplelib_on_register(const PurpleLibApi *api) {
    if (api == NULL || api->version < PURPLELIB_API_VERSION) return;
    api->add_options(&OPTIONS);
}

void forge_onUpdate(float delta) {
    if (g_save) {
        g_save = false;
        /* Write your settings file here. */
    }
}
```

The [C++ plugin](../examples-code/cpp.md) example is a complete page with every row kind, a help
topic, the page's own help and an action row that opens a window.

## Versions

This book describes API version 4.

| Purple-lib | API version | What it has |
| --- | --- | --- |
| r19 and later | 4 | Everything in this book |
| r17, r18 | 3 | Everything except [`help_shown`](../functions/help-shown.md) |
| r16 and earlier | none | Never calls `purplelib_on_register` |

A later version only adds entries at the end of the table and fields at the end of a record, so a
plugin built for version 4 keeps working with later Purple-lib releases.
