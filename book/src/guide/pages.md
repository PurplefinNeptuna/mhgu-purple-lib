# How a Mod Options page works

## What the player sees

Once at least one mod has registered a page, choosing **Options** in the start menu offers two
rows: **Options**, the game's own, and **Mod Options**. Mod Options opens the game's Options
window on a list of the registered pages, one row each, named by each page's
[`title`](../callbacks/page.md#title). A on a row opens that page, and B on a page goes back to
the list.

A page shows eight rows at a time. Left and Right turn the pages of rows, and Right on the last
page goes back to the first. To change a value the player presses A, then Left and Right, then A
to keep it or B to put it back. Holding Left or Right keeps stepping.

## What Purple-lib calls, and when

| When | Purple-lib calls |
| --- | --- |
| Once, at start | [`purplelib_on_register`](../functions/on-register.md), where you register |
| Right after that call | [`title`](../callbacks/page.md#title), every [`row`](../callbacks/page.md#row), each text row's first and last [`value_text`](../callbacks/page.md#value_text), and each help topic's `title` and pages, once, to check them |
| While drawing the page | `title`, `row`, [`get`](../callbacks/page.md#get) and, for text rows, [`value_text`](../callbacks/page.md#value_text) |
| Each step while the player changes a value | [`set`](../callbacks/page.md#set) with the new value |
| The player cancels a change with B | `set` again, with the old value |
| A on an action row | [`action`](../callbacks/page.md#action) |
| The window closes after at least one `set` | [`closed`](../callbacks/page.md#closed) |

Purple-lib never stores your values. It asks `get` whenever it draws a row and calls `set` when
the player changes one, so your plugin always holds the value on screen. There is no confirm step:
apply each value as soon as `set` receives it.

## Indexes and values

Every index Purple-lib passes counts from 0. Row 0 is the first row of the first page of rows,
and row 8 is the first row of the second. A value counts from 0 too: for a labels row it is an
index into your labels, and for a numbers or text row it runs from 0 to `value_count - 1`.

## Where callbacks run

`get` and `set` run inside the game's own update. Keep them short there: no file access, no locks
and no logging. Store the value and return.

`closed`, `action` and the help topic's [`open`](../callbacks/help.md#open) run from Purple-lib's
`forge_onUpdate`, so they can do slower work such as saving a file. `title`, `row` and the help
callbacks can run in either place.

## Strings

Every string you return must stay valid for as long as the game runs, because the game's
interface keeps the pointer. Use string literals, static arrays, or strings you allocate once and
never free. The one exception is `value_text`, whose string Purple-lib copies at once. Strings are
UTF-8.
