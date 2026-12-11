# Purple-lib

A helper mod that lets other mods put their settings in the game's own Options window and add
topics to the game's help screens. On its own it changes nothing: install it when a mod you use
supports it, such as Please do Better.

## Requirements

- MHGU 1.4.0 for Nintendo Switch.
- [Fexty's Forge 1.5.1](https://github.com/Fexty12573/forge/releases/tag/v1.5.1).

## Installation

1. Close the emulator.
2. Extract `purple-lib-r38.zip`.
3. Copy the whole `Purple-lib` folder into your emulator's MHGU mod directory:
   - Eden: `~/.local/share/eden/load/0100770008DD8000/`
   - Ryujinx: `mods/contents/0100770008dd8000/` inside its data directory.
   - MHGURecomp: `mods/` next to the game's executable.
4. Enable `Purple-lib` and launch MHGU.

## Usage

Choosing **Options** in the start menu opens a small menu with two rows:

- **Options** opens the game's Options as before.
- **Mod Options** opens the same window on a list of your mods, one row each. Choose a mod to
  open its settings.

| Action | Input |
| --- | --- |
| Move between rows | Up and Down |
| Turn a page | Left and Right |
| Open a mod's settings | A on its name in the list |
| Open another page of a mod's settings | A on the row that leads to it |
| Go back | B: to the page you came from, or to the list from a mod's first page |
| Change a setting | A, then Left and Right (hold to keep stepping) |
| Keep the new setting | A |
| Put the setting back as it was | B while changing it |
| Pick a setting from its list, when it has one | A on the setting, then Up and Down: the setting changes as you move |
| Keep the value you stopped on | A |
| Leave a list and put the setting back | B |
| Open the page's own help, when it has one | (−), or (+) if you swapped them in the game's settings |
| Close the window | B on the list |

A setting takes effect as soon as you change it with Left or Right, or move to it in a list. The list turns pages like
the settings do, eight mods to a page, and B on a mod's settings returns to that mod's row.

Some settings open a list of their values instead of stepping with Left and Right, and the help bar
can then describe the value under the cursor. A mod can also spread its settings over several
pages: a row such as "More" opens the next page, and B brings you back to that row.

A mod can gray out a setting that doesn't apply right now, often because of another setting. A on
it plays the game's "can't" sound.

Purple-lib's own text follows the game's language: English, French, Spanish, German, Italian,
and Traditional and Simplified Chinese, and Korean with a Korean patch installed. Each mod's pages and topics are in the languages that mod
supports.

A mod can also add a row that opens its own window, such as a list or an editor, on top of the
Options window. While that window is open, the game may ignore the buttons, so only the mod's
window reacts.

A mod's page can have a help screen of its own: the button guide then shows (−) "Mod Help", and
pressing it opens that help over the Options window. Closing it returns to the page.

Mods can also add topics to a help screen. They appear after the game's own topics and read like
them. Some topics open the mod's own window instead and close the help.

Purple-lib has no settings of its own and adds no Plugin UI panel. If no installed mod uses it,
**Mod Options** is grayed out, and its help line says Purple-lib works but no mod has added
settings. If **Options** opens the game's Options with no **Mod Options** row at all, Purple-lib
did not load: check that it is enabled, then look for `[purple-lib]` lines in the emulator's log.

## Update and removal

Close the emulator before updating or removing the mod. To update, replace the `Purple-lib`
folder with the one from the new ZIP. To remove it, disable the package or delete its folder from
the emulator's mod directory. Mods that use Purple-lib keep working without it, through their own
settings.
