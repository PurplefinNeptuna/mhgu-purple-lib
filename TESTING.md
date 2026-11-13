# Testing Purple-lib r2

r2 is the window scaffold of `work/mod-menus/PLAN.md` phase 1: the Options submenu, Mod Options
with two built-in test sets, and a read-only probe that logs every help open. The tester's
request is quoted in that plan.

## Steps

Run each on Eden, Ryubing and MHGURecomp where you can, with your usual mods (WishFinder
included). After each run send that emulator's log: Eden `eden_log.txt`, Ryubing
`portable/Logs/` (newest), MHGURecomp `recomplog.txt`.

1. In the village, open the start menu and choose Options. A two-row menu should appear
   beside it: Options and Mod Options. Note where it sits on screen.
2. Choose Options. The game's Options should look and work as before. Close it with B; the
   cursor should come back to the two-row menu.
3. Choose Mod Options. The title should read "Purple-lib test A", with 10 rows over two pages
   (Left/Right). Change a few rows with A and Left/Right, keep one with A and cancel one with B.
   Check "Sixteen labels" runs 1..16 and wraps.
4. Press R, then L: the title should switch between "Purple-lib test A" and "Purple-lib test B"
   (3 rows), on page 1 row 1, with a cursor sound.
5. Close with B and open Mod Options again: the values you kept should still show.
6. Repeat steps 1 to 4 inside a quest.
7. Open Help in the village (the Help shown at the bottom right), and the help of two or three
   facilities (Smithy, Courier, Palico Board).
8. With Mod Options open in a quest, let the quest end or abandon it, if that is easy to reach.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r2 loaded: 8 hooks, Options submenu and 2 test option sets ready` | Every hook installed and the window copy built |
| `help category table main+0x176fd0c: RW (Some(3))` | The help table can be written after start-up (needed for help topics). `R` means it cannot |
| `Options submenu shown (village/hub start menu)` | The two-row menu was sized for Options |
| `game Options opened` / `Mod Options opened ... "Purple-lib test A"` | Which row opened the window |
| `set "Purple-lib test A" row 3 "Sixteen labels" = "5" (value 4)` | A value change reached the mod at once |
| `R pressed: now "Purple-lib test B"` | L/R switched sets |
| `Mod Options closed (B)` or `(forced close)`, then one `values:` line per set | The window closed and the game's Options window got its own code back |
| `help requested: category 18 "Village/Hub", 10 topics, topic list` | A help screen asked to open, and which category |
| `Options submenu not added`, `unknown vtable`, `events dropped` | Problems: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
