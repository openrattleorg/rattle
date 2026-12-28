//! `Pool`: a blocking pool of `Connection`s, so that a request does not pay
//! for a TCP connect and a SCRAM sign-in each time (the sign-in alone
//! hashes with PBKDF2, 4,096 rounds by default). `std::sync::Mutex` and
//! `Condvar`, no thread of its own, no new dependency.
//!
//! ```ignore
//! let pool = Pool::new(&config, &Options::default(), &PoolOptions { max_size: 8, ..PoolOptions::default() })?;
//! let mut db = pool.get()?;                 // waits at most `checkout_timeout`
//! db.query("SELECT 1", &[])?;               // a PooledConnection is a Connection
//! drop(db);                                 // back to the pool
//! ```
//!
//! What the settings mean follows what the three pools that most programs
//! use document (read on 2026-12-21; where their pages say nothing, nothing
//! is taken from them):
//!
//! - r2d2 (docs.rs/r2d2, `Builder`, `ManageConnection`): `max_size` is the
//!   most connections the pool manages; `connection_timeout` is how long
//!   `get` waits before it returns an error; `max_lifetime` closes a
//!   connection that has lived that long, and "a connection that reaches its
//!   maximum lifetime while checked out is closed when returned to the
//!   pool"; `idle_timeout` closes one that has sat idle that long;
//!   `has_broken` is called every time a connection is returned and "if it
//!   returns `true`, the connection will be discarded".
//! - Go `database/sql` (pkg.go.dev/database/sql, `DB`): `SetConnMaxLifetime`
//!   is "the maximum amount of time a connection may be reused" and
//!   "expired connections may be closed lazily before reuse"; the same
//!   for `SetConnMaxIdleTime`; a limit of zero or less turns it off (here
//!   that is `None`, and a zero `Duration` is refused instead).
//! - deadpool (docs.rs/deadpool, `managed`): `Timeouts::wait` is the "timeout
//!   when waiting for a slot to become available"; `Pool::close` makes
//!   "all current and future tasks waiting for Objects return
//!   `PoolError::Closed` immediately".
//!
//! Where this pool differs: r2d2 has a thread that closes old connections
//! and keeps `min_idle` open; this one has no thread, so it closes lazily,
//! as Go does, at the next `get` and at a return, and it opens connections
//! only when `get` needs one. A pool whose connections all sit idle keeps
//! them open until the next `get` or `close`.
//!
//! The properties it keeps, each tested in `tests.rs`:
//!
//! - at most `max_size` connections are open, however many threads ask
//!   (`many_threads_share_a_small_pool_and_never_exceed_it`, with the counts
//!   in `next_step_follows_the_counts_and_opens_only_while_there_is_room`);
//! - `get` waits at most `checkout_timeout` for a connection, a new one's
//!   sign-in included, and then says `PoolError::Timeout` with how long it
//!   waited and the size (`get_waits_at_most_the_checkout_timeout_and_says_so`);
//! - a waiting `get` gets a connection when one is returned
//!   (`a_waiting_get_is_woken_when_a_connection_comes_back`);
//! - a connection returned while it listens is closed, never handed to the
//!   next caller (`a_pool_does_not_reuse_a_connection_that_listens`), also
//!   when the listener was started from a `DO` block
//!   (`a_listen_from_a_do_block_is_seen_when_the_connection_comes_back_to_the_pool`);
//! - a returned connection is used again: one sign-in serves many calls
//!   (`a_returned_connection_is_used_again_with_one_sign_in`);
//! - a connection that saw an I/O error, a timeout, a protocol error or a
//!   fatal server error is closed when it is returned, never handed out again
//!   (`a_connection_that_failed_is_closed_and_never_handed_out_again`,
//!   `on_return_never_keeps_an_unusable_or_busy_connection`);
//! - a connection returned inside a transaction, open or failed, is closed,
//!   not reused and not repaired: the server rolls the transaction back when
//!   the session ends (`a_connection_returned_inside_a_transaction_is_closed_not_reused`);
//! - an idle connection that is too old or has been idle too long is closed
//!   and a new one is opened in its place; a connection past `max_lifetime` is
//!   closed when it is returned
//!   (`an_idle_connection_that_is_too_old_is_closed_and_replaced`,
//!   `a_connection_past_its_lifetime_is_closed_when_it_is_returned`,
//!   `on_return_closes_a_connection_at_its_lifetime`,
//!   `on_idle_closes_by_age_and_by_idle_time_at_the_limit`), and so is one that
//!   sat idle past its lifetime (`an_idle_connection_past_its_lifetime_is_closed_and_replaced`);
//! - the sign-in of a new connection gets only what is left of the checkout time
//!   (`get_as_a_whole_stays_inside_the_checkout_timeout_even_when_sign_in_hangs`);
//! - a failed sign-in gives its place back (`a_failed_sign_in_gives_the_place_back`);
//! - `close` ends the idle sessions, wakes every waiter with `PoolError::Closed`,
//!   refuses later `get`s, and closes the connections that are in use as they
//!   are returned (`close_ends_idle_sessions_refuses_get_and_closes_what_comes_back`,
//!   `close_wakes_a_get_that_is_waiting`);
//! - a socket is never written to while the pool's lock is held, so a slow
//!   peer cannot stop other threads (by construction: connections are
//!   dropped after the lock is released);
//! - settings that cannot work are an error from `Pool::new`, not a panic
//!   (`pool_options_that_cannot_work_are_refused`).
//!
//! `get` hands out waiting threads in no fixed order (`Condvar` is not
//! fair). The pool counts per process, not per server: with several
//! processes, `max_size` times their number must stay under PostgreSQL's
//! `max_connections`.
//!
//! Like the rest of the crate: Rattle's Rust dialect, plain `std`.

use crate::error::Error;
use crate::reuse::{self, Next, PoolOptions};
use crate::{Config, Connection, Options, TxStatus};
use std::collections::VecDeque;
use std::fmt;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Why `get` gave no connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PoolError {
    /// Every connection stayed in use for the whole `checkout_timeout`.
    Timeout { waited: Duration, max_size: usize },
    /// The pool is closed.
    Closed,
    /// A new connection could not be opened (or signed in).
    Connect(Error),
}

impl fmt::Display for PoolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PoolError::Timeout { waited, max_size } => {
                write!(f, "no connection became free in {waited:?}: all {max_size} are in use (raise max_size or checkout_timeout, or return connections sooner)")
            }
            PoolError::Closed => f.write_str("the pool is closed"),
            PoolError::Connect(e) => write!(f, "cannot open a connection for the pool: {e}"),
        }
    }
}

impl std::error::Error for PoolError {}

/// The counts at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    /// Idle and in use and being opened, together.
    pub open: usize,
    /// Waiting to be handed out.
    pub idle: usize,
    pub max_size: usize,
    pub closed: bool,
}

struct Idle {
    conn: Connection,
    born: Instant,
    since: Instant,
}

struct State {
    /// Oldest idle first: `since` never goes down along it.
    idle: VecDeque<Idle>,
    /// `idle.len()` plus the connections in use plus those being opened.
    open: usize,
    closed: bool,
}

struct Shared {
    config: Config,
    options: Options,
    pool: PoolOptions,
    state: Mutex<State>,
    free: Condvar,
}

impl Shared {
    /// The state is only changed in short steps that run no code of the
    /// caller, so a thread that panicked elsewhere left it whole.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A pool of connections to one server. Cloning shares it.
#[derive(Clone)]
pub struct Pool {
    shared: Arc<Shared>,
}

impl fmt::Debug for Pool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pool").field("config", &self.shared.config).field("stats", &self.stats()).finish()
    }
}

impl Pool {
    /// Makes a pool. It opens nothing yet: connections are opened by `get`
    /// when it needs one. `options` are those of each `Connection`.
    pub fn new(config: &Config, options: &Options, pool: &PoolOptions) -> Result<Pool, Error> {
        pool.check()?;
        let state = State { idle: VecDeque::new(), open: 0, closed: false };
        let shared = Shared { config: config.clone(), options: *options, pool: *pool, state: Mutex::new(state), free: Condvar::new() };
        Ok(Pool { shared: Arc::new(shared) })
    }

    /// A connection, waiting at most `checkout_timeout` for one. It goes
    /// back to the pool when the guard is dropped.
    pub fn get(&self) -> Result<PooledConnection, PoolError> {
        let shared = &*self.shared;
        let start = Instant::now();
        let deadline = start + shared.pool.checkout_timeout; // checked in `PoolOptions::check`
        // Connections to close. They are dropped only with the lock released:
        // closing one writes to its socket.
        let mut doomed: Vec<Connection> = Vec::new();
        let mut state = shared.lock();
        loop {
            if !doomed.is_empty() {
                drop(state);
                doomed.clear();
                state = shared.lock();
            }
            let now = Instant::now();
            while let Some(oldest) = state.idle.front() {
                if reuse::on_idle(&shared.pool, oldest.born, oldest.since, now).is_none() {
                    break;
                }
                if let Some(old) = state.idle.pop_front() {
                    state.open -= 1;
                    doomed.push(old.conn);
                }
            }
            if !doomed.is_empty() {
                continue;
            }
            match reuse::next_step(state.closed, state.idle.len(), state.open, shared.pool.max_size) {
                Next::Closed => return Err(PoolError::Closed),
                Next::Reuse => {
                    let Some(entry) = state.idle.pop_back() else { continue };
                    if entry.conn.is_listening() {
                        state.open -= 1;
                        doomed.push(entry.conn);
                        continue;
                    }
                    if reuse::on_idle(&shared.pool, entry.born, entry.since, now).is_some() {
                        state.open -= 1;
                        doomed.push(entry.conn);
                        continue;
                    }
                    return Ok(PooledConnection { conn: Some(entry.conn), born: entry.born, shared: self.shared.clone() });
                }
                Next::Create => {
                    state.open += 1;
                    drop(state);
                    return self.open_one(deadline, start);
                }
                Next::Wait => {
                    let left = deadline.saturating_duration_since(now);
                    if left.is_zero() {
                        return Err(PoolError::Timeout { waited: now.saturating_duration_since(start), max_size: shared.pool.max_size });
                    }
                    state = shared.free.wait_timeout(state, left).unwrap_or_else(PoisonError::into_inner).0;
                }
            }
        }
    }

    /// Opens the connection for a place that `get` has counted already. The
    /// sign-in gets what is left of the checkout time, so that `get` as a
    /// whole stays inside it.
    fn open_one(&self, deadline: Instant, start: Instant) -> Result<PooledConnection, PoolError> {
        let shared = &*self.shared;
        let left = deadline.saturating_duration_since(Instant::now());
        let result = if left.is_zero() {
            Err(PoolError::Timeout { waited: start.elapsed(), max_size: shared.pool.max_size })
        } else {
            let options = Options { connect_timeout: shared.options.connect_timeout.min(left), ..shared.options };
            Connection::connect(&shared.config, &options).map_err(PoolError::Connect)
        };
        match result {
            Ok(conn) => Ok(PooledConnection { conn: Some(conn), born: Instant::now(), shared: self.shared.clone() }),
            Err(e) => {
                shared.lock().open -= 1;
                shared.free.notify_one();
                Err(e)
            }
        }
    }

    /// Closes the pool: the idle sessions end, everyone waiting in `get`
    /// gets `PoolError::Closed`, later `get`s say the same, and a connection
    /// that is in use is closed when it is returned. Calling it again does nothing.
    pub fn close(&self) {
        let shared = &*self.shared;
        let mut state = shared.lock();
        state.closed = true;
        let idle: Vec<Idle> = state.idle.drain(..).collect();
        state.open -= idle.len();
        drop(state);
        shared.free.notify_all();
        drop(idle);
    }

    pub fn stats(&self) -> Stats {
        let state = self.shared.lock();
        Stats { open: state.open, idle: state.idle.len(), max_size: self.shared.pool.max_size, closed: state.closed }
    }
}

/// A connection on loan. It is a `Connection` (`Deref`), and goes back to
/// the pool when dropped, unless the pool closes it (see the module doc).
pub struct PooledConnection {
    conn: Option<Connection>,
    born: Instant,
    shared: Arc<Shared>,
}

impl fmt::Debug for PooledConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PooledConnection").field("born", &self.born).finish_non_exhaustive()
    }
}

impl Deref for PooledConnection {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        // `conn` is `None` only inside `drop`.
        self.conn.as_ref().expect("a PooledConnection has its connection until it is dropped")
    }
}

impl DerefMut for PooledConnection {
    fn deref_mut(&mut self) -> &mut Connection {
        self.conn.as_mut().expect("a PooledConnection has its connection until it is dropped")
    }
}

impl Drop for PooledConnection {
    fn drop(&mut self) {
        let Some(mut conn) = self.conn.take() else { return };
        // A query can LISTEN through a DO block, a function or a trigger:
        // ask the server before the connection may go back to the pool.
        if conn.is_usable() && conn.tx_status() == TxStatus::Idle && !conn.is_listening() && conn.listening_may_have_changed() {
            conn.refresh_listening();
        }
        conn.drop_notifications();
        let shared = &*self.shared;
        let mut state = shared.lock();
        let now = Instant::now();
        let doomed = if conn.is_listening() {
            state.open -= 1;
            Some(conn)
        } else {
            match reuse::on_return(&shared.pool, state.closed, conn.is_usable(), conn.tx_status(), self.born, now) {
                None => {
                    state.idle.push_back(Idle { conn, born: self.born, since: now });
                    None
                }
                Some(_) => {
                    state.open -= 1;
                    Some(conn)
                }
            }
        };
        drop(state);
        shared.free.notify_one();
        drop(doomed);
    }
}
