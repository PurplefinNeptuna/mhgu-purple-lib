# Help callbacks

These are the functions you put in [PurpleLibHelp](../records/help.md), for a topic added with
[`add_help`](../functions/add-help.md) or [`add_set_help`](../functions/add-set-help.md). Each
receives the record's `context` unchanged. If several topics share the same callbacks, set each
topic's `context` to tell them apart, for example to its number.

## title

<!-- check: copy -->
```cpp
const char *(*title)(void *context, uint32_t language);
```

<!-- check: copy -->
```rust
pub title: Option<extern "C" fn(*mut c_void, u32) -> *const c_char>,
```

Returns the topic's name. It shows in the help screen's list of topics and as the title of the
topic's pages.

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `context` | `void *` | `*mut c_void` | The record's `context`. |
| `language` | `uint32_t` | `u32` | The game's language. See [Languages](../reference/languages.md). |

Returns a UTF-8 string that stays valid for as long as the game runs. Required. Purple-lib drops
the topic if it returns null at start.

## page

<!-- check: copy -->
```cpp
const char *(*page)(void *context, uint32_t language, uint32_t index);
```

<!-- check: copy -->
```rust
pub page: Option<extern "C" fn(*mut c_void, u32, u32) -> *const c_char>,
```

Returns the text of one page of the topic.

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `context` | `void *` | `*mut c_void` | The record's `context`. |
| `language` | `uint32_t` | `u32` | The game's language. |
| `index` | `uint32_t` | `u32` | The page, from 0 to `page_count - 1`. |

Returns a UTF-8 string that stays valid for as long as the game runs. A page holds up to five lines
of about 40 characters each, joined with `"\r\n"`. Required, even for a topic with `open`. At
start Purple-lib asks for every page once and drops the topic if any of them is null.

```cpp
const char *const PAGES[] = {
    "Example Mod adds a page under\r\nOptions > Mod Options.",
    "Its settings apply as soon as you\r\nchange them.",
};

const char *page(void *, uint32_t, uint32_t index) { return index < 2 ? PAGES[index] : nullptr; }
```

```rust
static PAGES: [&CStr; 2] = [
    c"Example Mod adds a page under\r\nOptions > Mod Options.",
    c"Its settings apply as soon as you\r\nchange them.",
];

extern "C" fn page(_: *mut c_void, _: u32, index: u32) -> *const c_char {
    PAGES.get(index as usize).map_or(core::ptr::null(), |p| p.as_ptr())
}
```

## open

<!-- check: copy -->
```cpp
void (*open)(void *context);
```

<!-- check: copy -->
```rust
pub open: Option<extern "C" fn(*mut c_void)>,
```

Optional. When it is set, choosing the topic closes the help screen and calls `open` instead of
showing the pages. Use it for a topic that opens your own window, such as a list or an editor.

It runs from Purple-lib's `forge_onUpdate`. While the window it opens is on screen, call
[`hold_input`](../functions/hold-input.md) every frame.

<!-- check: uses g_window_open -->
```cpp
void open(void *) { g_window_open = true; }
```

```rust
static WINDOW_OPEN: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

extern "C" fn open(_: *mut c_void) {
    WINDOW_OPEN.store(true, core::sync::atomic::Ordering::Release);
}
```
