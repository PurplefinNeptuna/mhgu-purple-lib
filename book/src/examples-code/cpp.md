# C++ plugin

A complete page: two labels rows, a numbers row (0% to 100% in steps of 5, stopping at the ends,
gray while Enabled is Off), a text row (the 24 Greek letters, which A shows as a list), an action
row that opens a window, and a page row that opens a second, one-row page. It also adds a help topic
for the page and a topic in the village and hub Help, and draws a preview beside the page while its
help is closed.

It builds like the C++ plugin template (`g++ -std=c++17`, no exceptions, no RTTI, no standard
library). Purple-lib's `verify` compiles it for the Switch with the template's flags and checks that
it defines `purplelib_on_register` and imports nothing.

```cpp
{{#include ../../../examples/cpp/example.cpp}}
```
