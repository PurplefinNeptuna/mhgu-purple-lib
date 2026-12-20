# FAQ

Short answers to the questions mod authors ask most. Each links to the details.

1. [`purplelib_on_register` is never called](#purplelib_on_register-is-never-called)
2. [`add_options` returned false](#add_options-returned-false)
3. [My page was accepted but isn't in Mod Options](#my-page-was-accepted-but-isnt-in-mod-options)
4. [A row is drawn blank](#a-row-is-drawn-blank)
5. [Where do I save my settings?](#where-do-i-save-my-settings)
6. [The player's buttons reach the game behind my window](#the-players-buttons-reach-the-game-behind-my-window)
7. [My window ignores the controller on MHGURecomp](#my-window-ignores-the-controller-on-mhgurecomp)
8. [Y moves the focus away from my window](#y-moves-the-focus-away-from-my-window)
9. [My Korean text shows in English](#my-korean-text-shows-in-english)
10. [Can I call Purple-lib from another thread?](#can-i-call-purple-lib-from-another-thread)
11. [Does my mod need Purple-lib?](#does-my-mod-need-purple-lib)

## `purplelib_on_register` is never called

Your plugin doesn't export it, or Purple-lib is missing, older than r17 or refused to start. When it
refused, its log says why. Purple-lib calls the function on its first update, so if your second
`forge_onUpdate` comes without a call, it won't come. See [Getting started](getting-started.md).

## `add_options` returned false

Purple-lib refused the page. The common causes are a call outside `purplelib_on_register`, a
`size` smaller than `sizeof(PurpleLibOptions)`, a missing `title`, `row`, `get` or `set`, and a
second page from the same record address. See [`add_options`](../functions/add-options.md#returns)
for the full list.

## My page was accepted but isn't in Mod Options

Purple-lib checks every page once, right after `purplelib_on_register` returns. It drops a page
whose `title` is null, whose `row` returns false or breaks a rule, whose text row has no
`value_text`, or whose action row has no `action`. Its log has a warning for each. See
[`add_options`](../functions/add-options.md#notes).

## A row is drawn blank

The row's kind, its label or value count, or whether it wraps changed while the page was open. On a
page with `rows`, a malformed row is blank too, and the log counts them. See [What must stay the same](rows.md#what-must-stay-the-same).

## Can I add or remove rows while the game runs?

Yes, between one opening of the page and the next, with the `rows` callback. Pages can't be added. See
[Lists that change](lists.md).

## Where do I save my settings?

In `closed`, or in your own `forge_onUpdate` after `closed` sets a flag. Never in `set`: it runs
inside the game's update at every step. See [Saving when the window
closes](page.md#saving-when-the-window-closes).

## The player's buttons reach the game behind my window

Call `hold_input` every frame while the window is open. See [Holding the
input](own-window.md#holding-the-input).

## My window ignores the controller on MHGURecomp

ImGui gets no controller input there while its overlay is closed. Read your buttons with Forge's
input instead of ImGui's navigation. See [Reading the buttons](own-window.md#reading-the-buttons).

## Y moves the focus away from my window

Original Forge feeds the controller to ImGui, and Y is ImGui's menu key. Leave Y out of your
window's controls. See [Leave Y out of your controls](own-window.md#leave-y-out-of-your-controls).

## My Korean text shows in English

Purple-lib reports Korean from r21 on. Earlier versions pass English. See
[Languages](languages.md#korean).

## Can I call Purple-lib from another thread?

`hold_input`, `options_shown`, `options_row` and `help_shown` may be called at any time, from any
thread. The three add functions work only inside `purplelib_on_register`. See [When callbacks
run](../reference/threads.md).

## Does my mod need Purple-lib?

It shouldn't. Keep your settings in your own file and treat the page as an easier way to change
them. See [When Purple-lib isn't there](getting-started.md#when-purple-lib-isnt-there).
