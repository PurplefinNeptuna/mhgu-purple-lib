# Testing Purple-lib r27

r27 raises three limits: a value help line keeps 255 bytes (127 before), pages go 16 deep (8 before),
and Mod Options holds 254 pages, child pages included (128 before). It carries r26's fix: a row or
value with no help line clears the help bar. Install Purple-lib Tester r18 beside it.

## Steps

1. Check the log for `[purple-lib] r27 loaded: 13 hooks; API version 5`, no `left out:` warning, and
   `Mod Options: N sets (176 opened from page rows)` with N at least 188: more than the 128 pages
   Purple-lib held before r27.
2. On **Purple-lib Test 4**, open "Sixteen pages deep" and press A on "Deeper" until "Test 4:
   level 16", which has no "Deeper" row. B goes back up one level at a time.
3. On **Purple-lib Test 3**, open "List, 2000 values":
   - #1 has a help line of two rows and #2 one of three. Note how many rows the bar shows for each.
   - #100, #200 and every hundredth show their whole long line (about 180 bytes), squeezed.
   - #500, #1000, #1500 and #2000 have lines past 255 bytes: they stop at 255, mid-word.
4. r26's steps: on Purple-lib Test 4, "Top page value", "Child value" and "Level value" leave the
   help bar empty, as does "No help line" on Purple-lib Test, page 1.
5. r24's step: disable every mod that uses Purple-lib, keep Purple-lib on, and open **Options**:
   **Mod Options** is greyed, with "Purple-lib works. No Mod has added settings." on the help bar.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r27 loaded: 13 hooks; API version 5` | Every hook installed and the window copy built |
| `Korean patch: the game's English item text is Korean; language 6` | A Korean patch was found: Purple-lib's words in Korean, mods get language 6. Before `purplelib_on_register called`: found at the first update |
| `no Korean patch` | The item text is the game's English |
| `purplelib_on_register called in 3 mods` | Mods that asked for the API were called: the tester, Please do Better r37 and Damage Numbers |
| `Mod Options: 190 sets (176 opened from page rows), 14 topics in their own help` | Pages, how many open from page rows, and page help topics that passed the check: the tester's 4 top pages, 176 child pages, 8 extra sets and 5 topics; Please do Better's 1 and 2; Damage Numbers' 1 and 7 |
| `no Mod Options registered; Mod Options shows greyed` | No mod's settings passed the check: Mod Options is greyed |
| `help category 18 "Village/Hub": 10 game topics + 1 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Mod Options set N ("title") left out: reason` | A page opened from a page row was refused (no parent, not a page row, a second page for one row, more than 16 deep, or a loop): send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped`, `item text table unreadable` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
