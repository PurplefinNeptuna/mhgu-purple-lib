# Versions

| Purple-lib | API version | What it has |
| --- | --- | --- |
| r41 and later | 6 | Everything in this book |
| r34 to r40 | 5 | Everything except [lists that change](../manual/lists.md), shared pages and pages of 0 or more than 255 rows |
| r21, r22 | 4 | The same as r34, without [picker lists](../manual/rows.md#picker-list), `value_help`, [pages inside pages](../manual/pages.md), disabled rows or help lines that wrap; `language` is 6 with a Korean patch |
| r19, r20 | 4 | The same as r21, but a Korean patch shows as English |
| r17, r18 | 3 | The same as r19, without [`help_shown`](../functions/help-shown.md); lower topic limits in r17 |
| r16 and earlier | none | Never calls `purplelib_on_register` |

A later version only adds entries at the end of the table and fields at the end of a record, and
Purple-lib reads a record by its `size`. So a plugin built for version 6 keeps working with later
Purple-lib releases.

[Supporting Purple-lib r17 and r18](../manual/preview.md#supporting-purple-lib-r17-and-r18)
shows how to register with version 3 as well. [Limits](limits.md) lists the lower limits of earlier releases.
