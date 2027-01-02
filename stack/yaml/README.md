# yaml

Reads a bounded, alias-free subset of YAML 1.2 and writes the same values as
flow documents. No I/O or dependency on another crate. This is a first part of
[#2332](https://github.com/openrattleorg/rattle/issues/2332), not a full YAML
implementation.

```rust
let value = yaml::parse("server:\n  port: 8080\n  flags: [true, false]\n")?;
let saved = yaml::emit(&value)?;
assert_eq!(yaml::parse(&saved)?, value);
```

| Reads | Limits and choices |
|---|---|
| Indented mappings and sequences, including `- name: Ada` | Indent children with spaces, including compact block children after a dash. A sequence used as a mapping value needs child indentation. |
| Single-line flow mappings and sequences, including empty ones and a trailing comma | Mapping keys must be strings. Quote names that would otherwise read as numbers, booleans or null. A duplicate key is refused. |
| Plain, single-quoted and double-quoted scalars | Quoting keeps strings as strings. Plain scalars use [YAML 1.2.2 Core resolution](https://yaml.org/spec/1.2.2/#1032-tag-resolution): null, booleans, decimal/octal/hex `i64`, `f64`, or text. Numbers that overflow their representation are refused. |
| A single document with optional `---` and `...` marker lines, comments, LF and CRLF | Marker lines may have a comment but no value on the same line. A document with no value is `Null`. Errors report a 1-based line and UTF-8 byte column after any initial byte order mark. Elsewhere, a byte order mark is accepted only inside quotes. |

Anchors, aliases and explicit tags are refused; no expansion is attempted. The
reader does not support block scalars (`|` or `>`), multiline quoted, plain or
flow values, directives, streams of multiple documents, or complex and
non-string keys. It accepts at most 1 MiB of source and up to 64
nested collections, including where indentation and flow syntax mix.

`emit` keeps map order, quotes strings, preserves integer versus float types,
and writes `\n` at the end. NaNs are written as `.nan`; they are not equal to
themselves. It refuses duplicate keys, excessive nesting and a document whose
emitted UTF-8, including escapes and the final LF, would exceed the reader's
size limit. Formatting and comments are not stored in `Value`.

This crate gives Rattle programs typed YAML values and a writer they can call
at runtime without Python. Repository checks still use
[`check_project_yaml.py`](../../docs/templates/project-yaml/check_project_yaml.py)
to read root YAML and project templates.
[`mistakes.py`](../../.github/scripts/mistakes.py) still reads the two maps
in `MISTAKES.yaml` and sorts and merges their formatted entries.

```sh
stack/test.sh yaml
python3 -B stack/controls.py yaml
```

The crate is tested, not proved.
