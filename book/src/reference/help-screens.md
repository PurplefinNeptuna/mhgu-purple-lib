# Help screens

The `category` of a [PurpleLibHelp](../records/help.md) passed to
[`add_help`](../functions/add-help.md) picks the help screen the topic goes in.

| Category | Help screen |
| --- | --- |
| 1 | Panel schemes (touch panels) |
| 2 | Hunter Search |
| 3 | Item Box |
| 4 | Soaratorium Lab |
| 5 | Smithy |
| 6 | Palico Armory |
| 7 | Palico Board |
| 8 | Felyne Bistro |
| 9 | Melding Pot |
| 10 | Trader |
| 11 | Palico Scout |
| 12 | Palico Dojo |
| 13 | Meownster Hunters |
| 14 | Meownster Hunters (second screen) |
| 15 | Hunters for Hire |
| 16 | Courier |
| 17 | World Map |
| 18 | The Help in the village and the hub |

Category 0 is the touch panels' own help, which shows a picture for each topic, so `add_help`
refuses it. For [`add_set_help`](../functions/add-set-help.md), category 0 means your page's own
help instead, and it is the only value accepted.
