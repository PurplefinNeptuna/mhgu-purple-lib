# Purple-lib: API, registry and help

Worked example from `mods/purple-lib/`. Game facts it rests on are in `mhgu-understanding`.

## API and registry

The plugin has eight API exports (`api::EXPORTS`): `registry.rs` holds `purplelib_api_version`
(6) and the three add calls, `window.rs` `purplelib_options_shown`, `_row` and
`purplelib_help_shown`, `input.rs` `purplelib_hold_input`. `registry::API` is the same eight as a
table (`api::Api`: the version word, then seven function pointers, 32 bytes; version 3's table
ends after `add_set_help`, at 28), which is what `API.md` documents. `link/exported.txt`
lists 13 exports including the Forge and runtime entries. scripts/verify.py compares the NRO with that list.
core/tests/exports.rs checks the eight API names and expects API.md to include the registration callback too.
It checks the C++ header's table order. The example files must name the callback and use only recognized API names.

A mod gets the table by exporting `purplelib_on_register(const PurpleLibApi *)`. At the first
update, before `registry::freeze`, `registry::call_mods` walks the process's mappings
(`platform::code_mappings`, `svcQueryMemory`) and, for each readable and executable one that
starts with an NRO header, reads the name from its dynamic symbol table (`core/src/nro.rs`
`nro_symbol`, every read checked readable first) and calls it. An entry that is not a multiple
of 4 or not in executable memory is not called. Purple-lib does not export the name, so it never
calls itself. Callback order follows mapping addresses. Top pages follow registration order, including earlier direct calls.
The mapping walk stops after 65,536 queries, on error or at the 32-bit address boundary.
The reader accepts lookup names of 1–64 bytes, scans at most 32 dynamic entries and requires 2–4096 symbols.
Missing required tags or a rejected count can leave a client undiscovered.
On MHGURecomp that followed `mods/load_order.txt` in the r20 run: Damage Numbers, Please do Better, then the tester, last in the file. The call runs on Eden and MHGURecomp (the tester's `purplelib_on_register: ... added`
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
afterwards from the game's update hook. Purple-lib's first active update calls clients before closing all three registries.
registry::freeze checks each title and the fixed rows until one fails. A dynamic page initially needs only its title checked.
checked_shape checks all labels and both endpoints of text rows. Ordinary row checks inspect up to 16 labels.
Parent row validation can repeat callbacks. Pages are checked again on open.
Placement precedes topic validation and installation. A null parent makes a top page in SHOWN.
nesting::place sorts CHILDREN by parent and row. Exact rows take priority over a shared ANY_ROW page.
Depth includes the top page and cannot exceed 16. A placement allocation failure leaves all pages absent.
Refused children are logged with
their reason (`nesting::Refusal`), and a refusal never removes the parent.
The language passed to callbacks is session (`0x188ca48`) +0xa5, defaulting to 0 before the session exists.
An English fallback becomes 6 after Korean detection. registry::check_korean retries until the item table loads.
core/src/text.rs checks up to 64 bytes of item string 2 for Hangul. Unreadable data ends detection.

## A page's own help

`purplelib_add_set_help(options, help)` (registry `SET_HELP`, 65535 topics, 255 a set, category 0)
adds a topic to the help screen of the set registered with `options`. In Mod Options, slot 0x94
tests the game's help button (`0x65f830`: menu bit 0x1, or 0x8 when `sUserInfo` +0x446d swaps
it) while browsing a set with topics, and the guide shows it ({`buttonName` 15 or 14, "Mod
Help"}). `help::open_set_help` copies category 18's record, sets its count and topic array to the
set's topics, points table word 18 at the copy, and opens the grid with `0x65ed60(18, 0xffff)`.
The Options page sets the game's no-help flag `0x176fdf8`, on which that opener refuses; only the
opener and `0x65ee6c` read it, so it is cleared with the game's setter `0x65efcc` for the call and
set again with `0x65efc8` only if previously set. A refused open restores the previous table word immediately.
The help is UI-manager object 7, drawn over the start menu, and the
start menu does not update its page while it is open (seen on Eden and MHGURecomp). The
mode-switch hook writes the set's `title` over the caption the switch set from the category name
(`0x65ebf0(1, title, 0, 55)`); the grid, page and `open` hooks take the set's topics while it is
open, so every cell's title is written (the game skips cells whose message is missing, as its
Village/Hub titles are in a quest). `forge_onUpdate` puts table word 18 back once object 7 is
closed (+0x4c 0xff) or missing, whatever closed it.

## Help topics

`help::install` (at the first update, after the registry's check) handles each category 1..18
that got topics. It checks the table word's page is RW (`svcQueryMemory`; RW on Eden, Ryubing and
MHGURecomp) and copies the category's 12-byte record and native topic array into one allocation of that size, never freed. It
appends one 16-byte record per added topic: title, head and page ids are message 0.. of the
category's body table (record +6), the page count is the topic's, and the lock is 0. It sets the
copy's count byte (+4) and topic pointer (+8), then points the table word at the copy. The native
record and topics are never written. Installation stops at the first access or allocation error.
Earlier installed categories remain published. Only a successful install loop logs individual category counts and overflow.
The grid takes
its size from the count at open, so topics go in before any help opens.

Category 0 is refused: its page view (mode 2) also sets a per-topic picture from a table clamped at
24 entries. Pages are at most 16, so ids 0..15 of the body table (LbHelp or CommonHelpMsg, both
longer) stay valid. Page text uses `\r\n`, five lines at most. A screen holds 255 topics with the
game's (`help::MAX_TOPICS`, the most the game's count byte holds; cUIOHelp reads it with `ldrb` and
compares unsigned, `0x5ab550`, `0x5abb04`, `0x5abbd0`, `0x5abcdc`): past that the later-registered
topics are omitted. Check the install result before relying on an overflow log.
The MHGURecomp screenshots described in EVIDENCE.json show last pages 27 and 26, both ending at Extra topic 200.
Category 18 has 10 native plus 201 added topics. The tester's second set has two ordinary plus 200 extra topics.
See Purple-lib Tester commit 48e624c, src/lib.rs. The 206 set topics logged across all sets are not one grid's count.
The full 255 remains unobserved in that test.

The five-line convention is a layout constraint. Registration checks page counts and pointers.
In src/help.rs, the native grid and page draws run first. Rewrite only visible added panels and clamp the page index.
On mode 1 entry with an open callback, close the help and queue the topic's registry index.
The next update restores any borrowed category before invoking queued callbacks.
The shared ring in core/src/events.rs holds 64 events. Later events can disappear, including an open callback.
The next drain logs the number lost.
