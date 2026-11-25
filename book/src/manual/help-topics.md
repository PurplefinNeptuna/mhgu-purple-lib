# Help topics

Your plugin can add topics to the game's own help screens, such as the Help in the village and the
hub, or the Smithy's. A topic appears after the game's topics and reads like them.

1. [Adding a topic](#adding-a-topic)
2. [Choosing the help screen](#choosing-the-help-screen)
3. [A topic that opens your window](#a-topic-that-opens-your-window)
4. [When a screen is full](#when-a-screen-is-full)

## Adding a topic

A topic is a `PurpleLibHelp` record: which help screen, how many pages, and two callbacks for the
title and the pages. Add it with `add_help` inside `purplelib_on_register`. The example's topic
goes in the Help in the village and the hub, category 18:

<!-- check: uses title -->
```cpp
{{#include ../../../examples/cpp/example.cpp:help}}

// In order: size, context, category, page count, title, page, open.
const PurpleLibHelp HELP = {sizeof(PurpleLibHelp), nullptr, 18, 2, title, help_page, nullptr};

bool add_topic(const PurpleLibApi *api) { return api->add_help(&HELP); }
```

```rust
{{#include ../../../examples/rust/example.rs:help}}

static HELP: Help = Help {
    size: core::mem::size_of::<Help>() as u32,
    context: core::ptr::null_mut(),
    category: 18,
    page_count: 2,
    title: Some(title),
    page: Some(help_page),
    open: None,
};

fn add_topic(api: &Api) -> bool {
    add_help(api, &HELP)
}
```

The pages follow the same rules as the [page's own help](page-help.md#writing-the-pages): 1 to 16
pages of up to five lines, each checked once at start.

## Choosing the help screen

`category` picks the screen, from 1 to 18. [Help screens](../reference/help-screens.md) lists them
all. Category 0 is the touch panels' own help, which shows a picture for each topic, so `add_help`
refuses it.

## A topic that opens your window

When the record's `open` is set, choosing the topic closes the help and calls `open` instead of
showing pages. Use it for a topic that opens a window of your own, such as a list or an editor.
`page_count` and `page` are still required.

<!-- check: uses title g_window_open -->
```cpp
// Choosing the topic opens the window forge_onImGuiFreeRender draws.
void open_window(void *) { g_window_open = true; }

const PurpleLibHelp LIST_TOPIC = {sizeof(PurpleLibHelp), nullptr, 18, 2, title, help_page, open_window};
```

```rust
static LIST_OPEN: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

// Choosing the topic opens the window your ImGui callback draws.
extern "C" fn open_window(_: *mut c_void) {
    LIST_OPEN.store(true, core::sync::atomic::Ordering::Release);
}

static LIST_TOPIC: Help = Help {
    size: core::mem::size_of::<Help>() as u32,
    context: core::ptr::null_mut(),
    category: 18,
    page_count: 2,
    title: Some(title),
    page: Some(help_page),
    open: Some(open_window),
};
```

`open` runs from Purple-lib's `forge_onUpdate`. While the window it opens is on screen, call
`hold_input` every frame: [Your own window](own-window.md) explains why.

## When a screen is full

A help screen holds 255 topics, the game's own included. If the mods add more than fit, the extra
topics are left out at Purple-lib's first update, with a warning in its log. The topics registered
first are kept.

Reference: [`add_help`](../functions/add-help.md), [`PurpleLibHelp`](../records/help.md),
[Help callbacks](../callbacks/help.md), [Help screens](../reference/help-screens.md)
