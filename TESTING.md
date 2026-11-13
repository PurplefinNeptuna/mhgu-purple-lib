# Testing Purple-lib r12

r12 is API version 2: up to 255 rows a set, rows with up to 65535 values, action rows that open a
mod's own window
with the game's input held, rows that stop at
their ends, and holding Left or Right to keep stepping. Version 1 mods no longer register, so
install Please do Better r33 and Purple-lib Tester r8 beside it.

## Steps

1. Run every step of Purple-lib Tester's TESTING.md (`mods/purple-lib-tester/TESTING.md`): it
   covers the row kinds, the ends, holding, cancel, rows past 22 (no game popup on rows 22 to 24),
   the action rows and the input hold, the preview beside the pages, the L/R hint and both help
   topics.
2. Please do Better's page works as with r6: both rows change, and closing logs its `Saved:` line.
3. Closing by itself: in a quest, open **Options > Mod Options**, change a Please do Better value
   and leave the window open until the quest fails, which closes the menu (being hit, stunned or
   carted leaves it open). The log should show Please do Better's `Saved:` line, and the tester's
   preview should close with the menu. Afterwards Options should work as before.
4. With French or Chinese as the game's language, the submenu row, Please do Better's page and the
   tester's translated rows follow it.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r12 loaded: 11 hooks; API version 2` | Every hook installed and the window copy built |
| `Mod Options: 3 sets` | Mods registered pages that passed the check (Please do Better 1, the tester 2) |
| `no Mod Options registered; Options opens the game's Options` | Nothing registered |
| `help category 18 "Village/Hub": 10 game topics + 2 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped` | Problems: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
