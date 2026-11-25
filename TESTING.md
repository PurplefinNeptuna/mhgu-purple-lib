# Testing Purple-lib r25

r25 completes API version 5. A picker list can show a help line for each value, and a row can open
another page of the same mod, up to eight pages deep. It also carries r24's greyed **Mod Options**
row and r23's picker lists, both untested. Install Purple-lib Tester r16 beside it.

## Steps

1. Check the log for `[purple-lib] r25 loaded: 13 hooks; API version 5` and, with only the tester,
   `Mod Options: 20 sets (8 opened from page rows), 5 topics in their own help` (22 sets and 14
   topics with Please do Better and Damage Numbers too). No `left out:` warning should appear.
2. Run Purple-lib Tester's TESTING.md steps for **Purple-lib Test 3** (help for each list value)
   and **Purple-lib Test 4** (pages inside pages). On each child page, check that the window's title
   changes to that page's name, and changes back on B. Do it on at least two depths.
3. On "List, 2000 values", stop on #100 and #200: their help lines are too long for the bar. Note
   what the bar shows (cut, shrunk, or running past the window).
4. Run r24's step: disable every mod that uses Purple-lib, keep Purple-lib on, and open **Options**:
   **Mod Options** is greyed, with "Purple-lib works. No Mod has added settings." on the help bar.
5. Run r23's steps: the picker lists on Purple-lib Test 3, then a few rows of Purple-lib Test that
   change with Left and Right, one cancelled with B.
6. Please do Better's and Damage Numbers' pages, if installed, work as before.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r25 loaded: 13 hooks; API version 5` | Every hook installed and the window copy built |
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
