# hold_input

<!-- check: copy -->
```cpp
void (*hold_input)(void);   // api->hold_input, purplelib_hold_input
```

<!-- check: copy -->
```rust
pub fn hold_input(api: &Api)   // purplelib.rs
```

Keeps the controller away from the game while your own window is open. Call it every frame the
window is open, so the buttons the player presses in your window don't also move the Options
window or the game behind it.

Used in: [Your own window](../manual/own-window.md).

## Parameters

None in C++. In Rust, the table.

## Returns

Nothing.

## When to call

Every frame while your window is open, usually from your `forge_onImGuiFreeRender`. It can be
called from any thread. It works for any window of yours, not only one opened from an
[action row](../callbacks/page.md#action).

Stop calling it when your window closes. The game gets its input back once every button is up, so
the press that closed your window doesn't reach the game. Because the calls are the only signal,
a window that stops drawing gives the input back by itself.

One call keeps the hold for the game's next 10 input updates, about a third of a second, so a few
missed frames don't end it. After the calls stop, the game waits at most six seconds for the
buttons to come up before it takes input again.

## Notes

The hold affects the game only. Your window still gets the buttons as long as it reads them with
Forge's input (`forge_input_isDown` in `forge/input.h`, or `forge::input::Input` in Rust). Read
[Your own window](../manual/own-window.md) before you design its controls.

A preview drawn beside your page takes no input, so don't hold the input for it.

## Example

<!-- check: uses g_api g_window_open -->
```cpp
// The action row's callback opens the window.
void action(void *, uint32_t index) {
    if (index == 4) g_window_open = true;
}

extern "C" void forge_onImGuiFreeRender() {
    if (!g_window_open) return;
    if (g_api) g_api->hold_input();
    // Draw the window with ImGui. Read its buttons with forge_input_isDown, and set
    // g_window_open = false when the player closes it.
}
```

```rust
static WINDOW_OPEN: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

// The action row's callback opens the window.
extern "C" fn action(_: *mut c_void, index: u32) {
    if index == 4 {
        WINDOW_OPEN.store(true, core::sync::atomic::Ordering::Release);
    }
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn forge_onImGuiFreeRender() {
    if !WINDOW_OPEN.load(core::sync::atomic::Ordering::Acquire) {
        return;
    }
    if let Some(api) = api() {
        hold_input(api);
    }
    // Draw the window with ImGui. Read its buttons with forge::input::Input, and clear
    // WINDOW_OPEN when the player closes it.
}
```
