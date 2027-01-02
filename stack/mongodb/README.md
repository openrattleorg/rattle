# mongodb

A pure codec for one uncompressed MongoDB [OP_MSG frame](https://www.mongodb.com/docs/manual/reference/mongodb-wire-protocol/#op_msg).
This is a wire-format milestone of [#2325](https://github.com/openrattleorg/rattle/issues/2325),
not a database client. It depends only on the standard library and [bson](../bson/README.md).

```rust
use bson::Value;
use mongodb::{Message, decode, encode};

let request = Message {
    request_id: 83,
    response_to: 0,
    body: vec![("ping".to_owned(), Value::Int32(1)),
               ("$db".to_owned(), Value::String("admin".to_owned()))],
    sequences: Vec::new(),
};
let frame = encode(&request)?;
assert_eq!(decode(&frame)?, request);
```

A frame has a little-endian header, exactly one body document (section kind
0), and optional document sequences (kind 1). The reader accepts either
kind in any order. The writer emits the body first and preserves sequence
and BSON field order. Top-level body field names and sequence identifiers
cannot be repeated, and an identifier cannot also be a field in the body.
This subset accepts only nonempty UTF-8 top-level identifiers, at most
1,024 bytes each. A zero byte in an input name ends the name on the wire;
the writer rejects zero bytes and both directions reject dotted names.

The codec checks the exact frame length before reading any section, then
bounds each sequence by its own length. The frame limit is 48,000,000 bytes
including its header, with at most 128 sequences and 100,000 documents
across those sequences. Each BSON document also has the limits and type
restrictions of the BSON crate. These are local caps, not negotiated server
limits. Errors from the BSON reader identify a byte offset from the start
of the frame.

The writer emits zero flags. The reader rejects all required flag bits and
the exhaust flag, and ignores unknown optional flags. Checksums, stream
continuation, telemetry or other section kinds, compressed and legacy
opcodes, transport, command validation, authentication, TLS, CRUD and
cursor handling are not implemented. This code has tests, not proofs;
fixtures are assembled from the protocol's byte layout, not recorded from
a live server.

Run `stack/test.sh mongodb` and `python3 -B stack/controls.py mongodb`.
