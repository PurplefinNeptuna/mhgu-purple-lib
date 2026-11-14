# Testing Purple-lib r17

r17 should look exactly as r16 did in game. What changed is how a mod reaches Purple-lib: r17
calls each mod's `purplelib_on_register` at start-up. Purple-lib Tester r10 registers that way,
and so does Please do Better from r37 on (r36 still finds Purple-lib itself). Install Purple-lib
Tester r10 and Please do Better r37 beside it. Purple-lib Tester r9 does not work with r17.

## Steps

1. Before anything else, check the log for `purplelib_on_register called in 2 mods`, the tester's
   `purplelib_on_register: 2 option sets, 2 help topics and 4 page help topics added` and
   `Mod Options: 3 sets`. Mod Options then lists Purple-lib Test,
   Purple-lib Test 2 and Please do Better.
2. Run Purple-lib Tester's TESTING.md (`mods/purple-lib-tester/TESTING.md`) in the village and in
   a quest: every row kind, the action rows' windows, the preview beside the page (it follows the
   page and the cursor's row) and the page help.
3. On Please do Better's page, (−) opens its own help, titled "Please do Better", with its two
   topics (Please do Better's TESTING.md has the details).
4. Closing by itself: in a quest, open Mod Options, change a Please do Better value and leave the
   window open until the quest fails, which closes the menu. Please do Better's `Saved:` line
   should appear. Afterwards the village or hub Help shows the game's topics as before.
5. With French or Chinese as the game's language, the guide's "Mod Help" and the rest follow it.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r17 loaded: 11 hooks; API version 3` | Every hook installed and the window copy built |
| `purplelib_on_register called in 2 mods` | Mods that asked for the API were called: the tester and Please do Better r37 (1 with Please do Better r36, which does not ask) |
| `Mod Options: 3 sets, 6 topics in their own help` | Pages and page help topics that passed the check (Please do Better 1 set and 2 topics, the tester 2 sets and 4 topics) |
| `no Mod Options registered; Options opens the game's Options` | Nothing registered |
| `help category 18 "Village/Hub": 10 game topics + 2 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
