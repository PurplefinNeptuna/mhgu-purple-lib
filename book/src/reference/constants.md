# Constants

The numbers the API uses, and where each is explained.

| What | Values | Page |
| --- | --- | --- |
| Row kinds | 0 labels, 1 numbers, 2 text, 3 action, 4 page (version 5) | [Row kinds](../records/option-row.md#row-kinds) |
| Row flags | 1 stop at both ends instead of wrapping; 2 A shows a list; 4 disabled (2 and 4 version 5) | [Wrapping](../records/option-row.md#wrapping), [Picker list](../records/option-row.md#picker-list), [Disabled](../records/option-row.md#disabled) |
| Languages | 2 to 8; any other value is English | [Languages](languages.md) |
| Help screens | 1 to 18 for `add_help`, 0 for `add_set_help` | [Help screens](help-screens.md) |
| Row numbers | `PURPLELIB_ANY_ROW` for `parent_row`, `PURPLELIB_NO_ROW` as `from_row` (version 6) | [Lists that change](../manual/lists.md) |
| API version | 6 | [Versions](versions.md) |

The names in code:

| C++ (`purplelib.h`) | Rust (`purplelib.rs`) |
| --- | --- |
| `PURPLELIB_ROW_LABELS`, `_NUMBERS`, `_TEXT`, `_ACTION`, `_PAGE` | `ROW_LABELS`, `ROW_NUMBERS`, `ROW_TEXT`, `ROW_ACTION`, `ROW_PAGE` |
| `PURPLELIB_ROW_NO_WRAP`, `PURPLELIB_ROW_LIST`, `PURPLELIB_ROW_DISABLED` | `ROW_NO_WRAP`, `ROW_LIST`, `ROW_DISABLED` |
| `PURPLELIB_FRENCH` and the other language names | `FRENCH` and the other language names |
| `PURPLELIB_ANY_ROW`, `PURPLELIB_NO_ROW` | `ANY_ROW`, `NO_ROW` |
| `PURPLELIB_API_VERSION` | `PURPLELIB_API_VERSION` |

Help screens have no names in code: use the number.
