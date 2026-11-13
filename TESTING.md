# Testing Purple-lib r16

r16 should behave exactly as r15 did. It reads a mod's records by their size and refuses a second
page from one record address, and its source was reorganised; no installed mod sends a longer
record or repeats an address, so the run checks that nothing else changed. Install Please do
Better r35 and Purple-lib Tester r9 beside it.

## Steps

1. Run Purple-lib Tester's TESTING.md (`mods/purple-lib-tester/TESTING.md`) in the village and in
   a quest: every row kind, the action rows' windows, the preview beside the page (it follows the
   page and the cursor's row) and the page help.
2. On Please do Better's page, (−) opens its own help, titled "Please do Better", with its two
   topics (Please do Better's TESTING.md has the details).
3. Closing by itself: in a quest, open Mod Options, change a Please do Better value and leave the
   window open until the quest fails, which closes the menu. Please do Better's `Saved:` line
   should appear. Afterwards the village or hub Help shows the game's topics as before.
4. With French or Chinese as the game's language, the guide's "Mod Help" and the rest follow it.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r16 loaded: 11 hooks; API version 2` | Every hook installed and the window copy built |
| `Mod Options: 3 sets, 6 topics in their own help` | Pages and page help topics that passed the check (Please do Better 1 set and 2 topics, the tester 2 sets and 4 topics) |
| `no Mod Options registered; Options opens the game's Options` | Nothing registered |
| `help category 18 "Village/Hub": 10 game topics + 2 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
