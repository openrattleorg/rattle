# middleware

Layers around [`server`](../server/README.md) handlers: CORS, gzip, a rate limit, protection against cross-site request forgery and security headers. Issue: [#276](https://github.com/openrattleorg/rattle/issues/276).

## What a middleware is

A function from handler to handler. `server::Handler` is a boxed `Fn(&Call) -> Response`, so a layer takes the handler it wraps and returns a new one. Any `Fn(Handler) -> Handler` is a `Layer`, and a `Stack` is a list of them:

```rust
use middleware::{cors::Config, Stack};

let cors = Config::new().allow_origin("https://app.example.com").allow_method("GET").build()?;
let stack = Stack::new().layer(cors).layer(|inner| my_logger(inner));
let router = stack.router(router);       // the whole router, 404 and 405 too
// or, for one route only:  router.route("GET", "/x", stack.wrap(handler))
server::serve(listener, router)?;
```

**Order.** The first layer added is the outermost: `new().layer(a).layer(b)` runs `a`, then `b`, then the handler, then the rest of `b`, then the rest of `a`. A request meets the layers in the order you wrote them, and the response goes back the other way. Put the layer that must see everything (logging, metrics) first.

**A whole router.** `Stack::router(router)` returns a router with one `fallback` handler: the layers around a dispatcher that does what the server does with a router (404, 405 with `Allow`, `HEAD` as `GET`). So a layer also sees the requests that no route takes, and CORS can answer a preflight, which is an `OPTIONS` request that no route has. The answers are the bare router's, byte for byte (tested). One difference: a request with a body that no route takes now has its body read before the 404, since the layers have to run.

`http` got one new function for this, `Router::fallback(handler)`: the handler for every request that no route takes. A route pattern cannot match every method and path, so there was no other way for a layer to see a 404. `server` is not changed.

**A panic** in a handler skips the way back of every layer: the server answers 500 and closes the connection (over HTTP/2 only the stream ends), as it does without layers. So that 500 has no CORS headers, and a logging layer that wants it must catch the panic itself, as `metrics::Instrument::wrap` does. All of this holds only in a program built with `--panic unwind`, but for the panics that [`server`](../server/README.md) names: by default [a panic aborts](../../rattle/docs/REFERENCE.md#a-panic-aborts) and nothing can catch it, so a handler or a layer must return an error, not panic.

**Logging and metrics.** `stack/log` and `stack/metrics` fit as ordinary layers: `|inner| instrument.wrap("/users/:id", inner)` is a `Layer`. The metrics wrapper needs the route's pattern, so put it on the route (`stack.wrap(instrument.wrap(pattern, handler))`), and the layers that need no pattern on the stack.

## CORS

The server's side of the [Fetch standard's CORS protocol](https://fetch.spec.whatwg.org/#http-cors-protocol). It tells a browser which pages may read an answer. It is not access control: the request is handled whatever its origin, so use CSRF protection and authentication for what must not happen. Use the layer with `Stack::router`.

| Rule | |
|---|---|
| Nothing is allowed until it is listed | A `Config` with no origin allows none; no method and no header beyond those listed |
| An origin is compared as a whole | Byte for byte against the listed ones, never by prefix, suffix or substring. Listed origins must be in the form a browser sends (`https://app.example.com`, lowercase, no path, no default port) or `build` refuses them |
| `null` | Only when listed (`allow_origin("null")`). It is the origin of sandboxed frames and local files, which anyone can make, so list it only with a reason |
| `*` | `allow_any_origin()`: every answer gets `*`, except one to a request with two `Origin` headers, which has `Vary: Origin` so a cache never serves it to others. With `allow_credentials()` `build` refuses it, and `*` as a method or header name too |
| Listed origin | The answer names that origin, never `*`, and has `Vary: Origin`: on every answer, also when the request had no `Origin`, so a cache never serves one origin's answer to another |
| Preflight | `OPTIONS` with `Origin` and `Access-Control-Request-Method` is answered by the layer, never by the handler: 204 with `Allow-Origin`, `Allow-Methods`, `Allow-Headers`, `Max-Age`, `Allow-Credentials` when origin, method (exact case) and every requested header (any case) are listed; 403 otherwise. `Vary` names all three request headers |
| Other `OPTIONS` | Go to the handler |
| Two `Origin` headers | Allow nothing, also with `allow_any_origin()`: no `Access-Control-*` header, and a preflight gets 403 |
| A handler's own `Access-Control-*` headers | Removed: the layer is the only authority |

## Rate limit

`limit::Config::new(requests, per)` is a limit of `requests` in each `per`, for each client. A client may make `requests` at once (`burst(n)` sets another size), and gets one request back every `per / requests`. Past that it gets `429 Too Many Requests` (RFC 6585 section 4) with `Retry-After` in whole seconds, rounded up and never 0 (RFC 9110 section 10.2.3), and the handler does not run.

```rust
use middleware::{limit, Stack};
use std::time::Duration;

let limit = limit::Config::new(100, Duration::from_secs(60)).exempt_path("/health").build()?;
let router = Stack::new().layer(limit).router(router);   // 100 a minute for each client
```

| Rule | |
|---|---|
| Who a client is | Its peer's address without the port. IPv6 counts by the first 64 bits, and `::ffff:a.b.c.d` is the IPv4 address. No header is believed: `X-Forwarded-For` is the client's own text. Behind a proxy, `key(\|call\| ...)` reads the header that only the proxy sets, and `None` from it goes to one shared bucket, as does a request with no peer |
| A refused request is free | It does not push the time back, so a client that keeps trying is let in again exactly when one that waited is |
| Memory | At most `max_keys` clients (10,000) are tracked. A client whose bucket is full again is forgotten, which changes nothing. When no tracked client's bucket is full again, a new one is refused until the first bucket is, even if its client may still make requests: a flood of addresses cannot reset the clients that are tracked |
| Health checks | `exempt_path("/health")` neither counts nor refuses that path, exactly, without the query |
| A rate that cannot work | Refused by `build`: no requests, no time, no burst, no table, more than one request a nanosecond, an exempt path without a leading `/` |
| The sums | Steps of `1 / requests` of a nanosecond in `u128`, so `per / requests` is exact: no floating point, no drift; the largest `Duration` does not overflow |

The count is in memory, in one process: with several copies of the server each has its own, so the limit is `requests` times the copies. Use the layer with `Stack::router`, so that probes of paths that do not exist are counted too. Tests: `src/limit/tests.rt`.

## Cross-site request forgery

`csrf::Config::new().build()?` is a layer that refuses a request that a browser says came from another site, with `403 Forbidden`. It needs no secret, no token and no cookie: the browser tells the server where a request comes from, in headers that a page cannot set. The rules are those of Go 1.25's [`CrossOriginProtection`](https://go.dev/doc/go1.25) (`src/net/http/csrf.go`), which follow [Filippo Valsorda's article](https://words.filippo.io/csrf/), with the [`Sec-Fetch-Site`](https://www.w3.org/TR/fetch-metadata/#sec-fetch-site-header) header from the W3C's Fetch Metadata spec.

```rust
use middleware::{cors, csrf, Stack};

let csrf = csrf::Config::new()
    .trust_origin("https://partner.example")   // a page that may post here
    .exempt_path("/hooks/pay")                 // a server that calls, signed in its own way
    .build()?;
let router = Stack::new().layer(cors).layer(csrf).router(router);   // CORS outside, so a 403 has its headers
```

| Request | Answer |
|---|---|
| `GET`, `HEAD`, `OPTIONS` | Pass. Never change anything on these methods: that is the app's part of the bargain |
| Other method, `Sec-Fetch-Site: same-origin` or `none` | Pass (the app's own page, or the user typed the address) |
| Other method, any other `Sec-Fetch-Site` (`cross-site`, `same-site`, an unknown or differently cased value) | 403 |
| Other method, no `Sec-Fetch-Site`, `Origin` is `scheme://` and the request's `Host` (port included, any case) | Pass. The scheme is not compared, as in Go |
| Other method, no `Sec-Fetch-Site`, any other `Origin` (`null`, another host, a lookalike, one with a path or user) | 403 |
| Neither header | Pass: not a browser, or too old to say |
| An empty header | As if missing |
| Two `Sec-Fetch-Site` or two `Origin` headers | 403, unless the path is exempt |
| `trust_origin(o)`, an exact match of `Origin` | Pass, also from another site. `build` refuses `null` and anything not in the form a browser sends |
| `exempt_path(p)`, an exact match of the path without the query | Pass |

Where it differs from Go: an `Origin` must be a bare `scheme://host[:port]`; an empty host never matches (in Go, `null` and a missing `Host` are both empty, so equal); names are compared without regard to case; a second `Origin` or `Sec-Fetch-Site` header is refused, where Go reads the first; exempt paths are exact, where Go takes `ServeMux` patterns; there is no deny handler. The module doc has the reasons.

What it does not do: a browser from before 2023 sends no `Sec-Fetch-Site`, and `Origin` has no scheme to compare, so an `http://` page can post to the `https://` app (send `Strict-Transport-Security`). It does not stop a script that runs on the app's own page, where every request is same-origin. CORS does not replace it: an origin that CORS allows to read answers still has to be named in `trust_origin` to post. Tests: `src/csrf/tests.rt`.

## Security headers

`security::Config::new().build()?` is a layer that adds the headers that tell a browser to be stricter with an answer.

```rust
use middleware::{security, Stack};
use std::time::Duration;

let security = security::Config::new()
    .strict_transport(Duration::from_secs(31_536_000))   // only when the host serves HTTPS
    .content_security_policy("default-src 'self'")
    .build()?;
let router = Stack::new().layer(security).router(router);   // first, so every layer's answer has them
```

| Header | Value |
|---|---|
| `X-Content-Type-Options` | `nosniff`, always |
| `X-Frame-Options` | `DENY`. `frames(Frames::SameOrigin)` sends `SAMEORIGIN`, `frames(Frames::Any)` sends nothing |
| `Referrer-Policy` | `strict-origin-when-cross-origin`. `referrer_policy(p)` takes another of the standard's policies |
| `Strict-Transport-Security` | Only with `strict_transport(age)` or `strict_transport_with_subdomains(age)`, because a browser remembers it |
| `Content-Security-Policy` | Only with `content_security_policy(p)`: what a page may load is the app's to say |

A header that the handler set itself is left as it is, so one route can differ. `build` refuses a value that cannot be sent. The layer does not see what the server answers by itself: a request that it cannot read, or a handler that panics. Tests: `src/security/tests.rt`.

## A time limit for a handler: left out

A handler cannot be stopped from outside: Rust has no way to cancel a thread, and `stack/` uses no `unsafe`. What exists is in `server`: a read or write that makes no progress for `TIMEOUT` (10 s) ends the connection, 256 connections at most, 1 MiB per body. None of it limits the time a handler takes, and `TIMEOUT` is per operation, so a client that sends a byte every 9 s is not cut.

What a layer could do is run the handler on its own thread, answer 503 when it takes too long, let the thread go on, and refuse requests (503) while N such threads are still running. That is not better than nothing, for these reasons:

- The work is not stopped. A thread that loops or waits for a lock keeps its CPU and its locks for good, so the limit protects the client's patience and nothing else.
- The 503 can be a lie. A `POST` that was cut off still commits later; a client that retries after the 503 does it twice.
- N stuck requests make every request fail, which is the outage that 256 stuck connections cause now. Only the status changes.
- Every request pays for a thread and a copy of its body, and a streamed body is read after the handler returned, so it is outside the limit anyway.

So the layer would be a promise that it cannot keep. Do this instead: give each outgoing call its own deadline (`client` has one), keep handlers short, and let `Stopper::stop` end a server that is stuck. A cooperative `Deadline` that a handler checks would be honest, and belongs with the I/O that it limits.

## Tests

```sh
stack/test.sh http middleware
```

Each rule has a test, run on a layer called directly, on whole routers over an in-memory stream, and on the stack over a real loopback socket.

## gzip

`compress::Gzip` compresses whole bodies with gzip, written by [`stack/compress`](../compress/README.md):

```rust
let stack = Stack::new().layer(Gzip::new()).layer(cors);   // min_size(n) to change the 256-byte floor
```

A body is compressed when it is not streamed, has 256 bytes or more, is text, JSON, JavaScript, XML, SVG or WebAssembly, has no `Content-Encoding` or `Content-Range`, the request's `Accept-Encoding` gives `gzip` (or `x-gzip`, or `*`) a weight above 0, and the result is shorter. Those responses get `Vary: Accept-Encoding` whether compressed or not, so a cache keeps the two apart, and a strong `ETag` becomes weak when the bytes change. Streamed bodies pass as they are. Tests: `src/compress/tests.rt`.

A layer never panics, even when a header value is refused (it answers 500): a program built with Rattle aborts on a panic, so a panic in a layer would end the whole server. `no_layer_can_panic_by_construction` scans `src/` with [`no-panic`](../no-panic/README.md).
