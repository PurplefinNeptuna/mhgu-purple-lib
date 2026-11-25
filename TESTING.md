# Testing Purple-lib r30

r30 tries the game's own text wrapping on the help bar: while Mod Options is open, Purple-lib turns on
the help bar text's AutoWrap, and turns it back when the window closes. r29 found the help bar but not
its text (step 5): the text classes it looked for had the wrong addresses. Everything else is r27's.
Install Purple-lib Tester r19 beside it.

## Steps

1. Open **Options > Mod Options** once, then close it. The log now has one of:
   - `[purple-lib] help bar text: CLASS in BAR, AutoWrap N, AutoScale M; AutoWrap 1 while Mod
     Options is open`: the text was found. N and M are the game's own settings for the help bar.
   - `[purple-lib] help bar text not found (step N, help bar vtable 0x...); its wrapping is left as
     the game's`: nothing changed. Send the log; the rest of these steps will look as in r27.
2. Open **Purple-lib Test 3**, then press A on **"List, help widths"**, the last row. Watch the help
   bar, the text box at the bottom of the screen, and move to "80 characters". In r27 that line
   stayed on one row, squeezed. Report whether it now breaks into two rows at full width.
3. In the same list, move to "45 characters", then "60" and "70": report the first one that breaks
   into two rows.
4. Open **"List, 2000 values"** on the same page and move to **#2000**, the 255-byte line. Report how
   many rows it takes, whether the text is squeezed, and whether it runs out of the box.
5. Close the Options window, then move the cursor along the game's own start menu (Items, Equipment
   and the rest): their help lines look as they always did.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r30 loaded: 13 hooks; API version 5` | Every hook installed and the window copy built |
| `Korean patch: the game's English item text is Korean; language 6` | A Korean patch was found: Purple-lib's words in Korean, mods get language 6. Before `purplelib_on_register called`: found at the first update |
| `help bar text: CLASS in BAR, AutoWrap N, AutoScale M; AutoWrap 1 while Mod Options is open` | The help bar's text was found, in help bar class BAR; its own AutoWrap and AutoScale, and what Purple-lib sets |
| `help bar text not found (step N, help bar vtable 0x...); its wrapping is left as the game's` | The lookup stopped at step N (1 the help bar or its class, 2 its GUI, 3 the instance, 4 the part, 5 not a text class): send the log |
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
