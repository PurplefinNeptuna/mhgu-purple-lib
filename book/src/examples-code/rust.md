# Rust plugin

The same page and topics as the C++ plugin, for forge-rs. It uses
[`purplelib.rs`](rust-bindings.md), so put both files in your plugin's `src/`. It exports
`purplelib_on_register`, and the comment at its top shows the Forge callbacks that use the rest. It
builds without `std`.

Purple-lib's host tests run its records through Purple-lib's own checks. They also call its
`purplelib_on_register` with a table built the way Purple-lib builds its own.

```rust
{{#include ../../../examples/rust/example.rs}}
```
