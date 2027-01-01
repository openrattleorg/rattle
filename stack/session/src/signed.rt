//! A signed session value.
//!
//! Owns: `Keys`, `sign`, `verify`, `read` and `issue`.
//! Never absorbs: the clock and the random source: `now` and the key bytes
//! are arguments.
//!
//! The value is `base64url(issued || payload) "." base64url(mac)`. `issued`
//! is eight bytes, big endian, in seconds. The mac is HMAC-SHA-256 (RFC
//! 2104) over a fixed tag, the length and the bytes of the cookie's name,
//! then `issued || payload`. Because the name is signed, a value copied
//! into another cookie does not verify there. Texts are read strictly (see
//! `base64url`), so each signed value has exactly one spelling.
//!
//! The payload is signed, NOT encrypted: whoever holds the cookie can read
//! it. And a signed value is a bearer token: whoever has it can send it
//! again until it expires. See the README for what to do about both.

use crate::base64url;
use crate::cookie::{Cookies, Invalid, SetCookie, MAX_PAIR};
use crypto::{ct, hmac_sha256};

/// The shortest key accepted: the length of the mac (RFC 2104 section 3).
pub const MIN_KEY_LEN: usize = 32;
/// The most keys one `Keys` holds.
pub const MAX_KEYS: usize = 8;
/// What `sign` and `verify` put in front of every mac input, so that a key
/// used for something else never produces a valid session mac.
const TAG: &[u8] = b"rattle-session/v1\0";
const MAC_LEN: usize = 32;
const TIME_LEN: usize = 8;

/// Why `Keys::new` said no.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyError {
    /// No keys, or more than `MAX_KEYS`.
    Count,
    /// This key (counting from 0) is under `MIN_KEY_LEN` bytes.
    TooShort(usize),
}

/// The signing keys, newest first. The first key signs; every key verifies,
/// so a key can be replaced without logging everybody out: put the new one
/// in front, keep the old one until its sessions have expired, then drop it.
/// `Debug` never shows the bytes.
pub struct Keys(Vec<Vec<u8>>);

impl Keys {
    pub fn new(keys: &[&[u8]]) -> Result<Keys, KeyError> {
        if keys.is_empty() || keys.len() > MAX_KEYS {
            return Err(KeyError::Count);
        }
        if let Some(i) = keys.iter().position(|k| k.len() < MIN_KEY_LEN) {
            return Err(KeyError::TooShort(i));
        }
        Ok(Keys(keys.iter().map(|k| k.to_vec()).collect()))
    }
}

impl std::fmt::Debug for Keys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Keys({} keys, hidden)", self.0.len())
    }
}

/// How long a value lives and how far a clock may be off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    /// Seconds a value is good for, from its time of issue.
    pub max_age: u64,
    /// Seconds a value may be from the future before it is refused: for
    /// servers whose clocks differ a little. It does not stretch `max_age`.
    pub leeway: u64,
}

impl Policy {
    /// `max_age` seconds, and 30 seconds of leeway.
    pub fn new(max_age: u64) -> Policy {
        Policy { max_age, leeway: 30 }
    }
}

/// What `verify` and `read` say when there is no session. Only these three
/// are told apart: the rest is `Invalid` on purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The request has no such cookie.
    Absent,
    /// A value we signed, past its lifetime. Safe to tell the user "log in
    /// again": only a genuine value gets here.
    Expired,
    /// Anything else: not our format, a bad signature, another cookie's
    /// value, from the future, sent twice. Do not say which.
    Invalid,
}

/// A value that checked out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verified {
    pub payload: Vec<u8>,
    /// When it was issued, in seconds.
    pub issued: u64,
    /// Which key signed it, counting from 0.
    pub key: usize,
}

impl Verified {
    /// The value was signed by an older key: send a fresh cookie so the old
    /// key can be dropped.
    pub fn stale_key(&self) -> bool {
        self.key != 0
    }
}

fn mac_input(name: &str, body: &[u8]) -> Vec<u8> {
    let mut input = TAG.to_vec();
    input.extend_from_slice(&(name.len() as u32).to_be_bytes());
    input.extend_from_slice(name.as_bytes());
    input.extend_from_slice(body);
    input
}

/// The cookie value that carries `payload`, issued at `now`, for the cookie
/// called `name`. Fails when `name` or the result would not be a valid
/// cookie.
pub fn sign(keys: &Keys, name: &str, payload: &[u8], now: u64) -> Result<String, Invalid> {
    if name.is_empty() || name.len() + base64url::encoded_len(TIME_LEN + payload.len()) + 1 + base64url::encoded_len(MAC_LEN) > MAX_PAIR {
        return Err(Invalid::TooLong);
    }
    let mut body = now.to_be_bytes().to_vec();
    body.extend_from_slice(payload);
    let mac = hmac_sha256(&keys.0[0], &mac_input(name, &body)); // no-panic-ok: Keys::new refuses an empty list and the field is private
    Ok(format!("{}.{}", base64url::encode(&body), base64url::encode(&mac)))
}

/// Checks `value` as the cookie `name` at time `now`.
pub fn verify(keys: &Keys, name: &str, value: &str, now: u64, policy: &Policy) -> Result<Verified, Failure> {
    if value.len() > MAX_PAIR {
        return Err(Failure::Invalid);
    }
    let (body, mac) = value.split_once('.').ok_or(Failure::Invalid)?;
    let body = base64url::decode(body).map_err(|_| Failure::Invalid)?;
    let mac = base64url::decode(mac).map_err(|_| Failure::Invalid)?;
    if body.len() < TIME_LEN || mac.len() != MAC_LEN {
        return Err(Failure::Invalid);
    }
    // Every key is tried every time, so the time taken does not say which
    // one signed.
    let input = mac_input(name, &body);
    let mut signer = None;
    for (i, key) in keys.0.iter().enumerate() {
        if ct::eq(&hmac_sha256(key, &input), &mac) && signer.is_none() {
            signer = Some(i);
        }
    }
    let key = signer.ok_or(Failure::Invalid)?;
    let Some(issued) = body.get(..TIME_LEN).and_then(|time| <[u8; TIME_LEN]>::try_from(time).ok()).map(u64::from_be_bytes) else {
        return Err(Failure::Invalid);
    };
    if issued > now.saturating_add(policy.leeway) {
        return Err(Failure::Invalid);
    }
    if now > issued.saturating_add(policy.max_age) {
        return Err(Failure::Expired);
    }
    let payload = body.get(TIME_LEN..).ok_or(Failure::Invalid)?.to_vec();
    Ok(Verified { payload, issued, key })
}

/// The session in a request's cookies. A name that is sent twice is
/// `Invalid`, never the first or the last: another site on the same domain
/// can plant a second cookie, and taking one of them would let it choose.
pub fn read(keys: &Keys, name: &str, cookies: &Cookies, now: u64, policy: &Policy) -> Result<Verified, Failure> {
    match cookies.all(name).as_slice() {
        [] => Err(Failure::Absent),
        [value] => verify(keys, name, value, now, policy),
        _ => Err(Failure::Invalid),
    }
}

/// A `Set-Cookie` for a new session: signed, with `Max-Age` of the policy's
/// `max_age`, and the safe defaults of `SetCookie`. Name it with the
/// `__Host-` prefix.
pub fn issue(keys: &Keys, name: &str, payload: &[u8], now: u64, policy: &Policy) -> Result<SetCookie, Invalid> {
    Ok(SetCookie::new(name, &sign(keys, name, payload, now)?).max_age(policy.max_age))
}
