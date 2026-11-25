# Testing Purple-lib r26

r26 fixes help lines that stayed in the help bar: a row or list value with no help line now clears
the bar. Everything else is r25's, which ran on MHGURecomp: pages inside pages down to level 8, the
title following each page, and value help lines, squeezed to one row when long. Install Purple-lib
Tester r16 beside it.

## Steps

1. Check the log for `[purple-lib] r26 loaded: 13 hooks; API version 5`.
2. On **Purple-lib Test 4**, move from "Eight pages deep" down to "Top page value": the help bar
   goes empty. The same on "Child value" and "Level value" on the child page and the levels.
3. On **Purple-lib Test**, page 1, the last row "No help line": the bar goes empty.
4. On **Purple-lib Test 3**, open "List, 30 labels" and move from M2 to M3: M2's own line, then the
   row's help line. Open "List, 24 letters": the row's help line on every letter.
5. Run r24's step: disable every mod that uses Purple-lib, keep Purple-lib on, and open **Options**:
   **Mod Options** is greyed, with "Purple-lib works. No Mod has added settings." on the help bar.
6. Please do Better's and Damage Numbers' pages, if installed, work as before.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r26 loaded: 13 hooks; API version 5` | Every hook installed and the window copy built |
| `Korean patch: the game's English item text is Korean; language 6` | A Korean patch was found: Purple-lib's words in Korean, mods get language 6. Before `purplelib_on_register called`: found at the first update |
| `no Korean patch` | The item text is the game's English |
| `purplelib_on_register called in 3 mods` | Mods that asked for the API were called: the tester, Please do Better r37 and Damage Numbers |
| `Mod Options: 22 sets (8 opened from page rows), 14 topics in their own help` | Pages, how many open from page rows, and page help topics that passed the check: the tester's 4 top pages, 8 child pages, 8 extra sets and 5 topics; Please do Better's 1 and 2; Damage Numbers' 1 and 7 |
| `no Mod Options registered; Mod Options shows greyed` | No mod's settings passed the check: Mod Options is greyed |
| `help category 18 "Village/Hub": 10 game topics + 1 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Mod Options set N ("title") left out: reason` | A page opened from a page row was refused (no parent, not a page row, a second page for one row, more than 8 deep, or a loop): send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped`, `item text table unreadable` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
