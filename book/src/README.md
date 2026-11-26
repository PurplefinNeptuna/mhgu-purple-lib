# Introduction

Purple-lib is a Forge plugin for Monster Hunter Generations Ultimate (Switch, game version 1.4.0).
It lets other mods put their settings in the game's own Options window and add topics to the
game's help screens. On its own it changes nothing.

This book is for authors of other Forge plugins. Your plugin can:

- add a page of settings under **Options > Mod Options**, with rows that pick from labels, step
  through numbers, show text of your own or run an action;
- give that page a help screen of its own, opened with the game's help button;
- add topics to the game's help screens, such as the Help in the village and the hub;
- open a window of its own from the page or from a help topic, with the game kept still behind it;
- draw a preview beside the page, showing what the row under the cursor changes.

The game's own Options window draws your page, so it looks like the game's settings.

## How this book works

- The Manual teaches one task per chapter. Start with [Getting started](manual/getting-started.md),
  then read the chapter for what you are building. The [FAQ](manual/faq.md) answers the common
  questions.
- The API Reference has a page for every function, callback and record: its parameters, its
  results and when it fails.
- Complete examples has the example plugins in full. The manual's longer code comes from them.

Every example comes in C++ and in Rust, with the same function names in both. The tabs above each
one switch languages, and the book remembers your choice.

This book describes API version 5, which Purple-lib r33 and later provide. Purple-lib is on
GameBanana: <https://gamebanana.com/mods/740376>.
