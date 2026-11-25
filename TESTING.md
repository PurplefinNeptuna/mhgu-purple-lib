# Testing Purple-lib r24

r24 keeps **Mod Options** in the Options submenu when no mod has added settings, greyed, with a help
line saying Purple-lib works. Everything else is r23's: test r23's picker lists with Purple-lib
Tester r15 as well.

## Steps

1. Disable every mod that uses Purple-lib (Purple-lib Tester, Please do Better, Damage Numbers),
   keep Purple-lib on, and launch. The log has `[purple-lib] r24 loaded: 13 hooks; API version 5`
   and `no Mod Options registered; Mod Options shows greyed`.
2. In the village or hub, open **Options**: the submenu has **Options** and a greyed **Mod
   Options**. With the cursor on it, the help bar reads "Purple-lib works. No Mod has added
   settings." A on it plays a tone and nothing opens. **Options** opens the game's
   Options as before.
3. Repeat step 2 in a quest, and in another language if you can (French or Chinese).
4. Enable Purple-lib Tester again and relaunch: **Mod Options** is white and opens the list. Then
   run r23's steps: Purple-lib Tester's TESTING.md step 9, the picker lists.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r24 loaded: 13 hooks; API version 5` | Every hook installed and the window copy built |
| `Korean patch: the game's English item text is Korean; language 6` | A Korean patch was found: Purple-lib's words in Korean, mods get language 6. Before `purplelib_on_register called`: found at the first update |
| `no Korean patch` | The item text is the game's English |
| `purplelib_on_register called in 3 mods` | Mods that asked for the API were called: the tester, Please do Better r37 and Damage Numbers |
| `Mod Options: 13 sets, 13 topics in their own help` | Pages and page help topics that passed the check (the tester 3 sets, 8 extra sets and 4 topics, Please do Better 1 and 2, Damage Numbers 1 and 7) |
| `no Mod Options registered; Mod Options shows greyed` | No mod's settings passed the check: Mod Options is greyed |
| `help category 18 "Village/Hub": 10 game topics + 1 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped`, `item text table unreadable` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
