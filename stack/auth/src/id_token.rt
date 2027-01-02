//! OpenID Connect ID tokens, checked by the app that asked for the sign-in
//! (OpenID Connect Core 1.0, sections 2 and 3.1.3.7).
//!
//! An ID token is a JWT that the provider signs with its private key. The
//! app checks it with the keys that the provider publishes (`jwk::KeySet`).
//! `token` is the other thing: tokens that a server signs for itself.
//!
//! No I/O and no clock: the token, the keys and the time are arguments.
//! <https://openid.net/specs/openid-connect-core-1_0.html>

use crate::jwk::{Algorithm, KeySet, SignatureError};
use crypto::ct;
use json::Value;
use session::base64url;

/// The longest ID token read, in bytes.
pub const MAX_ID_TOKEN: usize = 16 * 1024;
/// The longest `sub`, in characters (section 2).
pub const MAX_SUBJECT: usize = 255;
/// The largest time a claim may hold: 2^53 - 1, as in `token`.
pub const MAX_TIME: u64 = (1 << 53) - 1;

/// Which `iss` is right. When the key set says whose tokens the signing key
/// signs (the `issuer` member of a key, as Microsoft writes it, with
/// `{tenantid}` for every tenant), that has to fit as well, for each of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Issuer<'a> {
    /// This one, compared byte for byte.
    One(&'a str),
    /// Any of these: names of one provider that signs with one key set. The
    /// first is the one that `IdToken::issuer` gives for all of them.
    OneOf(&'a [&'a str]),
    /// `before`, the tenant of the `tid` claim, `after`: Microsoft's tokens
    /// for accounts of any organization. One key set serves all of them, so
    /// here a key without an `issuer` member is refused.
    PerTenant { before: &'a str, after: &'a str },
}

impl<'a> From<&'a str> for Issuer<'a> {
    fn from(issuer: &'a str) -> Issuer<'a> {
        Issuer::One(issuer)
    }
}

/// What the token has to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expected<'a> {
    /// The provider's issuer identifier.
    pub issuer: Issuer<'a>,
    /// The app's `client_id` at that provider. It has to be the only audience.
    pub client_id: &'a str,
    /// The `nonce` that this browser's sign-in was started with. `None` only
    /// when the request sent none; a token that has one is then refused, since
    /// it answers another request.
    pub nonce: Option<&'a str>,
    /// Seconds that the two clocks may differ.
    pub leeway: u64,
    /// The `max_age` of the request, when it sent one: how many seconds ago
    /// the person may have signed in at the provider. `auth_time` is then required.
    pub max_age: Option<u64>,
    /// Other client ids that may stand in `azp`: the app's own mobile client,
    /// say, that got the token for this server. Empty for a web sign-in.
    pub authorized_parties: &'a [&'a str],
}

impl<'a> Expected<'a> {
    /// Thirty seconds of leeway, no `max_age`, no other party.
    pub fn new(issuer: impl Into<Issuer<'a>>, client_id: &'a str, nonce: &'a str) -> Expected<'a> {
        Expected { issuer: issuer.into(), client_id, nonce: Some(nonce), leeway: 30, max_age: None, authorized_parties: &[] }
    }
}

/// Why a token was refused. For the server's log; tell the person only that
/// the sign-in did not work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Not three base64url parts with a JSON object in the first two, or too long.
    Malformed,
    /// An `alg` other than RS256 and ES256: `none` and HS256 end here.
    Algorithm,
    /// A `crit` list, a `typ` other than `JWT`, or a `kid` that is not text.
    Header,
    /// No key for this `kid` and algorithm: see `SignatureError::UnknownKey`.
    UnknownKey,
    BadSignature,
    /// A required claim is missing, or a claim has the wrong type.
    Claims,
    Issuer,
    /// The audience is not this client alone, or `azp` names a stranger.
    Audience,
    Nonce,
    Expired,
    /// `iat`, `nbf` or `auth_time` is in the future.
    NotYet,
    /// The person signed in at the provider longer ago than `max_age`.
    TooOld,
}

/// The claims of a token that passed every check. Its `Debug` shows none of
/// them, so a log line cannot print a person's name or address.
#[derive(Clone, PartialEq)]
pub struct IdToken {
    claims: Value,
    issuer: String,
    subject: String,
}

impl IdToken {
    /// The provider, to store with the subject. One name for each provider,
    /// also when its tokens use several (`Issuer::OneOf`); one for each tenant
    /// with `Issuer::PerTenant`.
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// Who signed in: the provider's own name for the person, which never
    /// changes hands. Store it with the issuer, and find the account by the
    /// two. Never find it by the email address: a person can change that, and
    /// not every provider checks it.
    pub fn subject(&self) -> &str {
        &self.subject
    }

    /// Any other claim, as the provider wrote it.
    pub fn claim(&self, name: &str) -> Option<&Value> {
        self.claims.get(name)
    }
}

impl std::fmt::Debug for IdToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("IdToken(claims hidden)")
    }
}

/// The claims of `token`, when a key of `keys` signed it and it says what
/// `expected` asks at the time `now` (seconds since 1970).
///
/// `keys` must be the set of the provider in `expected.issuer`. Take a nonce
/// once: forget it when the token was taken, or the same token works again.
pub fn verify(keys: &KeySet, token: &str, now: u64, expected: &Expected) -> Result<IdToken, Failure> {
    if token.len() > MAX_ID_TOKEN {
        return Err(Failure::Malformed);
    }
    let mut parts = token.split('.');
    let (Some(header), Some(payload), Some(signature), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return Err(Failure::Malformed);
    };
    let Some(signed) = token.get(..header.len() + 1 + payload.len()) else {
        return Err(Failure::Malformed);
    };
    let signature = base64url::decode(signature).map_err(|_| Failure::Malformed)?;
    let header = object(header)?;
    let algorithm = header.get("alg").and_then(Value::as_str).and_then(Algorithm::named).ok_or(Failure::Algorithm)?;
    let kid = kid_of_known_header(&header)?;
    let key_issuer = keys.signer(algorithm, kid, signed.as_bytes(), &signature).map_err(|e| match e {
        SignatureError::UnknownKey => Failure::UnknownKey,
        SignatureError::BadSignature => Failure::BadSignature,
    })?;
    // Only now is a claim read.
    let claims = object(payload)?;
    let issuer = check_issuer(&claims, key_issuer, &expected.issuer)?.to_string();
    let subject = check_claims(&claims, now, expected)?;
    Ok(IdToken { claims, issuer, subject })
}

/// The `kid`, from a header with nothing in it that changes what the token
/// means. A key or an address in the header (`jwk`, `jku`, `x5c`, `x5u`) is
/// never looked at: whoever wrote the token wrote those too.
fn kid_of_known_header(header: &Value) -> Result<Option<&str>, Failure> {
    // No extension is known here, so any `crit` has to be refused (RFC 7515,
    // section 4.1.11).
    if header.get("crit").is_some() {
        return Err(Failure::Header);
    }
    // Another `typ` is another kind of token of the same provider, such as an
    // access token (`at+jwt`, RFC 9068).
    if header.get("typ").is_some_and(|typ| !typ.as_str().is_some_and(|t| t.eq_ignore_ascii_case("JWT"))) {
        return Err(Failure::Header);
    }
    match header.get("kid") {
        None => Ok(None),
        Some(kid) => kid.as_str().map(Some).ok_or(Failure::Header),
    }
}

/// The name to store for the issuer, when `iss` is a right one.
/// `key_issuer` is what the key set says about the key that signed.
fn check_issuer<'v>(claims: &'v Value, key_issuer: Option<&str>, expected: &Issuer<'v>) -> Result<&'v str, Failure> {
    let iss = text(claims, "iss")?.ok_or(Failure::Issuer)?;
    let known = match *expected {
        Issuer::One(issuer) => (iss == issuer).then_some(issuer),
        Issuer::OneOf(names) => names.first().copied().filter(|_| names.contains(&iss)),
        Issuer::PerTenant { before, after } => {
            let tenant = text(claims, "tid")?.filter(|tid| is_guid(tid)).ok_or(Failure::Issuer)?;
            (key_issuer.is_some() && iss == format!("{before}{tenant}{after}")).then_some(iss)
        }
    };
    let known = known.ok_or(Failure::Issuer)?;
    if key_issuer.is_some_and(|owner| !signs_for(owner, iss, claims, expected)) {
        return Err(Failure::Issuer);
    }
    Ok(known)
}

/// Whether a key that the set gives to `owner` may sign for `iss`: the same
/// issuer, another name of the one provider, or every tenant, that of the
/// `tid` claim among them.
fn signs_for(owner: &str, iss: &str, claims: &Value, expected: &Issuer) -> bool {
    let tenant = claims.get("tid").and_then(Value::as_str).filter(|tid| is_guid(tid));
    owner == iss
        || matches!(expected, Issuer::OneOf(names) if names.contains(&owner))
        || tenant.is_some_and(|tid| owner.replace("{tenantid}", tid) == iss)
}

/// Lowercase, as in the documented issuers, so a tenant has one spelling.
fn is_guid(text: &str) -> bool {
    text.len() == 36
        && text.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => matches!(b, b'0'..=b'9' | b'a'..=b'f'),
        })
}

/// The steps of section 3.1.3.7 after the issuer. Gives the `sub`.
fn check_claims(claims: &Value, now: u64, expected: &Expected) -> Result<String, Failure> {
    let for_us = match claims.get("aud") {
        Some(Value::String(aud)) => aud == expected.client_id,
        // Another audience is one that this app has no reason to trust.
        Some(Value::Array(auds)) => !auds.is_empty() && auds.iter().all(|aud| aud.as_str() == Some(expected.client_id)),
        _ => false,
    };
    if !for_us {
        return Err(Failure::Audience);
    }
    if let Some(party) = text(claims, "azp")? {
        if party != expected.client_id && !expected.authorized_parties.contains(&party) {
            return Err(Failure::Audience);
        }
    }
    let same_nonce = match (text(claims, "nonce")?, expected.nonce) {
        (Some(got), Some(sent)) => ct::eq(got.as_bytes(), sent.as_bytes()),
        (None, None) => true,
        _ => false,
    };
    if !same_nonce {
        return Err(Failure::Nonce);
    }
    let latest = now.saturating_add(expected.leeway);
    let issued = time(claims, "iat")?.ok_or(Failure::Claims)?;
    let expires = time(claims, "exp")?.ok_or(Failure::Claims)?;
    if issued > latest || time(claims, "nbf")?.is_some_and(|nbf| nbf > latest) {
        return Err(Failure::NotYet);
    }
    if now >= expires.saturating_add(expected.leeway) {
        return Err(Failure::Expired);
    }
    if let Some(max_age) = expected.max_age {
        let signed_in = time(claims, "auth_time")?.ok_or(Failure::Claims)?;
        if signed_in > latest {
            return Err(Failure::NotYet);
        }
        if now > signed_in.saturating_add(max_age).saturating_add(expected.leeway) {
            return Err(Failure::TooOld);
        }
    }
    match text(claims, "sub")? {
        Some(sub) if !sub.is_empty() && sub.len() <= MAX_SUBJECT && sub.is_ascii() => Ok(sub.to_string()),
        _ => Err(Failure::Claims),
    }
}

/// A base64url part that holds a JSON object.
fn object(part: &str) -> Result<Value, Failure> {
    let bytes = base64url::decode(part).map_err(|_| Failure::Malformed)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| Failure::Malformed)?;
    match json::decode(text) {
        Ok(value @ Value::Object(_)) => Ok(value),
        _ => Err(Failure::Malformed),
    }
}

/// A claim that has to be text when it is there.
fn text<'v>(claims: &'v Value, name: &str) -> Result<Option<&'v str>, Failure> {
    match claims.get(name) {
        None => Ok(None),
        Some(value) => value.as_str().map(Some).ok_or(Failure::Claims),
    }
}

/// A time that has to be a whole number from 0 to `MAX_TIME` when it is there.
fn time(claims: &Value, name: &str) -> Result<Option<u64>, Failure> {
    match claims.get(name) {
        None => Ok(None),
        Some(Value::Number(n)) if *n >= 0.0 && *n <= MAX_TIME as f64 && n.fract() == 0.0 => Ok(Some(*n as u64)),
        Some(_) => Err(Failure::Claims),
    }
}

#[cfg(test)]
mod tests;
