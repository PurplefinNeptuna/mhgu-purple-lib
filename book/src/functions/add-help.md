# add_help

<!-- check: copy -->
```cpp
bool (*add_help)(const PurpleLibHelp *help);   // api->add_help, purplelib_add_help
```

<!-- check: copy -->
```rust
pub fn add_help(api: &Api, help: &Help) -> bool   // purplelib.rs
```

Adds a topic to one of the game's help screens, such as the Help in the village and the hub. The
topic appears after the game's own topics and reads like them: its pages turn with Left and Right
and stop at the first and last page.

Used in: [Help topics](../manual/help-topics.md).

## Parameters

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `help` | `const PurpleLibHelp *` | `&Help` | The topic: which help screen, how many pages, and its callbacks. See [PurpleLibHelp](../records/help.md). |

## Returns

`true` when Purple-lib accepted the topic, `false` when it refused it. It refuses when:

- `help` is null or not aligned to 4 bytes;
- `size` is smaller than `sizeof(PurpleLibHelp)` in this header (28 on the Switch);
- `title` or `page` is null;
- `category` is outside 1 to 18 (see [Help screens](../reference/help-screens.md));
- `page_count` is outside 1 to 16;
- 65535 topics are already registered, counting every mod, or no memory is left;
- registration has closed.

## When to call

Only inside [`purplelib_on_register`](on-register.md).

## Notes

Purple-lib copies the topic. Right after `purplelib_on_register` returns, it calls `title`, and
`page` for every page from 0 to `page_count - 1`. If any of them returns null, it drops the topic
with a warning in its log.

A help screen holds 255 topics, the game's own included. If the mods add more than fit, the extra
topics are left out at Purple-lib's first update, with a warning in its log. The topics registered
first are kept.

When `open` is set, choosing the topic closes the help and calls `open` instead of showing pages.
Use this to open your own window from the help. `page_count` and `page` are still required.

## Example

```cpp
const char *topic_title(void *, uint32_t) { return "Example Mod"; }

const char *const PAGES[] = {
    "Example Mod adds a page under\r\nOptions > Mod Options.",
    "Its settings apply as soon as you\r\nchange them.",
};
const char *topic_page(void *, uint32_t, uint32_t index) { return index < 2 ? PAGES[index] : nullptr; }

// In order: size, context, category (18, the Help in the village and the hub), page count,
// title, page, open (null: show the pages).
const PurpleLibHelp HELP = {sizeof(PurpleLibHelp), nullptr, 18, 2, topic_title, topic_page, nullptr};

extern "C" void purplelib_on_register(const PurpleLibApi *api) {
    if (!api || api->version < PURPLELIB_API_VERSION) return;
    if (!api->add_help(&HELP)) {
        // Refused: log it.
    }
}
```

```rust
extern "C" fn topic_title(_: *mut c_void, _: u32) -> *const c_char {
    c"Example Mod".as_ptr()
}

static PAGES: [&CStr; 2] = [
    c"Example Mod adds a page under\r\nOptions > Mod Options.",
    c"Its settings apply as soon as you\r\nchange them.",
];
extern "C" fn topic_page(_: *mut c_void, _: u32, index: u32) -> *const c_char {
    PAGES.get(index as usize).map_or(core::ptr::null(), |p| p.as_ptr())
}

static HELP: Help = Help {
    size: core::mem::size_of::<Help>() as u32,
    context: core::ptr::null_mut(),
    // 18: the Help in the village and the hub.
    category: 18,
    page_count: 2,
    title: Some(topic_title),
    page: Some(topic_page),
    // None: show the pages.
    open: None,
};

/// # Safety
/// `api` is null or Purple-lib's table.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn purplelib_on_register(api: *const Api) {
    // SAFETY: the caller's contract.
    let Some(api) = (unsafe { keep(api) }) else { return };
    if !add_help(api, &HELP) {
        // Refused: log it.
    }
}
```
