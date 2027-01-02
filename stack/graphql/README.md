# GraphQL document syntax

## Executable documents

`graphql::parse(&str)` parses one UTF-8 executable document into an ordered
syntax tree using the [GraphQL September 2025 language grammar](https://spec.graphql.org/September2025/#sec-Language).
The crate uses only the standard library and does not do I/O.

```rust
use graphql::{Definition, Selection, Value};

let doc = graphql::parse("query Find($id: ID!) { item: node(id: $id) { title } }")?;
let Definition::Operation(query) = &doc.definitions[0] else { unreachable!() };
let Selection::Field(field) = &query.selections[0] else { unreachable!() };
assert_eq!(field.alias, Some("item"));
assert_eq!(field.arguments[0].value, Value::Variable("id"));
```

The parser reads query shorthand, queries, mutations, subscriptions, named
and inline fragments, aliases, arguments, directives, variable definitions,
constant defaults, and descriptions. It leaves numbers as exact source
spellings and decodes quoted and block strings. The tree borrows names and
number spellings from the input; all lists preserve their source order. A
failure reports a zero-based byte offset.

## Type-system definitions

Use `graphql::parse_schema(&str)` for the
[GraphQL type-system definition grammar](https://spec.graphql.org/September2025/#sec-Type-System).
It returns descriptions, explicit root operation types, scalar, object,
interface, union, enum and input-object definitions, and directive declarations
in source order. The AST retains fields, input arguments and defaults,
implemented interfaces, union members and applied directives. Directive
arguments and defaults are constants, so they cannot refer to variables.

```rust
use graphql::{parse_schema, OperationKind};
use graphql::schema::SchemaDefinition;

let doc = parse_schema("schema { query: Catalog } type Catalog { title: String! }")?;
let SchemaDefinition::Schema { operations, .. } = &doc.definitions[0] else { unreachable!() };
assert_eq!(operations[0].kind, OperationKind::Query);
assert_eq!(operations[0].name, "Catalog");
```

This entry point rejects type-system extensions and executable definitions.
`parse` still rejects type-system definitions. Neither entry point validates
a schema or an operation. In particular, names are not resolved, duplicates
are retained, and optional definition bodies can be absent even when a
validator would require them.

## Type-system extensions

Use `graphql::parse_schema_extensions(&str)` when a document can contain
[extensions](https://spec.graphql.org/September2025/#sec-Type-System-Extensions)
as well as ordinary definitions. The returned list distinguishes definitions,
schema extensions, and the six named type extension kinds, in source order.

```rust
use graphql::parse_schema_extensions;
use graphql::schema::{SchemaDefinitionOrExtension, TypeKind};

let doc = parse_schema_extensions("extend type Catalog { subtitle: String }")?;
let SchemaDefinitionOrExtension::TypeExtension(ext) = &doc.definitions[0] else { unreachable!() };
assert_eq!(ext.name, "Catalog");
let TypeKind::Object { fields, .. } = &ext.kind else { unreachable!() };
assert_eq!(fields[0].name, "subtitle");
```

Each extension must add something: directives, root operation mappings,
interfaces, or members, depending on the kind. An extension cannot have its
own description, but its added fields, arguments and enum values can. A body
that is present cannot be empty. This parser does not resolve a target, check
for duplicates, or merge additions into a schema. Use the original
`parse_schema` entry point to require definitions only.

## Limits and scope

One document may contain at most 256 KiB and 16,384 significant tokens.
Selection sets, input lists and objects, and list types may nest at most
64 containers on a path, counting the root selection set when present.
Fragment references are not expanded. This is a syntactic bound, not a limit
on the depth or cost of running an operation.

These parsers are part of [#2330](https://github.com/openrattleorg/rattle/issues/2330).
They do not validate a query against a schema, resolve names or fragments,
select an operation, coerce variables, run a resolver, or serve HTTP/JSON. For example, a cyclic fragment reference can
be parsed; a later validation step must reject it. This crate has tests,
not proofs.

Run `stack/test.sh graphql` and `python3 -B stack/controls.py graphql`.
