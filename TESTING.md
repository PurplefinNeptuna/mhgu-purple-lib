# Testing Purple-lib r14

Purple-lib is API version 2: up to 255 rows a set, rows of up to 65535 values, action rows that
open a mod's own window with the game's input held, rows that stop at their ends, and holding
Left or Right to keep stepping. Install Please do Better r33 and Purple-lib Tester r8 beside it.

## Steps

r14 is r12 plus a diagnostic for a planned per-mod help (`work/purple-lib-mod-help/PLAN.md`,
phase 1): the game's help button, (−) (or (+) if you swapped them in the game's settings),
in Mod Options opens the game's own Village/Hub help over the Options window.

1. In the village or the hub, open **Options > Mod Options** and press (−):
   - Does the Village/Hub help open? Is it drawn over the Options window?
   - While it is open, press Up, Down, L, R, A and B in the help: only the help should react, the
     Options window behind it should not move or close.
   - Close the help with B. Is the Options window as it was (page, cursor, title at the top, the
     button guide at the bottom, the help line)? Describe anything that looks different, such as
     the bar at the top still saying "Village/Hub" or the guide showing the help's buttons.
   - Press (−) again and close; then switch mods with L/R and close Mod Options with B as usual.
2. The same in a quest.
3. Purple-lib Tester's TESTING.md steps still pass (spot-check the action windows and a preview).

Each (−) logs one `diagnostic: (-) in Mod Options` line and each close one `diagnostic: the help
closed` line; send the logs.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r14 loaded: 11 hooks; API version 2` | Every hook installed and the window copy built |
| `Mod Options: 3 sets` | Mods registered pages that passed the check (Please do Better 1, the tester 2) |
| `no Mod Options registered; Options opens the game's Options` | Nothing registered |
| `help category 18 "Village/Hub": 10 game topics + 2 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped` | Problems: send the log |
| `diagnostic: (-) in Mod Options: help opened true; no-help flag 1 (cleared for the call), quest menu state ...` | What (−) found; in a quest, the quest menu's state decides whether the help stays open |
| `diagnostic: the help closed after N frames; ...` | How long the help stayed open (a few frames: it closed by itself), the flag and the guide after it |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
