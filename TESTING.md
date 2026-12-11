# Testing Purple-lib r40

r40 works beside the Charge Blade to 4G mods (`cb_moveset_to_4g.nro`, `cb_presentation_to_4g.nro`). It fixes two things:

- On Eden those mods load before Purple-lib and change the game's Options window. That turned r35 off, so Mod Options was missing for every mod. r40 starts anyway.
- Their entries on the start menu's last page opened the Options / Mod Options choice instead of their own settings. In r40 they open their settings every time.

Mod Options works as in r35.

## Steps

1. Install Purple-lib r40 beside your usual Mod Options mods, and add both Charge Blade to 4G mods.
2. Start the game on Eden. The log shows `r40 loaded: 16 hooks; API version 5`, not `Inactive: Options window vtable differs`.
3. Press (+), press Left on the start menu's first page to reach the Charge Blade to 4G page, and open 「盾斧表现力变4G」. Its settings page opens. Close it with B and open it again: it opens again. Do the same for 「盾斧派生变4G」, this time reaching their page with Right from the game's last page. Then close the start menu, open it again and repeat.
4. Open Options from the start menu. The Options / Mod Options choice appears. Open Mod Options, change a row on any mod's page, and close the menu.
5. Open Options again and pick Options. The game's own settings open.
6. Repeat steps 3 to 5 during a quest.
7. Repeat steps 2 to 5 on MHGURecomp.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest), MHGURecomp `recomplog.txt` (replaced at every launch).

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r40 loaded: 16 hooks; API version 5` | Every hook installed and the window copy built |
| `Korean patch: the game's English item text is Korean; language 6` | A Korean patch was found: Purple-lib's words in Korean, mods get language 6. Before `purplelib_on_register called`: found at the first update |
| `help bar text: CLASS in BAR, AutoWrap N, AutoScale M; AutoWrap 2 while Mod Options is open` | The help bar's text was found, in help bar class BAR; its own AutoWrap and AutoScale, and what Purple-lib sets |
| `help bar text not found (step N, help bar vtable 0x...); its wrapping is left as the game's` | The lookup stopped at step N (1 the help bar or its class, 2 its GUI, 3 the instance, 4 the part, 5 not a text class): send the log |
| `no Korean patch` | The item text is the game's English |
| `purplelib_on_register called in N mods` | N mods that export `purplelib_on_register` were called |
| `Mod Options: N sets (M opened from page rows), K topics in their own help` | Pages that passed the check, how many open from page rows, and page help topics. Purple-lib Tester alone adds 182 sets (176 from page rows) and 5 topics |
| `no Mod Options registered; Mod Options shows grayed` | No mod's settings passed the check: Mod Options is grayed |
| `help category 18 "Village/Hub": 10 game topics + 1 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Mod Options set N ("title") left out: reason` | A page opened from a page row was refused (no parent, not a page row, a second page for one row, more than 16 deep, or a loop): send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped`, `item text table unreadable` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
