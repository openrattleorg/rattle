//! `Certificate::parse`: one X.509 certificate (RFC 5280 section 4.1) from its
//! DER bytes, strictly, with no allocation that grows faster than the input.
//!
//! ```text
//! Certificate  ::= SEQUENCE { tbsCertificate, signatureAlgorithm, signatureValue BIT STRING }
//! TBSCertificate ::= SEQUENCE {
//!     version [0] EXPLICIT INTEGER DEFAULT v1, serialNumber INTEGER,
//!     signature AlgorithmIdentifier, issuer Name, validity SEQUENCE { notBefore, notAfter },
//!     subject Name, subjectPublicKeyInfo,
//!     issuerUniqueID [1] IMPLICIT BIT STRING OPTIONAL, subjectUniqueID [2] ... OPTIONAL,
//!     extensions [3] EXPLICIT Extensions OPTIONAL }
//! ```
//!
//! # What this decides, and what it leaves to the verifier
//!
//! This is the syntax and the rules that one certificate has by itself. It does
//! **not** check a signature, a date against the clock, a name against a host, a
//! path, a trust anchor or a revocation: those are the verifier's, and need the
//! other certificates or the time. The fields are there for it, as views into the input.
//!
//! The rules that fail a parse:
//!
//! - **Size.** At most [`MAX_CERT_LEN`] bytes (65,536). A certificate for the public web is
//!   a few KB; the limit keeps a peer from handing over megabytes to parse.
//! - **DER.** Every rule of the `der` module, all the way down.
//! - **Version.** Absent (v1) or 2 (v3). A written-out 0 (DER omits defaults) and 1 (v2) are
//!   refused ([`Error::BadVersion`]). Extensions in a v1 certificate are refused.
//! - **Serial.** Not negative, and at most 20 bytes once the sign byte is taken off
//!   (4.1.2.2). RFC 5280 says "positive", but zero is read: a real root that servers
//!   send (Go Daddy Root Certificate Authority - G2) has serial 0, and a parser that
//!   refuses it cannot read the chain. A verifier that wants to refuse a leaf with
//!   serial 0 can ([`Certificate::serial`] is `[0]` then).
//! - **The two algorithm copies.** `signature` inside the TBS must equal the outer
//!   `signatureAlgorithm` byte for byte (4.1.1.2).
//! - **Issuer.** Not empty (4.1.2.4).
//! - **Validity.** `notBefore` is not after `notAfter`. Times are read as `time`
//!   says. Whether the certificate is valid *now* is the verifier's question.
//! - **Subject.** If it is empty, the subject alternative name must exist and be
//!   critical (4.1.2.6).
//! - **Unique identifiers.** Refused: they must not appear in a certificate that a
//!   CA issues (4.1.2.8) and no one uses them.
//! - **Signature value.** A BIT STRING without unused bits (the signatures here
//!   are whole bytes).
//! - **Extensions.** The `extensions` module's rules.
//! - **Nothing after the certificate.** [`Error::TrailingData`].
//!
//! The work is linear in the length of the input and the number of items is
//! capped (`extensions::MAX_EXTENSIONS` and `MAX_NAMES`), so the time is bounded
//! by the size limit.

use crate::algorithm::{SignatureAlgorithmId, SubjectPublicKeyInfo};
use crate::der::{self, context, context_primitive, tag, Reader};
use crate::error::{Error, Result};
use crate::extensions::{self, Extensions};
use crate::name::Name;
use crate::time::{self, UnixTime};

/// The largest certificate that is parsed, in bytes.
pub const MAX_CERT_LEN: usize = 65_536;

/// The longest serial number, in bytes without the sign byte (RFC 5280 4.1.2.2).
pub const MAX_SERIAL_LEN: usize = 20;

/// The version field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    V1,
    V3,
}

/// A parsed certificate. All byte fields are views into the input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate<'a> {
    /// The whole certificate.
    pub der: &'a [u8],
    /// The `tbsCertificate` with its header: the bytes that the signature covers.
    pub tbs: &'a [u8],
    pub version: Version,
    /// The serial as big-endian digits with no leading zero.
    pub serial: &'a [u8],
    pub signature_algorithm: SignatureAlgorithmId<'a>,
    /// The signature bytes (the BIT STRING's content, no unused bits).
    pub signature: &'a [u8],
    pub issuer: Name<'a>,
    pub subject: Name<'a>,
    pub not_before: UnixTime,
    pub not_after: UnixTime,
    pub public_key: SubjectPublicKeyInfo<'a>,
    pub extensions: Extensions<'a>,
}

impl<'a> Certificate<'a> {
    pub fn parse(der: &'a [u8]) -> Result<Certificate<'a>> {
        if der.len() > MAX_CERT_LEN {
            return Err(Error::TooLarge);
        }
        let mut top = Reader::new(der);
        let cert = top.expect(tag::SEQUENCE)?;
        top.finish()?;
        let mut r = Reader::new(cert.content);
        let tbs = r.expect(tag::SEQUENCE)?;
        let outer_alg = SignatureAlgorithmId::parse(r.expect(tag::SEQUENCE)?)?;
        let signature = der::bit_string_bytes(r.expect(tag::BIT_STRING)?.content)?;
        r.finish()?;
        if signature.is_empty() {
            return Err(Error::BadBitString);
        }

        let mut t = Reader::new(tbs.content);
        let version = match t.optional(context(0))? {
            None => Version::V1,
            Some(v) => {
                let mut inner = Reader::new(v.content);
                let n = der::small_integer(inner.expect(tag::INTEGER)?.content)?;
                inner.finish()?;
                if n != 2 {
                    return Err(Error::BadVersion);
                }
                Version::V3
            }
        };
        let serial = der::non_negative_integer(t.expect(tag::INTEGER)?.content).map_err(|_| Error::BadSerial)?;
        if serial.len() > MAX_SERIAL_LEN {
            return Err(Error::BadSerial);
        }
        let inner_alg = SignatureAlgorithmId::parse(t.expect(tag::SEQUENCE)?)?;
        if inner_alg.der != outer_alg.der {
            return Err(Error::AlgorithmMismatch);
        }
        let issuer = Name::parse(t.expect(tag::SEQUENCE)?)?;
        if issuer.is_empty() {
            return Err(Error::BadName);
        }
        let validity = t.expect(tag::SEQUENCE)?;
        let mut v = Reader::new(validity.content);
        let not_before = time::parse(v.read()?)?;
        let not_after = time::parse(v.read()?)?;
        v.finish()?;
        if not_after < not_before {
            return Err(Error::BadValidity);
        }
        let subject = Name::parse(t.expect(tag::SEQUENCE)?)?;
        let public_key = SubjectPublicKeyInfo::parse(t.expect(tag::SEQUENCE)?)?;
        if t.peek_tag() == Some(context_primitive(1)) || t.peek_tag() == Some(context_primitive(2)) {
            return Err(Error::UniqueIdentifier);
        }
        let extensions = match t.optional(context(3))? {
            None => Extensions::default(),
            Some(_) if version == Version::V1 => return Err(Error::BadExtension),
            Some(e) => extensions::parse(e.content)?,
        };
        t.finish()?;
        if subject.is_empty() && !(extensions.subject_alt_name.is_some() && extensions.subject_alt_name_critical) {
            return Err(Error::BadName);
        }
        Ok(Certificate {
            der,
            tbs: tbs.raw,
            version,
            serial,
            signature_algorithm: outer_alg,
            signature,
            issuer,
            subject,
            not_before,
            not_after,
            public_key,
            extensions,
        })
    }
}
