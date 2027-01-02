//! Live session ids on the server, so that a logout can forget a session.
//!
//! Owns: the `Store` trait and `Memory`, an in-memory store of live session
//! ids. A signed cookie can be played back until it expires; with this
//! store the server keeps the list of live ids, logout deletes the id, and
//! `signed::read` is followed by a lookup of the id.
//! Never absorbs: the clock (`now`, in seconds since 1970, is an argument
//! to every call that needs it) and, except in `create`, the random source
//! (the caller passes the bytes; `create` reads `crypto::random`).
//!
//! An id is `ID_BYTES` random bytes, base64url encoded, so it is both
//! unguessable and a valid cookie value. A session is live while
//! `now <= expires`; at `now > expires` it is gone.

use crate::base64url;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

/// The number of random bytes in a session id: 128 bits.
pub const ID_BYTES: usize = 16;

/// The most live sessions a `Memory` holds when none is given.
pub const DEFAULT_MAX: usize = 10_000;

/// Why a call to the store was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The store already holds `max` live sessions.
    Full,
    /// The random source gave no bytes.
    Random(crypto::random::Error),
    /// The id is already in use.
    Duplicate,
    /// The random bytes passed to `create_with` are not `ID_BYTES` long.
    BadLength,
}

/// What the server knows about a live session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// The user this session belongs to.
    pub user: String,
    /// The last second the session is valid, in seconds since 1970.
    pub expires: u64,
}

/// The list of live session ids on the server.
///
/// Every call that needs the time takes it (`now`, in seconds since 1970)
/// as an argument, so the store itself reads no clock. A session is live
/// while `now <= expires`; at `now > expires` it is gone.
pub trait Store: Send + Sync {
    /// A new session for `user`, valid until `now + ttl`. The id is
    /// `ID_BYTES` random bytes from `crypto::random`, base64url encoded.
    fn create(&self, user: &str, now: u64, ttl: u64) -> Result<String, Error>;

    /// A new session for `user`, valid until `now + ttl`, with the id made
    /// from `random` bytes the caller passes (for tests and for a caller
    /// with its own source). The id is `base64url(random)`; `random` must
    /// be exactly `ID_BYTES` long.
    fn create_with(&self, user: &str, random: &[u8], now: u64, ttl: u64) -> Result<String, Error>;

    /// The session `id` belongs to, if it is live at `now`. An unknown or
    /// expired id is `None`.
    fn get(&self, id: &str, now: u64) -> Option<Session>;

    /// Extends the session `id`: its expiry becomes the later of its current
    /// expiry and `now + ttl`, so a renew never shortens a live session.
    /// Returns `false` when the id is unknown or already expired.
    fn renew(&self, id: &str, now: u64, ttl: u64) -> bool;

    /// Forgets the session `id`. Returns `true` when it was there.
    fn delete(&self, id: &str) -> bool;

    /// Forgets every session of `user`. Returns how many were forgotten.
    fn delete_all(&self, user: &str) -> usize;
}

struct Entry {
    user: String,
    expires: u64,
}

/// The sessions of a `Memory`.
struct Sessions {
    by_id: HashMap<String, Entry>,
    /// No session expires before this: up to and with it, there is none to drop. It may be too early (the first
    /// one to expire was deleted or renewed), and then the next look at every session corrects it.
    first_expiry: u64,
}

impl Sessions {
    /// Drops every session that has expired at `now`. It looks at all of them only when one may have expired, so a
    /// store that is full of live sessions costs each new one no more than an empty store does.
    fn purge(&mut self, now: u64) {
        if now <= self.first_expiry {
            return;
        }
        let mut first = u64::MAX;
        self.by_id.retain(|_, entry| {
            if entry.expires < now {
                return false;
            }
            first = first.min(entry.expires);
            true
        });
        self.first_expiry = first;
    }
}

/// An in-memory `Store`: a `Mutex` around a `HashMap`, holding at most
/// `max` live sessions. Thread-safe; shared between threads through `Arc`.
pub struct Memory {
    sessions: Mutex<Sessions>,
    max: usize,
}

impl Memory {
    /// An empty store holding at most `max` live sessions.
    pub fn new(max: usize) -> Memory {
        Memory { sessions: Mutex::new(Sessions { by_id: HashMap::new(), first_expiry: u64::MAX }), max }
    }

    /// An empty store holding at most `DEFAULT_MAX` live sessions.
    pub fn with_default_max() -> Memory {
        Memory::new(DEFAULT_MAX)
    }

    /// How many sessions are stored now, live or not. Expired sessions are
    /// dropped on the next call that looks at them or creates a new one.
    pub fn len(&self) -> usize {
        self.lock().by_id.len()
    }

    /// Whether the store holds no session at all.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lock(&self) -> MutexGuard<'_, Sessions> {
        self.sessions.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Store for Memory {
    fn create(&self, user: &str, now: u64, ttl: u64) -> Result<String, Error> {
        let mut random = [0u8; ID_BYTES];
        crypto::random::fill(&mut random).map_err(Error::Random)?;
        self.create_with(user, &random, now, ttl)
    }

    fn create_with(&self, user: &str, random: &[u8], now: u64, ttl: u64) -> Result<String, Error> {
        if random.len() != ID_BYTES {
            return Err(Error::BadLength);
        }
        let id = base64url::encode(random);
        let mut sessions = self.lock();
        sessions.purge(now);
        if sessions.by_id.contains_key(&id) {
            return Err(Error::Duplicate);
        }
        if sessions.by_id.len() >= self.max {
            return Err(Error::Full);
        }
        let expires = now.saturating_add(ttl);
        sessions.first_expiry = sessions.first_expiry.min(expires);
        sessions.by_id.insert(id.clone(), Entry { user: user.to_string(), expires });
        Ok(id)
    }

    fn get(&self, id: &str, now: u64) -> Option<Session> {
        let mut sessions = self.lock();
        match sessions.by_id.get(id) {
            Some(entry) if now <= entry.expires => {
                Some(Session { user: entry.user.clone(), expires: entry.expires })
            }
            Some(_) => {
                sessions.by_id.remove(id);
                None
            }
            None => None,
        }
    }

    fn renew(&self, id: &str, now: u64, ttl: u64) -> bool {
        let mut sessions = self.lock();
        match sessions.by_id.get_mut(id) {
            Some(entry) if now <= entry.expires => {
                entry.expires = entry.expires.max(now.saturating_add(ttl));
                true
            }
            Some(_) => {
                sessions.by_id.remove(id);
                false
            }
            None => false,
        }
    }

    fn delete(&self, id: &str) -> bool {
        self.lock().by_id.remove(id).is_some()
    }

    fn delete_all(&self, user: &str) -> usize {
        let mut sessions = self.lock();
        let before = sessions.by_id.len();
        sessions.by_id.retain(|_, entry| entry.user != user);
        before - sessions.by_id.len()
    }
}
