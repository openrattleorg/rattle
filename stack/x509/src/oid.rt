//! The object identifiers that this crate knows, as the content bytes of their
//! DER encoding. Identifiers are compared as bytes (see `der::oid`), so a table
//! needs no decoder. Each constant says its dotted form and where it is defined.

/// 1.2.840.10045.2.1, id-ecPublicKey (RFC 5480 section 2.1.1).
pub const EC_PUBLIC_KEY: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01];
/// 1.2.840.10045.3.1.7, secp256r1 or P-256 (RFC 5480 section 2.1.1.1).
pub const SECP256R1: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07];
/// 1.3.132.0.34, secp384r1 or P-384.
pub const SECP384R1: &[u8] = &[0x2B, 0x81, 0x04, 0x00, 0x22];
/// 1.3.132.0.35, secp521r1 or P-521.
pub const SECP521R1: &[u8] = &[0x2B, 0x81, 0x04, 0x00, 0x23];
/// 1.2.840.113549.1.1.1, rsaEncryption (RFC 8017 appendix A.1).
pub const RSA_ENCRYPTION: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01];
/// 1.3.101.112, id-Ed25519 (RFC 8410).
pub const ED25519: &[u8] = &[0x2B, 0x65, 0x70];

/// 1.2.840.113549.1.1.11, sha256WithRSAEncryption (RFC 8017 appendix A.2.4).
pub const SHA256_WITH_RSA: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0B];
/// 1.2.840.113549.1.1.12, sha384WithRSAEncryption.
pub const SHA384_WITH_RSA: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0C];
/// 1.2.840.113549.1.1.13, sha512WithRSAEncryption.
pub const SHA512_WITH_RSA: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0D];
/// 1.2.840.10045.4.3.2, ecdsa-with-SHA256 (RFC 5758 section 3.2).
pub const ECDSA_WITH_SHA256: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x02];
/// 1.2.840.10045.4.3.3, ecdsa-with-SHA384.
pub const ECDSA_WITH_SHA384: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x03];
/// 1.2.840.10045.4.3.4, ecdsa-with-SHA512.
pub const ECDSA_WITH_SHA512: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x04];

/// 2.5.4.3, commonName.
pub const COMMON_NAME: &[u8] = &[0x55, 0x04, 0x03];

/// 2.5.29.14, subjectKeyIdentifier (RFC 5280 section 4.2.1.2).
pub const SUBJECT_KEY_IDENTIFIER: &[u8] = &[0x55, 0x1D, 0x0E];
/// 2.5.29.15, keyUsage (4.2.1.3).
pub const KEY_USAGE: &[u8] = &[0x55, 0x1D, 0x0F];
/// 2.5.29.17, subjectAltName (4.2.1.6).
pub const SUBJECT_ALT_NAME: &[u8] = &[0x55, 0x1D, 0x11];
/// 2.5.29.19, basicConstraints (4.2.1.9).
pub const BASIC_CONSTRAINTS: &[u8] = &[0x55, 0x1D, 0x13];
/// 2.5.29.30, nameConstraints (4.2.1.10).
pub const NAME_CONSTRAINTS: &[u8] = &[0x55, 0x1D, 0x1E];
/// 2.5.29.35, authorityKeyIdentifier (4.2.1.1).
pub const AUTHORITY_KEY_IDENTIFIER: &[u8] = &[0x55, 0x1D, 0x23];
/// 2.5.29.37, extKeyUsage (4.2.1.12).
pub const EXT_KEY_USAGE: &[u8] = &[0x55, 0x1D, 0x25];

/// 2.5.29.37.0, anyExtendedKeyUsage.
pub const ANY_EXTENDED_KEY_USAGE: &[u8] = &[0x55, 0x1D, 0x25, 0x00];
/// 1.3.6.1.5.5.7.3.1, id-kp-serverAuth.
pub const SERVER_AUTH: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x01];
/// 1.3.6.1.5.5.7.3.2, id-kp-clientAuth.
pub const CLIENT_AUTH: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x02];
