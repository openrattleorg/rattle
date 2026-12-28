//! The decisions of the pool, with no I/O and no clock of their own: the
//! time is a parameter, so a test can set it. `pool` does the locking and
//! the sockets and asks these functions what to do.
//!
//! Four decisions:
//!
//! - `next_step`: what `get` does next, from the counts alone: refuse (the
//!   pool is closed), reuse an idle connection, open a new one (fewer than
//!   `max_size` are open) or wait.
//! - `on_return`: whether a connection that comes back is kept or closed.
//! - `on_idle`: whether an idle connection is still fit to hand out.
//! - `PoolOptions::check`: whether the settings can work at all.

use crate::error::Error;
use crate::message::TxStatus;
use std::time::{Duration, Instant};

/// The settings of a pool. `None` for a limit of time means no limit. The
/// defaults follow r2d2's, which are a size of 10, 30 s to wait, 30 minutes
/// of life and 10 minutes idle (`max_idle_age`: r2d2 `idle_timeout`, Go
/// `SetConnMaxIdleTime`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoolOptions {
    /// The most connections open at once, in use and idle together. At least 1.
    pub max_size: usize,
    /// How long `get` waits for a connection, a new one included. Not zero.
    pub checkout_timeout: Duration,
    /// A connection older than this (counted from when it was opened) is
    /// closed, when it is returned or before it would be handed out again.
    /// Not zero.
    pub max_lifetime: Option<Duration>,
    /// An idle connection that has been idle this long is closed, not
    /// reused. Not zero.
    pub max_idle_age: Option<Duration>,
}

impl Default for PoolOptions {
    fn default() -> PoolOptions {
        PoolOptions {
            max_size: 10,
            checkout_timeout: Duration::from_secs(30),
            max_lifetime: Some(Duration::from_secs(30 * 60)),
            max_idle_age: Some(Duration::from_secs(10 * 60)),
        }
    }
}

impl PoolOptions {
    /// Refuses settings that cannot work: no room for a connection, or a
    /// time of zero (which would close every connection at once, or never
    /// wait), or one so long that the clock cannot add it. A pool never
    /// panics on its settings.
    pub fn check(&self) -> Result<(), Error> {
        if self.max_size == 0 {
            return Err(Error::BadRequest("the pool's max_size is 0"));
        }
        if self.checkout_timeout.is_zero() {
            return Err(Error::BadRequest("the pool's checkout_timeout is zero"));
        }
        if Instant::now().checked_add(self.checkout_timeout).is_none() {
            return Err(Error::BadRequest("the pool's checkout_timeout is too long"));
        }
        if self.max_lifetime.is_some_and(|d| d.is_zero()) {
            return Err(Error::BadRequest("the pool's max_lifetime is zero; use None for no limit"));
        }
        if self.max_idle_age.is_some_and(|d| d.is_zero()) {
            return Err(Error::BadRequest("the pool's max_idle_age is zero; use None for no limit"));
        }
        Ok(())
    }
}

/// Why a connection is closed instead of being kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// It saw an error that leaves it in a state nobody can know (`Connection::is_usable` is false).
    Unusable,
    /// It was returned inside a transaction, open or failed. Its session is
    /// closed, which makes the server roll the transaction back; nothing is
    /// sent on it.
    InTransaction,
    /// The pool is closed.
    PoolClosed,
    /// It has lived as long as `max_lifetime`.
    TooOld,
    /// It has been idle as long as `max_idle_age`.
    TooLongIdle,
}

/// What `get` does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// The pool is closed.
    Closed,
    /// Take an idle connection.
    Reuse,
    /// Open a new one: there is room.
    Create,
    /// Every connection is in use: wait for one to come back.
    Wait,
}

/// `idle` connections wait, `open` exist in all (idle, in use and being opened).
pub fn next_step(closed: bool, idle: usize, open: usize, max_size: usize) -> Next {
    if closed {
        Next::Closed
    } else if idle > 0 {
        Next::Reuse
    } else if open < max_size {
        Next::Create
    } else {
        Next::Wait
    }
}

fn reached(limit: Option<Duration>, since: Instant, now: Instant) -> bool {
    limit.is_some_and(|limit| now.saturating_duration_since(since) >= limit)
}

/// A connection comes back. `born` is when it was opened. `None` keeps it.
/// A connection that is not usable or is not idle (in a transaction) is
/// never kept: closing it is simpler to get right than repairing it.
pub fn on_return(options: &PoolOptions, closed: bool, usable: bool, tx: TxStatus, born: Instant, now: Instant) -> Option<Why> {
    if !usable {
        Some(Why::Unusable)
    } else if tx != TxStatus::Idle {
        Some(Why::InTransaction)
    } else if closed {
        Some(Why::PoolClosed)
    } else if reached(options.max_lifetime, born, now) {
        Some(Why::TooOld)
    } else {
        None
    }
}

/// An idle connection, opened at `born` and idle since `since`, is about to
/// be handed out (or swept). `None` means it is fit.
pub fn on_idle(options: &PoolOptions, born: Instant, since: Instant, now: Instant) -> Option<Why> {
    if reached(options.max_lifetime, born, now) {
        Some(Why::TooOld)
    } else if reached(options.max_idle_age, since, now) {
        Some(Why::TooLongIdle)
    } else {
        None
    }
}
