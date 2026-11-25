# Rust bindings

Copy `purplelib.rs` into your plugin's `src/` and declare it in `lib.rs` with `mod purplelib;`.
It is the Rust side of the C header: the records, the constants, the table and a safe function for
every call. Its `keep` checks the table's version and keeps it for `api()`. It builds without
`std`.

```rust
{{#include ../../../examples/rust/purplelib.rs}}
```
