# grpc-client

Blocking unary gRPC over HTTP/2. One thread makes one call at a time through
`&mut Client` and can make several calls on the same connection. The connection
has no background thread. During connect, a system DNS lookup may run on a helper
thread so the caller can leave at the connect deadline.

```rust
use grpc::{Metadata, Method};
use grpc_client::{Client, Options};
use std::time::Duration;

let mut client = Client::connect("http://127.0.0.1:50051", &Options::default())?;
let method = Method::new("shop.v1.Orders", "Get").unwrap();
let result = client.call(&method, &Metadata::new(), &request_bytes, Some(Duration::from_secs(5)));
```

The endpoint is a scheme, host and explicit port. `http://` starts with the
HTTP/2 preface. `https://` requires `Options::tls` with the trusted roots and
negotiates `h2` before sending the preface. The certificate must be valid for
the endpoint's host.

A call uses one deadline for writing and reading, and sends a `grpc-timeout`.
The default call and connect timeouts are 30 seconds. On expiry the client sends
CANCEL if it can do so without waiting. A failed write drops the connection.
The default message limit is 4 MiB in each direction. Messages are bytes.
Use [`protobuf`](../protobuf/README.md) to encode and decode them.

A success has response metadata, exactly one message and trailers. A failure
has one gRPC status and any trailers accepted for that status. `is_over()`
reports when the connection is known to take no more calls. After GOAWAY
or a connection failure, make a fresh connection for any later call. The client
never reconnects or retries automatically. `Unavailable` covers both a request
that the server never took and a connection that broke before the answer, as
gRPC defines it. So a call that ended with it may already have had an effect.
