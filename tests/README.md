# Tests

`core/tests/behavior.rs` runs on the host (`./build.sh test`) with no game, emulator, ARM code
or Forge: the signature table and the instructions each hook contract rests on, the installer's
displaced-word whitelist, which menu and row get the Options submenu, the window's page and row
mapping and the rows the base update reserves, L/R set cycling, the event ring, install
rollback and chaining, records read by their size, one set per record address, and the export
list against every copy of it. `core/tests/examples.rs` runs the Rust example through the
real record checks and a table built as Purple-lib builds its own. `scripts/verify.py` then checks the staged NRO: signatures against the
pinned NSO, imports, exports, text relocations and GE-affecting instructions. Neither run touches
a game, so runtime behaviour stays separate evidence.
