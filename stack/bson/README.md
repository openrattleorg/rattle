# bson

A bounded [BSON 1.1](https://bsonspec.org/spec.html) document codec. It uses
Rattle's Rust dialect and the standard library only, without I/O.

```rust
use bson::{Value, decode, encode};

let document = vec![
    ("name".to_owned(), Value::String("pear".to_owned())),
    ("stock".to_owned(), Value::Int32(12)),
];
let bytes = encode(&document).unwrap();
assert_eq!(decode(&bytes).unwrap(), document);
```

A document is an ordered list of pairs. Neither direction sorts the pairs or
discards duplicate names. Names are UTF-8 without a zero byte; string values
can contain zeros because they carry a length. Arrays use canonical decimal
keys starting at 0 on the wire and are vectors in memory.

The codec supports binary64 doubles, UTF-8 strings, nested documents and
arrays, generic binary (subtype 0), raw 12-byte ObjectIds, booleans, UTC
datetimes as signed Unix milliseconds, null, signed 32- and 64-bit
integers, and MongoDB's logical timestamps (tag 0x11). A timestamp stores
two unsigned 32-bit integers, `seconds` since the Unix epoch and
`increment` within that second; its eight payload bytes contain the
increment first, then the seconds. It remains distinct from the UTC
datetime and integer tags. This lets the codec preserve timestamp fields
in MongoDB reply metadata such as `operationTime` and `$clusterTime`
without interpreting or trusting the metadata.

It rejects other tags and binary subtypes instead of treating them as a
different value. In particular it does not yet support Decimal128,
regular expressions or UUID subtypes (including session IDs).

Lengths and numbers are read and written in little-endian order. The
decoder reads exactly one document and reports the byte offset of an error.
It checks each container's declared length and closing byte before giving
its elements a view of the payload. The encoder counts every appended byte,
patches container lengths, and only returns a complete document. Both limit
the frame to 16 MiB, nesting to 64 containers including the root, and the
total number of elements across all collections to 65,536.

Run `stack/test.sh bson` for exact wire fixtures, round trips, malformed
and truncated input, and limits at and above each boundary. These are
runtime tests, not proofs. This is the data format milestone for #2325;
there is no MongoDB connection, authentication, TLS, cursor or CRUD API.
