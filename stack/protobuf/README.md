# Protocol Buffers

Declare a proto3 message with `protobuf::message!`. The crate reads and writes
binary messages with the standard library alone. See [#2327](https://github.com/openrattleorg/rattle/issues/2327).

```rattle
use std::collections::BTreeMap;

protobuf::message! {
    pub struct Place { 1 => city: String as string, }
}

protobuf::message! {
    pub struct Part { 1 => count: u64 as uint64, }
}

protobuf::message! {
    pub struct Order {
        1 => name: String as string,
        2 => change: i32 as sint32,
        3 => sizes: Vec<u32> as repeated uint32,
        4 => place: Option<Place> as message,
        5 => parts: Vec<Part> as repeated message,
        6 => stock: BTreeMap<String, i64> as map(string, int64),
        7 => note: Option<String> as optional string,
        8 => state: i32 as enumeration,
        oneof paid: Option<Paid> {
            9 => Card(String) as string,
            10 => Cash(u64) as uint64,
        },
    }
}

let mut order = Order::default();
order.name = "paper".to_string();
order.paid = Some(Paid::Cash(0));
let bytes = order.encode();
let order = Order::decode(&bytes)?;
let limits = protobuf::Limits { depth: 20, elements: 500 };
let order = Order::decode_with(&bytes, &limits)?;
```

The macro checks field numbers at compile time and declares the enum for each
oneof. Put oneofs after ordinary fields, with a comma after each field and
oneof. Fields are written in number order. Use `Vec<u8>` for `bytes`, `f32`
for `float`, `f64` for `double`, and `i32` for `enumeration`.

Decode errors give a zero-based byte offset in the input. The default limits
are 100 levels below the root and 1,000,000 values across the whole message.
Map entries and skipped groups count toward depth. Known values count toward
the element limit, including each packed item, map entry, and key or value
read in an entry. Overwrites also count. Unknown fields are discarded. So is a
known field whose wire type doesn't fit: the specification leaves that open.

Unsupported: `.proto` files, groups as fields, extensions, JSON mapping,
`Any` and other well-known types, and gRPC.
