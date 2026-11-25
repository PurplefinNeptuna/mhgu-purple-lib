# Page callbacks

These are the functions you write and put in [PurpleLibOptions](../records/options.md). Purple-lib
calls them to draw your page and change your settings. Every one receives the record's `context`
unchanged as its first argument, so you can point it at your own state, or leave it null and use
globals.

## title

<!-- check: copy -->
```cpp
const char *(*title)(void *context, uint32_t language);
```

<!-- check: copy -->
```rust
pub title: Option<extern "C" fn(*mut c_void, u32) -> *const c_char>,
```

Returns the page's title. It shows as the page's row in the Mod Options list and as the window
title while the page is open. Usually this is your mod's name.

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `context` | `void *` | `*mut c_void` | The record's `context`. |
| `language` | `uint32_t` | `u32` | The game's language. See [Languages](../reference/languages.md). |

Returns a UTF-8 string that stays valid for as long as the game runs. Required. Purple-lib drops
the page if it returns null at start; a null later shows an empty title.

```cpp
const char *title(void *, uint32_t) { return "My Mod"; }
```

```rust
extern "C" fn title(_: *mut c_void, _: u32) -> *const c_char {
    c"My Mod".as_ptr()
}
```

## row

<!-- check: copy -->
```cpp
bool (*row)(void *context, uint32_t language, uint32_t index, PurpleLibOptionRow *out);
```

<!-- check: copy -->
```rust
pub row: Option<extern "C" fn(*mut c_void, u32, u32, *mut OptionRow) -> bool>,
```

Describes one row: its name, its help line, its kind and how its values show.

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `context` | `void *` | `*mut c_void` | The record's `context`. |
| `language` | `uint32_t` | `u32` | The game's language, for the row's name, help line and labels. |
| `index` | `uint32_t` | `u32` | The row, from 0 to `row_count - 1`. |
| `out` | `PurpleLibOptionRow *` | `*mut OptionRow` | The row to fill. Purple-lib sets every field to 0 before the call. |

Return `true` after filling `out`, or `false` only for an index you don't have. Required.

Because `out` starts zeroed, a row that sets only `name`, `help`, `labels` and `label_count` is a
labels row that wraps around. [PurpleLibOptionRow](../records/option-row.md) lists every field and
row kind.

The row's kind, its label or value count and its `PURPLELIB_ROW_NO_WRAP` flag must stay as they
were at the start-up check; a row that comes back different is drawn blank. The name, help line
and labels can change, for example with `language`.

```cpp
const char *const OFF_ON[] = {"Off", "On"};

bool row(void *, uint32_t, uint32_t index, PurpleLibOptionRow *out) {
    switch (index) {
    case 0:
        out->name = "Enabled";
        out->help = "Turn the example on or off.";
        out->labels = OFF_ON;
        out->label_count = 2;
        return true;
    case 1:
        // 0% to 100%.
        out->name = "Volume";
        out->kind = PURPLELIB_ROW_NUMBERS;
        out->value_count = 21;
        out->first = 0;
        out->step = 5;
        out->suffix = "%";
        out->flags = PURPLELIB_ROW_NO_WRAP;
        return true;
    default:
        return false;
    }
}
```

```rust
static OFF_ON: Labels<2> = Labels::new([c"Off", c"On"]);

extern "C" fn row(_: *mut c_void, _: u32, index: u32, out: *mut OptionRow) -> bool {
    // SAFETY: Purple-lib passes a writable, zeroed row.
    let Some(out) = (unsafe { out.as_mut() }) else { return false };
    match index {
        0 => {
            out.name = c"Enabled".as_ptr();
            out.help = c"Turn the example on or off.".as_ptr();
            out.labels = OFF_ON.as_ptr();
            out.label_count = OFF_ON.count();
        }
        // 0% to 100%.
        1 => {
            out.name = c"Volume".as_ptr();
            out.kind = ROW_NUMBERS;
            out.value_count = 21;
            out.first = 0;
            out.step = 5;
            out.suffix = c"%".as_ptr();
            out.flags = ROW_NO_WRAP;
        }
        _ => return false,
    }
    true
}
```

## get

<!-- check: copy -->
```cpp
uint32_t (*get)(void *context, uint32_t index);
```

<!-- check: copy -->
```rust
pub get: Option<extern "C" fn(*mut c_void, u32) -> u32>,
```

Returns the current value of row `index`.

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `context` | `void *` | `*mut c_void` | The record's `context`. |
| `index` | `uint32_t` | `u32` | The row. |

Returns a value from 0 up to, but not including, the row's label count or value count. A value
outside that range shows as the row's first value. Required. It is never called for action rows.

It runs inside the game's update, so keep it short: read your value and return it, without file
access, locks or logging.

```cpp
volatile uint32_t g_settings[2] = {1, 20};

uint32_t get(void *, uint32_t index) { return index < 2 ? g_settings[index] : 0; }
```

```rust
static SETTINGS: [core::sync::atomic::AtomicU32; 2] =
    [core::sync::atomic::AtomicU32::new(1), core::sync::atomic::AtomicU32::new(20)];

extern "C" fn get(_: *mut c_void, index: u32) -> u32 {
    SETTINGS.get(index as usize).map_or(0, |s| s.load(core::sync::atomic::Ordering::Relaxed))
}
```

## set

<!-- check: copy -->
```cpp
void (*set)(void *context, uint32_t index, uint32_t value);
```

<!-- check: copy -->
```rust
pub set: Option<extern "C" fn(*mut c_void, u32, u32)>,
```

Applies a new value to row `index`. Required.

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `context` | `void *` | `*mut c_void` | The record's `context`. |
| `index` | `uint32_t` | `u32` | The row. |
| `value` | `uint32_t` | `u32` | The new value, below the row's label count or value count. |

Purple-lib calls it at every step while the player changes the row, including each step while Left
or Right is held. If the player cancels with B, it calls `set` once more with the old value. There
is no confirm step, so apply the value right away. That way your mod is always in the state the
window shows.

It runs inside the game's update, with the same rules as `get`. Don't save your file here; save in
`closed`.

```cpp
void set(void *, uint32_t index, uint32_t value) {
    if (index < 2) g_settings[index] = value;
}
```

```rust
extern "C" fn set(_: *mut c_void, index: u32, value: u32) {
    if let Some(setting) = SETTINGS.get(index as usize) {
        setting.store(value, core::sync::atomic::Ordering::Relaxed);
    }
}
```

## closed

<!-- check: copy -->
```cpp
void (*closed)(void *context);
```

<!-- check: copy -->
```rust
pub closed: Option<extern "C" fn(*mut c_void)>,
```

Called after the Options window closes, but only if `set` ran for this page while it was open.
Optional: leave it null (`None` in Rust) if you don't need it.

It runs from Purple-lib's `forge_onUpdate`, so this is the place to save your settings file. You
can also set a flag and save from your own `forge_onUpdate`.

```cpp
volatile bool g_save_pending = false;

void closed(void *) { g_save_pending = true; }
```

```rust
static SAVE_PENDING: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

extern "C" fn closed(_: *mut c_void) {
    SAVE_PENDING.store(true, core::sync::atomic::Ordering::Release);
}
```

## value_text

<!-- check: copy -->
```cpp
const char *(*value_text)(void *context, uint32_t language, uint32_t index, uint32_t value);
```

<!-- check: copy -->
```rust
pub value_text: Option<extern "C" fn(*mut c_void, u32, u32, u32) -> *const c_char>,
```

Returns the text for one value of a text row (`PURPLELIB_ROW_TEXT`). Use it when the values are
too many or too varied for a list of labels.

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `context` | `void *` | `*mut c_void` | The record's `context`. |
| `language` | `uint32_t` | `u32` | The game's language. |
| `index` | `uint32_t` | `u32` | The row. |
| `value` | `uint32_t` | `u32` | The value to name, from 0 to the row's `value_count - 1`. |

Returns a UTF-8 string. Purple-lib copies it at once, so it only has to stay valid until your next
call: a shared buffer you overwrite each time is fine. The copy is cut at 63 bytes, on a character
boundary. Keep a value to about 11 columns, a Chinese character counting as two; the game's own
values are never wider than that.

Required when the page has a text row. At start Purple-lib asks for each text row's first and
last value, and drops the page if either is null. A null for any value after that shows as an
empty value.

```cpp
const char *const LETTERS[24] = {
    "Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta", "Theta",
    "Iota", "Kappa", "Lambda", "Mu", "Nu", "Xi", "Omicron", "Pi",
    "Rho", "Sigma", "Tau", "Upsilon", "Phi", "Chi", "Psi", "Omega",
};

const char *value_text(void *, uint32_t, uint32_t index, uint32_t value) {
    return index == 3 && value < 24 ? LETTERS[value] : nullptr;
}
```

```rust
static LETTERS: [&CStr; 24] = [
    c"Alpha", c"Beta", c"Gamma", c"Delta", c"Epsilon", c"Zeta", c"Eta", c"Theta",
    c"Iota", c"Kappa", c"Lambda", c"Mu", c"Nu", c"Xi", c"Omicron", c"Pi",
    c"Rho", c"Sigma", c"Tau", c"Upsilon", c"Phi", c"Chi", c"Psi", c"Omega",
];

extern "C" fn value_text(_: *mut c_void, _: u32, index: u32, value: u32) -> *const c_char {
    match (index, LETTERS.get(value as usize)) {
        (3, Some(letter)) => letter.as_ptr(),
        _ => core::ptr::null(),
    }
}
```

## action

<!-- check: copy -->
```cpp
void (*action)(void *context, uint32_t index);
```

<!-- check: copy -->
```rust
pub action: Option<extern "C" fn(*mut c_void, u32)>,
```

Called when the player presses A on an action row (`PURPLELIB_ROW_ACTION`). The Options window
stays open, with the cursor on the row.

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `context` | `void *` | `*mut c_void` | The record's `context`. |
| `index` | `uint32_t` | `u32` | The action row that was pressed. |

Required when the page has an action row. It runs from Purple-lib's `forge_onUpdate`.

Use it to open your own window, run a command such as "Restore defaults", or anything else that
isn't a value. While a window you opened this way is on screen, call
[`hold_input`](../functions/hold-input.md) every frame.

```cpp
volatile bool g_window_open = false;

void action(void *, uint32_t index) {
    if (index == 4) g_window_open = true;
}
```

```rust
static WINDOW_OPEN: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

extern "C" fn action(_: *mut c_void, index: u32) {
    if index == 4 {
        WINDOW_OPEN.store(true, core::sync::atomic::Ordering::Release);
    }
}
```
