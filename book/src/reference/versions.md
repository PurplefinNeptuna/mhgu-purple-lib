# Versions

| Purple-lib | API version | What it has |
| --- | --- | --- |
| r32 and later | 5 | Everything in this book |
| r25 to r31 | 5 | Everything except [disabled rows](../manual/rows.md#disabled-row): a page that sets the flag is dropped |
| r21, r22 | 4 | Everything except [picker lists](../manual/rows.md#picker-list), `value_help` and [pages inside pages](../manual/pages.md); `language` is 6 with a Korean patch |
| r19, r20 | 4 | The same as r21, but a Korean patch shows as English |
| r17, r18 | 3 | The same as r19, without [`help_shown`](../functions/help-shown.md); lower topic limits in r17 |
| r16 and earlier | none | Never calls `purplelib_on_register` |

A later version only adds entries at the end of the table and fields at the end of a record, and
Purple-lib reads a record by its `size`. So a plugin built for version 5 keeps working with later
Purple-lib releases.

[Supporting Purple-lib r17 and r18](../manual/preview.md#supporting-purple-lib-r17-and-r18)
shows how to register with version 3 as well. [Limits](limits.md) lists r17's lower limits.
