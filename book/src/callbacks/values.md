# Value callbacks

The two callbacks that put words to a row's values, both in [PurpleLibOptions](../records/options.md)
beside the [page callbacks](page.md): `value_text` names each value of a text row, and `value_help`
explains each value while a picker list is open.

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

## value_help

<!-- check: copy -->
```cpp
const char *(*value_help)(void *context, uint32_t language, uint32_t index, uint32_t value);
```

<!-- check: copy -->
```rust
pub value_help: Option<extern "C" fn(*mut c_void, u32, u32, u32) -> *const c_char>,
```

Returns the help-bar line for one value while a picker list (`PURPLELIB_ROW_LIST`) is open, so each
value can say what it does. Purple-lib calls it for the value under the cursor, each time the cursor
moves. API version 5.

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `context` | `void *` | `*mut c_void` | The record's `context`. |
| `language` | `uint32_t` | `u32` | The game's language. |
| `index` | `uint32_t` | `u32` | The row whose list is open. |
| `value` | `uint32_t` | `u32` | The value under the cursor, from 0 to the row's value count - 1. |

Returns a UTF-8 string, or null to show the row's own `help` for that value. Purple-lib copies it at
once, so it only has to stay valid until your next call. The copy is cut at 255 bytes, on a
character boundary. A line wider than the help bar wraps at a space onto the next row: about 65
characters fit in a row on MHGURecomp and Eden. Keep a line to 3 rows, because a fourth draws below
the box. Purple-lib r29 and older keep the line to one row and squeeze it sideways to fit.

Optional. It runs inside the game's update, so keep it as short as `get`: no file access, no locks.
A Purple-lib older than r25 doesn't read the field and shows the row's help, so it needs no version
check.

```cpp
const char *value_help(void *, uint32_t, uint32_t index, uint32_t value) {
    if (index != 3) return nullptr;
    if (value == 0) return "Alpha is the first letter.";
    if (value == 23) return "Omega is the last letter.";
    return nullptr;
}
```

```rust
extern "C" fn value_help(_: *mut c_void, _: u32, index: u32, value: u32) -> *const c_char {
    match (index, value) {
        (3, 0) => c"Alpha is the first letter.".as_ptr(),
        (3, 23) => c"Omega is the last letter.".as_ptr(),
        _ => core::ptr::null(),
    }
}
```
