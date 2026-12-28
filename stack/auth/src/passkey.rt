//! Passkeys: the server's side of WebAuthn Level 3, the checks of a
//! registration (section 7.1) and of a sign-in (section 7.2).
//!
//! A passkey is a key pair that the person's device or password manager makes
//! for this site. The server stores the public key; at each sign-in the device
//! signs a challenge that the server made. The browser adds the origin of the
//! page to what is signed, so a look-alike site gets nothing it can use.
//!
//! No I/O and no storage: the challenge, the answer and the stored credential
//! are arguments. <https://www.w3.org/TR/webauthn-3/>
//!
//! What the caller has to do, since only it can:
//!
//! - Make a new challenge for each ceremony, 16 bytes or more from
//!   `crypto::random`, keep it on the server with the browser's session, and
//!   forget it at the first answer. A challenge that works twice lets an old
//!   answer in.
//! - Refuse a registration whose `id` any account already has (7.1).
//! - At a sign-in, find the stored credential by the answer's `rawId`, and check
//!   that it belongs to the account: the one already named, or else the one
//!   in `userHandle` (7.2). When the request named credentials, it has to be
//!   one of those.
//! - Store the new `sign_count` and `backed_up` after a sign-in.

use crate::cbor::{self, Item};
use crypto::{ct, p256, rsa, sha256};
use json::Value;
use session::base64url;

/// The longest `clientDataJSON` read, in bytes.
pub const MAX_CLIENT_DATA: usize = 16 * 1024;
/// The longest attestation object or authenticator data read, in bytes.
pub const MAX_AUTHENTICATOR_DATA: usize = 64 * 1024;
/// The shortest challenge taken (section 13.4.3).
pub const MIN_CHALLENGE: usize = 16;
/// The longest credential id (section 7.1).
pub const MAX_CREDENTIAL_ID: usize = 1023;
/// What to list in `pubKeyCredParams`: the COSE numbers of ES256 and RS256.
/// EdDSA (-8) is not among them, since `crypto` has no Ed25519.
pub const ALGORITHMS: [i32; 2] = [-7, -257];

const FLAG_USER_PRESENT: u8 = 1;
const FLAG_USER_VERIFIED: u8 = 1 << 2;
const FLAG_BACKUP_ELIGIBLE: u8 = 1 << 3;
const FLAG_BACKED_UP: u8 = 1 << 4;
const FLAG_ATTESTED: u8 = 1 << 6;
const FLAG_EXTENSIONS: u8 = 1 << 7;

/// What the answer has to fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expected<'a> {
    /// The bytes that this ceremony's request sent.
    pub challenge: &'a [u8],
    /// The origins of the site's own pages, `https://example.com`, compared
    /// byte for byte.
    pub origins: &'a [&'a str],
    /// The RP ID: the domain that the credentials belong to, `example.com`.
    pub rp_id: &'a str,
    /// Refuse an answer without a PIN, a fingerprint or the like. On unless
    /// the passkey is only a second step: without it, whoever holds the
    /// device can sign in. Ask with `userVerification: "required"`.
    pub user_verification: bool,
    /// The origins of other sites' pages that may show this site in a frame
    /// during the ceremony. Empty: no framing. A browser that says it was
    /// framed and not by whom is refused.
    pub framed_by: &'a [&'a str],
}

impl<'a> Expected<'a> {
    /// With user verification and no framing.
    pub fn new(challenge: &'a [u8], origins: &'a [&'a str], rp_id: &'a str) -> Expected<'a> {
        Expected { challenge, origins, rp_id, user_verification: true, framed_by: &[] }
    }
}

/// Why an answer was refused. For the server's log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not the JSON, the CBOR or the layout of the specification, or too long.
    Malformed,
    /// A sign-in where a registration belongs, or the other way round.
    Ceremony,
    /// Another challenge, or the expected one is shorter than `MIN_CHALLENGE`.
    Challenge,
    Origin,
    /// The page was in a frame of a site that is not in `framed_by`.
    Framed,
    /// The credential belongs to another RP ID.
    RelyingParty,
    /// Nobody touched the device.
    UserNotPresent,
    /// Verification was required, and the device did not do it.
    UserNotVerified,
    /// The backup flags contradict each other or the stored credential.
    Backup,
    /// A key that is neither ES256 nor RS256, or not a good one.
    Key,
    /// An attestation other than `none` and `packed` self attestation, or a
    /// bad one. Ask with `attestation: "none"`.
    Attestation,
    BadSignature,
}

/// What to store for a passkey: the credential record of section 4.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Credential {
    /// Names the credential. No two accounts may have the same.
    pub id: Vec<u8>,
    /// The COSE key, as the device sent it.
    pub public_key: Vec<u8>,
    pub sign_count: u32,
    /// The device checked the person at the registration.
    pub user_verified: bool,
    /// It may be copied to the person's other devices. Never changes.
    pub backup_eligible: bool,
    /// It was, so losing one device does not lose it.
    pub backed_up: bool,
    /// The model of the authenticator, which nothing here proves. Often zeros.
    pub aaguid: [u8; 16],
}

/// A sign-in that passed every check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignedIn {
    /// Store both.
    pub sign_count: u32,
    pub backed_up: bool,
    pub user_verified: bool,
    /// The counter did not go up. The credential may have been copied, or two
    /// answers may have crossed: a sign, not a proof (section 7.2). Passkeys
    /// that are kept in step between devices send 0 always, which is not this.
    pub counter_stuck: bool,
}

/// Checks a registration and gives what to store. `client_data` and
/// `attestation_object` are the `clientDataJSON` and `attestationObject` of the
/// browser's answer, as bytes.
pub fn register(client_data: &[u8], attestation_object: &[u8], expected: &Expected) -> Result<Credential, Refused> {
    check_client_data(client_data, "webauthn.create", expected)?;
    if attestation_object.len() > MAX_AUTHENTICATOR_DATA {
        return Err(Refused::Malformed);
    }
    let object = cbor::whole(attestation_object).ok_or(Refused::Malformed)?;
    let bytes = object.text_key("authData").and_then(Item::as_bytes).ok_or(Refused::Malformed)?;
    let data = AuthenticatorData::read(bytes)?;
    data.check(expected)?;
    let attested = data.attested.as_ref().ok_or(Refused::Malformed)?;
    let key = Key::read(attested.key)?;
    match (object.text_key("fmt"), object.text_key("attStmt")) {
        (Some(Item::Text("none")), Some(Item::Map(statement))) if statement.is_empty() => {}
        (Some(Item::Text("packed")), Some(statement @ Item::Map(_))) => {
            // Section 8.2, self attestation: no certificate, and the new key
            // itself signed.
            let signature = statement.text_key("sig").and_then(Item::as_bytes).ok_or(Refused::Attestation)?;
            let same_algorithm = statement.text_key("alg") == Some(&key.algorithm());
            if statement.text_key("x5c").is_some() || !same_algorithm || !key.verify(&signed_bytes(bytes, client_data), signature) {
                return Err(Refused::Attestation);
            }
        }
        _ => return Err(Refused::Attestation),
    }
    Ok(Credential {
        id: attested.id.to_vec(),
        public_key: attested.key.to_vec(),
        sign_count: data.sign_count,
        user_verified: data.has(FLAG_USER_VERIFIED),
        backup_eligible: data.has(FLAG_BACKUP_ELIGIBLE),
        backed_up: data.has(FLAG_BACKED_UP),
        aaguid: attested.aaguid,
    })
}

/// Checks a sign-in with the stored `credential`. `client_data`,
/// `authenticator_data` and `signature` are the `clientDataJSON`,
/// `authenticatorData` and `signature` of the browser's answer, as bytes.
///
/// It says that the holder of this credential is there. Whose account that is,
/// the caller knows from where it found the credential (see the module).
pub fn sign_in(credential: &Credential, client_data: &[u8], authenticator_data: &[u8], signature: &[u8], expected: &Expected) -> Result<SignedIn, Refused> {
    check_client_data(client_data, "webauthn.get", expected)?;
    let data = AuthenticatorData::read(authenticator_data)?;
    data.check(expected)?;
    // Section 6.1: a sign-in carries no key.
    if data.attested.is_some() {
        return Err(Refused::Malformed);
    }
    if data.has(FLAG_BACKUP_ELIGIBLE) != credential.backup_eligible {
        return Err(Refused::Backup);
    }
    if !Key::read(&credential.public_key)?.verify(&signed_bytes(authenticator_data, client_data), signature) {
        return Err(Refused::BadSignature);
    }
    let counts = data.sign_count != 0 || credential.sign_count != 0;
    Ok(SignedIn {
        sign_count: data.sign_count,
        backed_up: data.has(FLAG_BACKED_UP),
        user_verified: data.has(FLAG_USER_VERIFIED),
        counter_stuck: counts && data.sign_count <= credential.sign_count,
    })
}

/// What the device signs: its own data, then the hash of the browser's.
fn signed_bytes(authenticator_data: &[u8], client_data: &[u8]) -> Vec<u8> {
    [authenticator_data, &sha256(client_data)].concat()
}

fn check_client_data(bytes: &[u8], ceremony: &str, expected: &Expected) -> Result<(), Refused> {
    if bytes.len() > MAX_CLIENT_DATA {
        return Err(Refused::Malformed);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| Refused::Malformed)?;
    // "Any leading byte order mark (BOM) must be stripped" (section 7.1).
    let data = json::decode(text.strip_prefix('\u{feff}').unwrap_or(text)).map_err(|_| Refused::Malformed)?;
    let member = |name: &str| data.get(name).and_then(Value::as_str).ok_or(Refused::Malformed);
    if member("type")? != ceremony {
        return Err(Refused::Ceremony);
    }
    let same = ct::eq(member("challenge")?.as_bytes(), base64url::encode(expected.challenge).as_bytes());
    if expected.challenge.len() < MIN_CHALLENGE || !same {
        return Err(Refused::Challenge);
    }
    if !expected.origins.contains(&member("origin")?) {
        return Err(Refused::Origin);
    }
    let crossed = match data.get("crossOrigin") {
        None => false,
        Some(Value::Bool(crossed)) => *crossed,
        Some(_) => return Err(Refused::Malformed),
    };
    match data.get("topOrigin") {
        None if crossed => Err(Refused::Framed),
        None => Ok(()),
        Some(_) if expected.framed_by.contains(&member("topOrigin")?) => Ok(()),
        Some(_) => Err(Refused::Framed),
    }
}

/// The authenticator data of section 6.1.
struct AuthenticatorData<'a> {
    rp_id_hash: &'a [u8],
    flags: u8,
    sign_count: u32,
    attested: Option<Attested<'a>>,
}

/// The attested credential data of section 6.5.1.
struct Attested<'a> {
    aaguid: [u8; 16],
    id: &'a [u8],
    key: &'a [u8],
}

impl<'a> AuthenticatorData<'a> {
    fn read(bytes: &'a [u8]) -> Result<AuthenticatorData<'a>, Refused> {
        if bytes.len() > MAX_AUTHENTICATOR_DATA {
            return Err(Refused::Malformed);
        }
        Self::parts(bytes).ok_or(Refused::Malformed)
    }

    fn parts(bytes: &'a [u8]) -> Option<AuthenticatorData<'a>> {
        let (rp_id_hash, rest) = bytes.split_at_checked(32)?;
        let (flags, rest) = rest.split_first()?;
        let (sign_count, mut rest) = rest.split_first_chunk::<4>()?;
        let mut attested = None;
        if flags & FLAG_ATTESTED != 0 {
            let (aaguid, more) = rest.split_first_chunk::<16>()?;
            let (length, more) = more.split_first_chunk::<2>()?;
            let (id, more) = more.split_at_checked(usize::from(u16::from_be_bytes(*length)))?;
            if id.is_empty() || id.len() > MAX_CREDENTIAL_ID {
                return None;
            }
            let (key, more) = more.split_at_checked(cbor::first(more)?.1)?;
            attested = Some(Attested { aaguid: *aaguid, id, key });
            rest = more;
        }
        // Extension results are read past, not looked at.
        let ended = match flags & FLAG_EXTENSIONS {
            0 => rest.is_empty(),
            _ => matches!(cbor::whole(rest), Some(Item::Map(_))),
        };
        ended.then_some(AuthenticatorData { rp_id_hash, flags: *flags, sign_count: u32::from_be_bytes(*sign_count), attested })
    }

    fn has(&self, flag: u8) -> bool {
        self.flags & flag != 0
    }

    /// The steps that both ceremonies share.
    fn check(&self, expected: &Expected) -> Result<(), Refused> {
        if self.rp_id_hash != sha256(expected.rp_id.as_bytes()) {
            return Err(Refused::RelyingParty);
        }
        if !self.has(FLAG_USER_PRESENT) {
            return Err(Refused::UserNotPresent);
        }
        if expected.user_verification && !self.has(FLAG_USER_VERIFIED) {
            return Err(Refused::UserNotVerified);
        }
        if self.has(FLAG_BACKED_UP) && !self.has(FLAG_BACKUP_ELIGIBLE) {
            return Err(Refused::Backup);
        }
        Ok(())
    }
}

/// A credential's public key (COSE_Key, RFC 9052, section 7).
enum Key {
    Es256(p256::VerifyingKey),
    Rs256(rsa::PublicKey),
}

impl Key {
    /// Section 5.8.5: the key type and the curve have to be the algorithm's.
    fn read(cose: &[u8]) -> Result<Key, Refused> {
        let map = cbor::whole(cose).ok_or(Refused::Key)?;
        let bytes = |label: u64| map.get(&Item::Negative(label)).and_then(Item::as_bytes).ok_or(Refused::Key);
        // kty is label 1 and alg is label 3; -1, -2 and -3 depend on kty.
        match (map.get(&Item::Unsigned(1)), map.get(&Item::Unsigned(3))) {
            (Some(Item::Unsigned(2)), Some(&ES256)) if map.get(&Item::Negative(0)) == Some(&Item::Unsigned(1)) => {
                let (x, y) = (bytes(1)?, bytes(2)?);
                if x.len() != 32 || y.len() != 32 {
                    return Err(Refused::Key);
                }
                p256::VerifyingKey::from_bytes(&[&[4], x, y].concat()).map(Key::Es256).map_err(|_| Refused::Key)
            }
            (Some(Item::Unsigned(3)), Some(&RS256)) => {
                rsa::PublicKey::from_components(bytes(0)?, bytes(1)?).map(Key::Rs256).map_err(|_| Refused::Key)
            }
            _ => Err(Refused::Key),
        }
    }

    fn algorithm(&self) -> Item<'static> {
        match self {
            Key::Es256(_) => ES256,
            Key::Rs256(_) => RS256,
        }
    }

    /// Section 6.5.5: an ES256 signature is in DER here, unlike in a JWT.
    fn verify(&self, message: &[u8], signature: &[u8]) -> bool {
        match self {
            Key::Es256(key) => p256::Signature::from_der(signature).is_ok_and(|s| key.verify(message, &s).is_ok()),
            Key::Rs256(key) => rsa::verify_pkcs1_v15(key, rsa::Hash::Sha256, message, signature).is_ok(),
        }
    }
}

/// -7 and -257, as CBOR writes them.
const ES256: Item = Item::Negative(6);
const RS256: Item = Item::Negative(256);

#[cfg(test)]
mod tests;
