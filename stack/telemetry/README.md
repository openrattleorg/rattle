# telemetry

Sends an app's logs, request spans and metrics to a collector or to a cloud's
monitoring, with the OpenTelemetry protocol: OTLP over HTTP, in its JSON form
([#1428](https://github.com/openrattleorg/rattle/issues/1428)). It was written by version
1.12.0 of the [OTLP specification](https://opentelemetry.io/docs/specs/otlp/).

## Read this first

This is plain Rust, **tested and not proved**, and it has had **no outside
review**. It was **never run against a real collector or cloud**: the tests
have a small one of their own, over plain http on the same machine.

```rust
let registry = Registry::new();
let mut settings = Settings::new("https://collector.example:4318", "shop");
settings.roots = Some(roots); // as for `client`
settings.sign = Arc::new(|_url, _body| vec![("Authorization".into(), format!("Bearer {}", token()))]);
let exporter = Exporter::start(settings, &registry)?;

// The log goes to stderr as before, and a copy to the service.
let logger = Logger::new(Sink::new(exporter.copy(std::io::stderr())), Level::Info);
// ... the app runs, with `log::Requests` and `metrics::Instrument` as before ...
exporter.shutdown(Duration::from_secs(5));
```

## What is sent

| Kind | From |
|---|---|
| Logs | Each line of the `log` crate: time, level, message and fields, with its trace. What `log` hides stays hidden. A number is always sent as a double |
| Spans | The line that `log::Requests` writes for each request: method, route pattern, status and duration |
| Metrics | Everything in the `metrics` registry, at each interval. Values count from the start of the app |

## The properties it keeps

Tested in `src/tests.rt`:

- **The app never waits for the network.** A line goes into a queue, and one
  thread sends. If the service hangs, writing thousands of lines is as fast as
  before.
- **The queue has a limit:** 8192 lines or 8 MiB, and 64 KiB for one line.
  What does not fit, or does not arrive, is counted in
  `telemetry_dropped_total`, by `kind`, which `/metrics` shows too.
- A request that fails for now (no answer, or 408, 429, 502, 503 or 504) is
  tried five times, with a wait that doubles from one second to at most 30,
  less a random part of up to a half. Any other refusal is final, and so is an
  answer of more than 4 MiB. Metrics are tried once, since the next report has
  the same counts.
- **If the service asks for a time** (`Retry-After`, in seconds or as a date),
  nothing of any kind is sent before it, for at most an hour. Lines wait in the
  queue meanwhile. Only `shutdown` does not wait: what was never tried goes
  out once, and a further try that waits is given up.
- A request ends after `Settings::timeout`, ten seconds if you set nothing.
- What the service took only in part is counted by the number it gives, and is
  not sent again. Its text is not shown anywhere.
- Nothing that `sign` returns is printed, also when it cannot be sent.
- Data leaves this machine over https only.

## Limits

- **Only the JSON form.** For a service that takes only the binary form, or a
  login that `sign` cannot make, put an OpenTelemetry collector between.
  `sign` gets the URL and the body, so it can sign for AWS with
  `object_store::sigv4`, or add a token for another cloud.
- One span for each request. No spans inside a handler, and the `sampled` bit
  of a caller is not looked at: each request is sent.
- If an answer is lost on its way back, the next try sends the same lines
  again.
- Lines are kept in memory only: a crash loses those of the last interval,
  which the log's first place still has.
- One exporter for each registry, one TLS connection for each request.
