# Callbacks

Callbacks are functions you write and put in a record. Purple-lib calls them to draw your page or
your help topic, and to tell you what the player did. Every callback receives the record's
`context` unchanged as its first argument.

| Record | Callbacks | Page |
| --- | --- | --- |
| [`PurpleLibOptions`](../records/options.md) | `title`, `row`, `get`, `set`, `closed`, `action` | [Page callbacks](page.md) |
| [`PurpleLibOptions`](../records/options.md) | `value_text`, `value_help` | [Value callbacks](values.md) |
| [`PurpleLibHelp`](../records/help.md) | `title`, `page`, `open` | [Help callbacks](help.md) |

In C++, write them as plain functions. In Rust, write them as `extern "C" fn` and put them in the
record's `Option` fields with `Some(...)`. [When callbacks run](../reference/threads.md) says which
thread each one runs on.
