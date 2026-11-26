# Glossary

The terms this book uses.

| Word | Meaning |
| --- | --- |
| action row | A row with no value. A on it calls the page's `action`. |
| callback | A function you write and put in a record. Purple-lib calls it to draw the page or to report what the player did. |
| category | The number of a help screen in a `PurpleLibHelp`: 1 to 18 for the game's screens, 0 for a page's own help. |
| context | A pointer you put in a record. Every callback gets it back unchanged, and Purple-lib never reads it. |
| disabled row | A row with `PURPLELIB_ROW_DISABLED`: shown gray, and A on it plays the game's "can't" sound and does nothing. |
| help screen | One of the game's help lists, such as the Help in the village and the hub, or a page's own help. |
| help topic | One entry in a help screen: a title and 1 to 16 pages. A `PurpleLibHelp`. |
| labels row | A row whose values are a fixed list of strings. The default kind. |
| language | The game's language, which every text callback receives. Any value not in the table is English. |
| Mod Options | The row under the start menu's **Options** that lists every mod's page. |
| numbers row | A row whose value `v` shows as `first + v * step`, then the suffix. |
| page | One mod's settings in Mod Options, described by a `PurpleLibOptions`. A mod may add several. |
| picker list | The list A opens on a row with `PURPLELIB_ROW_LIST`: one value a row. Moving the cursor sets the value under it, and B puts the old one back. `value_help` can give each value its own help line. |
| page row | A row with `PURPLELIB_ROW_PAGE`. A on it opens another page, whose `parent` and `parent_row` name the row. |
| page's own help | The help screen the help button opens while your page is on screen. `add_set_help` fills it. |
| record | A struct you pass to Purple-lib: `PurpleLibOptions`, `PurpleLibOptionRow` or `PurpleLibHelp`. |
| registration | Adding pages and topics. It is open only during `purplelib_on_register`. |
| row | One setting on a page. Its index counts from 0, and the window shows eight at a time. |
| table | `PurpleLibApi`, the functions Purple-lib hands your plugin through `purplelib_on_register`. |
| text row | A row whose values' text comes from the page's `value_text`. |
| value | A row's setting, counted from 0, below the row's label or value count. |
| wrap | Left on the first value goes to the last, and Right on the last to the first. `PURPLELIB_ROW_NO_WRAP` turns it off. |
