# Languages

Every callback that returns text gets a `language` argument: the game's language at the time of
the call. Return your text in that language, or your English text for a language you don't
translate. Purple-lib shows whatever string you return.

1. [Choosing the text](#choosing-the-text)
2. [Korean](#korean)

## Choosing the text

```cpp
const char *page_title(void *, uint32_t language) {
    switch (language) {
    case PURPLELIB_FRENCH: return "Mon mod";
    case PURPLELIB_GERMAN: return "Mein Mod";
    default: return "My Mod";
    }
}
```

```rust
extern "C" fn page_title(_: *mut c_void, language: u32) -> *const c_char {
    match language {
        FRENCH => c"Mon mod",
        GERMAN => c"Mein Mod",
        _ => c"My Mod",
    }
    .as_ptr()
}
```

Purple-lib passes the game's value as it is. Treat any value you don't know as English, as the
`default` case does. [Languages](../reference/languages.md) lists every value.

A row's name, help line and labels may differ by language. Its kind, its count and whether it wraps
must not: [Rows](rows.md#what-must-stay-the-same) explains why.

## Korean

The game has no Korean of its own. A Korean patch replaces the game's English text, so the game
itself still reports English. Purple-lib r21 and later detect the patch and pass
`PURPLELIB_KOREAN` (6). Earlier versions pass English, so a mod translated into Korean shows its
English text with them.

Reference: [Languages](../reference/languages.md), [Page callbacks](../callbacks/page.md),
[Help callbacks](../callbacks/help.md)
