# Purple-lib: development

**Current state.** r22 is READY_TO_DISTRIBUTE, released at `build/purple-lib/releases/r22/` and
working on Eden and MHGURecomp 0.17.5 with its game actions on: a mod window that holds the input
keeps the game still. The API stays version 4. The tested candidate stays in
`build/purple-lib/candidates/r22/`; the release before it is
`build/purple-lib/candidates/r21/purple-lib-r21.zip`. Purple-lib Tester (`mods/purple-lib-tester`), Please do Better
(`mods/please-do-better`) and Damage Numbers (`mods/damage-numbers`, this workspace's version 4 user)
are the clients and the examples to copy from.
[Install](README.md); [status](DISTRIBUTION.json); [tester steps](TESTING.md);
[results](EVIDENCE.json).

## Developing purple-lib

`./build.sh fetch|doctor|build|test|verify|package|export --output DEST`, as every Rust mod here.
`package` also writes `purple-lib-api-rN.zip` to the delivery folder for other mods' authors: the
built book under `purple-lib-book/`, `examples/` and the book's third-party licenses, exactly the
files `DISTRIBUTION.json` `archives` lists. Releases build the same kit from that entry. When
promoting, bump the version and run `python3 book/build.py --sync`, which renames the entry and
lists the book, examples and licenses again. `package --refresh-support` rebuilds the kit in an
existing release.
`core/` holds the native layout and pure logic with host tests in `core/tests/`; `src/` the
plugin. Native constants sit in one core module per game object: `menu` (start menu and session),
`window` (Options window), `guide` (button guide and UI manager), `pad` and `help`.
`scripts/windows.py` regenerates `core/src/signatures.rs` from the pinned main (`python3
scripts/windows.py > core/src/signatures.rs`): the 64-byte windows and the hook index constants,
each hook's index being its place in that script's `WINDOWS`. Never edit that file by hand. The research behind every address, with the decompiled sources and the
scanners, is `work/mod-menus/` (PLAN.md).
`book/` is an mdBook 0.5 for mod authors: a guide, a page per API function, the callbacks,
records and limits, written by hand from API.md and `examples/cpp/purplelib.h`, plus README.md and
the three examples included as they are. An API change goes into the book, and its rebuilt
`book/html/`, in the same commit.
`python3 book/build.py` compiles every C example in the book as C11 and C++20 against
`examples/cpp/purplelib.h` (a fragment names its context in a `<!-- check: -->` comment), compares
each copied struct with the header, builds the static HTML into `book/html/` (committed, stable file
names, byte-identical on rebuild; `index.html` opens from disk), fails on any mdBook error, checks
every local link and anchor, and checks that the `archives` entry lists exactly what the kit ships
(`--sync` rewrites it).

## Hooks

Thirteen Forge entry hooks. They act only while some mod's Mod Options set passed the check (the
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
| `0xbaade4` | `sPad::move` (pad), called only from `sFestaPad::move` `0x3ddf1c` before it builds the gameplay and menu views | While a mod holds the input (`core/src/hold.rs`): zeroes the 66 input bytes from +400 of the nine `sPad::Pad` records (`PAD_*`), as WishFinder's welcome window does; WishFinder hooks it too |
| `0x3ddf1c` | `sFestaPad::move` (pad): `sPad::move`, then `0x3de064` builds the gameplay view +0x6b98 and the menu view +0x6bf0 (cur, prev, pressed, released from +4, from what the view's translator returns for the pad's +0x1d0), then the menu view's D-pad repeat +0x6c34 and stick repeat +0x6c3c | While the hold blocks: in both views cur and pressed = 0, released = prev; both repeats = 0 |
| `0x792728` | Town avatar controls (avatar): read the menu view's pressed word for X, Y, (+) and (−) | While the hold blocks: the menu view's four words are 0 during the call and put back after |
| `0x5aa968` | cUIOHelp mode switch (help, mode, force) | Entering the page view (+0x4c = 1) on an added topic with `open`: closes the help (`0x5aaa7c(help, 0)`; the update returns right after the switch) and queues `open` for `forge_onUpdate` |

The runner has exactly two callers (`0x7904ac` lobby, `0x677f64` quest) and the close helper two
(`0x7912f8`, `0x678574`), so every open of object 31 passes the runner hook and sets the vtable.

## The window

Object 31 of the start menu is `cUIOOptionWindowForGame` (vtable `0x1772c88`). `window::build`
runs before any hook is installed, checks five ForGame slots (0x4c is ForGame's own update
`0x5e7000`, which runs the base update while byte +0x85 is 0), copies the 0xa4-byte vtable with its two header words into plugin
memory and replaces slots 0x60 (row count), 0x64 (title), 0x68 (describe row), 0x6c (get), 0x74
(set), 0x90 (base redraw `0x5e635c`, then the row's help line) and 0x94 (per frame: B back to the
list, the cancel snapshot and the hold). The
shared base update `0x5e5840` drives input: rows 8 a page, A to edit, Left/Right call slot 0x74
at once, A keeps, B restores the value from when A was pressed, B in browsing sets +0x80 = 2 and
the runner closes the window (below). Page turning wraps (Right on the last page shows the first); the
help's page view does not (seen on Eden and MHGURecomp).

The window opens on the list (`IN_SET` false): slot 0x60 gives the number of sets on show, 0x64
"Mod Options" (`text::MOD_OPTIONS`), 0x68 a row named by the set's `title` and shaped as an
action row, 0x90 the submenu's help line (`MOD_OPTIONS_HELP`). A on a list row reaches slot 0x84
as an action row does; it leaves editing, sets `SET` and `IN_SET`, sizes the cursor to the set's
rows (`0x54ee34(+0x4c, rows, 3)`), puts page +0x5c and row +0x59 at 0 and sets the dirty bit.
B while browsing plays the cancel tone and stores state 8 and +0x80 = 2 (`0x5e5eb8`..`0x5e5ed0`),
then the base update still runs the redraw and slot 0x94; the runner closes when +0x80 is not 1
(`0x674e48`), and the open `0x5e5664` stores 1. So slot 0x94, seeing state 8 and +0x80 = 2 in a
set, stores state 1 and +0x80 = 1 and shows the list again on that set's row
(`pages::list_position`). B on the list closes as before.

In a set the slots call the set on screen (`registry`): 0x60 its `row_count`, 0x64 `title`, 0x68 `row`
(left blank when the row's shape, its kind, value count and wrap, differs from the start-up
check), 0x6c `get` (clamped below the value count), 0x74 `set` (marks the set changed), 0x90 the
row's `help`. When the window closes, `forge_onUpdate` calls `closed` for every set changed while
it was open.

Every row is record kind 8: the value shows as `label[value]` from the record (+0xe count, +0x10
sixteen `char*`); the redraw draws it only for value <= 15 (`0x5e673c`). A labels row of up to 16
labels gives the window its labels, min 0, max count - 1 and the wrap byte from its flag. A
numbers or text row, or a labels row of more than 16 labels (`core/src/values.rs`), is shown as three labels {previous, current, next} written into
`window::TEXTS` (8 page rows x 3 x 64 bytes), get is always 1, and slot 0x74's 0 and 2 step the
mod's value back and forward; Purple-lib wraps it, and at a real end of a row that stops min or
max is 1, so the window hides that arrow and refuses the step (`0x5e5e04`..`0x5e6140`). The
window's cancel passes the value get gave on A (+0x7c), always 1 for these rows, so 1 means
cancel: slot 0x94 records the cursor row's value every browsing frame (`BEFORE`), and the cancel
restores it.

Hold: the window steps only on the menu-pressed edge (+0x6bfc, `held & ~previous`). While
editing, slot 0x94 steps the row on the repeat word's (+0x6c34) Left/Right bits that are not this
frame's press, then sets the redraw bit and plays tone 4, as the window does for a press
(`0x5e6144`). Slot 0x94 runs at the very end of the base update (`0x5e62bc`), after its input
and its redraw.

Action rows: describe gives one label (the mod's text, or "") with min = max = 0. A runs the base
update's edit entry (`0x5e5cb0`: tone 1, `0x54ecc0(+0x4c, 1)`, the dirty bit; get into +0x7c;
state 2 stored at `0x5e6274`), which then calls slot 0x84 (this, page, row, record), empty in
ForGame (`0x5e69cc`). The copy's slot 0x84 sees state 2 on an action row and leaves editing as
`0x5e5bc4` does (`0x54ecc0(+0x4c, 0)`, state 1, the dirty bit), then queues `Event::Action` for
`forge_onUpdate`, which calls the set's `action`. get and set are never called for action rows.

Shown and row (`window.rs`): `prepare` sets `OPEN` and shows the list when it puts the copy on
the window and `restore` clears it, on the runner's close and the forced close alike; slot 0x94 writes the cursor's
set row into `CURSOR` every update. `purplelib_options_shown(options)` is `OPEN`, `IN_SET` and the set on
screen being the one registered with `options` (the caller's record address, the set's registry
key); `purplelib_options_row` adds `CURSOR`, else -1. `purplelib_help_shown(options)` (version 4)
is `help::help_set()`, the set whose own help `open_set_help` opened (`SET_OPEN`, registry index
+ 1), being that set; `set_help_closed` clears it in the update after the help closes, so it is
at most one update late. `options_shown` stays true under the help. Atomics only, any thread.

Input hold (`core/src/hold.rs`, `src/input.rs`): each `purplelib_hold_input` call keeps the block
for 10 pad updates; after the calls stop it lasts until every button is up in Forge's input
(`forge::input`, which reads `nn::hid` itself) or 180 pad updates. Forge's ImGui reads that same
input, so the mod's window keeps it.
Emptying the pad records is not enough on MHGURecomp 0.17 with `[Actions] Enable=1` (its default):
its game actions replace the answers of the translators `0x3de4b0` (gameplay) and `0x3de4f8` (menu)
with the buttons of its own active bindings, ORs a virtual bit 0x8000 into the gameplay word when the
weapon R-action is split from Dash, and writes its town actions into the menu view's words around
`0x792728` (`runtime/hle/input_view.c`). Its hooks there are outer layers, run in front of any
plugin's hook whatever the install order, so Purple-lib's hooks after them see what it wrote. The
pad records still need emptying: the sticks are read from them.

Button guide: while a set with its own help is on screen, slot 0x94 keeps one extra guide entry,
{(−) or (+), "Mod Help"} in the game's language (`core/src/text.rs`), through
`window::guide_sync`: WishFinder's method. The guide is UI object 5 of manager
`0x55d2b4(*0x1899458, 0)`, with four extras at +0x228 {icon, label}. `0x65e8cc` adds one and
lays the guide out again, and does nothing when the pair is already there. An unwanted
Purple-lib entry, matched by label address, is freed by hand and the guide laid out with its
preset through `0x6439ec`. The list and the runner's close and the forced close call `guide_sync(&[])`.

Text: `core/src/text.rs` holds the submenu row (also the list's title), its help line and the guide label in English,
French, Spanish, German, Italian, Traditional and Simplified Chinese and Korean, indexed from
`registry::language()`; "Mod" stays "Mod", "Options" follows the game's StartMenuMsg 23 and Korean's
"Help" CommonMsg 113 (both from MHGU-Korean 1.0.5).

Korean: the game has no Korean language. A Korean patch (MHGU-Korean 1.0.5) replaces the English
text, so the session byte reads English. `registry::check_korean`, from `forge_onUpdate` before the
first `freeze`, reads the item text table at cell `0x18583ac` (`rGUIMessage`: count `+0x88`, `char*`
array `+0x98`, as `0xb84114`) and looks for a Hangul syllable in string 2 (`text::korean_patch`):
1.4.0 has "Book of Combos 1", the patch "조합서① 입문편" (itemData_eng: 0 of 5982 Hangul strings
in 1.4.0, 5979 under the patch). Cell 0 means not loaded: it asks again next update; the first
other answer is final and logged. On Eden and MHGURecomp the cell is still 0 at the first update, so
the decision comes after `freeze` and the mods' first calls (the row shapes) get English. The cell's one store is `0x193680` in the item setup `0x19355c`,
boot state 7 (`0xb450`, from `0xab58`). Then `language()` gives `text::KOREAN` (6) where the byte
means English, to Purple-lib's text and to the mods' callbacks; the game itself sends byte 6 to its
English case (`0x37a2e4`). The patch's own plugin exports only the standard `forge_*` names, so no
symbol lookup tells it apart. The check decides once, so a later change to the cell does not reach it.

A set has up to 255 rows (`pages::MAX_ROWS`, Purple-lib's storage; the cursor keeps rows and pages
as halfwords). The base update opens game confirm popups by position for any subclass when A
confirms an edit: page 2 rows 6/7 (set rows 22, 23) when the value becomes 1 from another, page 3
row 0 (set row 24) when it becomes neither 0 nor the old value (`0x5e5f74`..`0x5e5ffc`,
`0x5e61b0`..`0x5e61cc`; page +0x5c and row +0x59 count from 0). A three-label row's value is 1
before and after, so labels rows on those rows use the three-label window (`Shape::long_at`), and
numbers, text and action rows never reach the checks with a changed value.

## API and registry

The plugin has eight API exports (`api::EXPORTS`): `registry.rs` holds `purplelib_api_version`
(4) and the three add calls, `window.rs` `purplelib_options_shown`, `_row` and
`purplelib_help_shown`, `input.rs` `purplelib_hold_input`. `registry::API` is the same eight as a
table (`api::Api`: the version word, then seven function pointers, 32 bytes; version 3's table
ends after `add_set_help`, at 28), which is what `API.md` documents. `link/exported.txt`
is the linker's list; a host test holds it and `api::EXPORTS` to the same names, `API.md`, the
C++ header and both examples to those plus `purplelib_on_register`, and the table's entry order
in `API.md` and the C++ header to `api::Api`'s; `verify.py` holds the NRO to the linker's list.

A mod gets the table by exporting `purplelib_on_register(const PurpleLibApi *)`. At the first
update, before `registry::freeze`, `registry::call_mods` walks the process's mappings
(`platform::code_mappings`, `svcQueryMemory`) and, for each readable and executable one that
starts with an NRO header, reads the name from its dynamic symbol table (`core/src/nro.rs`
`nro_symbol`, every read checked readable first) and calls it. An entry that is not a multiple
of 4 or not in executable memory is not called. Purple-lib does not export the name, so it never
calls itself. Mods are called in mapping address order, which is also the list's order (registration order). On MHGURecomp that followed `mods/load_order.txt` in the r20 run: Damage Numbers, Please do Better, then the tester, last in the file. The call runs on Eden and MHGURecomp (the tester's `purplelib_on_register: ... added`
line). Please do Better r32 to r36 are version 2 mods: they find the exports themselves and still
register, r36 beside the tester on both hosts. Please do Better r37 uses the call. Please do Better
r31 (API version 1) does not register.

The add calls copy the record into a fixed registry (`core/src/api.rs` `Registry`: 128 sets, 255
topics, 255 set topics; a topic's index is a byte, 0xff for none) and do not depend on Purple-lib's own `forge_onInit`, so a version 2 mod
that found the exports itself may call them from its `forge_onInit`. `api::read_record`
reads a record by its `size`: at least version 2's (40-byte options, 28-byte help) is accepted, and
the first `size` bytes, at most this build's record, are copied over zeroes. A later version may
therefore only add fields at the end of a record, each optional when 0. Then the required callbacks
and ranges are checked. A registry slot also holds its key and whether it passed the check. A set's
key is the address of the record its mod passed, which `purplelib_options_shown`, `_row` and
`purplelib_add_set_help` look up, so a second set from one address is refused. Forge runs every plugin's `forge_onLoad` and `forge_onInit` in turn
(`tools/forge-local/source/forge/plugin.cpp` `forge_plugin_loadPlugins`), and `forge_onUpdate` starts
afterwards from the game's update hook. So registration closes at Purple-lib's first update
(`registry::freeze`), which calls every `title` and `row` once with the language then, records each
row's shape (`values::Shape`), checks every label of each labels row (`api::labels_present`; later
calls check the first 16), asks each text row's `value_text` for its first and last value,
drops a set or topic whose callback fails, and then installs the help topics.
The language passed to callbacks is session (`0x188ca48`) +0xa5, 0 before the session exists.

## Examples

`examples/cpp/` (header and plugin source) and `examples/rust/purple_lib_client.rs` define
`purplelib_on_register` and register a five-row page (two labels rows, a numbers row, a text row,
an action row), a page help topic and a two-page topic. `verify.py` compiles the C++ example with
the workspace's C++ plugin template flags under `-Werror`, requires it to define
`purplelib_on_register` as a global function and refuses any undefined symbol but the linker's
`_GLOBAL_OFFSET_TABLE_`. The host tests include the Rust example as a module: its records pass
`api::options_acceptable`/`help_acceptable` and a real `Registry`, its rows pass `row_acceptable`
in English and French, and its `purplelib_on_register`, called with an `api::Api` whose add
functions use the real record reader and checks, registers all three records and refuses an older
version. `nro_symbol` finds the eight exports in this build's NRO at the addresses
`arm-none-eabi-nm` gives (`build.py test` writes the listing).

## A page's own help

`purplelib_add_set_help(options, help)` (registry `SET_HELP`, 255 topics, 255 a set, category 0)
adds a topic to the help screen of the set registered with `options`. In Mod Options, slot 0x94
tests the game's help button (`0x65f830`: menu bit 0x1, or 0x8 when `sUserInfo` +0x446d swaps
it) while browsing a set with topics, and the guide shows it ({`buttonName` 15 or 14, "Mod
Help"}). `help::open_set_help` copies category 18's record, sets its count and topic array to the
set's topics, points table word 18 at the copy, and opens the grid with `0x65ed60(18, 0xffff)`.
The Options page sets the game's no-help flag `0x176fdf8`, on which that opener refuses; only the
opener and `0x65ee6c` read it, so it is cleared with the game's setter `0x65efcc` for the call and
set again with `0x65efc8`. The help is UI-manager object 7, drawn over the start menu, and the
start menu does not update its page while it is open (seen on Eden and MHGURecomp). The
mode-switch hook writes the set's `title` over the caption the switch set from the category name
(`0x65ebf0(1, title, 0, 55)`); the grid, page and `open` hooks take the set's topics while it is
open, so every cell's title is written (the game skips cells whose message is missing, as its
Village/Hub titles are in a quest). `forge_onUpdate` puts table word 18 back once object 7 is
closed (+0x4c 0xff), whatever closed it.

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
longer) stay valid. Page text uses `\r\n`, five lines at most. A screen holds 255 topics with the
game's (`help::MAX_TOPICS`, the most the game's count byte holds; cUIOHelp reads it with `ldrb` and
compares unsigned, `0x5ab550`, `0x5abb04`, `0x5abbd0`, `0x5abcdc`): past that the later-registered
topics are left out and logged. The game pages the grid by the count alone: Village/Hub with 211
topics showed 27 pages and a page help with 202 showed 26, each titled to the last (MHGURecomp). A
full 255 is unseen.

## Logs

A start-up line, the registry summary at the first update, and warnings for refusals and native
problems. Hooks push packed events into a 64-slot ring (`core/src/events.rs`); `forge_onUpdate`
logs them and runs the mods' `closed` and `open` there. Log lines are listed in TESTING.md.

## Do not

- Write the help category table without checking its page is RW first.
- Name a vtable slot from the base class's table: check each slot constant against the subclass's own vtable in the pinned main (`scripts/verify.py` does).
- Add a field anywhere but the end of an API record, or make a new field required: a mod built for an earlier header sends a shorter record.
- Add an entry anywhere but the end of `api::Api`, or remove an export: a mod built for an earlier header reads the table by position, and version 2 mods find the exports by name.
- Rely on the pad records alone to block the game's buttons: MHGURecomp's game actions build the views from its own bindings.
- Give a labels row on set rows 22..24 the window's own value: a confirm there opens the game's popups (see above).

## Open items

- The forced close (`0x674e7c`) has not run in a test: the start menu takes it when UI-manager entry 3's byte +0x370 is set (writers at `0x3275f0`, `0x3279c0`, `0x349e3c`, `0x353104`, `0xc119d0`; which object entry 3 is is unread). Being hit, stunned or carted leaves the start menu and the Options window open (MHGURecomp run with r12); a failed quest closes them, and Purple-lib's `restore` ran then (the tester's preview closed), through which of the two closing paths is unread. TESTING.md step 6 checks the `closed` call there through Please do Better's `Saved:` line.
- Whether the game's repeat word steps at a comfortable speed for long rows (unseen).
- An API to open a help topic directly (`0x65ed60(category, topic)`) is not offered: for a topic with `open` it would close the help inside `0x5ab188`, which then still runs its screen effect `0xdc1424` (unread whether that leaves the effect on).
