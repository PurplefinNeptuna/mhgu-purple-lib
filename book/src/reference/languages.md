# Languages

Every callback that returns text gets a `language` argument: the game's language at the time of
the call. Purple-lib passes the game's value as it is, so treat any value not in this table as
English.

| Value | C++ | Rust | Language |
| --- | --- | --- | --- |
| 2 | `PURPLELIB_FRENCH` | `FRENCH` | French |
| 3 | `PURPLELIB_SPANISH` | `SPANISH` | Spanish |
| 4 | `PURPLELIB_GERMAN` | `GERMAN` | German |
| 5 | `PURPLELIB_ITALIAN` | `ITALIAN` | Italian |
| 6 | `PURPLELIB_KOREAN` | `KOREAN` | Korean, with a Korean patch installed |
| 7 | `PURPLELIB_CHINESE_TRADITIONAL` | `CHINESE_TRADITIONAL` | Traditional Chinese |
| 8 | `PURPLELIB_CHINESE_SIMPLIFIED` | `CHINESE_SIMPLIFIED` | Simplified Chinese |
| Any other value | | | English |

The game has no Korean of its own. Purple-lib r21 and later pass 6 when a Korean patch replaces
the game's English text; earlier versions pass English then. [Languages](../manual/languages.md)
in the manual shows a title in three languages.
