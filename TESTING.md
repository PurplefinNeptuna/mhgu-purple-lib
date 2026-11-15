# Testing Purple-lib r21

r21 adds Korean: with a Korean patch installed (MHGU_Korean), Purple-lib's own words are in
Korean and mods receive language 6 instead of English. Everything else is r20's. The API stays
version 4. Install Purple-lib Tester r13, Please do Better r37 and Damage Numbers r47 beside it,
with the tester last in MHGURecomp's `mods/load_order.txt`. Run once with MHGU_Korean enabled
and once without it.

## Steps

1. Check the log for `purplelib_on_register called in 3 mods` and `Mod Options: 128 sets` (the
   tester fills the rest of the 128 with its extra sets).
2. Open **Options > Mod Options**. The window is titled "Mod Options" and lists Damage Numbers,
   Please do Better, Purple-lib Test, Purple-lib Test 2 and the extra sets on 16 pages, with "Change the settings of your
   installed Mods." in the help bar. The button guide shows no L or R, and neither the tester's
   preview nor the Damage Numbers frame is on screen.
3. Move to Please do Better and press A: its page opens on its first row. Press B: the list is
   back with the cursor on Please do Better, and the window stays open. B on the list closes it.
4. On each page, change a row, cancel a change with B while changing it, and go back to the list:
   the cancel restores the row and does not leave the page; only B while browsing does.
5. On the Damage Numbers page the preview frame shows; press (−) (or (+) if you swapped them):
   its help opens and the preview disappears. Close the help: the preview comes back. Press B: the
   preview disappears with the page.
6. Change a Please do Better setting, go back to the list, open another mod, then close the
   window: Please do Better logs its `Saved:` line once, at the close.
7. Run Purple-lib Tester's TESTING.md (`mods/purple-lib-tester/TESTING.md`), reaching each set
   from the list.
8. With French or Chinese as the game's language, the list's title, its help line and the
   guide's "Mod Help" follow it.
9. With MHGU_Korean enabled: the log has `Korean patch: the game's English item text is Korean;
   language 6`. The submenu row reads "Mod 옵션", the help bar "설치된 Mod의 설정을 변경합니다.",
   and on a page with help the guide shows "Mod 도움말". The other mods' pages stay in English (none
   translates into Korean yet). Note whether that log line comes before or after
   `purplelib_on_register called`.
10. Without MHGU_Korean: the log has `no Korean patch` and the text is English, as in r20.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r21 loaded: 11 hooks; API version 4` | Every hook installed and the window copy built |
| `Korean patch: the game's English item text is Korean; language 6` | A Korean patch was found: Purple-lib's words in Korean, mods get language 6. Before `purplelib_on_register called`: found at the first update |
| `no Korean patch` | The item text is the game's English |
| `purplelib_on_register called in 3 mods` | Mods that asked for the API were called: the tester, Please do Better r37 and Damage Numbers |
| `Mod Options: 128 sets, 13 topics in their own help` | Pages and page help topics that passed the check (the tester 2 sets, 124 extra sets and 4 topics, Please do Better 1 and 2, Damage Numbers 1 and 7) |
| `6 registration calls refused (malformed record or registry full)` | With the tester r13: its 6 extra sets past the 128 |
| `no Mod Options registered; Options opens the game's Options` | Nothing registered |
| `help category 18 "Village/Hub": 10 game topics + 1 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped`, `item text table unreadable` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
