# serverless

Runs a stack app as a serverless function: on AWS Lambda, and on Google Cloud, Azure and Oracle Cloud ([below](#the-other-clouds)). On AWS it answers behind a Lambda function URL or an API Gateway HTTP API. You keep the `Router<Handler>` you pass to `server::serve` and hand it to `serverless::run`, which serves it at the runtime API that Lambda names in `AWS_LAMBDA_RUNTIME_API`. Issue: [#287](https://github.com/openrattleorg/rattle/issues/287), [#1421](https://github.com/openrattleorg/rattle/issues/1421).

```rust
fn main() {
    let router = build_router(); // your app's Router<Handler>
    if std::env::var_os("AWS_LAMBDA_RUNTIME_API").is_some() {
        serverless::run(&router).expect("the runtime API failed");
    } else {
        server::serve(std::net::TcpListener::bind("0.0.0.0:8080").unwrap(), router).unwrap();
    }
}
```

Build the binary for Linux, name it `bootstrap`, zip it and deploy it with the `provided.al2023` runtime. There is no TLS, because Lambda talks to the function over its own local runtime API.

Each event is written as an HTTP/1.1 request, answered by `server::handle` in memory, and read back. Routing, 404 and 405, the body limit, `HEAD`, and 500 for a handler that panics all work exactly as they do behind a socket.

| What it keeps | Why |
|---|---|
| A method, path, query, header or cookie that could end its line is refused, and the app never sees it | A crafted event cannot add a header such as `X-Admin` |
| The client's `Content-Length`, `Transfer-Encoding` and `Connection` are dropped | The body's real length is the only one |
| A body that is not UTF-8 goes back base64 encoded | Lambda's answer is JSON text |
| Each `Set-Cookie` goes back on its own in `cookies` | A comma in `Expires` would split joined cookies wrongly |
| A request id that could change the runtime URL gets nothing posted | The id is part of the path we post to |
| A bad event is posted to the invocation's `error` path, and the loop goes on | One bad event never stops the function |

## A function without a router

For a function that only computes something, `run_json` reads the event itself as the input and answers with the output, both as JSON:

```rust
use serverless::HandlerError;

json::record! {
    pub struct Panel {
        pub tilt: f64, // degrees
        pub diffuse: f64, // W/m²
    }
}

json::record! {
    pub struct Sky {
        pub on_panel: f64,
    }
}

/// Diffuse light on a tilted panel, from a sky that is equally bright everywhere.
fn sky(panel: Panel) -> Result<Sky, HandlerError> {
    if panel.diffuse < 0.0 {
        return Err(HandlerError("diffuse must not be negative"));
    }
    Ok(Sky { on_panel: panel.diffuse * (1.0 + panel.tilt.to_radians().cos()) * 0.5 })
}

fn main() {
    serverless::run_json(sky).expect("the runtime API failed");
}
```

`{"tilt":0,"diffuse":100}` gives `{"on_panel":100}`. This is for `aws lambda invoke` and calls from other services. Behind a function URL, use `run` with a router.

| What happens | What the caller gets |
|---|---|
| The event is not JSON, or does not fit the input type | An error of type `BadEvent`. In a type declared with `record!` or `wire_struct!`, a field that is missing or does not fit is named, the innermost one. An unknown key is not named, and at the top level the error has no field |
| The handler returns `Err(HandlerError(reason))` | An error of type `HandlerError` with the reason, so keep internal details out of it |
| A number in the output is NaN or infinite | `null`, as `json::encode` writes it everywhere. A reader takes it back with an `Option<f64>` field. If you want an error instead, check `is_finite()` and return `Err` |
| The handler panics | The process ends, so return `Err` instead |

## The other clouds

The router stays the same; only the loop differs. Each cloud has a module whose `run` takes the router and serves until it fails.

| Cloud | Call | What the platform sends |
|---|---|---|
| Google Cloud (Cloud Run) | `google::run(router)` | The client's own request, or a CloudEvent, to the port in `PORT` |
| Azure Functions (custom handler) | `azure::run(router)`, with other triggers `azure::run_with_calls(router, calls)` | A POST with the request as JSON, to the port in `FUNCTIONS_CUSTOMHANDLER_PORT` |
| Oracle Cloud Functions | `oracle::run(router)`, with direct calls `oracle::run_with_calls(router, calls)` | `POST /call` on the Unix socket in `FN_LISTENER`, the request in its headers |

On each, a method, URL or header that could end its line is refused before the app, a bad event gets a 400, and the next one is served. The loops are tested against stand-ins that send what each platform's public documentation describes. **None of them has run on the real service yet.**

### Google Cloud

The function is a container that answers HTTP on Cloud Run. For events (a bucket, Pub/Sub, an audit log), point an Eventarc trigger at it and give the router a handler for them:

```rust
let router = router.route("POST", "/", serverless::google::on_event(|event| {
    println!("{} from {}: {} bytes", event.kind, event.source, event.data.len());
    Ok::<(), std::io::Error>(())
}));
```

204 tells the platform that the event is done. An error is a 500 and a bad event a 400, and the platform may send both again. It may also send an event twice that went well: `source` and `id` together name an event, so remember them where doing it twice would harm.

The handler does not check who sent the event. Deploy the service so that only the trigger's service account may call it.

### Azure Functions

The Functions host starts the program. `host.json` names it, and an empty route prefix keeps the app's own paths:

```json
{
  "version": "2.0",
  "customHandler": { "description": { "defaultExecutablePath": "app" } },
  "extensions": { "http": { "routePrefix": "" } }
}
```

`web/function.json` sends every path to the app. The names `req` and `res` are fixed: the loop knows an HTTP call by the name `req`, so give no other trigger that name.

```json
{
  "bindings": [
    { "type": "httpTrigger", "direction": "in", "name": "req", "authLevel": "anonymous", "route": "{*path}" },
    { "type": "http", "direction": "out", "name": "res" }
  ]
}
```

In this form both bodies are JSON text. An answer that is not text, or that sets several cookies, does not fit: the client gets a 500 and the function's log says why. For those, set `enableForwardingHttpRequest` under `customHandler` and call `azure::run_forwarded(router)`; the host then sends the client's own request.

A call of another trigger (a queue, a timer) comes as `POST /FunctionName` with `Data` and `Metadata` in a JSON body, and the app answers it with `Outputs`, `Logs` and `ReturnValue`. Give those handlers a router of their own:

```rust
let calls = Router::new().route("POST", "/QueueFunction", on_queue);
serverless::azure::run_with_calls(router, calls)
```

The clients' requests go to `router` and the host's own calls to `calls`. `run(router)` answers a call of another trigger with 404.

With `run_forwarded` the host sends both kinds to the one router. If the app has other triggers, keep the clients' paths and the functions' names apart: leave `routePrefix` at its default (`api`), or give the HTTP trigger a route such as `app/{*path}`.

### Oracle Cloud

The function is a container whose entry point is the program. Behind an API gateway `router` sees the client's request. A direct call, with no gateway, goes to `calls` as `POST /call`; `run(router)` answers it with 404. `Fn-Call-Id` and `Fn-Deadline` come from the platform; a client's header of such a name is dropped.

## Lambda@Edge

`edge` is a function that CloudFront calls beside its cache: with a request on its way in, or with an answer on its way back. It may change either, or answer by itself. The router of your app can give that answer.

```rust
use http::response::Response;
use serverless::edge::{Edge, Next};

fn main() {
    let edge = Edge::new()
        .on_request(|request| {
            if request.headers.get("cookie").is_none() {
                return Ok(Next::Answer(Response::text(401, "sign in first")));
            }
            if request.path == "/" {
                request.path = "/index.html".to_owned();
            }
            Ok(Next::Forward)
        })
        .on_response(|_, answer| answer.headers.set("X-Content-Type-Options", "nosniff"));
    serverless::edge::run(&edge).expect("the events ended early");
}
```

Lambda@Edge runs only Node.js and Python. So the function that it starts is [`edge/index.mjs`](edge/index.mjs), which runs your program beside it and gives it each event as a line. Build the program for x86-64 Linux, name it `edge`, zip it with `index.mjs`, and make a Node.js function in `us-east-1` with the handler `index.handler`. CloudFront takes a numbered version of it, not `$LATEST`.

| What it keeps | Why |
|---|---|
| A bad event, a function that fails and a program that ends are a 502, never "go on" | The function may be what checks who may enter |
| A header, status or body that CloudFront would refuse is an error that names it, in the function's log | CloudFront's own 502 does not say which one it was |
| What the function did not change goes back as it came | CloudFront may add fields that this crate does not know |
| Each answer carries the number of its event | No answer can reach another person's request |
| `request.ask(&router)` refuses a body that CloudFront cut, and a field that could end its line | The app would take half a body for a whole one |

Your program's output carries the answers, so write to the log with `eprintln!`.

The tests send events in the form that AWS documents, also through Node.js and the real `index.mjs`. **It has not run on the real service yet.** Not here: choosing a bucket as another origin (`send_to` takes a server), and the deploy file.

## Limits

| Limit | Meaning |
|---|---|
| A request body has at most 1 MiB, the limit of `server` | On Azure without forwarding, that is the whole JSON event |
| An answer made from an event has at most 6 MiB | A larger one is a 500, except on Lambda |
| On Lambda those 6 MiB are the whole JSON answer, headers included | Base64 makes a body that is not UTF-8 a third longer, so it has at most about 4.5 MiB. A larger answer goes to the invocation's `error` path |
| At the edge an answer has at most 40 KB near the person and 1 MB near the origin, headers included | CloudFront takes no more |
| A batch of CloudEvents is refused | Set the trigger to send one event per request |
| JSON data inside a JSON CloudEvent is written anew, its numbers as 64-bit floats | A whole number over 2^53 can change; events with their attributes in headers keep every byte |
| No loop acts on the platform's stop signal | A call that runs at that moment is cut |

Cloudflare Workers run wasm, not a native binary. A stack app can run there once the wasm build in [`ui-web`](../ui-web/README.md) can host it.

## Tests

```sh
stack/test.sh serverless
```
