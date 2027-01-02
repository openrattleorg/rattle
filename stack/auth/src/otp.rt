//! One-time codes for two-step sign in: HOTP (RFC 4226) and TOTP (RFC 6238), the codes
//! of authenticator apps, and the `otpauth://` link that a QR code carries.
//!
//! A code is a short number that the server and the app both work out from a shared
//! secret and a counter. HOTP counts uses. TOTP counts time: the counter is the number
//! of whole `period` seconds since 1970 (a step), 30 by default.
//!
//! - `hotp` is HMAC of the 8-byte big-endian counter under the secret (RFC 4226 section
//!   5.3), cut at the offset that the low four bits of the last byte give, the 31 bits
//!   found there (the top bit cleared, so the sign cannot matter), reduced modulo
//!   10^digits and written with leading zeros. It takes 6 to 8 digits. The hash is
//!   SHA-1 for HOTP and for nearly every app; TOTP also allows SHA-256 and SHA-512
//!   (RFC 6238 section 1.2). SHA-1 is only here for this: see `crypto::sha1`.
//! - `Totp::verify` accepts the code of the current step and of at most `window` steps
//!   on each side (1 is the usual: it forgives a clock that is 30 seconds off), says
//!   which step matched, and refuses any step at or before `last_step`, the one the
//!   caller stored when it last accepted a code. Without that a code seen on the wire
//!   could be used again within its window (RFC 6238 section 5.2).
//! - The code is compared with `crypto::ct::eq`, and every step of the window is
//!   worked out and compared even after one has matched, so the time says nothing
//!   about which digit was wrong or which step was right.
//! - A secret is at least 16 bytes (128 bits, RFC 4226 section 4 R6; 20 are
//!   recommended). `generate_secret` makes one from the operating system's random
//!   source. It is the only function here that does I/O.
//! - `uri` writes `otpauth://totp/ISSUER:ACCOUNT?secret=...&issuer=...&algorithm=...
//!   &digits=...&period=...` (the Key URI format of Google Authenticator), with
//!   the issuer and the account percent-encoded, and the secret in base32.
//!
//! Nothing here panics on any input. A bad parameter is a `Refused`; a code that is
//! the wrong length or is not digits is `None`, as for any wrong code.
//!
//! Never absorbs: the clock (`time` is in seconds since 1970, an argument), where the
//! last accepted step is stored, and how many wrong codes a person may try. A server
//! must limit the tries: a code of six digits has a million values.

use crate::base32;
use crypto::{ct, hmac_sha1, hmac_sha256, hmac_sha512, random};

/// The fewest bytes a secret may have: 128 bits (RFC 4226 section 4, R6).
pub const MIN_SECRET: usize = 16;
/// The length `generate_secret` is usually asked for: 160 bits, which RFC 4226 recommends.
pub const RECOMMENDED_SECRET: usize = 20;
/// The most bytes a secret may have. The longest seed in RFC 6238 is 64 bytes.
pub const MAX_SECRET: usize = 128;
/// The fewest and the most digits of a code. RFC 4226 section 5.3 asks for at least 6;
/// 31 bits hold nine digits, but a ninth would not be spread evenly, so 8 is the end.
pub const MIN_DIGITS: u32 = 6;
pub const MAX_DIGITS: u32 = 8;
/// The seconds of one TOTP step, as authenticator apps use it.
pub const DEFAULT_PERIOD: u64 = 30;
/// The longest step accepted: an hour.
pub const MAX_PERIOD: u64 = 3600;
/// The steps either side of the current one that `verify` takes, when the caller has no reason
/// for another number.
pub const DEFAULT_WINDOW: u64 = 1;
/// The most steps either side that `verify` can be asked to take.
pub const MAX_WINDOW: u64 = 10;
/// The most counters ahead that `hotp_verify` can be asked to look (RFC 4226 section 7.4).
pub const MAX_LOOK_AHEAD: u64 = 100;
/// The longest issuer or account in a link, in bytes.
pub const MAX_LABEL: usize = 128;

/// Why a call was refused. A wrong code is never one of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The secret is shorter than `MIN_SECRET` or longer than `MAX_SECRET`.
    Secret,
    /// Fewer than `MIN_DIGITS` or more than `MAX_DIGITS`.
    Digits,
    /// A period of 0 or longer than `MAX_PERIOD`.
    Period,
    /// A window larger than `MAX_WINDOW`, or a look ahead larger than `MAX_LOOK_AHEAD`.
    Window,
    /// An issuer or an account that is empty, longer than `MAX_LABEL`, or has a `:` (which
    /// would end it early in the link).
    Label,
    /// The operating system gave no random bytes.
    Random(random::Error),
}

/// The hash under HMAC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    /// The default of every app. Here for this and nothing new.
    Sha1,
    Sha256,
    Sha512,
}

impl Algorithm {
    /// The name in an `otpauth://` link.
    pub fn name(self) -> &'static str {
        match self {
            Algorithm::Sha1 => "SHA1",
            Algorithm::Sha256 => "SHA256",
            Algorithm::Sha512 => "SHA512",
        }
    }
}

fn check_secret(secret: &[u8]) -> Result<(), Refused> {
    if secret.len() < MIN_SECRET || secret.len() > MAX_SECRET {
        return Err(Refused::Secret);
    }
    Ok(())
}

fn check_digits(digits: u32) -> Result<(), Refused> {
    if !(MIN_DIGITS..=MAX_DIGITS).contains(&digits) {
        return Err(Refused::Digits);
    }
    Ok(())
}

/// A secret of `len` bytes from the operating system. `Refused::Secret` when `len` is outside
/// `MIN_SECRET..=MAX_SECRET`. Show it to the person as `base32::encode` of it, once.
pub fn generate_secret(len: usize) -> Result<Vec<u8>, Refused> {
    if len < MIN_SECRET || len > MAX_SECRET {
        return Err(Refused::Secret);
    }
    let mut secret = vec![0u8; len];
    random::fill(&mut secret).map_err(Refused::Random)?;
    Ok(secret)
}

/// The 31-bit number of RFC 4226 section 5.3, "dynamic truncation": the HMAC of the counter, then
/// four bytes at the offset that the low four bits of its last byte name, the top bit cleared.
fn truncate(algorithm: Algorithm, secret: &[u8], counter: u64) -> u32 {
    let message = counter.to_be_bytes();
    let tag: Vec<u8> = match algorithm {
        Algorithm::Sha1 => hmac_sha1(secret, &message).to_vec(),
        Algorithm::Sha256 => hmac_sha256(secret, &message).to_vec(),
        Algorithm::Sha512 => hmac_sha512(secret, &message).to_vec(),
    };
    // The shortest tag has 20 bytes and the offset is at most 15, so the four bytes are always
    // there; `get` makes that a fact of the code and not a promise about it.
    let offset = tag.last().map_or(0, |last| (last & 0x0f) as usize);
    match tag.get(offset..offset + 4) {
        Some(&[a, b, c, d]) => u32::from_be_bytes([a & 0x7f, b, c, d]),
        _ => 0,
    }
}

/// The code for `counter`: `digits` characters, `0` to `9`, with leading zeros (RFC 4226
/// section 5.3). Checks the secret and the digits.
pub fn hotp(algorithm: Algorithm, secret: &[u8], counter: u64, digits: u32) -> Result<String, Refused> {
    check_secret(secret)?;
    check_digits(digits)?;
    Ok(code(algorithm, secret, counter, digits))
}

/// `hotp` without the checks: the caller has made them.
fn code(algorithm: Algorithm, secret: &[u8], counter: u64, digits: u32) -> String {
    let number = truncate(algorithm, secret, counter) % 10u32.pow(digits);
    format!("{:0width$}", number, width = digits as usize)
}

/// The counter in `counters` whose code is `given`, the last one if two have the same code. All
/// of them are worked out and compared, whether or not one matched.
fn find(algorithm: Algorithm, secret: &[u8], digits: u32, given: &str, counters: std::ops::RangeInclusive<u64>) -> Option<u64> {
    // `ct::eq` is false at once for a text of another length, and no text with a character that
    // is not a digit is a code. The length of what a person typed is not secret.
    let mut found = None;
    for counter in counters {
        let want = code(algorithm, secret, counter, digits);
        if ct::eq(want.as_bytes(), given.as_bytes()) {
            found = Some(counter);
        }
    }
    found
}

/// Checks `given` against the counters `counter` to `counter + look_ahead` (RFC 4226 section
/// 7.4: a phone's counter can run ahead of the server's when a person makes codes that they
/// do not send). Returns the counter that matched; the caller stores that plus one. `None`
/// for a code that is wrong, the wrong length or not digits.
pub fn hotp_verify(
    algorithm: Algorithm,
    secret: &[u8],
    given: &str,
    digits: u32,
    counter: u64,
    look_ahead: u64,
) -> Result<Option<u64>, Refused> {
    check_secret(secret)?;
    check_digits(digits)?;
    if look_ahead > MAX_LOOK_AHEAD {
        return Err(Refused::Window);
    }
    Ok(find(algorithm, secret, digits, given, counter..=counter.saturating_add(look_ahead)))
}

/// How a TOTP code is made: the hash, the digits and the seconds of a step. Apps all take
/// `Totp::default()`: SHA-1, 6 digits, 30 seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Totp {
    algorithm: Algorithm,
    digits: u32,
    period: u64,
}

impl Default for Totp {
    fn default() -> Self {
        Totp { algorithm: Algorithm::Sha1, digits: MIN_DIGITS, period: DEFAULT_PERIOD }
    }
}

impl Totp {
    pub fn new(algorithm: Algorithm, digits: u32, period: u64) -> Result<Totp, Refused> {
        check_digits(digits)?;
        if period == 0 || period > MAX_PERIOD {
            return Err(Refused::Period);
        }
        Ok(Totp { algorithm, digits, period })
    }

    pub fn algorithm(&self) -> Algorithm {
        self.algorithm
    }

    pub fn digits(&self) -> u32 {
        self.digits
    }

    pub fn period(&self) -> u64 {
        self.period
    }

    /// The step of `time`, in seconds since 1970: the number of whole periods (RFC 6238
    /// section 4.2, with the start at 0).
    pub fn step(&self, time: u64) -> u64 {
        time / self.period
    }

    /// The code that an app shows at `time`.
    pub fn code(&self, secret: &[u8], time: u64) -> Result<String, Refused> {
        hotp(self.algorithm, secret, self.step(time), self.digits)
    }

    /// Checks `given` at `time`: the current step and `window` steps either side
    /// (`DEFAULT_WINDOW` is usual). Returns the step that matched, which the caller stores as
    /// `last_step`; steps up to and including `last_step` are not taken, so a code that was
    /// used once is not taken again. `None` for a code that is wrong, the wrong length or not
    /// digits, or one that was used.
    pub fn verify(&self, secret: &[u8], given: &str, time: u64, window: u64, last_step: Option<u64>) -> Result<Option<u64>, Refused> {
        check_secret(secret)?;
        if window > MAX_WINDOW {
            return Err(Refused::Window);
        }
        let now = self.step(time);
        let mut first = now.saturating_sub(window);
        if let Some(last) = last_step {
            match last.checked_add(1) {
                Some(next) => first = first.max(next),
                // Nothing comes after the last step there can be.
                None => return Ok(None),
            }
        }
        Ok(find(self.algorithm, secret, self.digits, given, first..=now.saturating_add(window)))
    }
}

/// `text` with every byte but a letter, a digit, `-`, `.`, `_` and `~` written as `%` and two
/// capital hex digits (RFC 3986 section 2.1 and 2.3), so that a space, `&`, `#`, `?`, `%` and
/// every byte of a letter outside ASCII stay inside their part of the link.
fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for &b in text.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn check_label(text: &str) -> Result<(), Refused> {
    if text.is_empty() || text.len() > MAX_LABEL || text.contains(':') {
        return Err(Refused::Label);
    }
    Ok(())
}

/// The link that a QR code carries for an app to add the account:
/// `otpauth://totp/ISSUER:ACCOUNT?secret=BASE32&issuer=ISSUER&algorithm=SHA1&digits=6&period=30`.
/// The issuer is the name of the service and the account is the person's name there, such as
/// their email address. The issuer is in the label and in the `issuer` parameter, as the format
/// asks, both percent-encoded. It checks the secret and the labels. Treat the link as the secret
/// it contains.
pub fn uri(issuer: &str, account: &str, secret: &[u8], totp: &Totp) -> Result<String, Refused> {
    check_secret(secret)?;
    check_label(issuer)?;
    check_label(account)?;
    let issuer = percent_encode(issuer);
    Ok(format!(
        "otpauth://totp/{issuer}:{}?secret={}&issuer={issuer}&algorithm={}&digits={}&period={}",
        percent_encode(account),
        base32::encode(secret),
        totp.algorithm.name(),
        totp.digits,
        totp.period,
    ))
}
