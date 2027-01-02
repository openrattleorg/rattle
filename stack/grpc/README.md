# grpc

[gRPC](https://grpc.io) over HTTP/2, so far what both sides of a call write and read, without I/O. Part of [#2327](https://github.com/openrattleorg/rattle/issues/2327).

| Part | What it does |
|---|---|
| `Call`, `Method`, `read_call` | The head of a call: the client writes it, and the server reads it or says why it takes no such request |
| `put`, `Reader` | Messages with the prefix that says how long they are, out of bytes cut anywhere. A message over the limit (4 MiB unless you say otherwise) is refused before it arrives |
| `Status`, `Code` | How a call ended. HTTP statuses and HTTP/2 resets become gRPC's codes |
| `Metadata` | Names and values beside the messages. A name that ends in `-bin` holds any bytes |
| `answer_head`, `answer_trailers`, `answer_only` | What the server answers |
| `Reply` | Reads an answer on the client. Every call ends with exactly one status, also when the server sent none |

A message is bytes here. [`protobuf`](../protobuf/README.md) turns values into them:

```rust
use grpc::{Call, Metadata, Method};
use std::time::Duration;

let method = Method::new("shop.v1.Orders", "Get").unwrap();
let call = Call { method, timeout: Some(Duration::from_secs(5)), metadata: Metadata::new() };
let head = call.head("shop.example", true);
let mut body = Vec::new();
assert!(grpc::put(&order.encode(), &mut body), "a message of 4 GiB");
```

`http2` carries the head and the body, and gives back what goes into `Reply`.

Unary server handlers run on the existing HTTP/2 server. [grpc-server](../grpc-server/README.md)

## Not here yet

- A client that runs calls on a connection.
- Compressed messages. This side says that it takes none.
- `grpc-status-details-bin`, reading `.proto` files, gRPC-Web, and retries.
