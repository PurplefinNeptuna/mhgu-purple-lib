# Testing Purple-lib r6

r6 adds the L/R hint to the button guide, translates Purple-lib's own text into the game's seven
languages and makes room for 128 mods' pages and 128 help topics. The Mod Options window, the
help topics and the API otherwise work as in r4,
which was accepted with Please do Better r30 on Eden, Ryubing and MHGURecomp. Install Please do
Better r31 beside it.

The L/R hint shows only while two or more mods have pages, because L and R do nothing with one.
Please do Better is the only client so far, so the hint itself cannot be seen yet; step 1 checks
that the guide stays as it was with one mod.

## Steps

1. Open Mod Options with only Please do Better registered: the guide should show no L/R entry,
   and the game's own guide entries should be as before.
2. Switch the game to French, German or Chinese (system language or the game's setting) and open
   Options: the second row should read "Options de Mod", "Mod-Optionen" or "Mod選項"/"Mod选项",
   with its help line in that language, and Please do Better's page, labels and help topic in
   that language too.
3. Back in English, check the texts read as before.
4. Forced close: in a quest, open **Options > Mod Options**, change a Please do Better value and
   leave the window open, then let a monster hit you so the menu closes by itself. The log should
   show Please do Better's `Saved:` line (Purple-lib ran the mod's `closed` from the forced close).
   Open Options again: both rows should work as before.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r6 loaded: 10 hooks; API version 1` | Every hook installed and the window copy built |
| `Mod Options: 1 sets` | Mods registered pages that passed the check |
| `no Mod Options registered; Options opens the game's Options` | Nothing registered (step 2) |
| `help category 18 "Village/Hub": 10 game topics + 1 added` | Registered help topics went in |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped` | Problems: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
