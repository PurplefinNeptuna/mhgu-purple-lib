# Purple-lib: development

**Current state.** r45 is a DEVELOPMENT candidate, accepted on MHGURecomp. It puts start menu submenus
on an even line for a clean border at 1080p, and opens Mod Options whichever vtable another mod gave the Options
window (that case has not run). r43 is PUBLISHED on GitHub, with MHGURecomp and Eden runs. Both are API version 6: pages of 0 to
65,535 rows, `rows` (rows counted as a page opens), shared pages (`ANY_ROW`), and 65,535 pages and
topics of each kind, in memory sized by what mods register. A child page's own help now shows that
page's title. Purple-lib Tester (`mods/purple-lib-tester`) uses every feature. Please do Better
(`mods/please-do-better`), Skin Loader (`mods/skin-loader`) and Damage Numbers (`mods/damage-numbers`) are
the other clients to copy from.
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
each hook's index being its place in that script's `WINDOWS`. Never edit that file by hand.
`verify.py` checks every window against the pinned NSO; the plugin compares only the hook sites'
first 8 bytes and the build ID, so another plugin's hook on nearby code cannot stop it. The research behind every address, with the decompiled sources and the
scanners, is `work/mod-menus/` (PLAN.md).
`book/` is an mdBook 0.5 for mod authors, laid out as WishFinder's. A numbered manual teaches one
task per chapter with C++ and Rust tabs (`book/theme/tabs.js`), plus an FAQ and a glossary. The
API reference has a page per function and callback with both signatures, the records, constants
and behavior pages. Complete examples include the four example files as they are. It is written
by hand from API.md and the examples. An API change goes into the book, and its rebuilt
`book/html/`, in the same commit.
`python3 book/build.py` checks every page's code before building. The book has C++ and Rust blocks
only, and a plain C block outside Complete examples fails. A page's C++ blocks compile as one unit
against `examples/cpp/purplelib.h` with the C++ plugin template's flags. Its Rust blocks are
type-checked as one module beside `purplelib.rs` and `example.rs`. `{{#include file:anchor}}`
regions of the examples are expanded first. A block names the C++ context it relies on in a
`<!-- check: uses ... -->` comment. A `<!-- check: copy -->` block must appear in the header or
`example.cpp`, or in `purplelib.rs` or `example.rs`. Each copied C++ struct is compared with the
header's. The script then builds the static HTML into `book/html/` (committed, stable file names,
byte-identical on rebuild; `index.html` opens from disk) and fails on any mdBook error. It numbers
only the manual in the sidebar, checks every local link and anchor, and checks that the `archives`
entry lists exactly what the kit ships (`--sync` rewrites it).

## How it works

Design, hooks and native detail are in `docs/worked/`: [Purple-lib: hooks and the Options window](docs/worked/purple-lib-window.md), [Purple-lib: API, registry and help](docs/worked/purple-lib-registry.md).

## Examples

`examples/cpp/` (header and plugin source), `examples/rust/purplelib.rs` (bindings) and
`examples/rust/example.rs` (plugin) register a six-row page (two labels rows, a numbers row that is disabled while the first is Off, a
text row that opens a picker list with help for its first and last values, an action row, a page
row), the one-row page that page row opens, a page help topic and a two-page topic. Each function in `example.cpp`
has a twin in `example.rs` with the same name, inputs and result. `purplelib.rs` cannot export
`purplelib_on_register` for the plugin, because registration happens inside that call; its `keep`
checks the version and keeps the table, and the plugin's own export calls it. `verify.py`
compiles the C++ example with the workspace's C++ plugin template flags under `-Werror`, requires
it to define `purplelib_on_register` as a global function and refuses any undefined symbol but the
linker's `_GLOBAL_OFFSET_TABLE_`. `build.py test` builds the Rust pair as a `no_std` rlib.
`core/tests/examples.rs` includes both as modules: the records pass
`api::options_acceptable`/`help_acceptable` and a real `Registry`, the rows pass `row_acceptable`
in English and French, and `purplelib_on_register`, called with an `api::Api` whose add functions
use the real record reader and checks, registers all three records and refuses null and an older
version. `nro_symbol` finds the eight exports in this build's NRO at the addresses
`arm-none-eabi-nm` gives (`build.py test` writes the listing).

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
- Compare the Options window's vtable or ForGame's slots in game: other mods change both, and a refusal
  closes every mod's settings. `scripts/verify.py` checks the slots in the pinned main.
- Compare the top cursor between frames to find another plugin's move: each menu's slot 0x48 list
  setup resets it through `0x67006c` too.
- Give the window 0 rows: it then draws eight (`0x5e63c0`).
- Count an open page's rows from the record or the mod: only `navigation` has the number shown.
- Keep rows for pages that are not open: 256 full pages would fill the 64 MiB `malloc` pool the plugins share.
- Give a labels row on set rows 22..24 the window's own value: a confirm there opens the game's popups (see above).

## Open items

- The forced close (`0x674e7c`) has not run in a test: the start menu takes it when UI-manager entry 3's byte +0x370 is set (writers at `0x3275f0`, `0x3279c0`, `0x349e3c`, `0x353104`, `0xc119d0`; which object entry 3 is is unread). Being hit, stunned or carted leaves the start menu and the Options window open (MHGURecomp run with r12); a failed quest closes them, and Purple-lib's `restore` ran then (the tester's preview closed), through which of the two closing paths is unread.
- How much of the 64 MiB `malloc` pool is free in play: r43 logs only its own use.
- Whether the game's repeat word steps at a comfortable speed for long rows (unseen).
- An API to open a help topic directly (`0x65ed60(category, topic)`) is not offered: for a topic with `open` it would close the help inside `0x5ab188`, which then still runs its screen effect `0xdc1424` (unread whether that leaves the effect on).
