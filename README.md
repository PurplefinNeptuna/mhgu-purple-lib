# Purple-lib

Lets other mods put their settings in the game's own Options window and add topics to its help
screens. It changes nothing by itself, so install it when a mod you use supports it.

## Requirements

- MHGU 1.4.0 for Nintendo Switch.
- [Fexty's Forge 1.5.1](https://github.com/Fexty12573/forge/releases/tag/v1.5.1).

## Installation

1. Close the emulator.
2. Extract `purple-lib-r40.zip`.
3. Copy the whole `Purple-lib` folder into your emulator's MHGU mod directory:
   - Eden: `~/.local/share/eden/load/0100770008DD8000/`
   - Ryujinx: `mods/contents/0100770008dd8000/` inside its data directory.
   - MHGURecomp: `mods/` next to the game's executable.
4. Enable `Purple-lib` and launch MHGU.

## Usage

Choosing **Options** in the start menu opens a small menu:

- **Options** opens the game's own settings.
- **Mod Options** lists your mods. Choose one to open its settings.

| Action | Input |
| --- | --- |
| Move between rows | Up and Down |
| Turn a page | Left and Right |
| Open a mod's settings, or a row that leads to another page | A |
| Change a setting | A, then Left and Right (hold to keep stepping) |
| Choose from a setting's list, when it has one | A, then Up and Down |
| Keep the new setting | A |
| Put the setting back as it was | B while changing it |
| Open the page's help, when it has one | (−), or (+) if you swapped them in the game's settings |
| Go back, or close the window from the list of mods | B |

Settings take effect as you change them. A grayed-out setting doesn't apply right now, often
because of another setting.

Mods can also add topics to the game's help screens, after the game's own. Some topics open the
mod's own window, and the game may ignore the buttons until you close it.

Purple-lib's text follows the game's language: English, French, Spanish, German, Italian,
Traditional and Simplified Chinese, and Korean with a Korean patch. Each mod has its own list of
languages.

If **Mod Options** is grayed out, no installed mod uses it. If it's missing, Purple-lib did not
load: check that it is enabled, then look for `[purple-lib]` lines in the emulator's log.

## Update and removal

Close the emulator before updating or removing the mod. To update, replace the `Purple-lib`
folder with the one from the new ZIP. To remove it, disable the package or delete its folder from
the emulator's mod directory. Mods that use Purple-lib keep working without it, through their own
settings.

## License

Copyright (c) 2026 PurplefinNeptuna. Purple-lib is licensed under the GNU GPL, version 3 or
later. The source code and the license text are at
https://github.com/PurplefinNeptuna/mhgu-purple-lib.
