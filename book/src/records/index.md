# Records

The three records you pass to Purple-lib, each 4-byte aligned. Purple-lib copies each one when you
add it.

| C++ | Rust | Size | Holds |
| --- | --- | --- | --- |
| [`PurpleLibOptions`](options.md) | `Options` | 40 bytes | One Mod Options page: its row count and callbacks. |
| [`PurpleLibOptionRow`](option-row.md) | `OptionRow` | 40 bytes | One row, filled by your `row` callback. |
| [`PurpleLibHelp`](help.md) | `Help` | 28 bytes | One help topic: its help screen, page count and callbacks. |

The sizes are the Switch's, where pointers are 4 bytes. The table itself,
[`PurpleLibApi`](api.md), is listed with the functions.

In Rust, `Labels` holds a labels row's strings in a form a `static` can hold:
`static OFF_ON: Labels<2> = Labels::new([c"Off", c"On"]);`. Its `as_ptr` and `count` fill the
row's `labels` and `label_count`.
