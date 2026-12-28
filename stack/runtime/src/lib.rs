//! `runtime`: an async runtime on one thread. See issue #240 (part of #69).
//!
//! Owns: `executor` (`block_on`, `spawn`, join handles, abort and
//! `yield_now`), `future` (`join`, `join_all`, `select`, `select_all` and
//! `Either`), `time` (`sleep`, `sleep_until` and `timeout`), `reactor`
//! (waiting for the next timer, a readable or writable socket, or a wake
//! from another thread, in one `poll(2)`) and `net` (non-blocking TCP
//! listeners and streams, on Unix and Windows). Never absorbs: several worker threads
//! stealing tasks, files, or protocols on top of the sockets; those belong
//! to the crates that use it. No crates; `unsafe` only for the one
//! `poll(2)` call (`WSAPoll` on Windows), in `reactor`.
//!
//! The properties, tested in `tests/`: every spawned task runs to its end,
//! is cancelled by `abort` or when `block_on` returns, and its handle says
//! which; a panic in a task fails only that task; a waker from any thread,
//! a timer or a ready socket ends the wait, and nothing else polls a task;
//! timers fire in deadline order and a dropped one leaves nothing behind;
//! many sockets make progress at once on the one thread; `join` and
//! `join_all` wait for all futures without repolling finished ones, and
//! `select` and `select_all` return the first winner, alternate poll order,
//! and drop every loser.

pub mod executor;
pub mod future;
#[cfg(any(unix, windows))]
pub mod net;
mod reactor;
pub mod time;

pub use executor::{block_on, spawn, yield_now, JoinError, JoinHandle};
pub use future::{join, join_all, select, select_all, Either};
pub use time::{sleep, sleep_until, timeout, Elapsed};

#[cfg(test)]
mod tests;
