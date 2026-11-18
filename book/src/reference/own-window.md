# Your own window

An [action row](../callbacks/page.md#action) or a help topic's [`open`](../callbacks/help.md#open)
can open a window of your own, usually an ImGui window drawn from your `forge_onImGuiFreeRender`.
It is drawn on top of the Options window.

## Hold the input

While the window is open, call [`hold_input`](../functions/hold-input.md) every frame. The game
then ignores the controller, so the Options window and the game behind it stay still while the
player uses your window. Stop calling it when the window closes.

## Read the buttons with Forge's input

Read your window's buttons with Forge's input: `forge_input_isDown` in `forge/input.h`, or
`forge::input::Input` in Rust. Don't rely on ImGui's controller navigation. On MHGURecomp, ImGui
gets no controller input while its overlay (its settings or the Forge menu) is closed, so a window
that depends on ImGui's navigation can't be used there with a controller. Forge's input works on
every host.

Keep your own copy of last frame's buttons and compare, so that a press is neither repeated nor
missed when game updates and drawn frames don't line up. On the first frame, count every button
that is already down as seen, so the A that opened the window doesn't also close it.

## Leave Y out of your controls

Original Forge, on the Switch, Eden and Ryujinx, feeds the controller to ImGui's navigation every
frame, whether its menu is open or not, and Y is ImGui's menu key. A tap on Y toggles the focused
window's menu layer. Holding Y opens ImGui's window switcher, where L and R move the focus to
another window, yours included. `hold_input` doesn't stop this, because ImGui reads Forge's input
rather than the game's. On MHGURecomp, Y does nothing in your window while ImGui's overlay is
closed.

## A preview beside your page

A window that only shows something beside your page, such as a preview of your settings, takes no
input, so it needs no `hold_input`. Draw it while [`options_shown`](../functions/options-shown.md)
is true and [`help_shown`](../functions/help-shown.md) is false, and use
[`options_row`](../functions/options-row.md) to show what the row under the cursor changes. Give it
ImGui's `NoInputs` and `NoFocusOnAppearing` flags, so it never takes ImGui's focus or input.
