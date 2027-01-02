# toml

A TOML 1.1 reader for configuration files: a `Document` of `Value`s, `parse` and typed getters by dotted path, with no I/O.

```rust
let doc = toml::parse(r#"
[server]
host = "localhost"
port = 8080
"#)?;
assert_eq!(doc.get_str("server.host"), Some("localhost"));
assert_eq!(doc.get_integer("server.port"), Some(8080));
```

| Rule | Why |
|---|---|
| Reads tables, arrays of tables, inline tables (including newlines, comments and trailing commas), arrays, all four string forms (including `\e` and `\xHH`), integers in the four bases with underscores, floats with `inf` and `nan`, booleans, and offset and local date-times (seconds optional) kept as their text after validation | What a configuration file needs |
| Refuses with a 1-based line and column: a key or table defined twice, extending an inline table or a static array, a dotted key crossing a `[table]`-form table or an array, a bad escape, a leading zero, an integer out of range, text after a value | What the specification forbids, so readers cannot disagree |
| A date must exist, hours below 24, minutes below 60 and seconds (when given) up to 60 (a leap second); as in RFC 3339, `T` and `Z` may be lower case and one space may stand for `T` | The date-time text is validated, then kept exactly as written, space delimiter and omitted seconds included |
| Input beyond `MAX_SIZE` (1 MiB) bytes or `MAX_DEPTH` (128) levels of nesting — arrays, inline tables or table path segments — is refused | A hostile file cannot overflow the stack; the reader never panics |
| `Document::get` walks a dotted path such as `server.port`; `get_str`, `get_integer`, `get_float`, `get_bool` and `get_datetime` read it typed | Typed getters by dotted path |
| A key that contains a dot is written in double quotes in a path: `servers."a.example.com".port`. Inside the quotes `\"` is a quote and `\\` a backslash; a quoted segment that doesn't read gives `None` | As TOML writes such a key |

```sh
stack/test.sh toml
```
