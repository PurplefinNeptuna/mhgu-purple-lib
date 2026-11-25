# Limits

| What | Limit |
| --- | --- |
| Rows on a page | 1 to 255, eight on screen at a time |
| Values in a labels, numbers or text row | 2 to 65535 |
| Width of a value | About 11 columns, a Chinese character counting as two |
| Length of a value's text | Cut at 63 bytes |
| Pages in a help topic | 1 to 16 |
| Lines on a help page | 5, about 40 characters each |
| Pages, counting every mod and every page opened from a page row | 254 (128 up to Purple-lib r22) |
| Pages deep, the page in the Mod Options list counting as one | 16 |
| Length of a value's help line (`value_help`) | Cut at 255 bytes |
| Help bar in Mod Options | 3 rows of about 65 characters on MHGURecomp and Eden; a line wraps at a space, and a 4th row draws below the box |
| Help topics in the game's help screens, counting every mod | 255 |
| Topics in pages' own help screens, counting every mod | 255 |
| Topics in one page's own help screen | 255 |
| Topics in one help screen, the game's own included | 255; later topics are left out |

Purple-lib r17 had lower limits: 128 help topics, 128 page help topics, and 64 topics in one help
screen or one page's help.
