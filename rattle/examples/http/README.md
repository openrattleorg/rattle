# Reading HTTP/1.1 requests

This example is to become a parser for the head of an HTTP/1.1 request, proved against a written grammar. So far it has the grammar, a function in AnTT that reads a head, and the proofs that the two agree. The parser in Rattle comes next ([#151](https://github.com/openrattleorg/rattle/issues/151)).

## Why

A request often passes through several programs, such as a proxy and then a server. If they read the same bytes differently, an attacker can hide one request inside another. This is called request smuggling. It comes from grammars that are written in prose, and from parsers that each forgive something else.

## What is proved

[`Grammar.antt`](grammar/src/Grammar.antt) follows the rules of [RFC 9112](https://www.rfc-editor.org/rfc/rfc9112) and [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110), and names the section of each. `IsHead front found` says that the bytes `front` are the head `found`. [`Reading.antt`](grammar/src/Reading.antt) has the function `head`, which takes a head from the start of a text. [`Heads.antt`](grammar/src/Heads.antt) proves two theorems about heads.

- **`head_reads`**: the function finds a head just where the grammar has one, and gives the same one and the same rest.
- **`one_head`**: no text starts with two different heads, however it goes on. So two programs that keep to this grammar agree on what a head says and on where it ends.

[`Lines.antt`](grammar/src/Lines.antt) proves the same two things for a single field line: `field_line_sound` and `field_line_complete` say that `field_line` reads just the lines the grammar allows, and gives the same field and the same rest. [`Runs.antt`](grammar/src/Runs.antt) has the laws of `All` and `Stops`, and the soundness and completeness of the small readers (`after`, `run`, `digit`, `and_then`) that `Heads` and `Lines` build on.

[`Host.antt`](grammar/src/Host.antt) and [`Requests.antt`](grammar/src/Requests.antt) add the rule of RFC 9112 section 3.2 for the `Host` field: an HTTP/1.1 request has exactly one, any request has at most one, and the value is a host with an optional port (RFC 9110 section 7.2), or empty. `request` is `head` plus that rule, and `request_reads` and `one_request` are the two theorems again for it. The rule is a function, like the others in `Host.antt`, not a relation. The value is stricter than RFC 3986 section 3.2.2: a name is letters, digits and `- . _ ~` (no percent escapes, no sub-delimiters, which host confusion tricks use), and an IP-literal is checked by its bytes only (hex digits, `:` and `.`), not by how they group. IPvFuture is refused.

[`Values.antt`](grammar/src/Values.antt) proves that the short definition of a field's value in the grammar is what the rules of RFC 9110 come to. [`Examples.antt`](grammar/src/Examples.antt) has requests that are read, and some known tricks that are refused.

## Where it is strict

Where RFC 9112 leaves a recipient a choice, the grammar takes the strict side:

| In the request | RFC 9112 | Here |
|---|---|---|
| More than one space, or a tab, between the parts of the request line | May be accepted (section 3) | Refused |
| A line that ends with LF alone | May be accepted (2.2) | Refused |
| CR without LF in a field's value | Refuse it, or replace it with a space (2.2) | Refused |
| A field's value that goes on in the next line | Refuse it, or replace the break with spaces (5.2) | Refused |
| A space before the first field | Refuse it, or skip the line (2.2) | Refused |
| A space between a field's name and the colon | Must be refused (5.1) | Refused |
| An empty line before the request line | Should be skipped (2.2) | Refused: the caller can skip it |

## The parser

The web stack's parser, [`stack/http`](https://github.com/openrattleorg/stack/blob/main/http/README.md), reads a head with [`src/head.rt`](https://github.com/openrattleorg/stack/blob/main/http/src/head.rt), a Rattle crate whose contract says that when it returns a head, `request` reads the same head and leaves the same rest. It copies the grammar files that its proofs use (`stack/http/src/specs.rt`, built as `asked/http_specs` and run by `stack/test.sh`, keeps the copies equal to [`grammar/src`](grammar/src)). It may refuse more than the grammar, never less. [`Cases.antt`](grammar/src/Cases.antt) still proves what `request` does with each request head in [`stack/http/src/heads.txt`](https://github.com/openrattleorg/stack/blob/main/http/src/heads.txt), and the tests of that crate hold the parser to the same list.

## What isn't covered

- The four forms of a request target. The grammar takes any run of visible ASCII characters. So it does not say that a `Host` is to be ignored when the target is in absolute form (RFC 9112 section 3.2.2), and the parser, which reads only a path, refuses such a target.
- What fields mean. Apart from `Host`, it doesn't look at `Content-Length` or `Transfer-Encoding`. So nothing is said yet about where the body ends, which is the other half of request smuggling.
- Limits on the size of a head. A server needs one.
- Responses.

## Checking it

```sh
../antt/target/release/antt check examples/http/grammar/src   # from rattle/
```
