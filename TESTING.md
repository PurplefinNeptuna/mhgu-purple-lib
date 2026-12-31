# Testing Purple-lib r45

r45 opens Mod Options even when another mod gave the Options window its own vtable, as Definitive Edition
6.3.0 does. It also fixes the border of the {Options, Mod Options} submenu, which changed thickness partway
across at 1080p. Definitive Edition 6.3.1 no longer has its own vtable, so only 6.3.0 tests the first part.

## Steps

1. Install Purple-lib r45 beside Definitive Edition and your usual Mod Options mods.
2. In the village or hub at 1080p, open Start > Options. The submenu's top and bottom border is even all the
   way across, and the cursor still lines up with it.
3. Open Mod Options, change one row and close it.
4. Open the game's own Options. Definitive Edition's Quest End Skip row is on the last page and changes.
5. Open Mod Options once more.

Send `recomplog.txt`, which MHGURecomp replaces at every launch.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r45 loaded: 17 hooks; API version 6` | Every hook installed and the window copy built |
| `Korean patch: the game's English item text is Korean; language 6` | A Korean patch was found: Purple-lib's words in Korean, mods get language 6. Before `purplelib_on_register called`: found at the first update |
| `help bar text: CLASS in BAR, AutoWrap N, AutoScale M; AutoWrap 2 while Mod Options is open` | The help bar's text was found, in help bar class BAR; its own AutoWrap and AutoScale, and what Purple-lib sets |
| `help bar text not found (step N, help bar vtable 0x...); its wrapping is left as the game's` | The lookup stopped at step N (1 the help bar or its class, 2 its GUI, 3 the instance, 4 the part, 5 not a text class): send the log |
| `no Korean patch` | The item text is the game's English |
| `purplelib_on_register called in N mods` | N mods that export `purplelib_on_register` were called |
| `N bytes of memory for pages and help topics` | What Purple-lib holds until the game exits. |
| `N bytes of memory for the open pages' rows` | A new highest total, 4 bytes a row; freed as pages close |
| `Mod Options: N sets (M opened from page rows), K topics in their own help` | Pages that passed the check, how many open from page rows, and page help topics |
| `no Mod Options registered; Mod Options shows grayed` | No mod's settings passed the check: Mod Options is grayed |
| `help category 18 "Village/Hub": 10 game topics + 1 added` | Registered help topics went in (also category 5, Smithy) |
| `N registration calls refused:`, then one line a reason | Malformed, full, after registration closed, record already used, out of memory, or page not registered. The tester causes some on purpose |
| `Mod Options set N ("title"): K malformed rows left blank` | A page opened with bad rows. The tester causes some on purpose |
| `Mod Options set N ("title"): K rows, 65535 at most; shown as empty` | A `rows` callback answered too many |
| `no memory ...` | The shared memory is full: send the log |
| `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Mod Options set N ("title") left out: reason` | A page opened from a page row was refused (no parent, not a page row, a second page for one row, a second shared page, more than 16 deep, or a loop): send the log |
| `Options submenu not added`, `events dropped`, `item text table unreadable` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
