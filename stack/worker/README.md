# worker

Runs a stack app as a Cloudflare Worker, as the whole site or in front of one. You keep the `Router<Handler>` you pass to `server::serve` and hand it to `worker::start`. Tracking: [#1419](https://github.com/openrattleorg/rattle/issues/1419).

```rust
#[unsafe(no_mangle)]
pub extern "C" fn worker_start() {
    worker::start(build_router()); // your app's Router<Handler>
}
```

```sh
rustup target add wasm32-unknown-unknown
python3 stack/worker/build.py app.rt out
```

`out` is then a whole Worker of three files: `app.wasm`, `worker.js` (the JavaScript side, [`src/worker.js`](src/worker.js)) and `index.js`, its entry. `build.py` links the crates that this one uses; an app with more crates links them the same way.

Each request is written as HTTP/1.1, answered by `server::respond` in memory, and handed back. Routing, 404 and 405, the body limit and `HEAD` work as they do behind a socket.

| What it keeps | Why |
|---|---|
| A method, target or header that could end its line is refused, and the app never sees it | A crafted request cannot add a header such as `X-Admin` |
| The client's `Content-Length`, `Transfer-Encoding` and `Connection` are dropped | The body's real length is the only one |
| Each `Set-Cookie` stays on its own | A comma in `Expires` would split joined cookies wrongly |
| A streamed answer is made piece by piece, as the client reads it | It is never whole in memory |
| A streamed body that fails, or breaks its promised length, is cut | The client never takes a part for the whole |
| A panic gives 500, and the next request gets a new instance | A panic ends a Wasm instance |

## In front of a site

`worker::start_in_front(router)` is for a Worker on a site's own address, where requests reach it before the cache. A path that no route has goes on to the cache and the site, with a body of any length. A handler lets a request go on with `worker::pass()`, and headers added to that are set on the answer that comes back:

```rust
worker::start_in_front(Router::<Handler>::new().route("GET", "/members/:page", Box::new(|call| match call.request.header("Cookie") {
    Some(_) => worker::pass(),
    None => Response::text(401, "sign in first"),
})));
```

**A route guards only the paths it matches.** Every other path goes on to the site, which may read it as the same page. With the route above:

| The client asks for | What happens |
|---|---|
| `/members/a`, `/members/a/` | The route runs |
| `/%6dembers/a`, `/members%2Fa`, `//members/a`, `/members//a`, `/x/..%2Fmembers/a`, `/members/%ff` | 404 from the Worker: the route's path in another spelling never goes on |
| `/Members/a` | Goes on, unchecked: the same page on a site that ignores case |
| `/members`, `/members/a/b`, `/members;x/a` | Goes on, unchecked: other paths, which need routes of their own |

A site may know more spellings than these. Let it check for itself what must stay private, and use the Worker's check as a first one. A `fallback` on the router gets every path that no route has, so nothing goes on that a handler did not pass; the app's body limit then holds for all of them.

## What is different from a server

- A panic loses what the app kept in memory, and cuts the answers it was still streaming. Return an error instead (`server::fallible`). The service may also end or start an instance at any time, so keep nothing there that must last.
- The module has no clock, no files, no sockets, no threads and no random bytes. `Instant::now`, `SystemTime::now` and `thread::sleep` panic, and crates that need any of these do not work here: `session`, `auth`, `client` and the databases among them.
- A handler cannot make a request of its own or read the Worker's settings and secrets.
- `Call::peer` is `None`, and a `101` (WebSocket) is answered with 501.

## Tests

```sh
stack/test.sh worker
WORKERD=/path/to/workerd python3 stack/worker/test.py
```

The first compares the answers with those of a socket, without a Worker runtime. The second runs the module in `workerd`, the runtime that Cloudflare publishes, on this machine alone: no account, and the Worker can reach only the test's own server. Because `workerd` has no built-in CDN cache, `test_a_worker_in_front_of_a_cache` places a minimal local HTTP cache proxy between the Worker and the origin to verify `HIT`/`MISS`, `private`/`no-store` bypass, warm-cache protection for guarded routes and spelling bypasses, and `worker::pass()` headers on cache hits. No pull request check runs the second one yet, since the runners have no `workerd`.
