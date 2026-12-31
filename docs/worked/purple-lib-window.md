# Purple-lib: hooks and the Options window

Worked example from `mods/purple-lib/`. Game facts it rests on are in `mhgu-understanding`.

## Hooks

Seventeen Forge entry hooks. The submenu hooks act once the window copy is built. Mod Options is
enabled only while some mod's set passed the check, and grayed otherwise (fill writes its enabled
byte; the help reader writes `text::NO_MOD_OPTIONS_HELP`). The help hooks act for added topics.
Otherwise each passes straight through. Each runs the original once with its own arguments and only reads or
writes around it, so each may stack on another plugin's hook (WishFinder hooks the sizers, fills
and help reader too, gated on top index 5). The installer's whitelist adds three displaced forms the
template lacked: `vpush` of d registers (`vpush {d8}` at `0x66f0a8`), data processing with an immediate and no `pc` operand (`sub r1, r1, #4` at
`0x792490`) and `ldr`/`ldrb` with an immediate offset, no writeback and no `pc` (`ldrb r2,
[r0,#0x109]` at `0x66fd7c`).

| Offset | Function | Detour |
| --- | --- | --- |
| `0x792490` / `0x6786d0` | Lobby / quest slot 0xb0, "has a submenu" (menu, top index) | If the original says no and no outside move applies, for index 14 (lobby) / 10 (quest): `0x670098(menu, 2, 1)` and return 1, when the submenu row and help arrays (+0xb4, +0xcc) hold 2 |
| `0x7918d8` / `0x6793d0` | Lobby / quest slot 0x9c, submenu fill | Row 0 = the top list's Options row (enabled byte, text, help entry bytes +4..+12); row 1 = {window::available(), "Mod Options"}, help flag 0xff |
| `0x66fd7c` | Slot 0x8c, submenu help line | At level 1 on row 1: localized MOD_OPTIONS_HELP or NO_MOD_OPTIONS_HELP through `0x65e5bc(4,0,1,14,0,1,text)` |
| `0x674da0` | Options page runner, both menus | At step +0x58 == 0, for an active Mod Options choice: keep object 31's vtable, whichever it is, and put the copy on. On a nonzero return, put the kept one back |
| `0x674e7c` | Options close helper (forced close) | The kept vtable back |
| `0x5ab7c0` | cUIOHelp topic grid fill (help) | Within the first eight panels, added topics on the grid page get their titles (the mod's `title`): panel slot j shows topic page x (columns x rows) + j; text through `0x56e808(panel, +0x50, +0x8c, title)`, skipping hidden panels (+0x88 = 2) |
| `0x5ababc` | cUIOHelp page view draw, mode 1 (help) | On an added topic: `title` into instance 0x11 part 2, `page(min(+0xb0, page_count − 1))` into instance 0x14 (`0x56fac8`) |
| `0xbaade4` | `sPad::move` (pad), called only from `sFestaPad::move` `0x3ddf1c` before it builds the gameplay and menu views | While a mod holds the input (`core/src/hold.rs`): zeroes the 66 input bytes from +400 of the nine `sPad::Pad` records (`PAD_*`), as WishFinder's welcome window does; WishFinder hooks it too |
| `0x3ddf1c` | `sFestaPad::move` (pad): `sPad::move`, then `0x3de064` builds the gameplay view +0x6b98 and the menu view +0x6bf0 (cur, prev, pressed, released from +4, from what the view's translator returns for the pad's +0x1d0), then the menu view's D-pad repeat +0x6c34 and stick repeat +0x6c3c | While the hold blocks: in both views cur and pressed = 0, released = prev; both repeats = 0 |
| `0x792728` | Town avatar controls (avatar): read the menu view's pressed word for X, Y, (+) and (−) | While the hold blocks: the menu view's four words are 0 during the call and put back after |
| `0x66f868` | Top list input (menu), level 0 of both menus: moves the top cursor; on A stores +0x4c and asks slot 0xb0 | Decides whether this A counts as outside (below): the sizer then leaves Options without a submenu, and the runner opens ForGame's window. Marks the menu when the call changed the page |
| `0x66ed24` | Start menu base update (menu), slot 0x24; the lobby's slot 0x24 `0x78f38c` calls it | Notes the state +0x38 before and after, and the top cursor place at entry. Open (2) on both sides with no start menu update inside means another plugin's slot 0x64 handled the update alone: the menu is marked |
| `0x66f0a8` | Start menu update (menu, opening), slot 0x64 | Marks that it ran inside the base update of that menu, whoever called it. Marks the menu when the top cursor place differs from the one at the base update's entry |
| `0x62cb68` | Submenu y setter (submenu object, y in s0), called only by `0x66f0a8` | Rounds y down to an even line, so the frame starts on a whole pixel at 1080p. Covers every start menu submenu. `src/submenu_y.S` carries the float, which the soft-float plugin can't receive |
| `0x5aa968` | cUIOHelp mode switch (help, mode, force) | Entering the page view (+0x4c = 1) on an added topic with `open`: closes the help (`0x5aaa7c(help, 0)`; the update returns right after the switch) and queues `open` for `forge_onUpdate` |

Outside moves (`menu::top_input`): the Charge Blade to 4G plugins add a third top list page of their own. While it
shows, their slot 0x64 handles the input and never runs the start menu update `0x66f0a8`. Their A moves the cursor
to Options and runs `0x66f0a8` once, and they need the Options page open (level 3) when it returns. They then show
their rows through their patch of ForGame's update slot. With Purple-lib's submenu that same A opened the submenu,
so they gave up. A marked menu's next A counts as outside. The top list input clears the mark when it
returns, then marks the menu again if it changed the page. A menu is marked when:

- an update of that menu was swallowed: open before and after, and `0x66f0a8` did not run in it;
- the top cursor's page and row (+0xe8, +0xe5) changed between the base update's entry and `0x66f0a8`, on a
  call that is not the open (`opening` 0);
- the top list input changed the page.

The game never swallows an update: state 2 always calls slot 0x64 (`0x66ee64`), and the slot 0x60 gate that may
pause the top list sits inside `0x66f0a8`. On the way to slot 0x64, state 2 only reads the UI manager
(`0x55d2b4`, a getter) and writes no cursor. So a move found by the second check came from the code on slot
0x64. The game does write the top cursor outside the top list input: each menu's slot 0x48 list setup
(`0x78f784` lobby, `0x677d0c` quest) resets it through `0x67006c`. A check between frames would count that.

The first check covers a repeat visit: the plugin leaves the cursor on Options, so its next jump changes
nothing, but its page swallows updates first. The third covers the frame after a page wrap. The plugin shows
its page on a wrap (last page to first, or first to last) after running `0x66f0a8` itself, so that frame is
not swallowed. A wrap keeps the row (`0x54ee98`), so left from page 0 row 6 (lobby, 8 rows a page) or row 3
(quest, 7 rows a page) lands on Options. An A on the very next frame then leaves the game's memory exactly
as a real A on Options would. The cost of the third check: a real A in the top list input's next call after a page change
opens the game's Options page without the submenu. An A that counts as outside gets the game's own behavior. The
runner ignores +0x50 then, which the skipped submenu left at an older choice.

The runner has exactly two callers (`0x7904ac` lobby, `0x677f64` quest) and the close helper two
(`0x7912f8`, `0x678574`), so every open of object 31 passes the runner hook and sets the vtable.

## The window

Object 31 of the start menu is `cUIOOptionWindowForGame` (vtable `0x1772c88`). `window::build`
runs before any hook is installed. It compares no slot: another plugin may change any of them first.
The Charge Blade to 4G plugins patch 0x4c in `forge_onInit`, and they load before Purple-lib on Eden.
Definitive Edition 6.3.0 gives the window a vtable of its own at `0x5e6f3c`; 6.3.1 changes ForGame's slots
in place as the first window is made. `scripts/verify.py` checks five slots against the pinned main.
The copy's update calls ForGame's own `0x5e7000` directly, which runs the base update while byte
+0x85 is 0. Then `build` copies the 0xa4-byte vtable with its two header words into plugin
memory and replaces slots 0x4c (update, for disabled rows), 0x60 (row count), 0x64 (title), 0x68 (describe row), 0x6c (get), 0x74
(set), 0x84 (state change), 0x90 (base redraw `0x5e635c`, then the row's help line) and 0x94 (per frame: B back to the
list, the cancel snapshot and the hold). The
shared base update `0x5e5840` drives input: rows 8 a page, A to edit, Left/Right call slot 0x74
at once, A keeps, B restores the value from when A was pressed, B in browsing sets +0x80 = 2 and
the runner closes the window (below). Page turning wraps (Right on the last page shows the first); the
help's page view does not (seen on Eden and MHGURecomp).

The window opens on the list (`navigation`'s stack empty): slot 0x60 gives the number of top pages on show, 0x64
"Mod Options" (`text::MOD_OPTIONS`), 0x68 a row named by the set's `title` and shaped as an
action row, 0x90 the submenu's help line (`MOD_OPTIONS_HELP`). A on a list row reaches slot 0x84
as an action row does; it leaves editing, puts that set on the stack (`navigation::open`), sizes
the cursor to the set's rows (`0x54ee34(+0x4c, rows, 3)`), puts page +0x5c and row +0x59 at 0 and sets the dirty bit.
B while browsing plays the cancel tone and stores state 8 and +0x80 = 2 (`0x5e5eb8`..`0x5e5ed0`),
then the base update still runs the redraw and slot 0x94; the runner closes when +0x80 is not 1
(`0x674e48`), and the open `0x5e5664` stores 1. So slot 0x94, seeing state 8 and +0x80 = 2 in a
set, stores state 1 and +0x80 = 1 and pops the stack (`navigation::back`). A top page goes back to
the list on its own row, a child page to its parent with the cursor on the page row it opened from
(`pages::list_position`). B on the list closes as before.

Pages inside pages (`navigation.rs`, `core/src/stack.rs`, version 5): the stack holds up to
`nesting::MAX_DEPTH` (16) pages, the one on screen last. Each has its registry index, the row it
opened from and its rows' shapes. An index is written before the depth grows to cover it,
so readers see initialized entries. Separate queries can span a navigation change. A on a `ROW_PAGE` row reaches slot 0x84 in state 2 as an
action row does; the copy leaves editing, pushes the row's child (`registry::child_of`) and shows
its rows from (0, 0) through the same `show` as list -> set. A page row whose child was left out at
the check is drawn blank and does nothing. Page rows have no value (`Shape::no_value`), so
describe, get, set and the hold treat them as action rows, and the popup rows never confirm one.

Rows as a page opens (version 6): `navigation::open` is the one way to open a page. It asks `rows`, or
takes `row_count`, then `stack::check` reads every row once and keeps one packed shape a row (4 bytes,
one exact allocation, 0 for a malformed row). The count stays fixed until close. Excess counts or reservation failure give an empty page. `back`
and the window's close free them. A page with no rows gives the window one row, because a window of 0
rows has 0 pages and the redraw then draws 8 (`0x5e63c0`). Describe names that row "Empty" and marks it
disabled, so A is denied. Every blank row of a page is marked the same way.

A blank row must still be written. The redraw sets up one record on its stack before the loop
(`0x5e63ec`..`0x5e6450`), and the loop (`0x5e65b4`..`0x5e6858`) never resets it. Left alone, a blank row
shows the row above it, or the game's Off/On (kind 0) at the top. Describe first writes an empty action row.

Shared pages (version 6): `nesting::child_of` looks up the exact (parent, row), then (parent,
`ANY_ROW`). B goes to the row kept on the stack, as a shared page has no row of its own.

In a set the slots call the set on screen (`registry`): 0x60 its rows on the stack, 0x64 `title`, 0x68 `row`
(blank when kind, value count, wrap or list mode differs from the check as
the page opened), 0x6c `get` (out-of-range values become zero), 0x74 `set` (marks the set changed), 0x90 the
row's `help`. When the window closes, `forge_onUpdate` calls `closed` for every set changed while
it was open, if the close event arrives. The 64-entry ring drops and counts the newest event on overflow.

Every row is record kind 8: the value shows as `label[value]` from the record (+0xe count, +0x10
sixteen `char*`); the redraw draws it only for value <= 15 (`0x5e673c`). A labels row of up to 16
labels outside popup rows 22–24 gives the window its labels, min 0, max count - 1 and the wrap byte from its flag. A
numbers or text row, or a labels row with over 16 labels or at a popup position (`core/src/values.rs`), is shown as three labels {previous, current, next} written into
`rows::TEXTS` (8 page rows x 3 x 64 bytes), get is always 1, and slot 0x74's 0 and 2 step the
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

Picker lists (`picker.rs`, version 5): A on a set row with `ROW_LIST` (labels and text rows;
`Shape::list`, bit 20, with wrapping at bit 19 of the packed shape) reaches slot 0x84 in state 2 as an action row does. The
copy leaves editing the same way, stores the row plus one in `PICK` and shows the row's value count, the
cursor on the current value (`pages::list_position`). While `PICK` is set, slots 0x60, 0x64, 0x68
and 0x90 give the value count, the row's name, one action-shaped row per value (named by
`rows::value_text` into `TEXTS` slot 0) and a help line; get answers 0 and set does nothing. The help line
is the set's `value_help` for the cursor's value, copied into one 256-byte buffer (`picker::LINE`), or the row's `help` when there is none, or an empty line when the row
has none either. The base redraw leaves the bar as it was, so a page row with no `help` also writes
an empty line; without it the previous row's line stays. The base update sets the dirty
bit when the cursor's page or row changes and then runs slot 0x90 (`0x5e5840`), so the line follows
the cursor. That slot also calls `set` with the cursor's value when it differs (`picker::follow`),
so the value follows the cursor; `open` keeps the value from before in `ORIGINAL`. A on a
value reaches slot 0x84 again: `follow` runs once more, then the set comes back on that
row. B gives state 8 and +0x80 = 2 as in a set, and slot 0x94 sets `ORIGINAL` again when it differs
(`picker::cancel`) and goes back to the set instead.
While `PICK` is set, slot 0x94 skips `CURSOR`, `BEFORE` and help input, and removes the guide entry.
`prepare` and `restore` clear it. The window never confirms an edit there, so the popup rows
never open a game popup.

Disabled rows (`disabled.rs`, `core/src/disabled.rs`, version 5): the window has no disabled state
(see `mhgu-understanding` options-and-help), so Purple-lib makes one. The redraw clears the page's
disabled bits, the base redraw's describe of each row sets its bit from `ROW_DISABLED` (the flag is
outside the shape, so it may change on any call), and after the base redraw every disabled row's
name and value parts (instances `0x16256bc`, parts 1 and 2) get color id 11, the start menu's
disabled color, through the `Color` setter. Each part's color is saved before the first change
and put back when its row is enabled again, and at the window's open and close. Slot 0x4c wraps
ForGame's update `0x5e7000`: while browsing a page with A pressed on a disabled row, it plays tone
3 and clears A in the menu pressed word for the call, then puts it back. So the base update plays
The check uses the cursor before update. Simultaneous A and movement test the row being left.

Shown and row (`window.rs`): `prepare` sets `OPEN` and shows the list when it puts the copy on
the window and `restore` clears it, on the runner's close and the forced close alike; slot 0x94 writes the cursor's
set row into `CURSOR` outside the picker. `purplelib_options_shown(options)` is `OPEN` and the page on
screen, the top of the stack, being the one registered with `options` (the caller's record address, the set's registry
key). `purplelib_options_row` returns the set row or -1 for an empty or hidden page. `purplelib_help_shown(options)` (version 4)
is `help::help_set()`, the set whose own help `open_set_help` opened (`SET_OPEN`, registry index
+ 1), being that set; `set_help_closed` clears it in the update after the help closes, so it is
at most one update late. `options_shown` stays true under the help. Atomics only, any thread.

Input hold (`core/src/hold.rs`, `src/input.rs`): each `purplelib_hold_input` call keeps the block
for 10 pad updates. Then it waits for release of the monitored buttons in Forge's input
(`forge::input`, which reads `nn::hid` itself), releasing at the latest on the 180th additional update. Forge's ImGui reads that same
input, so the mod's window keeps it.
Emptying the pad records is not enough on MHGURecomp 0.17 with `[Actions] Enable=1` (its default):
its game actions replace the answers of the translators `0x3de4b0` (gameplay) and `0x3de4f8` (menu)
with the buttons of its own active bindings, add virtual bit 0x8000 to the hunt word when the split
weapon R-action is active, and write town actions into the menu view's words around
`0x792728` (`runtime/hle/input_view.c`). Its hooks there are outer layers, run in front of any
plugin's hook whatever the install order, so Purple-lib's hooks after them see what it wrote. The
pad records still need emptying: the sticks are read from them.

Button guide: outside the picker, a set with help requests a free guide entry through slot 0x94.
The pair is {(−) or (+), "Mod Help"} in the game's language (`core/src/text.rs`), through
`guide::guide_sync`. If all four slots are taken, the entry is omitted. The guide is UI object 5 of manager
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
array `+0x98`, as `0xb84114`) and checks up to 64 bytes of string 2 for Hangul (`text::korean_patch`):
1.4.0 has "Book of Combos 1", the patch "조합서① 입문편" (itemData_eng: 0 of 5982 Hangul strings
in 1.4.0, 5979 under the patch). Cell 0 means not loaded: it asks again next update; the first
other answer is final and logged. On Eden and MHGURecomp the cell is still 0 at the first update, so
the decision can follow `freeze`. Fixed rows can first see English. Dynamic rows are checked on open. The known direct store is `0x193680` in the item setup `0x19355c`,
boot state 7 (`0xb450`, from `0xab58`). Then `language()` gives `text::KOREAN` (6) where the byte
means English, to Purple-lib's text and to the mods' callbacks; the game itself sends byte 6 to its
English case (`0x37a2e4`). The patch's own plugin exports only the standard `forge_*` names, so no
symbol lookup tells it apart. The check decides once, so a later change to the cell does not reach it.

A set has up to 65535 rows (`pages::MAX_ROWS`): the cursor keeps rows and pages as halfwords
(`0x54ee34`), and its reads, the base update's and the redraw's are unsigned `ldrh`. The base update opens game confirm popups by position for any subclass when A
confirms an edit: page 2 rows 6/7 (set rows 22, 23) when the value becomes 1 from another, page 3
row 0 (set row 24) when it becomes neither 0 nor the old value (`0x5e5f74`..`0x5e5ffc`,
`0x5e61b0`..`0x5e61cc`; page +0x5c and row +0x59 count from 0). A three-label row's value is 1
before and after, so labels rows on those rows use the three-label window (`Shape::long_at`), and
numbers, text and action rows never reach the checks with a changed value.

Help bar wrapping (`wrap.rs`, `core/src/wrap.rs`): the help bar is UI object 4 of the manager behind
`GUIDE_CELL`, a `cUIOUnderExpWindow` (vtable `0x1777b48`) or its one subclass `cUIOKaiwaExpWindow`
(`0x1777bc0`). Each class's set-text slot 0x64 writes through `0x56e808`: the base `0x642b6c` as
instance 1, part 13, the subclass `0x6431bc` as instance 9, part 1. The setter's lookup `0x547564`
takes the instance from GUI +0xf8 (below the count at +0x298). Use a recognized text instance directly, otherwise take the part from the instance's
objects at +0xd8. In the Options window object 4 is the subclass. The lookup accepts a holder by its
DTI (slot 0x14), so only those exact classes, never a subclass. `prepare` follows that path and, only
when the holder's vtable is `cGUIObjMessage` (`0x178fdc8`), `cGUIObjText` (`0x178fe58`),
`cGUIInstMessage` (`0x178f7ac`) or `cGUIInstText` (`0x178f848`), saves its AutoWrap (DTI getter) and sets it to `WRAP_ON`, 2, through the DTI setter,
which only stores the 2-bit field. `restore` checks the saved address for a supported vtable before restoring. The observed AutoWrap is 0
and AutoScale 1 (squeeze). A long line wraps at the box's width, about 65 characters on MHGURecomp and
Eden: AutoWrap 1 breaks mid-word, 2 at a space (the two hosts pick different spaces). The box holds 3
rows; a 4th draws outside it, and nothing squeezes the rows vertically.
