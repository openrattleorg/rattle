//! Window size and media query signals, with no platform call.
//!
//! Owns: `Window`, the window's size and the media features the renderer
//! reports, and the signals a component reads: one for the window's size and
//! one for each query it `watch`es. Never absorbs: any platform or browser
//! call. The renderer reports the window's size and each preference it can
//! read, and a test reports them the same way. Until the renderer reports a
//! preference, a query uses its CSS initial value: a light color scheme and no
//! reduced motion.
//!
//! The properties it keeps, tested in `tests/window.rs`: a report wakes only
//! the readers of a signal whose value changed, each once, in the order they
//! first read it; reporting the same value again wakes no one; a query's
//! readers are woken only when that query starts or stops matching; a reader
//! of several signals is woken once; `unsubscribe` forgets a reader in both
//! the size and the query signals; and a signal of another window reads
//! nothing.

use crate::observe::Size;
use crate::signals::{Reader, Signal, Signals};
use std::collections::BTreeMap;

/// The `prefers-color-scheme` values a query can ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorScheme {
    Light,
    Dark,
}

/// The values a media query is evaluated against: the window's size and the
/// user's preferences.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Environment {
    /// The window's size, in the renderer's units (CSS pixels on the web,
    /// points on native), as for an element's `Size`.
    pub size: Size,
    /// The preferred color scheme.
    pub color_scheme: ColorScheme,
    /// Whether the user asked for reduced motion.
    pub reduced_motion: bool,
}

/// One condition of a media query. A query matches when every one of its
/// conditions holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Condition {
    /// The window is at least this wide (`min-width`).
    MinWidth(f64),
    /// The window is at most this wide (`max-width`).
    MaxWidth(f64),
    /// The window is at least this high (`min-height`).
    MinHeight(f64),
    /// The window is at most this high (`max-height`).
    MaxHeight(f64),
    /// The preferred color scheme (`prefers-color-scheme`).
    ColorScheme(ColorScheme),
    /// The reduced-motion preference (`prefers-reduced-motion`): `true`
    /// asks for reduced motion.
    ReducedMotion(bool),
}

/// A media query: every condition must hold for it to match. A query is built
/// as a value; reading one from CSS text is the renderer's job, and so is
/// reporting the features a query does not cover here.
#[derive(Clone, Debug, PartialEq)]
pub struct Query {
    conditions: Vec<Condition>,
}

impl Query {
    /// A query that matches when every `condition` holds. An empty query
    /// matches whatever the environment.
    pub fn all(conditions: impl IntoIterator<Item = Condition>) -> Query {
        Query { conditions: conditions.into_iter().collect() }
    }

    /// Whether every condition holds in `env`, each threshold included on both
    /// sides: `min-width` matches at and above its value, `max-width` at and
    /// below it.
    pub fn matches(&self, env: &Environment) -> bool {
        self.conditions.iter().all(|condition| match condition {
            Condition::MinWidth(width) => env.size.width >= *width,
            Condition::MaxWidth(width) => env.size.width <= *width,
            Condition::MinHeight(height) => env.size.height >= *height,
            Condition::MaxHeight(height) => env.size.height <= *height,
            Condition::ColorScheme(scheme) => env.color_scheme == *scheme,
            Condition::ReducedMotion(reduce) => env.reduced_motion == *reduce,
        })
    }
}

/// The window's size and media features, and the signals a component reads.
///
/// Keep one `Window` where the renderer can reach it. Read the size with
/// `read_size` and each query's match with `read_query`; between renders, hand
/// the woken readers on with `take_woken`, as `Selector` does, and call
/// `unsubscribe` for every reader that leaves. The renderer calls `report`
/// for a complete environment, or `resize`, `color_scheme` and `reduced_motion`
/// for individual changes; nothing polls.
pub struct Window {
    env: Environment,
    sizes: Signals<Size>,
    size_signal: Signal,
    queries: Signals<bool>,
    watched: BTreeMap<Signal, Query>,
}

impl Window {
    /// A window whose size is `size`. The preferences start at their CSS
    /// initial values until the renderer reports them.
    pub fn new(size: Size) -> Window {
        let mut sizes = Signals::new();
        let size_signal = sizes.create(size);
        Window {
            env: Environment { size, color_scheme: ColorScheme::Light, reduced_motion: false },
            sizes,
            size_signal,
            queries: Signals::new(),
            watched: BTreeMap::new(),
        }
    }

    /// The environment the queries are evaluated against.
    pub fn environment(&self) -> Environment {
        self.env
    }

    /// The window's size, and `reader` is woken when the size changes. Read
    /// again after each wake to stay subscribed.
    pub fn read_size(&mut self, reader: Reader) -> Size {
        *self.sizes.read(self.size_signal, reader).expect("the window's own size signal is live")
    }

    /// The window's size, without subscribing.
    pub fn peek_size(&self) -> Size {
        *self.sizes.peek(self.size_signal).expect("the window's own size signal is live")
    }

    /// Reports the size and preferences together. Watched queries see only
    /// the complete report, never a new size with the old preferences.
    pub fn report(&mut self, env: Environment) {
        if env == self.env {
            return;
        }
        if env.size != self.env.size {
            // The signal is live: it belongs to this window and is never dropped.
            let _ = self.sizes.set(self.size_signal, env.size);
        }
        self.env = env;
        self.reevaluate();
    }

    /// The renderer reports the window's new size. Readers of the size signal
    /// are woken when it changed, and every watched query is re-evaluated.
    pub fn resize(&mut self, size: Size) {
        self.report(Environment { size, ..self.env });
    }

    /// The renderer reports the preferred color scheme. Watched queries are
    /// re-evaluated; their readers are woken only when a result changed.
    pub fn color_scheme(&mut self, scheme: ColorScheme) {
        if scheme == self.env.color_scheme {
            return;
        }
        self.env.color_scheme = scheme;
        self.reevaluate();
    }

    /// The renderer reports the reduced-motion preference. Watched queries are
    /// re-evaluated; their readers are woken only when a result changed.
    pub fn reduced_motion(&mut self, reduce: bool) {
        if reduce == self.env.reduced_motion {
            return;
        }
        self.env.reduced_motion = reduce;
        self.reevaluate();
    }

    /// Watches `query`: returns the signal that holds whether it matches. Read
    /// it with `read_query` to subscribe; its readers are woken when the query
    /// starts or stops matching.
    pub fn watch(&mut self, query: Query) -> Signal {
        let matches = query.matches(&self.env);
        let signal = self.queries.create(matches);
        self.watched.insert(signal, query);
        signal
    }

    /// Whether the watched query `signal` matches, and `reader` is woken when
    /// that changes. Read again after each wake to stay subscribed. `None`
    /// when the signal belongs to another window.
    pub fn read_query(&mut self, signal: Signal, reader: Reader) -> Option<bool> {
        self.queries.read(signal, reader).copied()
    }

    /// Whether the watched query `signal` matches, without subscribing.
    pub fn peek_query(&self, signal: Signal) -> Option<bool> {
        self.queries.peek(signal).copied()
    }

    /// Forgets every subscription of `reader`, in the size and the query
    /// signals, as when a component goes away.
    pub fn unsubscribe(&mut self, reader: Reader) {
        self.sizes.unsubscribe(reader);
        self.queries.unsubscribe(reader);
    }

    /// The readers woken since the last call, each once: the size readers
    /// first, then the query readers, each in the order they were first
    /// woken.
    pub fn take_woken(&mut self) -> Vec<Reader> {
        let mut woken = self.sizes.take_woken();
        for reader in self.queries.take_woken() {
            if !woken.contains(&reader) {
                woken.push(reader);
            }
        }
        woken
    }

    fn reevaluate(&mut self) {
        for (&signal, query) in &self.watched {
            let matches = query.matches(&self.env);
            if self.queries.peek(signal) != Some(&matches) {
                // The signal is live: it was made by `watch` and never dropped.
                let _ = self.queries.set(signal, matches);
            }
        }
    }
}
