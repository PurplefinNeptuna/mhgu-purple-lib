# Getting started

Your plugin talks to Purple-lib through a table of functions that Purple-lib hands it once. This
chapter sets that up and adds a page with one setting.

1. [How your plugin gets the table](#how-your-plugin-gets-the-table)
2. [Setup](#setup)
3. [The smallest page](#the-smallest-page)
4. [When Purple-lib isn't there](#when-purple-lib-isnt-there)

## How your plugin gets the table

Your plugin doesn't link against Purple-lib. Instead:

1. Your plugin defines and exports one function, `purplelib_on_register`.
2. On its first `forge_onUpdate`, Purple-lib finds that function by name and calls it once. It
   passes a table of its own functions, `PurpleLibApi`.
3. Inside that call, you register your page and help topics with the table's functions.
4. From then on, Purple-lib calls your callbacks to draw the page and to change your settings.

Registration closes when `purplelib_on_register` returns. Forge runs every plugin's
`forge_onInit` before any `forge_onUpdate`. So whatever your `forge_onInit` set up is ready when
Purple-lib calls you, and load order doesn't matter.

## Setup

For C++:

1. Copy [`purplelib.h`](../examples-code/header.md) into your plugin. It works from C and C++.
2. Add `purplelib_on_register` to the symbols your plugin exports, next to `forge_onInit`.
   Purple-lib finds the function by name, so it never calls one that isn't exported.
3. Write the function and register your records in it.

For Rust:

1. Copy [`purplelib.rs`](../examples-code/rust-bindings.md) into your plugin's `src/`.
2. Declare it in `lib.rs` with `mod purplelib;`.
3. Write `purplelib_on_register` with `#[unsafe(no_mangle)]`, which exports it.

`purplelib.rs` has the records, the constants and a safe function for every call in the table.
Its `keep` checks the table's version, keeps the table and hands it back. Call it first in your
`purplelib_on_register`.

## The smallest page

This plugin adds a page with one Off/On setting. It saves the setting when the player closes the
window after changing it.

```cpp
#include "purplelib.h"

volatile uint32_t g_enabled = 1;
volatile bool g_save = false;
const char *const OFF_ON[] = {"Off", "On"};

const char *title(void *, uint32_t) { return "My Mod"; }

bool row(void *, uint32_t, uint32_t index, PurpleLibOptionRow *out) {
    if (index != 0) return false;
    out->name = "Enabled";
    out->labels = OFF_ON;
    out->label_count = 2;
    return true;
}

uint32_t get(void *, uint32_t) { return g_enabled; }
void set(void *, uint32_t, uint32_t value) { g_enabled = value; }
void closed(void *) { g_save = true; }

// In order: size, context, title, row count, row, get, set, closed, value_text, action.
const PurpleLibOptions OPTIONS = {
    sizeof(PurpleLibOptions), nullptr, title, 1, row, get, set, closed, nullptr, nullptr, nullptr, nullptr, 0,
    nullptr,
};

// Export this next to forge_onInit.
extern "C" void purplelib_on_register(const PurpleLibApi *api) {
    if (!api || api->version < PURPLELIB_API_VERSION) return;
    api->add_options(&OPTIONS);
}

extern "C" void forge_onUpdate(float) {
    if (g_save) {
        g_save = false;
        // Write your settings file here.
    }
}
```

```rust
// purplelib.rs goes in your src/, declared in lib.rs with `mod purplelib;`.
use crate::purplelib::*;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static ENABLED: AtomicU32 = AtomicU32::new(1);
static SAVE: AtomicBool = AtomicBool::new(false);
static OFF_ON: Labels<2> = Labels::new([c"Off", c"On"]);

extern "C" fn title(_: *mut c_void, _: u32) -> *const c_char {
    c"My Mod".as_ptr()
}

extern "C" fn row(_: *mut c_void, _: u32, index: u32, out: *mut OptionRow) -> bool {
    // SAFETY: Purple-lib passes a writable, zeroed row.
    let Some(out) = (unsafe { out.as_mut() }) else { return false };
    if index != 0 {
        return false;
    }
    out.name = c"Enabled".as_ptr();
    out.labels = OFF_ON.as_ptr();
    out.label_count = OFF_ON.count();
    true
}

extern "C" fn get(_: *mut c_void, _: u32) -> u32 {
    ENABLED.load(Ordering::Relaxed)
}
extern "C" fn set(_: *mut c_void, _: u32, value: u32) {
    ENABLED.store(value, Ordering::Relaxed);
}
extern "C" fn closed(_: *mut c_void) {
    SAVE.store(true, Ordering::Release);
}

static OPTIONS: Options = Options {
    size: core::mem::size_of::<Options>() as u32,
    context: core::ptr::null_mut(),
    title: Some(title),
    row_count: 1,
    row: Some(row),
    get: Some(get),
    set: Some(set),
    closed: Some(closed),
    value_text: None,
    action: None,
    value_help: None,
    parent: core::ptr::null(),
    parent_row: 0,
    rows: None,
};

/// # Safety
/// `api` is null or Purple-lib's table.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn purplelib_on_register(api: *const Api) {
    // SAFETY: the caller's contract.
    let Some(api) = (unsafe { keep(api) }) else { return };
    add_options(api, &OPTIONS);
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn forge_onUpdate(_delta: f32) {
    if SAVE.swap(false, Ordering::AcqRel) {
        // Write your settings file here.
    }
}
```

[A Mod Options page](page.md) explains each callback and what the player sees.

## When Purple-lib isn't there

If Purple-lib isn't installed, nothing calls `purplelib_on_register`. Your plugin loads and runs as
usual. So check for the table before each use, and let your mod do its whole job without it:

- Keep your settings in your own file, such as an INI, and read them at start.
- Treat the Mod Options page as an easier way to change them.
- Don't make a feature reachable only through Purple-lib, and don't list Purple-lib as a
  requirement of your mod.

> [!TIP]
> If your second `forge_onUpdate` comes and you still have no table, Purple-lib is missing,
> switched off, older than r17, or refused to start. In the last case its log says why.

Check `version` too. Register only when it is at least `PURPLELIB_API_VERSION`, 5 for this book.
A later version only adds entries at the end of the table and fields at the end of a record, so it
still reads your records.

Reference: [`purplelib_on_register`](../functions/on-register.md), [`PurpleLibApi`](../records/api.md),
[`add_options`](../functions/add-options.md), [Versions](../reference/versions.md)
