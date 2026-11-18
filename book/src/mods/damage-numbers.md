# Damage Numbers

Registration reads only the fields every version 3 table has, and keeps the table for later:

```rust
{{#include ../snippets/dn-add.rs}}
```

The preview beside the page asks this every frame. `help_shown` is called only when the table is
version 4 or later, so the mod still works with Purple-lib r17 and r18:

```rust
{{#include ../snippets/dn-shown.rs}}
```

A text row whose values come from `value_text`:

```rust
{{#include ../snippets/dn-value-text.rs}}
```

An action row that restores the defaults. `closed` runs only after a `set`, so the action asks
for the save itself:

```rust
{{#include ../snippets/dn-action.rs}}
```
