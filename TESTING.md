# Testing Purple-lib r3

r3 adds phase 2 of `work/mod-menus/PLAN.md` to the phase 1 window: three built-in help topics, two
in Village/Hub and one in the Smithy, one of which opens an ImGui window. The Options steps are
unchanged from r2. The tester's request is quoted in that plan.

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
7. Open Help in the village (the Help shown at the bottom right). The topic list should have a
   second page holding "Purple-lib pages" and "Purple-lib window" after the game's 10 topics.
   Open "Purple-lib pages": its title and three pages should read as Purple-lib's, page counter
   1 / 3. Go back with B, then check two game topics still read as before ("Settings & Search").
8. Choose "Purple-lib window": the help should close and a "Purple-lib test window" appear.
   Close it with B or its Close button, then open Help again.
9. Open the Smithy's help: "Purple-lib smithy test" should follow the game's 12 topics, with two
   pages. Open another facility's help (Courier, Palico Board) and check it is unchanged.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r3 loaded: 11 hooks, Options submenu and 2 test option sets ready` | Every hook installed and the window copy built |
| `help category 18 "Village/Hub": 10 game topics + 2 added` (and 5 "Smithy": 12 + 1) | The help topics went in |
| `help topics not added: ...` | The help topics were refused; the rest works |
| `help: topic 11 "Purple-lib pages" of category 18 "Village/Hub" opened` | An added topic's pages opened |
| `help: topic 12 "Purple-lib window" ... handed to its window; help closed` / `help window closed` | The window hand-over |
| `help category table main+0x176fd0c: RW (Some(3))` | The help table can be written after start-up |
| `Options submenu shown (village/hub start menu)` | The two-row menu was sized for Options |
| `game Options opened` / `Mod Options opened ... "Purple-lib test A"` | Which row opened the window |
| `set "Purple-lib test A" row 3 "Sixteen labels" = "5" (value 4)` | A value change reached the mod at once |
| `R pressed: now "Purple-lib test B"` | L/R switched sets |
| `Mod Options closed (B)` or `(forced close)`, then one `values:` line per set | The window closed and the game's Options window got its own code back |
| `help requested: category 18 "Village/Hub", 10 topics, topic list` | A help screen asked to open, and which category |
| `Options submenu not added`, `unknown vtable`, `events dropped` | Problems: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
