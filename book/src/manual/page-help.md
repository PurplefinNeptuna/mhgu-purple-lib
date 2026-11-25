# The page's own help

Your page can have a help screen of its own. While the page is on screen, the button guide shows
**Mod Help** on the game's help button: (−), or (+) if the player swapped the two in the game's
settings. Pressing it opens a help screen titled with your page's `title`, holding only your page's
topics. Closing it returns to your page as it was.

1. [Adding a topic](#adding-a-topic)
2. [Writing the pages](#writing-the-pages)
3. [Something drawn beside the page](#something-drawn-beside-the-page)

## Adding a topic

A topic is a `PurpleLibHelp` record. For the page's own help, its `category` is 0. Add it with
`add_set_help` inside `purplelib_on_register`, after `add_options` for the same page:

<!-- check: uses OPTIONS -->
```cpp
{{#include ../../../examples/cpp/example.cpp:about}}

// In order: size, context, category, page count, title, page, open.
const PurpleLibHelp PAGE_HELP = {sizeof(PurpleLibHelp), nullptr, 0, 2, about_title, about_page, nullptr};

bool add_page_and_help(const PurpleLibApi *api) {
    return api->add_options(&OPTIONS) && api->add_set_help(&OPTIONS, &PAGE_HELP);
}
```

```rust
{{#include ../../../examples/rust/example.rs:about}}

static PAGE_HELP: Help = Help {
    size: core::mem::size_of::<Help>() as u32,
    context: core::ptr::null_mut(),
    category: 0,
    page_count: 2,
    title: Some(about_title),
    page: Some(about_page),
    open: None,
};

fn add_page_and_help(api: &Api) -> bool {
    add_options(api, &OPTIONS) && add_set_help(api, &OPTIONS, &PAGE_HELP)
}
```

Pass the same `OPTIONS` address you gave `add_options`: that address is how Purple-lib knows which
page the topic belongs to. Topics appear in the order you add them.

## Writing the pages

A topic has 1 to 16 pages. Each holds up to five lines of about 40 characters, joined with
`"\r\n"`. The pages turn with Left and Right and stop at the first and the last, as in the game's
own help.

Right after `purplelib_on_register` returns, Purple-lib asks for the title and every page once. If
any of them is null, it drops the topic with a warning in its log.

A topic can also open your own window instead of showing its pages: see [Help
topics](help-topics.md#a-topic-that-opens-your-window).

## Something drawn beside the page

The page's help covers the page, but [`options_shown`](../functions/options-shown.md) stays true
under it. If you draw a preview beside the page, hide it while
[`help_shown`](../functions/help-shown.md) is true. [A preview beside the page](preview.md) shows
how.

Reference: [`add_set_help`](../functions/add-set-help.md), [`PurpleLibHelp`](../records/help.md),
[Help callbacks](../callbacks/help.md)
