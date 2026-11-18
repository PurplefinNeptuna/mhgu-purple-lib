# Languages

Every callback that returns text gets a `language` argument: the game's language at the time of
the call. Return your text in that language, or your English text for any language you don't
translate. Purple-lib shows whatever string you return. It passes the game's value as it is, so
treat any value not in this table as English.

| Value | Constant | Language |
| --- | --- | --- |
| 2 | `PURPLELIB_FRENCH` | French |
| 3 | `PURPLELIB_SPANISH` | Spanish |
| 4 | `PURPLELIB_GERMAN` | German |
| 5 | `PURPLELIB_ITALIAN` | Italian |
| 6 | `PURPLELIB_KOREAN` | Korean, with a Korean patch installed |
| 7 | `PURPLELIB_CHINESE_TRADITIONAL` | Traditional Chinese |
| 8 | `PURPLELIB_CHINESE_SIMPLIFIED` | Simplified Chinese |
| Any other value | | English |

The game has no Korean of its own. A Korean patch replaces the game's English text, so the game
itself still reports English. Purple-lib r21 and later detect the patch and pass 6 instead;
earlier versions pass English, so a mod translated into Korean shows its English text with them.

```c
static const char *title(void *ctx, uint32_t language) {
    switch (language) {
    case PURPLELIB_FRENCH: return "Mon mod";
    case PURPLELIB_GERMAN: return "Mein Mod";
    default: return "My Mod";
    }
}
```
