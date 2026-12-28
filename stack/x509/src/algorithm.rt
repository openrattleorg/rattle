//! Signature algorithms and public keys: the `AlgorithmIdentifier` of a
//! signature and the `SubjectPublicKeyInfo` of a key, read and checked for
//! shape. **Nothing here verifies a signature or checks that a point is on its
//! curve**; that is for the crypto code that uses a key (a later step).
//!
//! # Signature algorithms
//!
//! The ones this crate names are those that public chains use (41 hosts measured in
//! December 2026 used SHA-256 and SHA-384 only, and SHA-512 is named too): ECDSA with SHA-256, SHA-384 and SHA-512, and RSA
//! PKCS#1 v1.5 with the same hashes, and Ed25519 for private chains. Each one
//! has exactly the parameters its RFC says: ECDSA and Ed25519 have none
//! (RFC 5758 section 3.2, RFC 8410 section 3), and RSA has a NULL (RFC 8017
//! appendix A.2.4). Anything else (SHA-1, MD5, RSASSA-PSS, a new algorithm) is
//! [`SignatureAlgorithm::Unknown`]: it parses, so that a chain with a spare
//! certificate does not fail, and no verifier may accept a signature with it.
//! The bytes of the identifier are kept, because RFC 5280 section 4.1.1.2 wants
//! the two copies in a certificate to be the same.
//!
//! # Public keys
//!
//! | Algorithm | Parameters | Key | Checked here |
//! |---|---|---|---|
//! | rsaEncryption | NULL | `RSAPublicKey { n, e }` | `n` and `e` are positive, minimal; `n` is odd and 512 to 16384 bits; `e` is odd, 3 to 2^33 - 1 |
//! | id-ecPublicKey | a curve: P-256, P-384 or P-521 | an uncompressed point `04 X Y` | the length for the curve (65, 97, 133 bytes) and the `04` |
//! | id-Ed25519 | none | 32 bytes | the length |
//!
//! Policy (a RSA key under 2048 bits, an exponent under 65537) is not decided
//! here: the verifier does that, so that a lint or a test tool can still read
//! the certificate. Any other algorithm, or a curve that is not named, is
//! [`PublicKey::Unknown`].

use crate::der::{self, tag, Reader, Tlv};
use crate::error::{Error, Result};
use crate::oid;

/// The signature algorithms that a verifier may use, and `Unknown` for the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignatureAlgorithm {
    EcdsaSha256,
    EcdsaSha384,
    EcdsaSha512,
    RsaPkcs1Sha256,
    RsaPkcs1Sha384,
    RsaPkcs1Sha512,
    Ed25519,
    Unknown,
}

/// An `AlgorithmIdentifier` of a signature: what it names, and its bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignatureAlgorithmId<'a> {
    pub algorithm: SignatureAlgorithm,
    /// The whole encoding, header included: two copies are equal if these are equal.
    pub der: &'a [u8],
}

impl<'a> SignatureAlgorithmId<'a> {
    pub fn parse(tlv: Tlv<'a>) -> Result<SignatureAlgorithmId<'a>> {
        if tlv.tag != tag::SEQUENCE {
            return Err(Error::UnexpectedTag);
        }
        let mut r = Reader::new(tlv.content);
        let id = der::oid(r.expect(tag::OID)?.content)?;
        let params = r.optional_any()?;
        r.finish()?;
        let (algorithm, null_params) = match id {
            _ if id == oid::ECDSA_WITH_SHA256 => (SignatureAlgorithm::EcdsaSha256, false),
            _ if id == oid::ECDSA_WITH_SHA384 => (SignatureAlgorithm::EcdsaSha384, false),
            _ if id == oid::ECDSA_WITH_SHA512 => (SignatureAlgorithm::EcdsaSha512, false),
            _ if id == oid::SHA256_WITH_RSA => (SignatureAlgorithm::RsaPkcs1Sha256, true),
            _ if id == oid::SHA384_WITH_RSA => (SignatureAlgorithm::RsaPkcs1Sha384, true),
            _ if id == oid::SHA512_WITH_RSA => (SignatureAlgorithm::RsaPkcs1Sha512, true),
            _ if id == oid::ED25519 => (SignatureAlgorithm::Ed25519, false),
            _ => return Ok(SignatureAlgorithmId { algorithm: SignatureAlgorithm::Unknown, der: tlv.raw }),
        };
        match (params, null_params) {
            (None, false) => {}
            (Some(p), true) if p.tag == tag::NULL => der::null(p.content)?,
            _ => return Err(Error::BadAlgorithm),
        }
        Ok(SignatureAlgorithmId { algorithm, der: tlv.raw })
    }
}

/// The named curves of a public key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    P256,
    P384,
    P521,
}

impl Curve {
    /// The length of an uncompressed point `04 X Y` on this curve.
    pub fn point_len(self) -> usize {
        match self {
            Curve::P256 => 65,
            Curve::P384 => 97,
            Curve::P521 => 133,
        }
    }
}

/// A public key, as bytes that point into the certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublicKey<'a> {
    /// Big-endian `n` and `e`, with no leading zero byte.
    Rsa { modulus: &'a [u8], exponent: &'a [u8] },
    /// The uncompressed point, `04 X Y`. Not checked to be on the curve.
    Ec { curve: Curve, point: &'a [u8] },
    Ed25519(&'a [u8]),
    /// An algorithm (or, for id-ecPublicKey, a curve) that this crate does not
    /// know: the content bytes of its identifier.
    Unknown(&'a [u8]),
}

/// A `SubjectPublicKeyInfo`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubjectPublicKeyInfo<'a> {
    /// The whole encoding, header included.
    pub der: &'a [u8],
    pub key: PublicKey<'a>,
}

/// Bounds of an RSA modulus, in bits, that the parser takes (policy is the verifier's).
pub const RSA_MIN_BITS: usize = 512;
pub const RSA_MAX_BITS: usize = 16384;
/// An RSA public exponent is below this (the same limit as `ring`'s).
const RSA_MAX_EXPONENT: u64 = 1 << 33;

impl<'a> SubjectPublicKeyInfo<'a> {
    pub fn parse(tlv: Tlv<'a>) -> Result<SubjectPublicKeyInfo<'a>> {
        if tlv.tag != tag::SEQUENCE {
            return Err(Error::UnexpectedTag);
        }
        let mut r = Reader::new(tlv.content);
        let alg = r.expect(tag::SEQUENCE)?;
        let bits = r.expect(tag::BIT_STRING)?;
        r.finish()?;
        let key_bytes = der::bit_string_bytes(bits.content).map_err(|_| Error::BadPublicKey)?;
        let mut a = Reader::new(alg.content);
        let id = der::oid(a.expect(tag::OID)?.content)?;
        let params = a.optional_any()?;
        a.finish()?;
        let key = if id == oid::RSA_ENCRYPTION {
            match params {
                Some(p) if p.tag == tag::NULL => der::null(p.content)?,
                _ => return Err(Error::BadAlgorithm),
            }
            parse_rsa(key_bytes)?
        } else if id == oid::EC_PUBLIC_KEY {
            let p = params.ok_or(Error::BadAlgorithm)?;
            if p.tag != tag::OID {
                return Err(Error::BadAlgorithm);
            }
            let curve_id = der::oid(p.content)?;
            let curve = if curve_id == oid::SECP256R1 {
                Curve::P256
            } else if curve_id == oid::SECP384R1 {
                Curve::P384
            } else if curve_id == oid::SECP521R1 {
                Curve::P521
            } else {
                return Ok(SubjectPublicKeyInfo { der: tlv.raw, key: PublicKey::Unknown(curve_id) });
            };
            if key_bytes.len() != curve.point_len() || key_bytes[0] != 0x04 {
                return Err(Error::BadPublicKey);
            }
            PublicKey::Ec { curve, point: key_bytes }
        } else if id == oid::ED25519 {
            if params.is_some() || key_bytes.len() != 32 {
                return Err(Error::BadPublicKey);
            }
            PublicKey::Ed25519(key_bytes)
        } else {
            PublicKey::Unknown(id)
        };
        Ok(SubjectPublicKeyInfo { der: tlv.raw, key })
    }
}

fn parse_rsa(bytes: &[u8]) -> Result<PublicKey<'_>> {
    let bad = Error::BadPublicKey;
    let mut outer = Reader::new(bytes);
    let seq = outer.expect(tag::SEQUENCE).map_err(|_| bad)?;
    outer.finish().map_err(|_| bad)?;
    let mut r = Reader::new(seq.content);
    let n = r.expect(tag::INTEGER).map_err(|_| bad)?;
    let e = r.expect(tag::INTEGER).map_err(|_| bad)?;
    r.finish().map_err(|_| bad)?;
    let modulus = der::positive_integer(n.content).map_err(|_| bad)?;
    let exponent = der::positive_integer(e.content).map_err(|_| bad)?;
    let bits = modulus.len() * 8 - modulus[0].leading_zeros() as usize;
    if !(RSA_MIN_BITS..=RSA_MAX_BITS).contains(&bits) || modulus[modulus.len() - 1] & 1 == 0 {
        return Err(bad);
    }
    if exponent.len() > 5 {
        return Err(bad);
    }
    let value = exponent.iter().fold(0u64, |acc, &b| (acc << 8) | u64::from(b));
    if !(3..RSA_MAX_EXPONENT).contains(&value) || value & 1 == 0 {
        return Err(bad);
    }
    Ok(PublicKey::Rsa { modulus, exponent })
}
