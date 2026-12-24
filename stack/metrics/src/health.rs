//! Health: is the program alive, and is it ready for traffic.
//!
//! Owns: `Health`, its checks, the `Shutdown` switch and the two routes.
//! Never absorbs: what a check looks at; a check is the caller's function.
//! Two questions, two answers. Alive (`/livez`): is the process working,
//! so that restarting it would not be better; ready (`/readyz`): should it
//! be sent traffic now. Each is 200 when all its checks pass, else 503, and
//! the body says `ok` or `failing`, then a line per check: `ok NAME` or
//! `fail NAME: REASON`. No checks means 200.
//!
//! A check returns `Ok(())` or `Err(reason)`. Each runs on a thread of its
//! own, all together, and the answer waits at most `timeout` (2 s) for all
//! of them. One that is not done by then, or panics, fails alone; the others
//! and the endpoint are not affected. Rust cannot stop a thread, so a check
//! that never returns keeps its thread for good, but it is started only once:
//! while it runs, every request waits for that same run and fails with it.
//! So a hung check costs one thread, not one per probe. Keep checks short.
//!
//! Shutdown: call `Shutdown::begin` first when the program is asked to stop.
//! From then on ready is 503 at once (its checks are not run) so a load
//! balancer stops sending traffic, and alive stays 200, so nothing restarts
//! the program while it finishes its requests. Stop the listener later.

use http::response::Response;
use http::router::Router;
use server::{Call, Handler};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How long an answer waits for its checks, unless `Health::timeout` says otherwise.
pub const TIMEOUT: Duration = Duration::from_secs(2);
/// Longest reason written for a failed check, in characters.
const MAX_REASON: usize = 200;

type Outcome = Result<(), String>;
type Func = Arc<dyn Fn() -> Outcome + Send + Sync>;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The switch that turns ready to 503. Clones share it.
#[derive(Clone, Debug, Default)]
pub struct Shutdown(Arc<AtomicBool>);

impl Shutdown {
    pub fn begin(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    pub fn has_begun(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

struct Run {
    outcome: Mutex<Option<Outcome>>,
    done: Condvar,
}

struct Check {
    name: String,
    func: Func,
    /// The latest run, finished or not.
    current: Mutex<Option<Arc<Run>>>,
}

impl Check {
    /// Starts a run, unless one is still going: then that one is joined.
    fn start(&self) -> Arc<Run> {
        let mut current = lock(&self.current);
        if let Some(run) = current.as_ref().filter(|r| lock(&r.outcome).is_none()) {
            return run.clone();
        }
        let run = Arc::new(Run { outcome: Mutex::new(None), done: Condvar::new() });
        let (func, mine) = (self.func.clone(), run.clone());
        let spawned = std::thread::Builder::new().name(format!("check {}", plain(&self.name))).spawn(move || {
            let outcome = match catch_unwind(AssertUnwindSafe(|| func())) {
                Ok(outcome) => outcome,
                Err(_) => Err("panicked".to_string()),
            };
            *lock(&mine.outcome) = Some(outcome);
            mine.done.notify_all();
        });
        if spawned.is_err() {
            *lock(&run.outcome) = Some(Err("could not start a thread".to_string()));
        }
        *current = Some(run.clone());
        run
    }
}

fn wait(run: &Run, deadline: Option<Instant>) -> Outcome {
    let mut outcome = lock(&run.outcome);
    loop {
        if let Some(done) = outcome.as_ref() {
            return done.clone();
        }
        match deadline {
            Some(deadline) => {
                let now = Instant::now();
                if now >= deadline {
                    return Err("timed out".to_string());
                }
                outcome = run.done.wait_timeout(outcome, deadline - now).unwrap_or_else(|p| p.into_inner()).0;
            }
            None => {
                outcome = run.done.wait(outcome).unwrap_or_else(|p| p.into_inner());
            }
        }
    }
}

fn plain(reason: &str) -> String {
    reason.chars().map(|c| if c.is_control() { ' ' } else { c }).take(MAX_REASON).collect()
}

/// What the checks said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub ok: bool,
    /// Each check, in the order it was added.
    pub checks: Vec<(String, Outcome)>,
}

impl Report {
    /// 200 or 503, `Cache-Control: no-store`, the lines described above.
    pub fn response(&self) -> Response {
        let mut body = String::from(if self.ok { "ok\n" } else { "failing\n" });
        for (name, outcome) in &self.checks {
            match outcome {
                Ok(()) => body.push_str(&format!("ok {}\n", plain(name))),
                Err(reason) => body.push_str(&format!("fail {}: {}\n", plain(name), plain(reason))),
            }
        }
        let response = Response::text(if self.ok { 200 } else { 503 }, &body);
        response.header("Cache-Control", "no-store").unwrap_or_else(|_| Response::text(500, "internal server error"))
    }
}

pub struct Health {
    live: Vec<Check>,
    ready: Vec<Check>,
    shutdown: Shutdown,
    timeout: Duration,
}

impl Default for Health {
    fn default() -> Health {
        Health::new()
    }
}

impl Health {
    pub fn new() -> Health {
        Health { live: Vec::new(), ready: Vec::new(), shutdown: Shutdown::default(), timeout: TIMEOUT }
    }

    /// Sets the maximum wait for checks. If the deadline cannot be represented,
    /// checks wait without a deadline instead of panicking.
    pub fn timeout(mut self, timeout: Duration) -> Health {
        self.timeout = timeout;
        self
    }

    fn check(name: &str, func: impl Fn() -> Outcome + Send + Sync + 'static) -> Check {
        Check { name: name.to_string(), func: Arc::new(func), current: Mutex::new(None) }
    }

    /// A check for alive: is this process itself working?
    pub fn live_check(mut self, name: &str, func: impl Fn() -> Outcome + Send + Sync + 'static) -> Health {
        self.live.push(Health::check(name, func));
        self
    }

    /// A check for ready: can this program serve now (a database it needs answers)?
    pub fn ready_check(mut self, name: &str, func: impl Fn() -> Outcome + Send + Sync + 'static) -> Health {
        self.ready.push(Health::check(name, func));
        self
    }

    /// The switch for an orderly shutdown; take it before `routes`.
    pub fn shutdown(&self) -> Shutdown {
        self.shutdown.clone()
    }

    fn run(&self, checks: &[Check]) -> Report {
        let deadline = Instant::now().checked_add(self.timeout);
        let runs: Vec<Arc<Run>> = checks.iter().map(Check::start).collect();
        let results: Vec<(String, Outcome)> =
            checks.iter().zip(&runs).map(|(c, run)| (c.name.clone(), wait(run, deadline))).collect();
        Report { ok: results.iter().all(|(_, o)| o.is_ok()), checks: results }
    }

    pub fn alive(&self) -> Report {
        self.run(&self.live)
    }

    pub fn ready(&self) -> Report {
        if self.shutdown.has_begun() {
            return Report { ok: false, checks: vec![("shutdown".to_string(), Err("shutting down".to_string()))] };
        }
        self.run(&self.ready)
    }

    /// Adds `GET /livez` and `GET /readyz`.
    pub fn routes(self, router: Router<Handler>) -> Router<Handler> {
        let health = Arc::new(self);
        let live = health.clone();
        router
            .route("GET", "/livez", Box::new(move |_: &Call| live.alive().response()) as Handler)
            .route("GET", "/readyz", Box::new(move |_: &Call| health.ready().response()) as Handler)
    }
}
