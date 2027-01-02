//! What keeps sign in and sign up from being used to wear the server down or
//! to guess passwords. Pure code: the clock is passed in, nothing here does I/O.
//!
//! `Gate` is a cap on how many passwords are hashed at once. `Throttle` slows
//! down the sign ins for a name that keeps getting its password wrong.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

/// Wrong passwords for one name that cost nothing: people mistype.
pub const FREE_FAILURES: u32 = 5;
/// The longest a name is slowed down for, in seconds. Short on purpose: whoever
/// can send wrong passwords for a name can keep it slowed down, so the delay
/// must be a nuisance for its owner and never a lock.
pub const MAX_DELAY: u64 = 60;
/// A name with no wrong password for this long, in seconds, is forgotten.
pub const FORGET_AFTER: u64 = 15 * 60;
/// How many names are tracked at most.
pub const MAX_TRACKED: usize = 10_000;

/// At most `limit` permits at once.
pub struct Gate {
    limit: usize,
    busy: AtomicUsize,
}

/// A place in the gate, given back when it is dropped.
pub struct Permit<'a>(&'a Gate);

impl Gate {
    pub fn new(limit: usize) -> Gate {
        Gate { limit, busy: AtomicUsize::new(0) }
    }

    /// A permit, or `None` when `limit` are out. Never waits.
    pub fn enter(&self) -> Option<Permit<'_>> {
        let mut busy = self.busy.load(Ordering::Acquire);
        loop {
            if busy >= self.limit {
                return None;
            }
            match self.busy.compare_exchange_weak(busy, busy + 1, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => return Some(Permit(self)),
                Err(now) => busy = now,
            }
        }
    }

    /// How many permits are out now.
    pub fn busy(&self) -> usize {
        self.busy.load(Ordering::Acquire)
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        // `enter` added one for this permit, so the count is above 0 and this cannot wrap.
        self.0.busy.fetch_sub(1, Ordering::AcqRel);
    }
}

struct Entry {
    failures: u32,
    /// When the last wrong password came, in seconds.
    last: u64,
    /// Until when the name is slowed down, in seconds.
    until: u64,
}

/// Wrong passwords for each name. Following OWASP's Authentication Cheat Sheet,
/// "Protect Against Automated Attacks": the count belongs to the name and not to
/// the address, so many addresses cannot each try again, and the delay grows
/// with each failure (1 s, 2 s, 4 s ... up to `MAX_DELAY`). It never locks a name.
pub struct Throttle {
    table: Mutex<HashMap<String, Entry>>,
}

/// The delay after `failures` wrong passwords in a row, in seconds: none for the first
/// `FREE_FAILURES`, then 1, 2, 4 ... up to `MAX_DELAY`.
pub fn delay(failures: u32) -> u64 {
    if failures <= FREE_FAILURES {
        return 0;
    }
    let doublings = (failures - FREE_FAILURES - 1).min(32);
    (1u64 << doublings).min(MAX_DELAY)
}

impl Throttle {
    pub fn new() -> Throttle {
        Throttle { table: Mutex::new(HashMap::new()) }
    }

    fn table(&self) -> MutexGuard<'_, HashMap<String, Entry>> {
        // The lock is only held for a lookup, but a poisoned table is still a usable one.
        self.table.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// How many names are tracked now.
    pub fn tracked(&self) -> usize {
        self.table().len()
    }

    /// The seconds `name` must wait before it may try again, if it must. Never 0.
    pub fn wait(&self, name: &str, now: u64) -> Option<u64> {
        let table = self.table();
        let entry = table.get(name)?;
        (now < entry.until).then(|| entry.until - now)
    }

    /// A wrong password for `name` at `now`. Asking while slowed down is not a
    /// failure, so only a try that was let in comes here and the delay is never
    /// pushed back by a refused one.
    pub fn failed(&self, name: &str, now: u64) {
        let mut table = self.table();
        if !table.contains_key(name) && table.len() >= MAX_TRACKED {
            // The table is full of names that are not forgotten: the names it has keep their delay,
            // and a new one is not tracked rather than letting a flood of names reset the others.
            table.retain(|_, entry| now <= entry.last.saturating_add(FORGET_AFTER));
            if table.len() >= MAX_TRACKED {
                return;
            }
        }
        let entry = table.entry(name.to_string()).or_insert(Entry { failures: 0, last: now, until: 0 });
        if now > entry.last.saturating_add(FORGET_AFTER) {
            entry.failures = 0;
        }
        entry.failures = entry.failures.saturating_add(1);
        entry.last = now;
        entry.until = now.saturating_add(delay(entry.failures));
    }

    /// A right password for `name`: the count starts again.
    pub fn succeeded(&self, name: &str) {
        if let Some(entry) = self.table().get_mut(name) {
            entry.failures = 0;
            entry.until = 0;
        }
    }
}
