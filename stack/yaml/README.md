# yaml

Reads a bounded subset of YAML 1.2 and writes the same values as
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
| Literal (`\|`) and folded (`>`) block scalars as root, sequence and mapping values | Use [YAML 1.2.2 block scalar headers](https://yaml.org/spec/1.2.2/#811-block-scalar-headers): optional indentation `1`–`9`, strip (`-`) or keep (`+`) in either order; clip by default. The digit counts spaces after the parent indentation; at the document root, digit 1 allows content in column one. LF and CRLF normalize to LF; bare CR is refused. |
| Plain, single-quoted and double-quoted scalars | Quoting keeps strings as strings. Plain scalars use [YAML 1.2.2 Core resolution](https://yaml.org/spec/1.2.2/#1032-tag-resolution): null, booleans, decimal/octal/hex `i64`, `f64`, or text. Numbers that overflow their representation are refused. |
| A single document with optional `---` and `...` marker lines, comments, LF and CRLF | Marker lines may have a comment but no value on the same line. A document with no value is `Null`. Errors report a 1-based line and UTF-8 byte column after any initial byte order mark. Elsewhere, a byte order mark is accepted only inside quotes. |

Explicit tags are refused. The reader does not support multiline quoted, plain or flow values, directives,
streams of multiple documents, or complex and non-string keys. Block scalars
are values only, not keys or flow items. Indented comment-looking text, extra
spaces and tabs after content indentation stay in the value. The reader
accepts at most 1 MiB of source and up to 64
nested collections, including where indentation and flow syntax mix.

### Anchors and aliases

A value can carry an [anchor](https://yaml.org/spec/1.2.2/#692-node-anchors)
to reuse it later in the same document. Aliases copy values, including their
children, rather than sharing objects.

```yaml
defaults: &defaults
  retries: 3
  labels: [quiet, nightly]
weekend: *defaults
```

Names must be nonempty and cannot contain spaces, tabs or flow punctuation.
An alias must follow a completed anchor. Duplicate anchor names, forward
references and references to an unfinished node are refused. Anchors and
aliases are supported only in values, not in mapping keys; there is no
special merge-key behavior.

The reader checks the copied value's depth at the alias site. Each document
can copy at most 65,536 value nodes and 1 MiB of UTF-8 string and mapping-key
bytes in total, counting both the copies saved for anchors and the copies
returned by aliases. It checks these limits before each copy. The writer emits
the expanded value without anchor names, and its own byte limit still applies.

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
