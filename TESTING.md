# Testing Purple-lib r23

r23 adds picker lists: a row can open a list of its values in the Options window, and the player
picks one with A. Rows without the new flag work as in r22. The API is now version 5. Install
Purple-lib Tester r15 beside it.

## Steps

1. Check the log for `[purple-lib] r23 loaded: 13 hooks; API version 5` and
   `[purple-lib-tester] purplelib_on_register: 3 option sets, 2 help topics and 4 page help topics
   added`.
2. Open **Options > Mod Options > Purple-lib Test 3** and run Purple-lib Tester's TESTING.md step 9
   on each row: the list opens on the row's current value, A picks a value and B goes back with
   the old one.
3. On "List, 2000 values", turn a few of the list's pages with Left and Right.
4. Close the Options window: the tester logs one line for each row you picked a new value on.
5. On Purple-lib Test, change a few rows with Left and Right and cancel one with B (the tester's
   steps 2 to 4): they work as in r22.
6. Please do Better's and Damage Numbers' pages, if installed, work as before.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r23 loaded: 13 hooks; API version 5` | Every hook installed and the window copy built |
| `Korean patch: the game's English item text is Korean; language 6` | A Korean patch was found: Purple-lib's words in Korean, mods get language 6. Before `purplelib_on_register called`: found at the first update |
| `no Korean patch` | The item text is the game's English |
| `purplelib_on_register called in 3 mods` | Mods that asked for the API were called: the tester, Please do Better r37 and Damage Numbers |
| `Mod Options: 13 sets, 13 topics in their own help` | Pages and page help topics that passed the check (the tester 3 sets, 8 extra sets and 4 topics, Please do Better 1 and 2, Damage Numbers 1 and 7) |
| `no Mod Options registered; Options opens the game's Options` | Nothing registered |
| `help category 18 "Village/Hub": 10 game topics + 1 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped`, `item text table unreadable` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
