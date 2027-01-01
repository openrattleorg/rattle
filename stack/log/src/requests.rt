//! One line for each request a handler answers.
//!
//! Owns: `Requests`, which wraps a `server` handler, and `Ctx`, what the
//! handler gets beside the call.
//! Never absorbs: the router or the server, which stay as they are, and the
//! source of random ids, which the caller gives.
//! `http` and `server` are not changed: the route's pattern is known where
//! the route is added, so `route` and `wrap` take it there (as `metrics`
//! does), and the handler the router calls is the wrapper. The handler is a
//! function of the call and a `Ctx`: its `logger` is the caller's logger with
//! the request id in every line, so the lines a handler writes can be found
//! with the line of its request.
//! The line is `request` with `method`, `route`, `status` and `duration_ms`.
//! The route is the pattern (`/users/:id`), never the path: a path may hold
//! a name or a token, and a client chooses it. The line is `error` for a 5xx
//! status and `info` for the rest. A panic is logged as 500 and goes on, so
//! the server answers 500 as before. The time is that of the handler, up to
//! the point where it returns its response; a streamed body is sent after,
//! and is not in it. A request that matches no route (404, 405) or is refused
//! before routing never reaches a handler and is not logged here.
//! Every line of the handler and the request line also carry `trace_id` and
//! `span_id` (see `trace`), and the request line `parent_id` when the request
//! came with a valid `traceparent`.
//! The request id is made here from `IdSource` (the caller's randomness: this
//! stack has none yet). An `X-Request-Id` that a client sends is not taken:
//! it is the client's text, and would be in every line.

use crate::field::field;
use crate::logger::Logger;
use crate::trace::Span;
use crate::Level;
use http::response::Response;
use http::router::Router;
use server::{Call, Handler};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::Arc;
use std::time::Instant;

/// Where random bytes come from. Any `Fn(&mut [u8])` is one. Ids need to be
/// different from each other, not secret.
pub trait IdSource: Send + Sync {
    fn fill(&self, bytes: &mut [u8]);
}

impl<F: Fn(&mut [u8]) + Send + Sync> IdSource for F {
    fn fill(&self, bytes: &mut [u8]) {
        self(bytes)
    }
}

/// What a wrapped handler is given beside the call.
pub struct Ctx {
    /// Its lines carry `request_id`.
    pub logger: Logger,
    /// 16 lowercase hex digits.
    pub request_id: String,
    /// This request's place in a trace; its ids are in every line of `logger`.
    /// `span.traceparent()` is the header for a request that the handler makes.
    pub span: Span,
}

/// A handler that wants a `Ctx`.
pub type Routed = Box<dyn Fn(&Call, &Ctx) -> Response + Send + Sync>;

#[derive(Clone)]
pub struct Requests {
    logger: Logger,
    ids: Arc<dyn IdSource>,
}

impl Requests {
    pub fn new(logger: Logger, ids: impl IdSource + 'static) -> Requests {
        Requests { logger, ids: Arc::new(ids) }
    }

    /// `handler`, logged as route `pattern`.
    pub fn wrap(&self, pattern: &str, handler: Routed) -> Handler {
        let (me, pattern) = (self.clone(), pattern.to_string());
        Box::new(move |call: &Call| {
            let mut bytes = [0u8; 8];
            me.ids.fill(&mut bytes);
            let request_id = hex(&bytes);
            let span = Span::begin(call.request, &*me.ids);
            let logger = me.logger.with(vec![
                field("request_id", request_id.as_str()),
                field("trace_id", hex(&span.trace_id)),
                field("span_id", hex(&span.span_id)),
            ]);
            let ctx = Ctx { logger, request_id, span };
            let start = Instant::now();
            let result = catch_unwind(AssertUnwindSafe(|| handler(call, &ctx)));
            let status = result.as_ref().map_or(500, |response| response.status);
            let level = if status >= 500 { Level::Error } else { Level::Info };
            let milliseconds = start.elapsed().as_secs_f64() * 1000.0;
            ctx.logger.log(level, "request", || {
                let mut fields = vec![
                    field("method", call.request.method.as_str()),
                    field("route", pattern.as_str()),
                    field("status", u32::from(status)),
                    field("duration_ms", milliseconds),
                ];
                fields.extend(span.parent_id.map(|parent| field("parent_id", hex(&parent))));
                fields
            });
            result.unwrap_or_else(|panic| resume_unwind(panic))
        })
    }

    /// `router.route(method, pattern, ...)` with the handler wrapped.
    pub fn route(&self, router: Router<Handler>, method: &str, pattern: &str, handler: Routed) -> Router<Handler> {
        router.route(method, pattern, self.wrap(pattern, handler))
    }
}

/// The bytes as lower case hex digits, written into one string.
pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(2 * bytes.len());
    for &byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    out
}
