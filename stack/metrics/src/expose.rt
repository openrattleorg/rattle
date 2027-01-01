//! The text of the Prometheus exposition format, version 0.0.4.
//!
//! Owns: `Registry::render`, `Registry::handler` and the escaping.
//! Never absorbs: who may fetch it.
//! Source: <https://prometheus.io/docs/instrumenting/exposition_formats/>.
//! For each family: a `# HELP` line (backslash and line feed escaped), a
//! `# TYPE` line, then its samples as one group. A label value escapes
//! backslash, double quote and line feed. A counter is an integer, a gauge
//! any float (`NaN`, `+Inf`, `-Inf`). A histogram `x` is `x_bucket` with an
//! `le` label, in increasing order and cumulative, ending in `le="+Inf"`,
//! then `x_sum` and `x_count`, and `x_count` is the `+Inf` bucket. Families
//! come sorted by name, series by label values.

use crate::registry::{Cell, Family, Kind, Registry};
use http::response::Response;
use server::{Call, Handler};
use std::fmt::Write;

/// The `Content-Type` of this format.
pub const CONTENT_TYPE: &str = "text/plain; version=0.0.4; charset=utf-8";

pub(crate) fn escape_help(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n")
}

pub(crate) fn escape_value(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

/// A float as Prometheus reads it: whole numbers without `.0` (so `le="1"`).
pub(crate) fn float(x: f64) -> String {
    if x.is_nan() {
        "NaN".into()
    } else if x == f64::INFINITY {
        "+Inf".into()
    } else if x == f64::NEG_INFINITY {
        "-Inf".into()
    } else if x == x.trunc() && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        format!("{x:?}")
    }
}

fn labels(names: &[String], values: &[String]) -> String {
    let mut text = String::new();
    for (name, value) in names.iter().zip(values) {
        text.push(if text.is_empty() { '{' } else { ',' });
        let _ = write!(text, "{name}=\"{}\"", escape_value(value));
    }
    if !text.is_empty() {
        text.push('}');
    }
    text
}

fn write_family(out: &mut String, family: &Family) {
    let kind = match family.kind {
        Kind::Counter => "counter",
        Kind::Gauge => "gauge",
        Kind::Histogram(_) => "histogram",
    };
    let _ = writeln!(out, "# HELP {} {}", family.name, escape_help(&family.help));
    let _ = writeln!(out, "# TYPE {} {kind}", family.name);
    let series = family.series.read().unwrap_or_else(|p| p.into_inner());
    for (values, cell) in series.iter() {
        let name = &family.name;
        let plain = labels(&family.labels, values);
        match cell {
            Cell::Counter(c) => {
                let _ = writeln!(out, "{name}{plain} {}", c.get());
            }
            Cell::Gauge(g) => {
                let _ = writeln!(out, "{name}{plain} {}", float(g.get()));
            }
            Cell::Histogram(h) => {
                let Kind::Histogram(bounds) = &family.kind else { continue };
                let (cumulative, sum) = h.0.read();
                // Only the final label changes from one bucket to the next.
                let (prefix, sep) = match plain.strip_suffix('}') {
                    Some(before) => (before, ","),
                    None => ("{", ""),
                };
                for (i, count) in cumulative.iter().enumerate() {
                    let le = bounds.get(i).map_or_else(|| "+Inf".to_string(), |b| float(*b));
                    let _ = writeln!(out, "{name}_bucket{prefix}{sep}le=\"{le}\"}} {count}");
                }
                let _ = writeln!(out, "{name}_sum{plain} {}", float(sum));
                let _ = writeln!(out, "{name}_count{plain} {}", cumulative.last().copied().unwrap_or(0));
            }
        }
    }
}

impl Registry {
    /// Every metric, as the text a scrape reads. A scrape is not one instant:
    /// each series is read on its own, but a histogram is always consistent
    /// with itself (see `Histogram`: its count is the sum of its buckets).
    pub fn render(&self) -> String {
        let mut out = String::new();
        for family in self.families() {
            write_family(&mut out, &family);
        }
        out
    }

    /// A handler for `GET /metrics`. Do not serve it to the public: see the README.
    pub fn handler(&self) -> Handler {
        let registry = self.clone();
        Box::new(move |_: &Call| {
            match Response::new(200).header("Content-Type", CONTENT_TYPE) {
                Ok(mut response) => {
                    response.body = registry.render().into_bytes();
                    response
                }
                Err(_) => Response::text(500, "internal server error"),
            }
        })
    }
}
