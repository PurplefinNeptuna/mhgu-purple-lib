# Your own window

An action row, or a help topic's `open`, can open a window of your own. That is usually an ImGui
window drawn from your `forge_onImGuiFreeRender`, on top of the Options window.

1. [Opening it](#opening-it)
2. [Holding the input](#holding-the-input)
3. [Reading the buttons](#reading-the-buttons)
4. [Leave Y out of your controls](#leave-y-out-of-your-controls)

## Opening it

The example's Window row sets a flag in `action`, and its ImGui callback draws the window while the
flag is set:

```cpp
{{#include ../../../examples/cpp/example.cpp:settings}}

{{#include ../../../examples/cpp/example.cpp:action}}

extern "C" void forge_onImGuiFreeRender() {
    if (!window_open()) return;
    // Keep the game from reacting to the buttons while the window is open.
    if (g_api) g_api->hold_input();
    // Draw the window here, and call close_window() when the player closes it.
}
```

```rust
{{#include ../../../examples/rust/example.rs:settings}}

{{#include ../../../examples/rust/example.rs:action}}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn forge_onImGuiFreeRender() {
    if !window_open() {
        return;
    }
    // Keep the game from reacting to the buttons while the window is open.
    if let Some(api) = api() {
        hold_input(api);
    }
    // Draw the window here, and call close_window() when the player closes it.
}
```

`action` and `open` run from Purple-lib's `forge_onUpdate`. The Options window stays open behind
yours.

## Holding the input

While your window is open, call `hold_input` every frame. The game then ignores the controller, so
the Options window and the game behind it stay still while the player uses your window. Stop
calling it when the window closes.

- One call holds the input for the game's next 10 input updates, about a third of a second, so a
  few missed frames don't end it.
- When the calls stop, the game gets its input back once every button is up. So the press that
  closed your window doesn't reach the game. The game waits at most six seconds for the buttons to
  come up.
- A window that stops drawing gives the input back by itself, because the calls are the only
  signal.

## Reading the buttons

Read your window's buttons with Forge's input: `forge_input_isDown` in `forge/input.h`, or
`forge::input::Input` in Rust. `hold_input` keeps the buttons from the game only, and Forge's input
still sees them.

Don't rely on ImGui's controller navigation. On MHGURecomp, ImGui gets no controller input while
its overlay (its settings or the Forge menu) is closed. So a window that depends on ImGui's
navigation can't be used there with a controller. Forge's input works on every host.

Keep your own copy of last frame's buttons and compare, so that a press is neither repeated nor
missed when game updates and drawn frames don't line up. On the first frame, count every button
that is already down as seen, so the A that opened the window doesn't also close it.

## Leave Y out of your controls

Original Forge, on the Switch, Eden and Ryujinx, feeds the controller to ImGui's navigation every
frame, whether its menu is open or not, and Y is ImGui's menu key. A tap on Y toggles the focused
window's menu layer. Holding Y opens ImGui's window switcher, where L and R move the focus to
another window, yours included. `hold_input` doesn't stop this, because ImGui reads Forge's input
and not the game's. On MHGURecomp, Y does nothing in your window while ImGui's overlay is closed.

Reference: [`hold_input`](../functions/hold-input.md), [`action`](../callbacks/page.md#action),
[`open`](../callbacks/help.md#open)
