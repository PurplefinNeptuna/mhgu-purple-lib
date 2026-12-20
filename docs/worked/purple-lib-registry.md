# Purple-lib: API, registry and help

Worked example from `mods/purple-lib/`. Game facts it rests on are in `mhgu-understanding`.

## API and registry

The plugin has eight API exports (`api::EXPORTS`): `registry.rs` holds `purplelib_api_version`
(6) and the three add calls, `window.rs` `purplelib_options_shown`, `_row` and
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

The add calls copy the record into a growing registry (`core/src/registry.rs`: 65535 sets, topics and
set topics; an index is 16 bits, 0xffff for none). Storage is Forge's `malloc`, always through
`try_reserve`: with no memory left the call is refused and logged. Lists change on the main thread
only, before the freeze. Keys sit in one sorted list, so a lookup never scans the sets. The calls do not depend on Purple-lib's own `forge_onInit`, so a version 2 mod
that found the exports itself may call them from its `forge_onInit`. `api::read_record`
reads a record by its `size`: at least version 2's (40-byte options, 28-byte help) is accepted, and
the first `size` bytes, at most this build's record, are copied over zeroes. A later version may
therefore only add fields at the end of a record, each optional when 0. Then the required callbacks
and ranges are checked. A registry slot also holds its key and whether it passed the check. A set's
key is the address of the record its mod passed, which `purplelib_options_shown`, `_row` and
`purplelib_add_set_help` look up, so a second set from one address is refused. Forge runs every plugin's `forge_onLoad` and `forge_onInit` in turn
(`tools/forge-local/source/forge/plugin.cpp` `forge_plugin_loadPlugins`), and `forge_onUpdate` starts
afterwards from the game's update hook. So registration closes at Purple-lib's first update
(`registry::freeze`), which calls every `title` and `row` once with the language then (only `title` for
a page with `rows`), checks every label of each labels row (`api::labels_present`; later
calls check the first 16), asks each text row's `value_text` for its first and last value,
drops a set or topic whose callback fails, and then installs the help topics. Then it places every
set with `nesting::place` (version 5): a set whose `parent` is null is a top page, in the list
(`SHOWN`); the children go in one list sorted by parent and row (`CHILDREN`). Placing walks down from the
top pages, so its time follows the number of sets. Refused children are logged with
their reason (`nesting::Refusal`), and a refusal never removes the parent.
The language passed to callbacks is session (`0x188ca48`) +0xa5, 0 before the session exists.

## A page's own help

`purplelib_add_set_help(options, help)` (registry `SET_HELP`, 65535 topics, 255 a set, category 0)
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
MHGURecomp) and copies the category's 12-byte record and native topic array into one allocation of that size, never freed. It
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
