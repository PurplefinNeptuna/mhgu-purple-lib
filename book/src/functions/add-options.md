# add_options

<!-- check: copy -->
```cpp
bool (*add_options)(const PurpleLibOptions *options);   // api->add_options, purplelib_add_options
```

<!-- check: copy -->
```rust
pub fn add_options(api: &Api, options: &'static Options) -> bool   // purplelib.rs
```

Adds one page to Mod Options. The page's settings, their names and how they show all come from
the callbacks in `options`.

Used in: [Getting started](../manual/getting-started.md), [A Mod Options page](../manual/page.md).

## Parameters

| Name | C++ | Rust | Description |
| --- | --- | --- | --- |
| `options` | `const PurpleLibOptions *` | `&'static Options` | Your page: its size, context, row count and callbacks. See [PurpleLibOptions](../records/options.md). |

## Returns

`true` when Purple-lib accepted the page, `false` when it refused it. It refuses when:

- `options` is null or not aligned to 4 bytes;
- `size` is below 40, version 2's record (this header's is 56 on the Switch);
- `title`, `row`, `get` or `set` is null;
- `row_count` is over 65535 and `rows` is null;
- 65535 pages are already registered, counting every mod and every page opened from a page row;
- no memory is left;
- registration has closed, because you called it outside `purplelib_on_register`;
- a page was already added from the same `options` address.

## When to call

Only inside [`purplelib_on_register`](on-register.md).

## Notes

Purple-lib copies the record, but it also uses its address to tell your pages apart. Keep each
page's record at an address that doesn't change, such as a `static` or a global. Pass that same
address to [`add_set_help`](add-set-help.md), [`options_shown`](options-shown.md),
[`options_row`](options-row.md) and [`help_shown`](help-shown.md). A mod can add several pages,
each with its own record. In Rust, the `&'static` keeps the record in place.

Purple-lib checks the page again right after `purplelib_on_register` returns, by calling your
`title` and every `row` once. On a page with [`rows`](../callbacks/page.md#rows) it calls only
`title`. It drops the page, with a warning in its log, when:

- `title` returns null;
- `row` returns `false`, or describes a row that breaks the rules in
  [PurpleLibOptionRow](../records/option-row.md);
- one of a labels row's labels is null;
- a text row has no `value_text`, or `value_text` returns null for the row's first or last value;
- an action row has no `action`.

It checks the rows again each time the page opens. Until the page closes, each row's kind, its label or
value count and whether it wraps must stay the same. A row that comes back different is drawn blank.

## Example

<!-- check: uses title row get set closed -->
```cpp
// In order: size, context, title, row count, row, get, set, closed, value_text, action.
// closed is optional; value_text and action are needed only for text and action rows.
const PurpleLibOptions OPTIONS = {
    sizeof(PurpleLibOptions), nullptr, title, 3, row, get, set, closed, nullptr, nullptr, nullptr, nullptr, 0,
    nullptr,
};

extern "C" void purplelib_on_register(const PurpleLibApi *api) {
    if (!api || api->version < PURPLELIB_API_VERSION) return;
    if (!api->add_options(&OPTIONS)) {
        // Refused: log it. Your mod keeps working with its own settings file.
    }
}
```

```rust
// closed is optional; value_text and action are needed only for text and action rows.
static OPTIONS: Options = Options {
    size: core::mem::size_of::<Options>() as u32,
    context: core::ptr::null_mut(),
    title: Some(title),
    row_count: 3,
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
    if !add_options(api, &OPTIONS) {
        // Refused: log it. Your mod keeps working with its own settings file.
    }
}
```
