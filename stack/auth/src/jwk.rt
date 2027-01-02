//! JSON Web Key Sets (RFC 7517, section 5): the public keys that a sign-in
//! provider publishes at its `jwks_uri`, and one check with them.
//!
//! ```text
//! {"keys": [{"kty":"RSA","kid":"...","n":"...","e":"AQAB"}, {"kty":"EC","crv":"P-256","kid":"...","x":"...","y":"..."}]}
//! ```
//!
//! No I/O: the caller fetches the document over HTTPS, from the address that
//! the provider documents, and never from an address that a token names.

use crypto::{p256, rsa};
use json::Value;
use session::base64url;

/// The longest key set read, in bytes.
pub const MAX_SET: usize = 256 * 1024;
/// The most keys a set may list.
pub const MAX_KEYS: usize = 64;

/// The signature algorithms taken (RFC 7518, section 3.1). There is no
/// `none` and no HMAC here, so a caller cannot ask for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    /// RSASSA-PKCS1-v1_5 with SHA-256.
    Rs256,
    /// ECDSA on P-256 with SHA-256.
    Es256,
}

impl Algorithm {
    /// The algorithm with this `alg` name, which is case-sensitive.
    pub fn named(name: &str) -> Option<Algorithm> {
        match name {
            "RS256" => Some(Algorithm::Rs256),
            "ES256" => Some(Algorithm::Es256),
            _ => None,
        }
    }
}

/// Why a document is not a usable key set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetError {
    /// Longer than `MAX_SET`, or more than `MAX_KEYS` keys.
    TooLarge,
    /// Not a JSON object with an array `keys`.
    Malformed,
    /// A set, but none of its keys can check RS256 or ES256.
    NoUsableKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignatureError {
    /// No key here has this `kid` and fits this algorithm. The provider may
    /// have changed its keys: fetch the set again, but not more often than
    /// once in a while, since anyone can send a made-up `kid`.
    UnknownKey,
    /// The key is here and the signature is not its signature.
    BadSignature,
}

#[derive(Clone, Debug)]
enum PublicKey {
    Rsa(rsa::PublicKey),
    P256(p256::VerifyingKey),
}

#[derive(Clone, Debug)]
struct Key {
    kid: Option<String>,
    /// Whose tokens the key signs, when the set says so (Microsoft's does).
    issuer: Option<String>,
    public: PublicKey,
}

/// The keys of one provider that can check a signature.
#[derive(Clone, Debug)]
pub struct KeySet {
    keys: Vec<Key>,
    /// How many keys the document listed, usable or not.
    listed: usize,
}

impl KeySet {
    /// Reads a set. A key that this module cannot use is left out, as RFC
    /// 7517, section 5, asks: another `kty` or curve, a missing or bad
    /// member, a size out of range, an `alg`, `use` or `key_ops` for
    /// something else. So is a key that comes with its private half (`d`):
    /// whoever read the document can sign with it.
    pub fn from_json(text: &str) -> Result<KeySet, SetError> {
        if text.len() > MAX_SET {
            return Err(SetError::TooLarge);
        }
        let set = json::decode(text).map_err(|_| SetError::Malformed)?;
        let Some(Value::Array(listed)) = set.get("keys") else {
            return Err(SetError::Malformed);
        };
        if listed.len() > MAX_KEYS {
            return Err(SetError::TooLarge);
        }
        let keys: Vec<Key> = listed.iter().filter_map(key).collect();
        if keys.is_empty() {
            return Err(SetError::NoUsableKey);
        }
        Ok(KeySet { keys, listed: listed.len() })
    }

    /// Checks `signature` over `signed`. The key is chosen by `kid` and has
    /// to be of the algorithm's own type, so an RSA key never checks an
    /// ES256 token. Without a `kid` the set must list one key only (OpenID
    /// Connect Core 1.0, section 10.1): there is no trying of every key.
    pub fn verify(&self, algorithm: Algorithm, kid: Option<&str>, signed: &[u8], signature: &[u8]) -> Result<(), SignatureError> {
        self.signer(algorithm, kid, signed, signature).map(|_| ())
    }

    /// As `verify`, and gives the `issuer` member of the key that signed.
    pub(crate) fn signer(&self, algorithm: Algorithm, kid: Option<&str>, signed: &[u8], signature: &[u8]) -> Result<Option<&str>, SignatureError> {
        let mut known = false;
        for key in &self.keys {
            let chosen = match kid {
                Some(kid) => key.kid.as_deref() == Some(kid),
                None => self.listed == 1,
            };
            if !chosen {
                continue;
            }
            // Two keys of one type may share a `kid` only by mistake; then
            // either may be the one.
            let good = match (algorithm, &key.public) {
                (Algorithm::Rs256, PublicKey::Rsa(public)) => {
                    rsa::verify_pkcs1_v15(public, rsa::Hash::Sha256, signed, signature).is_ok()
                }
                (Algorithm::Es256, PublicKey::P256(public)) => es256(public, signed, signature),
                _ => continue,
            };
            if good {
                return Ok(key.issuer.as_deref());
            }
            known = true;
        }
        Err(if known { SignatureError::BadSignature } else { SignatureError::UnknownKey })
    }
}

/// RFC 7518, section 3.4: the signature is R and S, 32 bytes each, never DER.
fn es256(public: &p256::VerifyingKey, signed: &[u8], signature: &[u8]) -> bool {
    let Ok(bytes) = <&[u8; p256::SIGNATURE_LEN]>::try_from(signature) else {
        return false;
    };
    p256::Signature::from_bytes(bytes).is_ok_and(|signature| public.verify(signed, &signature).is_ok())
}

/// One key of the set, or `None` when it is not one to check signatures with.
fn key(jwk: &Value) -> Option<Key> {
    let text = |name: &str| jwk.get(name).and_then(Value::as_str);
    let number = |name: &str| base64url::decode(text(name)?).ok();
    let kid = match jwk.get("kid") {
        None => None,
        Some(kid) => Some(kid.as_str()?.to_string()),
    };
    let issuer = match jwk.get("issuer") {
        None => None,
        Some(issuer) => Some(issuer.as_str()?.to_string()),
    };
    if jwk.get("d").is_some() || jwk.get("use").is_some_and(|u| u.as_str() != Some("sig")) {
        return None;
    }
    match jwk.get("key_ops") {
        None => {}
        Some(Value::Array(ops)) if ops.iter().any(|op| op.as_str() == Some("verify")) => {}
        Some(_) => return None,
    }
    let (algorithm, public) = match text("kty")? {
        "RSA" => ("RS256", PublicKey::Rsa(rsa::PublicKey::from_components(&number("n")?, &number("e")?).ok()?)),
        "EC" if text("crv")? == "P-256" => {
            let (x, y) = (number("x")?, number("y")?);
            // Each coordinate at its full size (RFC 7518, section 6.2.1.2).
            if x.len() != 32 || y.len() != 32 {
                return None;
            }
            let point = [&[4], x.as_slice(), y.as_slice()].concat();
            ("ES256", PublicKey::P256(p256::VerifyingKey::from_bytes(&point).ok()?))
        }
        _ => return None,
    };
    if jwk.get("alg").is_some_and(|alg| alg.as_str() != Some(algorithm)) {
        return None;
    }
    Some(Key { kid, issuer, public })
}

#[cfg(test)]
mod tests;
