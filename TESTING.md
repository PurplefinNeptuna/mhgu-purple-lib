# Testing Purple-lib r22

r22 fixes the input hold on MHGURecomp 0.17: with its game actions on (the default), a mod's
window that holds the input let the game behind it move. Everything else is r21's. The API stays
version 4. Install Purple-lib Tester r14 beside it; MHGURecomp needs no change to its settings.

## Steps

1. On MHGURecomp, check `recomplog.txt` for `[actions] translators hooked` (the game actions are
   on) and `[purple-lib] r22 loaded: 13 hooks; API version 4`.
2. Open **Options > Mod Options > Purple-lib Test 2** and run its "Window, holds input" row
   (Purple-lib Tester's TESTING.md step 9): press Up, Down, Left, Right, L, R and X. The tester's
   count goes up and the Options window behind it stays as it is.
3. Close the tester's window with A, then open it again and close it with B: the Options window
   does not react to the closing press, and works again afterwards.
4. Run "Window, no hold": the Options window behind it moves with the buttons, as before.
5. Repeat steps 2 to 4 on Eden: the same as r21.
6. Play a little with no window open, in the village and in a quest: moving, attacking and the
   menus work as usual.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r22 loaded: 13 hooks; API version 4` | Every hook installed and the window copy built |
| `Korean patch: the game's English item text is Korean; language 6` | A Korean patch was found: Purple-lib's words in Korean, mods get language 6. Before `purplelib_on_register called`: found at the first update |
| `no Korean patch` | The item text is the game's English |
| `purplelib_on_register called in 3 mods` | Mods that asked for the API were called: the tester, Please do Better r37 and Damage Numbers |
| `Mod Options: 12 sets, 13 topics in their own help` | Pages and page help topics that passed the check (the tester 2 sets, 8 extra sets and 4 topics, Please do Better 1 and 2, Damage Numbers 1 and 7) |
| `no Mod Options registered; Options opens the game's Options` | Nothing registered |
| `help category 18 "Village/Hub": 10 game topics + 1 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped`, `item text table unreadable` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
