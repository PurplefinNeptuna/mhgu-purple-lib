# Please do Better

The exported entry point that Purple-lib calls. It logs what happened, so a refusal shows up in the
log:

```rust
{{#include ../snippets/pdb-register.rs}}
```

The records: one page and a help topic for each row, each at a fixed address. A topic's `context`
is its row:

```rust
{{#include ../snippets/pdb-records.rs}}
```

`row` fills a labels row from per-language tables. Purple-lib keeps the label pointers:

```rust
{{#include ../snippets/pdb-row.rs}}
```

`get` and `set` run inside the game's update, so they only touch a lock-free request. `closed` only
asks for the save, which runs later from the ImGui callback:

```rust
{{#include ../snippets/pdb-values.rs}}
```

The help topics:

```rust
{{#include ../snippets/pdb-help.rs}}
```

Registration checks the version, fills the label tables once, then adds the page before its help:

```rust
{{#include ../snippets/pdb-add.rs}}
```
