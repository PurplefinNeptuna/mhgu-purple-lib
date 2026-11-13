# Purple-lib: development

**Current state.** r4 DEVELOPMENT candidate at `build/purple-lib/candidates/r4/`, not run; r3 is
the last accepted build (Eden, Ryubing and MHGURecomp). r4 is phase 3 of `work/mod-menus/PLAN.md`:
the C API (`API.md`) replaces r3's built-in test pages, test topics and test window, and the probes
and per-action log lines are gone. Mods register Mod Options sets and help topics in their
`forge_onInit`; with none registered the game's menus stay as they are. Please do Better r30 is the
first client (phase 4). [Install](README.md); [status](DISTRIBUTION.json); [tester
steps](TESTING.md); [results](EVIDENCE.json).

## Developing purple-lib

`./build.sh fetch|doctor|build|test|verify|package|export --output DEST`, as every Rust mod here.
`core/` holds the native layout and pure logic with host tests in `core/tests/`; `src/` the
plugin. `scripts/windows.py` regenerates `core/src/signatures.rs` from the pinned main; never
edit that file by hand. The research behind every address, with the decompiled sources and the
scanners, is `work/mod-menus/` (PLAN.md).

## Hooks

Ten Forge entry hooks. They act only while some mod's Mod Options set passed the check (the
submenu) or for added help topics; otherwise each passes straight through. Each runs the original once with its own arguments and only reads or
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
| `0x5ab7c0` | cUIOHelp topic grid fill (help) | Added topics on the grid page get their titles (the mod's `title`): panel slot j shows topic page x (columns x rows) + j; text through `0x56e808(panel, +0x50, +0x8c, title)`, skipping hidden panels (+0x88 = 2) |
| `0x5ababc` | cUIOHelp page view draw, mode 1 (help) | On an added topic: `title` into instance 0x11 part 2, `page(+0xb0)` into instance 0x14 (`0x56fac8`) |
| `0x5aa968` | cUIOHelp mode switch (help, mode, force) | Entering the page view (+0x4c = 1) on an added topic with `open`: closes the help (`0x5aaa7c(help, 0)`; the update returns right after the switch) and queues `open` for `forge_onUpdate` |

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

The slots call the set on screen (`registry`): 0x60 its `row_count`, 0x64 `title`, 0x68 `row`
(skipped when the label count differs from the start-up check), 0x6c `get` (clamped below the label
count), 0x74 `set` (marks the set changed), 0x90 the row's `help`. When the window closes,
`forge_onUpdate` calls `closed` for every set changed while it was open.

Rows are kind 8: the value shows as `label[value]` from the record (+0xe count, +0x10 sixteen
`char*`), min 0, max labels - 1, wrapping. L/R: menu-pad pressed bits from `0x65f8c4`/`0x65f914`
(0x100/0x200, 0x400/0x800 when the shoulder swap byte is set); the window's cursor uses Up/Down
and Left/Right only. A switch sets the cursor length (`0x54ee34(+0x4c, rows, 3)`), page +0x5c and
row +0x59 to 0, the dirty bit +0x78, and plays tone 4.

A set has at most 22 rows: the base update opens game confirm popups by position for any subclass
(page 2 rows 6/7 and page 3 row 0 in editing).

## API and registry

`registry.rs` exports `purplelib_api_version` (1), `purplelib_add_options` and `purplelib_add_help`
(`API.md`). The add calls copy the record into a fixed registry (`core/src/api.rs`: 16 sets, 32
topics) after checking its size, required callbacks and ranges; they do not depend on Purple-lib's
own `forge_onInit`. Forge runs every plugin's `forge_onLoad` and `forge_onInit` in turn
(`tools/forge-local/source/forge/plugin.cpp` `forge_plugin_loadPlugins`), and `forge_onUpdate` starts
afterwards from the game's update hook. So registration closes at Purple-lib's first update
(`registry::freeze`), which calls every `title` and `row` once with the language then, records each
row's label count, drops a set or topic whose callback fails, and then installs the help topics.
The language passed to callbacks is session (`0x188ca48`) +0xa5, 0 before the session exists.

## Help topics

`help::install` (at the first update, after the registry's check) handles each category 1..18
that got topics. It checks the table word's page is RW (`svcQueryMemory`; RW on Eden, Ryubing and
MHGURecomp) and copies the category's 12-byte record and native topic array into plugin storage. It
appends one 16-byte record per added topic: title, head and page ids are message 0.. of the
category's body table (record +6), the page count is the topic's, and the lock is 0. It sets the
copy's count byte (+4) and topic pointer (+8), then points the table word at the copy. The native
record and topics are never written. All eight readers of the table are in cUIOHelp. The grid takes
its size from the count at open, so topics go in before any help opens.

Category 0 is refused: its page view (mode 2) also sets a per-topic picture from a table clamped at
24 entries. Pages are at most 16, so ids 0..15 of the body table (LbHelp or CommonHelpMsg, both
longer) stay valid. Page text uses `\r\n`, five lines at most.

## Logs

A start-up line, the registry summary at the first update, and warnings for refusals and native
problems. Hooks push packed events into a 64-slot ring (`core/src/events.rs`); `forge_onUpdate`
logs them and runs the mods' `closed` and `open` there. Log lines are listed in TESTING.md.

## Do not

- Write the help category table without checking its page is RW first.
- Name a vtable slot from the base class's table: check each slot constant against the subclass's own vtable in the pinned main (`scripts/verify.py` does).
- Place a set row at index 22..24 (see above).

## Open items

- The forced close (`0x674e7c`) has not run: the start menu takes it when UI-manager entry 3's byte +0x370 is set; what sets it in play is unread (writers at `0x3275f0`, `0x3279c0`, `0x349e3c`, `0x353104`, `0xc119d0`).
- Whether tone 4 suits L/R.
- The guide shows no L/R hint in the window yet.
- Purple-lib's own two strings ("Mod Options" and its help line) are English only; mods get the language.
- An API to open a help topic directly (`0x65ed60(category, topic)`) is not offered: for a topic with `open` it would close the help inside `0x5ab188`, which then still runs its screen effect `0xdc1424` (unread whether that leaves the effect on).
