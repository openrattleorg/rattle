//! The metrics and where they are kept.
//!
//! Owns: `Registry`, the three kinds, their labels, and the rules for names.
//! Never absorbs: the text they are written as (`expose`).
//!
//! A metric is updated through its handle with atomic operations only, no
//! lock: `Counter::inc`, `Gauge::add`, `Histogram::observe`. A lock is taken
//! to make a metric and to look a label combination up (`with`), so keep the
//! handle when the labels do not change. A counter stops at `u64::MAX`
//! instead of wrapping: a wrap to zero looks like a restart and loses what
//! was counted, a stop does not. Updates use `Relaxed` ordering: a scrape sees
//! each value whole, but not several values as of one instant.
//!
//! Labels with unbounded values (a path, a user's name) are how a metrics
//! system runs out of memory: one series per value, kept for good. So a
//! family holds at most `MAX_SERIES` series and a value is at most
//! `MAX_LABEL_VALUE` bytes. Past that `with` fails, and the failure is
//! counted in `metrics_refused_series_total`. Label by something the code
//! fixes, such as a route's pattern, never by what a client sends.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, RwLock};

/// The most series one metric name may have.
pub const MAX_SERIES: usize = 1000;
/// The longest label value, in bytes.
pub const MAX_LABEL_VALUE: usize = 128;

const REFUSED: &str = "metrics_refused_series_total";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// Not `[a-zA-Z_:][a-zA-Z0-9_:]*`.
    BadName(String),
    /// Not `[a-zA-Z_][a-zA-Z0-9_]*`, starts with `__`, is `le` on a histogram, or is given twice.
    BadLabel(String),
    EmptyHelp(String),
    /// The name, or one of the sample names it writes, is taken.
    Taken(String),
    /// Bounds must be finite and strictly increasing; `+Inf` is always there.
    BadBuckets(String),
    /// `with` was given another number of values than the metric has labels.
    LabelCount { want: usize, got: usize },
    ValueTooLong(String),
    /// The family already holds `MAX_SERIES` series.
    TooManySeries(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::BadName(n) => write!(f, "{n:?} is not a metric name"),
            Error::BadLabel(n) => write!(f, "{n:?} is not allowed as a label name"),
            Error::EmptyHelp(n) => write!(f, "{n} has no help text"),
            Error::Taken(n) => write!(f, "{n} is already a metric"),
            Error::BadBuckets(n) => write!(f, "{n} has buckets that are not finite and increasing"),
            Error::LabelCount { want, got } => write!(f, "{got} label values for {want} labels"),
            Error::ValueTooLong(n) => write!(f, "a value for {n} is over {MAX_LABEL_VALUE} bytes"),
            Error::TooManySeries(n) => write!(f, "{n} already has {MAX_SERIES} series"),
        }
    }
}

impl std::error::Error for Error {}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn saturating_add(cell: &AtomicU64, n: u64) {
    let _ = cell.try_update(Ordering::Relaxed, Ordering::Relaxed, |v| Some(v.saturating_add(n)));
}

fn add_float(cell: &AtomicU64, x: f64) {
    let _ = cell.try_update(Ordering::Relaxed, Ordering::Relaxed, |bits| Some((f64::from_bits(bits) + x).to_bits()));
}

#[derive(Clone, Debug)]
pub struct Counter(Arc<AtomicU64>);

impl Counter {
    pub fn inc(&self) {
        self.add(1);
    }
    /// Adds `n`, stopping at `u64::MAX`.
    pub fn add(&self, n: u64) {
        saturating_add(&self.0, n);
    }
    pub fn get(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
}

#[derive(Clone, Debug)]
pub struct Gauge(Arc<AtomicU64>);

impl Gauge {
    pub fn set(&self, x: f64) {
        self.0.store(x.to_bits(), Ordering::Relaxed);
    }
    pub fn add(&self, x: f64) {
        add_float(&self.0, x);
    }
    pub fn inc(&self) {
        self.add(1.0);
    }
    pub fn dec(&self) {
        self.add(-1.0);
    }
    pub fn get(&self) -> f64 {
        f64::from_bits(self.0.load(Ordering::Relaxed))
    }
}

#[derive(Debug)]
pub(crate) struct Hist {
    bounds: Arc<Vec<f64>>,
    /// One per bound, then one for `+Inf`. Each value is in exactly one.
    counts: Vec<AtomicU64>,
    sum: AtomicU64,
}

impl Hist {
    fn new(bounds: Arc<Vec<f64>>) -> Hist {
        let counts = (0..=bounds.len()).map(|_| AtomicU64::new(0)).collect();
        Hist { bounds, counts, sum: AtomicU64::new(0f64.to_bits()) }
    }

    /// The cumulative counts, `+Inf` last (so the last is the count), and the sum.
    pub(crate) fn read(&self) -> (Vec<u64>, f64) {
        let mut total = 0u64;
        let cumulative = self
            .counts
            .iter()
            .map(|c| {
                total = total.saturating_add(c.load(Ordering::Relaxed));
                total
            })
            .collect();
        (cumulative, f64::from_bits(self.sum.load(Ordering::Relaxed)))
    }
}

#[derive(Clone, Debug)]
pub struct Histogram(pub(crate) Arc<Hist>);

impl Histogram {
    /// Counts `x` in the first bucket whose bound is at least `x`. A NaN is
    /// not observed: it has no bucket and would turn the sum into NaN.
    pub fn observe(&self, x: f64) {
        if x.is_nan() {
            return;
        }
        let i = self.0.bounds.partition_point(|b| *b < x);
        // `partition_point` is at most `bounds.len()`, and `counts` has one more entry (the `+Inf` bucket).
        if let Some(count) = self.0.counts.get(i) {
            saturating_add(count, 1);
            add_float(&self.0.sum, x);
        }
    }
    /// How many values were observed.
    pub fn count(&self) -> u64 {
        self.0.read().0.last().copied().unwrap_or(0)
    }
    pub fn sum(&self) -> f64 {
        self.0.read().1
    }
}

pub(crate) enum Kind {
    Counter,
    Gauge,
    Histogram(Arc<Vec<f64>>),
}

#[derive(Clone)]
pub(crate) enum Cell {
    Counter(Counter),
    Gauge(Gauge),
    Histogram(Histogram),
}

pub(crate) struct Family {
    pub(crate) name: String,
    pub(crate) help: String,
    pub(crate) labels: Vec<String>,
    pub(crate) kind: Kind,
    pub(crate) series: RwLock<BTreeMap<Vec<String>, Cell>>,
    max_series: usize,
    refused: Counter,
}

impl Family {
    fn make(&self) -> Cell {
        match &self.kind {
            Kind::Counter => Cell::Counter(Counter(Arc::new(AtomicU64::new(0)))),
            Kind::Gauge => Cell::Gauge(Gauge(Arc::new(AtomicU64::new(0f64.to_bits())))),
            Kind::Histogram(bounds) => Cell::Histogram(Histogram(Arc::new(Hist::new(bounds.clone())))),
        }
    }

    fn cell(&self, values: &[&str]) -> Result<Cell, Error> {
        if values.len() != self.labels.len() {
            return Err(Error::LabelCount { want: self.labels.len(), got: values.len() });
        }
        let refuse = |error| {
            self.refused.inc();
            Err(error)
        };
        if values.iter().any(|v| v.len() > MAX_LABEL_VALUE) {
            return refuse(Error::ValueTooLong(self.name.clone()));
        }
        let key: Vec<String> = values.iter().map(|v| v.to_string()).collect();
        if let Some(cell) = self.series.read().unwrap_or_else(|p| p.into_inner()).get(&key) {
            return Ok(cell.clone());
        }
        let mut series = self.series.write().unwrap_or_else(|p| p.into_inner());
        if let Some(cell) = series.get(&key) {
            return Ok(cell.clone());
        }
        if series.len() >= self.max_series {
            return refuse(Error::TooManySeries(self.name.clone()));
        }
        let cell = self.make();
        series.insert(key, cell.clone());
        Ok(cell)
    }
}

#[derive(Clone)]
pub struct CounterVec(Arc<Family>);
#[derive(Clone)]
pub struct GaugeVec(Arc<Family>);
#[derive(Clone)]
pub struct HistogramVec(Arc<Family>);

impl CounterVec {
    /// The counter for these label values, made on first use.
    pub fn with(&self, values: &[&str]) -> Result<Counter, Error> {
        match self.0.cell(values)? {
            Cell::Counter(c) => Ok(c),
            _ => unreachable!("a counter family holds counters"), // no-panic-ok: the kind of a family is fixed when it is made, and the field is private
        }
    }
}

impl GaugeVec {
    pub fn with(&self, values: &[&str]) -> Result<Gauge, Error> {
        match self.0.cell(values)? {
            Cell::Gauge(g) => Ok(g),
            _ => unreachable!("a gauge family holds gauges"), // no-panic-ok: the kind of a family is fixed when it is made, and the field is private
        }
    }
}

impl HistogramVec {
    pub fn with(&self, values: &[&str]) -> Result<Histogram, Error> {
        match self.0.cell(values)? {
            Cell::Histogram(h) => Ok(h),
            _ => unreachable!("a histogram family holds histograms"), // no-panic-ok: the kind of a family is fixed when it is made, and the field is private
        }
    }
}

struct State {
    families: BTreeMap<String, Arc<Family>>,
    /// Every name a sample may carry, so that two metrics never write the same one.
    taken: BTreeSet<String>,
}

/// All the metrics of a program. Clones share them.
#[derive(Clone)]
pub struct Registry {
    state: Arc<Mutex<State>>,
    max_series: usize,
    refused: Counter,
}

impl Default for Registry {
    fn default() -> Registry {
        Registry::new()
    }
}

fn name_ok(s: &str, colon: bool) -> bool {
    let mut bytes = s.bytes();
    let first = |b: u8| b.is_ascii_alphabetic() || b == b'_' || (colon && b == b':');
    bytes.next().is_some_and(first) && bytes.all(|b| first(b) || b.is_ascii_digit())
}

impl Registry {
    pub fn new() -> Registry {
        Registry::with_max_series(MAX_SERIES)
    }

    /// A registry whose families hold at most `max_series` series each.
    pub fn with_max_series(max_series: usize) -> Registry {
        let refused = Counter(Arc::new(AtomicU64::new(0)));
        let mine = refused.clone();
        let state = State { families: BTreeMap::new(), taken: BTreeSet::new() };
        let registry = Registry { state: Arc::new(Mutex::new(state)), max_series, refused: mine };
        let family = registry
            .family(REFUSED, "Label combinations refused because a metric had too many series.", &[], Kind::Counter)
            .expect("constant name"); // no-panic-ok: REFUSED is a constant that name_ok accepts, so every test that makes a registry shows it
        family.series.write().unwrap_or_else(|p| p.into_inner()).insert(Vec::new(), Cell::Counter(refused));
        registry
    }

    fn family(&self, name: &str, help: &str, labels: &[&str], kind: Kind) -> Result<Arc<Family>, Error> {
        if !name_ok(name, true) {
            return Err(Error::BadName(name.to_string()));
        }
        if help.is_empty() {
            return Err(Error::EmptyHelp(name.to_string()));
        }
        let histogram = matches!(kind, Kind::Histogram(_));
        for (i, label) in labels.iter().enumerate() {
            let bad = !name_ok(label, false)
                || label.starts_with("__")
                || (histogram && *label == "le")
                || labels.iter().take(i).any(|earlier| earlier == label);
            if bad {
                return Err(Error::BadLabel(label.to_string()));
            }
        }
        if let Kind::Histogram(bounds) = &kind {
            let finite = bounds.iter().all(|b| b.is_finite());
            if !finite || bounds.windows(2).any(|pair| matches!(pair, [low, high] if low >= high)) {
                return Err(Error::BadBuckets(name.to_string()));
            }
        }
        let names: Vec<String> = if histogram {
            ["", "_bucket", "_sum", "_count"].iter().map(|s| format!("{name}{s}")).collect()
        } else {
            vec![name.to_string()]
        };
        let mut state = lock(&self.state);
        if let Some(taken) = names.iter().find(|n| state.taken.contains(*n)) {
            return Err(Error::Taken(taken.clone()));
        }
        state.taken.extend(names);
        let family = Arc::new(Family {
            name: name.to_string(),
            help: help.to_string(),
            labels: labels.iter().map(|l| l.to_string()).collect(),
            kind,
            series: RwLock::new(BTreeMap::new()),
            max_series: self.max_series,
            refused: self.refused.clone(),
        });
        state.families.insert(name.to_string(), family.clone());
        Ok(family)
    }

    /// A counter without labels. Name it `..._total`, as Prometheus advises.
    pub fn counter(&self, name: &str, help: &str) -> Result<Counter, Error> {
        self.counter_vec(name, help, &[])?.with(&[])
    }

    pub fn counter_vec(&self, name: &str, help: &str, labels: &[&str]) -> Result<CounterVec, Error> {
        self.family(name, help, labels, Kind::Counter).map(CounterVec)
    }

    pub fn gauge(&self, name: &str, help: &str) -> Result<Gauge, Error> {
        self.gauge_vec(name, help, &[])?.with(&[])
    }

    pub fn gauge_vec(&self, name: &str, help: &str, labels: &[&str]) -> Result<GaugeVec, Error> {
        self.family(name, help, labels, Kind::Gauge).map(GaugeVec)
    }

    /// `bounds` are the upper bounds of the buckets, finite and increasing;
    /// the bucket for `+Inf` is added.
    pub fn histogram(&self, name: &str, help: &str, bounds: &[f64]) -> Result<Histogram, Error> {
        self.histogram_vec(name, help, &[], bounds)?.with(&[])
    }

    pub fn histogram_vec(&self, name: &str, help: &str, labels: &[&str], bounds: &[f64]) -> Result<HistogramVec, Error> {
        self.family(name, help, labels, Kind::Histogram(Arc::new(bounds.to_vec()))).map(HistogramVec)
    }

    /// How many label combinations were refused, see `MAX_SERIES`.
    pub fn refused_series(&self) -> u64 {
        self.refused.get()
    }

    /// The families, by name.
    pub(crate) fn families(&self) -> Vec<Arc<Family>> {
        lock(&self.state).families.values().cloned().collect()
    }
}
