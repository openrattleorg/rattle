//! The one error type of this crate. Every refusal names its cause, and the
//! text of an error is fixed: it is never made from the input, so it can go
//! into a log.

use std::fmt;

/// Why a certificate (or a part of it) was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A header or a length runs past the end of the input.
    Truncated,
    /// Bytes are left over after a structure that has to end there.
    TrailingData,
    /// The input is longer than `MAX_CERT_LEN`, or a list is longer than its limit.
    TooLarge,
    /// A tag other than the one the structure has at this place.
    UnexpectedTag,
    /// A tag with a number of 31 or more (the multi-byte form of X.690 8.1.2.4).
    HighTagNumber,
    /// The length `0x80` (X.690 8.1.3.6): DER has only definite lengths.
    IndefiniteLength,
    /// A length that is not the shortest encoding, or one with more than four length bytes.
    BadLength,
    /// An INTEGER that is empty or has a needless leading byte.
    BadInteger,
    /// A BOOLEAN that is not `0x00` or `0xFF`, or an explicit DEFAULT value.
    BadBoolean,
    /// A NULL with content.
    BadNull,
    /// An OBJECT IDENTIFIER that is empty or has a padded or unfinished arc.
    BadOid,
    /// A BIT STRING with a wrong count of unused bits or with unused bits that are set.
    BadBitString,
    /// A UTCTime or GeneralizedTime that is not in the form of RFC 5280 section 4.1.2.5.
    BadTime,
    /// A string whose bytes do not fit its type, or an empty one.
    BadString,
    /// A version that is not v1 or v3, or a v1 that was written out.
    BadVersion,
    /// A serial number that is negative, not minimal or longer than 20 bytes. From the
    /// verifier also zero, in the server's certificate.
    BadSerial,
    /// A Name that is empty where it may not be, or built wrongly.
    BadName,
    /// An AlgorithmIdentifier with parameters that its algorithm does not allow.
    BadAlgorithm,
    /// The signature algorithm of the certificate differs from the one inside it (RFC 5280 4.1.1.2).
    AlgorithmMismatch,
    /// A public key that is not shaped as its algorithm says.
    BadPublicKey,
    /// `notAfter` before `notBefore`.
    BadValidity,
    /// An issuerUniqueID or subjectUniqueID (RFC 5280 4.1.2.8).
    UniqueIdentifier,
    /// An extension that is built wrongly, or that is not allowed here.
    BadExtension,
    /// An extension twice (RFC 5280 section 4.2).
    DuplicateExtension,
    /// A critical extension that this crate does not process.
    UnknownCriticalExtension,
    /// A GeneralName that is built wrongly.
    BadGeneralName,
}

impl Error {
    /// A fixed description.
    pub fn text(self) -> &'static str {
        match self {
            Error::Truncated => "a length runs past the end of the input",
            Error::TrailingData => "bytes are left over after the structure",
            Error::TooLarge => "the input or a list in it is too large",
            Error::UnexpectedTag => "an unexpected tag",
            Error::HighTagNumber => "a tag with a number of 31 or more",
            Error::IndefiniteLength => "an indefinite length",
            Error::BadLength => "a length that is not the shortest encoding or is too long",
            Error::BadInteger => "an INTEGER that is empty or has a needless leading byte",
            Error::BadBoolean => "a BOOLEAN that is not 0x00 or 0xFF, or a written-out default",
            Error::BadNull => "a NULL with content",
            Error::BadOid => "an OBJECT IDENTIFIER that is empty or badly encoded",
            Error::BadBitString => "a BIT STRING with wrong unused bits",
            Error::BadTime => "a time that is not in the form of RFC 5280 section 4.1.2.5",
            Error::BadString => "a string that does not fit its type",
            Error::BadVersion => "a version other than v1 or v3, or a written-out v1",
            Error::BadSerial => "a serial number that is negative, padded or over 20 bytes, or zero in a server certificate",
            Error::BadName => "a Name that is built wrongly",
            Error::BadAlgorithm => "an AlgorithmIdentifier with parameters that its algorithm does not allow",
            Error::AlgorithmMismatch => "the two signature algorithms of the certificate differ",
            Error::BadPublicKey => "a public key that is not shaped as its algorithm says",
            Error::BadValidity => "notAfter is before notBefore",
            Error::UniqueIdentifier => "a unique identifier, which RFC 5280 forbids",
            Error::BadExtension => "an extension that is built wrongly or not allowed here",
            Error::DuplicateExtension => "an extension that appears twice",
            Error::UnknownCriticalExtension => "a critical extension that is not processed",
            Error::BadGeneralName => "a GeneralName that is built wrongly",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
