//! SHA-2 (256, 384, 512), HMAC with the three, SHA-1 and HMAC-SHA-1 (only for what older standards ask of them), RSA signatures, P-384 signature verification, HKDF, PBKDF2, ChaCha20-Poly1305, AES-GCM, X25519, ECDSA P-256,
//! random bytes of the operating system and constant-time compare.
//!
//! Plain Rust, tested: each module is checked against the published test
//! vectors and, for the larger sets, against Python's `hashlib` and `hmac`.
//! Only SHA-256, SHA-384, SHA-512, HMAC-SHA-256, HKDF-SHA-256,
//! PBKDF2-HMAC-SHA-256, ChaCha20, Poly1305, the AEAD built from them, AES-GCM, the function
//! `x25519(k, u)` (not `public_key` or `shared_secret` around it) and the Montgomery arithmetic
//! under P-256 are proved, against FIPS 180-4, FIPS 198-1, RFC 5869, RFC 8018, RFC 8439, FIPS 197,
//! SP 800-38D, RFC 7748 and arithmetic mod `m` (the README says what that covers); no theorem covers the rest. It has had no outside review, and
//! nothing checks by machine that the running time is independent of secrets.
//! Do not put it in front of the internet on the strength of these tests. The
//! tests are in a `mod tests` at the bottom of each source file.

pub mod sha2;
pub mod sha1;
pub mod hmac;
pub mod hkdf;
pub mod pbkdf2;
pub mod ct;
pub mod chacha20;
pub mod poly1305;
pub mod aead;
pub mod aes;
pub mod ghash;
pub mod gcm;
pub mod random;
pub mod x25519;
mod mont;
pub mod p256;
pub mod rsa;
pub mod rsa_sign;
pub mod p384;
pub mod ecdh_p256;
#[cfg(test)]
mod testbig;
#[cfg(test)]
mod rfc8439_vectors;
#[cfg(test)]
mod ecdh_p256_vectors;

pub use sha2::{sha256, sha384, sha512};
pub use hmac::{hmac_sha1, HmacSha1, hmac_sha256, hmac_sha384, hmac_sha512, HmacSha256, HmacSha384, HmacSha512};
pub use ct::eq;
pub use pbkdf2::pbkdf2_sha256;
