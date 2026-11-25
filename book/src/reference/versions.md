# Versions

| Purple-lib | API version | What it has |
| --- | --- | --- |
| r21 and later | 4 | Everything in this book; `language` is 6 with a Korean patch |
| r19, r20 | 4 | Everything in this book; a Korean patch shows as English |
| r17, r18 | 3 | Everything except [`help_shown`](../functions/help-shown.md); lower topic limits in r17 |
| r16 and earlier | none | Never calls `purplelib_on_register` |

A later version only adds entries at the end of the table and fields at the end of a record, and
Purple-lib reads a record by its `size`. So a plugin built for version 4 keeps working with later
Purple-lib releases.

[Supporting Purple-lib r17 and r18](../manual/preview.md#supporting-purple-lib-r17-and-r18)
shows how to register with version 3 as well. [Limits](limits.md) lists r17's lower limits.
