# Testing Purple-lib r33

r33 is r32 with American spelling; r32 adds disabled rows (`PURPLELIB_ROW_DISABLED`): a page can gray a row, and A on it plays the
game's "can't" sound and does nothing. Everything else is r31's, help lines wrapping at a space
included. Install Purple-lib Tester r21 beside it.

## Steps

1. Follow step 15 of the tester's [TESTING.md](../purple-lib-tester/TESTING.md), "Disabled rows",
   on Purple-lib Test 5. Report for each part whether it looks and sounds as written there.
2. Look at the gray: is it the same gray as Mod Options in the start menu when no mod adds a page?
   Is the gray row still gray with the cursor on it?
3. On Test 5, hold Up or Down across the gray rows, and press A and Down at the same moment on the
   row above a gray one: report anything odd.
4. Open Purple-lib Test, Test 3 and Test 4, and the game's own Options: no row is gray, and A works
   as before.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r33 loaded: 13 hooks; API version 5` | Every hook installed and the window copy built |
| `Korean patch: the game's English item text is Korean; language 6` | A Korean patch was found: Purple-lib's words in Korean, mods get language 6. Before `purplelib_on_register called`: found at the first update |
| `help bar text: CLASS in BAR, AutoWrap N, AutoScale M; AutoWrap 2 while Mod Options is open` | The help bar's text was found, in help bar class BAR; its own AutoWrap and AutoScale, and what Purple-lib sets |
| `help bar text not found (step N, help bar vtable 0x...); its wrapping is left as the game's` | The lookup stopped at step N (1 the help bar or its class, 2 its GUI, 3 the instance, 4 the part, 5 not a text class): send the log |
| `no Korean patch` | The item text is the game's English |
| `purplelib_on_register called in 3 mods` | Mods that asked for the API were called: the tester, Please do Better r37 and Damage Numbers |
| `Mod Options: 190 sets (176 opened from page rows), 14 topics in their own help` | Pages, how many open from page rows, and page help topics that passed the check: the tester's 4 top pages, 176 child pages, 8 extra sets and 5 topics; Please do Better's 1 and 2; Damage Numbers' 1 and 7 |
| `no Mod Options registered; Mod Options shows grayed` | No mod's settings passed the check: Mod Options is grayed |
| `help category 18 "Village/Hub": 10 game topics + 1 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Mod Options set N ("title") left out: reason` | A page opened from a page row was refused (no parent, not a page row, a second page for one row, more than 16 deep, or a loop): send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped`, `item text table unreadable` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
