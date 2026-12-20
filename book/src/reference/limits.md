# Limits

| What | Limit |
| --- | --- |
| Rows on a page | 0 to 65535, eight on screen at a time |
| Values in a labels, numbers or text row | 2 to 65535 |
| Width of a value | About 11 columns, a Chinese character counting as two |
| Length of a value's text | Cut at 63 bytes |
| Pages in a help topic | 1 to 16 |
| Lines on a help page | 5, about 40 characters each |
| Pages, counting every mod and every page opened from a page row | 65535 |
| Pages deep, the page in the Mod Options list counting as one | 16 |
| Length of a row's help line (`help`) | Cut at 511 bytes |
| Length of a value's help line (`value_help`) | Cut at 255 bytes |
| Help bar in Mod Options | 3 rows of about 65 characters on MHGURecomp and Eden; a line wraps at a space, and a 4th row draws below the box |
| Help topics in the game's help screens, counting every mod | 65535 |
| Topics in pages' own help screens, counting every mod | 65535 |
| Topics in one page's own help screen | 255 |
| Topics in one help screen, the game's own included | 255; later topics are left out |

Pages, topics and rows take memory the game and every mod share: about 90 bytes a page and 40 a topic
for as long as the game runs, and 4 a row while its page is open. When no memory is left, Purple-lib
refuses the page or topic, or shows the page as "Empty", and its log says so.

| Purple-lib | Lower limits |
| --- | --- |
| r34 to r40 | 1 to 255 rows on a page; 254 pages, 255 help topics and 255 page help topics from all mods |
| r19 to r22 | As above, with 128 pages |
| r17 | 128 help topics, 128 page help topics, and 64 topics in one help screen or one page's help |
