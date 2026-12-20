# When callbacks run

## Registration

[`add_options`](../functions/add-options.md), [`add_set_help`](../functions/add-set-help.md) and
[`add_help`](../functions/add-help.md) work only inside
[`purplelib_on_register`](../functions/on-register.md). Purple-lib calls it once, from its first
`forge_onUpdate`, after every plugin's `forge_onInit`. Registration closes when the call returns,
and a later add returns false.

Right after the call returns, Purple-lib checks what you added. It calls `title`, every `row`, each
text row's first and last `value_text`, and each help topic's `title` and pages, once each. It
drops a page or topic that fails, with a warning in its log. A page with `rows` has no rows yet, so only
its `title` is called.

## Opening a page

Each time the player opens a page, Purple-lib calls its `rows`, when it has one, then every `row` and
each text row's first and last `value_text`. Going back to a page with B calls none of them again.

## Calls you make at any time

[`hold_input`](../functions/hold-input.md), [`options_shown`](../functions/options-shown.md),
[`options_row`](../functions/options-row.md) and [`help_shown`](../functions/help-shown.md) may be
called at any time, from any thread. They answer on the spot.

## Callbacks

| Callback | Runs |
| --- | --- |
| `rows`, `get`, `set`, `value_help` | Inside the game's own update |
| `closed`, `action`, `open` | From Purple-lib's `forge_onUpdate` |
| `title`, `row`, `value_text`, `page` | In either place |

`rows`, `get`, `set` and `value_help` run inside the game's update, so keep them short there: no file
access, no locks and no logging. `closed`, `action` and `open` may do slower
work, such as saving a file.

## Strings

The game copies each string as it draws it, and Purple-lib asks for a page's strings again at every
draw. Strings are UTF-8.

| Strings from | Keep them |
| --- | --- |
| `value_text`, `value_help` | Until your next call |
| A page's `title` and `row` | Until the page opens again. With `rows`, change or free the old ones inside it |
| A help topic's `title` and `page` | For as long as the game runs |

## Records

Purple-lib copies every record you add. It keeps only the address of a `PurpleLibOptions`, to tell
your pages apart, so that record must stay at one address. Every record pointer must be aligned to
4 bytes.
