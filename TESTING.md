# Testing Purple-lib r35

r35 changes how Purple-lib checks the game when it starts. It now reads only the game's build ID and the bytes its own hooks replace, so it starts even when another mod hooks game code close to them. The Frontier Style weapons' `mhgu-sdk.nro` does that, and turned r34 off when it loaded first. Mod Options works as in r34.

## Steps

1. Install Purple-lib r35 with Purple-lib Tester r22, and the Frontier Style weapon mods with `0-mhgu-sdk` first in the load order.
2. Start the game. The log shows `r35 loaded: 13 hooks; API version 5`.
3. Open Mod Options from the start menu, open Purple-lib Test 3, change a row, and close the menu.
4. Turn the Frontier Style weapon mods off and repeat steps 2 and 3.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest), MHGURecomp `recomplog.txt` (replaced at every launch).

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r35 loaded: 13 hooks; API version 5` | Every hook installed and the window copy built |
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
