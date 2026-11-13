# Purple-lib: development

**Current state.** r2 DEVELOPMENT candidate at `build/purple-lib/candidates/r2/`, reported working on
Eden, Ryubing and MHGURecomp ("looks working from the gameplay"), in the village/hub and in quests;
no build is accepted yet. It is phase 1 of `work/mod-menus/PLAN.md`: Options becomes a two-row
submenu {Options, Mod Options} in both start menus, and Mod Options opens the game's Options window
with two built-in test sets, switched with L/R. A read-only probe logs every help open; the help
category table is RW on all three emulators. The forced close never ran. The C API (phase 3) and
help topics (phase 2) are not written. [Install](README.md); [status](DISTRIBUTION.json); [tester
steps](TESTING.md); [results](EVIDENCE.json).

## Developing purple-lib

`./build.sh fetch|doctor|build|test|verify|package|export --output DEST`, as every Rust mod here.
`core/` holds the native layout and pure logic with host tests in `core/tests/`; `src/` the
plugin. `scripts/windows.py` regenerates `core/src/signatures.rs` from the pinned main; never
edit that file by hand. The research behind every address, with the decompiled sources and the
scanners, is `work/mod-menus/` (PLAN.md).

## Hooks

Eight Forge entry hooks. Each runs the original once with its own arguments and only reads or
writes around it, so each may stack on another plugin's hook (WishFinder hooks the sizers, fills
and help reader too, gated on top index 5). The installer's whitelist adds two displaced forms the
template lacked: data processing with an immediate and no `pc` operand (`sub r1, r1, #4` at
`0x792490`) and `ldr`/`ldrb` with an immediate offset, no writeback and no `pc` (`ldrb r2,
[r0,#0x109]` at `0x66fd7c`).

| Offset | Function | Detour |
| --- | --- | --- |
| `0x792490` / `0x6786d0` | Lobby / quest slot 0xb0, "has a submenu" (menu, top index) | For index 14 (lobby) / 10 (quest): `0x670098(menu, 2, 1)` and return 1, when the submenu row and help arrays (+0xb4, +0xcc) hold 2 |
| `0x7918d8` / `0x6793d0` | Lobby / quest slot 0x9c, submenu fill | Row 0 = the top list's Options row (enabled byte, text, help entry bytes +4..+12); row 1 = {1, "Mod Options"}, help flag 0xff |
| `0x66fd7c` | Slot 0x8c, submenu help line | At level 1 on row 1: "Change the settings of your installed mods." through `0x65e5bc(4,0,1,14,0,1,text)` |
| `0x674da0` | Options page runner, both menus | At step +0x58 == 0: object 31's vtable = the copy for row 1, ForGame's for row 0; on a nonzero return, ForGame's back |
| `0x674e7c` | Options close helper (forced close) | ForGame's vtable back |
| `0x5ab188` | cUIOHelp open (help, category, topic, flag) | Probe: logs category, topic and the record's topic count |

The runner has exactly two callers (`0x7904ac` lobby, `0x677f64` quest) and the close helper two
(`0x7912f8`, `0x678574`), so every open of object 31 passes the runner hook and sets the vtable.

## The window

Object 31 of the start menu is `cUIOOptionWindowForGame` (vtable `0x1772c88`). `window::build`
runs before any hook is installed, checks five ForGame slots (0x4c is ForGame's own update
`0x5e7000`, which runs the base update while byte +0x85 is 0), copies the 0xa4-byte vtable with its two header words into plugin
memory and replaces slots 0x60 (row count), 0x64 (title), 0x68 (describe row), 0x6c (get), 0x74
(set), 0x90 (base redraw `0x5e635c`, then the row's help line) and 0x94 (per frame: L/R). The
shared base update `0x5e5840` drives input: rows 8 a page, A to edit, Left/Right call slot 0x74
at once, A keeps, B restores the value from when A was pressed, B in browsing sets +0x80 = 2 and
the runner closes the window.

Rows are kind 8: the value shows as `label[value]` from the record (+0xe count, +0x10 sixteen
`char*`), min 0, max labels - 1, wrapping. L/R: menu-pad pressed bits from `0x65f8c4`/`0x65f914`
(0x100/0x200, 0x400/0x800 when the shoulder swap byte is set); the window's cursor uses Up/Down
and Left/Right only. A switch sets the cursor length (`0x54ee34(+0x4c, rows, 3)`), page +0x5c and
row +0x59 to 0, the dirty bit +0x78, and plays tone 4.

A set has at most 22 rows: the base update opens game confirm popups by position for any subclass
(page 2 rows 6/7 and page 3 row 0 in editing).

## Logs

Hooks push packed events into a 64-slot ring (`core/src/events.rs`); `forge_onUpdate` formats
them. Log lines are listed in TESTING.md.

## Do not

- Write the help category table before the start-up probe shows it writable on every emulator (Eden: RW).
- Name a vtable slot from the base class's table: check each slot constant against the subclass's own vtable in the pinned main (`scripts/verify.py` does).
- Place a set row at index 22..24 (see above).

## Open items

- The forced close (`0x674e7c`) has not run: the start menu takes it when UI-manager entry 3's byte +0x370 is set; what sets it in play is unread (writers at `0x3275f0`, `0x3279c0`, `0x349e3c`, `0x353104`, `0xc119d0`).
- Whether tone 4 suits L/R.
- The guide shows no L/R hint in the window yet.
- Text is English only; the game language (session +0xa5) is not read yet.
