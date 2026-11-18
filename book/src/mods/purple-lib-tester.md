# Purple-lib Tester

The second page's rows, including the action rows that open the mod's own window:

```rust
{{#include ../snippets/plt-row.rs}}
```

The action callback only records which window to show; `forge_onImGuiFreeRender` draws it:

```rust
{{#include ../snippets/plt-action.rs}}
```

The window reads Forge's input, calls `hold_input` every frame while it holds the input, and
ignores the buttons that were already down when it opened:

```rust
{{#include ../snippets/plt-window.rs}}
```

A preview beside the page that takes no input, hidden while the page's help covers it:

```rust
{{#include ../snippets/plt-preview.rs}}
```
