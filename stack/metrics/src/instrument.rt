//! Counting and timing requests.
//!
//! Owns: `Instrument`, which wraps a `server` handler.
//! Never absorbs: the router or the server, which stay as they are.
//! `http` and `server` are not changed: the route's pattern is known where
//! the route is added, so `route` and `wrap` take it there, and the handler
//! the router calls is the wrapper. It writes `http_requests_total` and
//! `http_request_duration_seconds`, both by `method`, `route` and `status`.
//! The route is the pattern (`/users/:id`), never the path, so the number of
//! series is the number of routes times a few statuses, whatever clients send.
//! The time is that of the handler, up to the point where it returns its
//! response; a streamed body is sent after, and is not in it. A request that
//! matches no route (404, 405) or is refused before routing never reaches a
//! handler and is not counted here. A handler that panics is counted as 500
//! and the panic goes on, so the server answers 500 as before.

use crate::registry::{CounterVec, Error, HistogramVec, Registry};
use http::router::Router;
use server::{Call, Handler};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::time::Instant;

/// Seconds: 5 ms to 10 s, Prometheus's usual spread for a service.
pub const BUCKETS: [f64; 11] = [0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0];

#[derive(Clone)]
pub struct Instrument {
    requests: CounterVec,
    seconds: HistogramVec,
}

impl Instrument {
    /// Makes the two metrics in `registry`; fails if their names are taken.
    pub fn new(registry: &Registry) -> Result<Instrument, Error> {
        let labels = ["method", "route", "status"];
        Ok(Instrument {
            requests: registry.counter_vec("http_requests_total", "Requests answered by a route's handler.", &labels)?,
            seconds: registry.histogram_vec(
                "http_request_duration_seconds",
                "Time a route's handler took to return its response.",
                &labels,
                &BUCKETS,
            )?,
        })
    }

    fn record(&self, method: &str, route: &str, status: u16, seconds: f64) {
        let status = status.to_string();
        let values = [method, route, status.as_str()];
        // A refusal (too many series) is already counted by the registry.
        if let Ok(counter) = self.requests.with(&values) {
            counter.inc();
        }
        if let Ok(histogram) = self.seconds.with(&values) {
            histogram.observe(seconds);
        }
    }

    /// `handler`, counted and timed as route `pattern`.
    pub fn wrap(&self, pattern: &str, handler: Handler) -> Handler {
        let (me, pattern) = (self.clone(), pattern.to_string());
        Box::new(move |call: &Call| {
            let start = Instant::now();
            let result = catch_unwind(AssertUnwindSafe(|| handler(call)));
            let status = result.as_ref().map_or(500, |response| response.status);
            me.record(&call.request.method, &pattern, status, start.elapsed().as_secs_f64());
            result.unwrap_or_else(|panic| resume_unwind(panic))
        })
    }

    /// `router.route(method, pattern, ...)` with the handler wrapped.
    pub fn route(&self, router: Router<Handler>, method: &str, pattern: &str, handler: Handler) -> Router<Handler> {
        router.route(method, pattern, self.wrap(pattern, handler))
    }
}
