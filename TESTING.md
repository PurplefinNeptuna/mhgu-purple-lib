# Testing Purple-lib r19

r19 adds API version 4: one table entry, `purplelib_help_shown`, true while a page's own help
screen is open. Everything else is as in r18, so version 3 mods must behave exactly as before.
Install Purple-lib Tester r11, Please do Better r37 and Damage Numbers r44 beside it.

## Steps

1. Check the log for `purplelib_on_register called in 3 mods` and `Mod Options: 4 sets`. Mod
   Options then lists Purple-lib Test, Purple-lib Test 2, Please do Better and Damage Numbers.
2. On the Damage Numbers page, the preview frame shows. Press (−) (or (+) if you swapped them):
   its help opens and the preview disappears. Close the help with B: the preview comes back.
3. Run Purple-lib Tester's TESTING.md (`mods/purple-lib-tester/TESTING.md`): the tester is a
   version 3 mod, so its preview still shows under its own help, as with r18.
4. On Please do Better's page, (−) opens its own help with its two topics, as with r18.
5. With French or Chinese as the game's language, the guide's "Mod Help" and the rest follow it.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r19 loaded: 11 hooks; API version 4` | Every hook installed and the window copy built |
| `purplelib_on_register called in 3 mods` | Mods that asked for the API were called: the tester, Please do Better r37 and Damage Numbers |
| `Mod Options: 4 sets, 13 topics in their own help` | Pages and page help topics that passed the check (the tester 2 sets and 4 topics, Please do Better 1 and 2, Damage Numbers 1 and 7) |
| `no Mod Options registered; Options opens the game's Options` | Nothing registered |
| `help category 18 "Village/Hub": 10 game topics + 2 added` | Registered help topics went in (also category 5, Smithy) |
| `registration calls refused`, `refused at the check`, `help topics not added`, `topics left out` | A mod's registration was refused: send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped` | Problems: send the log |
| `the game refused to open a Mod Options help screen` | (−) on a page with help, but the game did not open it: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
