# Testing Purple-lib r34

r34 changes picker lists (`PURPLELIB_ROW_LIST`): moving the cursor in the list now sets the value under it, as Left and Right do on a row, so a mod can show each choice at once. A keeps the value; B puts back the value from before the list opened. Everything else is r33's. Install Skin Loader r26 beside it, or Purple-lib Tester r21.

## Steps

1. In Mod Options > Skin Loader, press A on Female hunter. Move the cursor down the list: your hunter changes to each skin as the cursor reaches it.
2. Press A on a skin: the list closes and your hunter keeps that skin.
3. Open the list again, move to another skin, then press B: the list closes and your hunter goes back to the skin from before.
4. On Purple-lib Test 3, open "List, 24 letters" and move the cursor down three letters, then press B: the row shows the letter from before. Open it again, move, and press A: the row shows the letter you stopped on.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest), MHGURecomp `recomplog.txt` (replaced at every launch).

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r34 loaded: 13 hooks; API version 5` | Every hook installed and the window copy built |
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
