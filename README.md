# Purple-lib

Adds a Mod Options entry to the game's Options menu and extra topics to the game's help
screens, so other mods can show their settings and help in the game's own windows. This
development build shows test settings and test help topics that change nothing in the game.

## Requirements

- MHGU 1.4.0 for Nintendo Switch.
- [Fexty's Forge 1.5.1](https://github.com/Fexty12573/forge/releases/tag/v1.5.1).

## Installation

1. Close the emulator.
2. Extract `purple-lib-r3-candidate.zip`.
3. Copy the whole `Purple-lib` folder into your emulator's MHGU mod directory:
   - Eden: `~/.local/share/eden/load/0100770008DD8000/`
   - Ryujinx: `mods/contents/0100770008dd8000/` inside its data directory.
   - MHGURecomp: `mods/` next to the game's executable.
4. Enable `Purple-lib` and launch MHGU.

## Usage

Open the start menu and choose **Options**. It now opens a small menu with two rows:

- **Options** opens the game's Options as before.
- **Mod Options** opens the same window with mod settings.

| Action | Input |
| --- | --- |
| Move between rows | Up and Down |
| Turn a page | Left and Right |
| Switch to the next or previous mod | R or L |
| Change a setting | A, then Left and Right |
| Keep the new setting | A |
| Put the setting back as it was | B while changing it |
| Close the window | B |

A setting takes effect as soon as you change it with Left or Right. If you swapped L and R
with ZL and ZR in the game's settings, use ZL and ZR instead.

This build has no settings of its own and adds no Plugin UI panel. Its two test sets, "Purple-lib
test A" and "Purple-lib test B", keep their values until you close the game.

### Help topics

Purple-lib's topics appear after the game's own in a help screen's topic list:

- **Village/Hub** help: "Purple-lib pages" (three pages) and "Purple-lib window".
- **Smithy** help: "Purple-lib smithy test" (two pages).

Choosing "Purple-lib window" closes the help and opens a small window instead. Close that window
with its Close button or B.

## Update and removal

Close the emulator before updating or removing the mod. To update, replace the `Purple-lib`
folder with the one from the new ZIP. To remove it, disable the package or delete its folder
from the emulator's mod directory. Options then opens the game's Options directly again.
