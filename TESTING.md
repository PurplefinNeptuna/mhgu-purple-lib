# Testing Purple-lib r4

r4 is phase 3 of `work/mod-menus/PLAN.md`: the C API (`API.md`) replaces the built-in test pages
and topics, and Please do Better r30 is its first client (phase 4). The Options window and the
help code that ran in r3 are unchanged; what is new is that their content comes from registered
mods. The tester's request is quoted in that plan.

## Steps

1. With Purple-lib r4 and Please do Better r30 installed, follow Please do Better's
   `TESTING.md` (steps 1 to 5): its Mod Options page, the saved values and its help topic.
2. With Purple-lib alone (Please do Better disabled), Options should open the game's Options
   directly, with no two-row menu, and the help screens should show only the game's topics.

Send each emulator's log afterwards: Eden `eden_log.txt`, Ryubing `portable/Logs/` (newest),
MHGURecomp `recomplog.txt`.

## Log lines

All start with `[purple-lib]`.

| Line | Meaning |
| --- | --- |
| `r4 loaded: 10 hooks; API version 1` | Every hook installed and the window copy built |
| `Mod Options: 1 sets` | Mods registered pages that passed the check |
| `no Mod Options registered; Options opens the game's Options` | Nothing registered (step 2) |
| `help category 18 "Village/Hub": 10 game topics + 1 added` | Registered help topics went in |
| `registration calls refused`, `refused at the check`, `help topics not added` | A mod's registration was refused: send the log |
| `Options submenu not added`, `unknown vtable`, `events dropped` | Problems: send the log |
| `Inactive: ...` | Purple-lib refused to start; nothing was changed |
