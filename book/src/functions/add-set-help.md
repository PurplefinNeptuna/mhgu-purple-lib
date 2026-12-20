# add_set_help

<!-- check: copy -->
```cpp
bool (*add_set_help)(const PurpleLibOptions *options, const PurpleLibHelp *help);   // api->add_set_help
```

<!-- check: copy -->
```rust
pub fn add_set_help(api: &Api, options: &'static Options, help: &Help) -> bool   // purplelib.rs
```

Adds a topic to your page's own help screen. While your page is on screen, the button guide shows
**Mod Help** on the game's help button: (−), or (+) if the player swapped the two in the game's
settings. Pressing it opens a help screen titled with your page's `title` that holds only your
page's topics. Closing it returns to your page as it was.

Used in: [The page's own help](../manual/page-help.md).

## Parameters

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `options` | `const PurpleLibOptions *` | `&'static Options` | The page the topic belongs to. Pass the same address you gave [`add_options`](add-options.md). |
| `help` | `const PurpleLibHelp *` | `&Help` | The topic: its title, pages and optional `open`. Its `category` must be 0. See [PurpleLibHelp](../records/help.md). |

## Returns

`true` when Purple-lib accepted the topic, `false` when it refused it. It refuses when:

- `options` was not added with `add_options` first;
- `help` is null or not aligned to 4 bytes;
- `help->size` is smaller than `sizeof(PurpleLibHelp)` in this header (28 on the Switch);
- `help->title` or `help->page` is null;
- `help->category` is not 0;
- `help->page_count` is outside 1 to 16;
- the page already has 255 topics, all pages together have 65535, or no memory is left;
- registration has closed.

## When to call

Only inside [`purplelib_on_register`](on-register.md), after `add_options` for the same page.

## Notes

Purple-lib copies the topic. Right after `purplelib_on_register` returns, it drops the topic, with
a warning in its log, if `title` or any of its pages returns null.

Topics appear in the order you add them. Their pages and the optional `open` work as in any help
topic; see [Help callbacks](../callbacks/help.md).

If you draw something beside your page, hide it while this help is open: see
[`help_shown`](help-shown.md).

## Example

<!-- check: uses OPTIONS -->
```cpp
const char *const ABOUT[] = {
    "Volume runs from 0% to 100% in steps\r\nof 5. Hold Left or Right to keep\r\nstepping.",
    "Letter picks one of the 24 Greek\r\nletters. A shows them as a list.",
};
const char *about_title(void *, uint32_t) { return "About the rows"; }
const char *about_page(void *, uint32_t, uint32_t index) { return index < 2 ? ABOUT[index] : nullptr; }

// In order: size, context, category (0, the page's own help), page count, title, page, open.
const PurpleLibHelp PAGE_HELP = {sizeof(PurpleLibHelp), nullptr, 0, 2, about_title, about_page, nullptr};

extern "C" void purplelib_on_register(const PurpleLibApi *api) {
    if (!api || api->version < PURPLELIB_API_VERSION) return;
    if (api->add_options(&OPTIONS) && !api->add_set_help(&OPTIONS, &PAGE_HELP)) {
        // The page is in, but its help topic was refused: log it.
    }
}
```

```rust
static ABOUT: [&CStr; 2] = [
    c"Volume runs from 0% to 100% in steps\r\nof 5. Hold Left or Right to keep\r\nstepping.",
    c"Letter picks one of the 24 Greek\r\nletters. A shows them as a list.",
];
extern "C" fn about_title(_: *mut c_void, _: u32) -> *const c_char {
    c"About the rows".as_ptr()
}
extern "C" fn about_page(_: *mut c_void, _: u32, index: u32) -> *const c_char {
    ABOUT.get(index as usize).map_or(core::ptr::null(), |p| p.as_ptr())
}

static PAGE_HELP: Help = Help {
    size: core::mem::size_of::<Help>() as u32,
    context: core::ptr::null_mut(),
    // 0: the page's own help.
    category: 0,
    page_count: 2,
    title: Some(about_title),
    page: Some(about_page),
    open: None,
};

/// # Safety
/// `api` is null or Purple-lib's table.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn purplelib_on_register(api: *const Api) {
    // SAFETY: the caller's contract.
    let Some(api) = (unsafe { keep(api) }) else { return };
    if add_options(api, &OPTIONS) && !add_set_help(api, &OPTIONS, &PAGE_HELP) {
        // The page is in, but its help topic was refused: log it.
    }
}
```
