//! Password hashes: `$pbkdf2-sha256$i=ITERATIONS$SALT$HASH`.
//!
//! PBKDF2-HMAC-SHA-256 (RFC 8018) with a salt per password. The text keeps
//! its own iteration count, so the count can go up later: `needs_rehash`
//! tells when, and the next good login stores a new hash.

use crypto::{ct, pbkdf2_sha256};
use session::base64url;

/// The fewest iterations `hash` takes. OWASP's Password Storage Cheat Sheet
/// asks for 600 000 with HMAC-SHA-256; this floor only stops a mistake
/// like 1 or 10.
pub const MIN_ITERATIONS: u32 = 10_000;
/// What to pass to `hash` today, from the same cheat sheet.
pub const RECOMMENDED_ITERATIONS: u32 = 600_000;
/// The shortest salt `hash` takes, in bytes (RFC 8018, section 4.1: at
/// least eight; NIST SP 800-132: at least 16).
pub const MIN_SALT: usize = 16;
/// The longest salt either function takes, in bytes.
pub const MAX_SALT: usize = 64;
/// The longest password either function takes, in bytes. HMAC hashes a
/// long key first, so length costs little, but a limit keeps a request
/// from sending megabytes into it.
pub const MAX_PASSWORD: usize = 4096;
/// The bytes of the hash itself.
pub const HASH_LEN: usize = 32;

const PREFIX: &str = "$pbkdf2-sha256$i=";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Fewer than `MIN_ITERATIONS`, or more than the caller's limit.
    Iterations,
    /// A salt shorter than `MIN_SALT` or longer than `MAX_SALT`.
    Salt,
    /// A password longer than `MAX_PASSWORD`.
    Password,
    /// A stored text that `hash` did not write: the store is broken.
    Malformed,
}

/// The stored text for `password`, with `salt` from a random source.
pub fn hash(password: &[u8], salt: &[u8], iterations: u32) -> Result<String, Refused> {
    if iterations < MIN_ITERATIONS {
        return Err(Refused::Iterations);
    }
    if salt.len() < MIN_SALT || salt.len() > MAX_SALT {
        return Err(Refused::Salt);
    }
    if password.len() > MAX_PASSWORD {
        return Err(Refused::Password);
    }
    let digest = derive(password, salt, iterations);
    Ok(format!("{PREFIX}{iterations}${}${}", base64url::encode(salt), base64url::encode(&digest)))
}

/// Whether `password` is the one `stored` was made from. `Err` when the
/// stored text is malformed or asks for more than `max_iterations`.
pub fn verify(password: &[u8], stored: &str, max_iterations: u32) -> Result<bool, Refused> {
    let parts = parse(stored)?;
    if parts.iterations > max_iterations {
        return Err(Refused::Iterations);
    }
    if password.len() > MAX_PASSWORD {
        return Ok(false);
    }
    Ok(ct::eq(&derive(password, &parts.salt, parts.iterations), &parts.hash))
}

/// Whether `stored` was made with fewer than `iterations`, so that the
/// next good login should store `hash(password, new_salt, iterations)`.
pub fn needs_rehash(stored: &str, iterations: u32) -> Result<bool, Refused> {
    Ok(parse(stored)?.iterations < iterations)
}

struct Parts {
    iterations: u32,
    salt: Vec<u8>,
    hash: Vec<u8>,
}

/// Exactly the text `hash` writes: a count with no sign and no leading
/// zero, at least `MIN_ITERATIONS`, a salt within the limits and a hash
/// of `HASH_LEN` bytes, both in canonical base64url.
fn parse(stored: &str) -> Result<Parts, Refused> {
    let rest = stored.strip_prefix(PREFIX).ok_or(Refused::Malformed)?;
    let mut fields = rest.split('$');
    let (Some(count), Some(salt), Some(hash), None) = (fields.next(), fields.next(), fields.next(), fields.next()) else {
        return Err(Refused::Malformed);
    };
    if count.is_empty() || count.starts_with('0') || !count.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Refused::Malformed);
    }
    let iterations: u32 = count.parse().map_err(|_| Refused::Malformed)?;
    let salt = base64url::decode(salt).map_err(|_| Refused::Malformed)?;
    let hash = base64url::decode(hash).map_err(|_| Refused::Malformed)?;
    if iterations < MIN_ITERATIONS || salt.len() < MIN_SALT || salt.len() > MAX_SALT || hash.len() != HASH_LEN {
        return Err(Refused::Malformed);
    }
    Ok(Parts { iterations, salt, hash })
}

fn derive(password: &[u8], salt: &[u8], iterations: u32) -> [u8; HASH_LEN] {
    let mut out = [0u8; HASH_LEN];
    // Never fails: `iterations` is at least MIN_ITERATIONS and `out` is not empty.
    let _ = pbkdf2_sha256(password, salt, iterations, &mut out);
    out
}
