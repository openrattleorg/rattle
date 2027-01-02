# grpc-server

Unary gRPC methods share a router and listening port with ordinary HTTP routes. Pass the router to `server::serve` for cleartext HTTP/2 or to `https::serve` for TLS with ALPN `h2`. [server](../server/README.md) · [https](../https/README.md)

```rust
use grpc_server::{Incoming, Method, Reply, Service, Status};

let orders = Service::new()
    .unary(Method::new("shop.v1.Orders", "Get").unwrap(), |call: &mut Incoming| -> Result<Reply, Status> {
        call.trailers.insert("x-store", b"orders").unwrap();
        Ok(Reply::new(call.message.clone()))
    });
let router = orders.onto(router);
```

Register all unary methods in one `Service` per router. `onto` selects gRPC media types and registered paths before ordinary path routes. This lets it return `Unimplemented` for unknown gRPC paths, including those that overlap ordinary routes. Other requests go through the router as usual. Each message is bytes. When you need protobuf, encode and decode it in the handler. [protobuf](../protobuf/README.md)

| What the server receives | What the client gets |
|---|---|
| A successful unary call | HTTP 200, one message and `OK` in final trailers |
| A gRPC error | HTTP 200 with the status in the ending head. A handler's status text is preserved |
| Wrong HTTP method or media type on a registered path | HTTP 405 or 415 |
| A gRPC POST over HTTP/1.1 | HTTP 505 with text that says HTTP/2 is required |
| No message, a partial message or extra bytes after one message | `Internal` |
| Compression | `Unimplemented` |
| A gRPC message over `message_limit` | `ResourceExhausted` |
| An HTTP request body over 1 MiB, including the five-byte gRPC prefix | The HTTP server answers 413 before dispatch. A gRPC client maps that answer to `Unknown` |

The default gRPC limit is 4 MiB. With the server's body limit, at most 1 MiB minus five bytes can reach a handler. Request metadata is in `Incoming::metadata`. Put initial metadata in `Reply::metadata` and trailing metadata in `Incoming::trailers`, including when returning an error. Names ending in `-bin` carry arbitrary bytes. Response metadata uses names allowed in HTTP/2 trailers, and gRPC owns its protocol fields. [grpc](../grpc/README.md)

`Incoming::time_left` includes the time since the server received the request head. A call whose deadline passes while its handler runs gets `DeadlineExceeded`. The handler may keep running and its late result is discarded. Each service allows 64 timed handlers still running and answers excess timed calls with `Unavailable`. A handler without a deadline runs on the connection's thread. The HTTP server also applies its own request read timeout.

With panic unwinding enabled, a handler panic returns `Unknown` with empty status text and the connection continues. The default Rattle build aborts on panic. To exercise recovery, build a second standard-library package in unwind mode and run the crate's tests with that package.

```sh
STACK_RATTLE_PANIC=unwind stack/rattle-std.sh "$COMPILER" "$RATTLE_SOURCES" "$UNWIND_PACKAGE"
STACK_RATTLE_PANIC=unwind stack/rattle.sh "$UNWIND_PACKAGE" grpc-server
```
