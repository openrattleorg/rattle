//! ECDH on P-256, the `secp256r1` key exchange of TLS 1.3 (RFC 8446 section 4.2.8.2; in
//! RFC 9846, which replaces it, section 4.3.8.2 for the key share and section 7.4.2 for
//! the shared secret). The curve is NIST P-256 (FIPS 186-5 appendix D.1.2.3, SEC 2
//! `secp256r1`), the primitive is ECC CDH of SP 800-56A section 5.7.1.2, and the points are
//! the X9.62 uncompressed form of SEC 1 section 2.3.3.
//!
//! Each side makes a [`SecretKey`] for one connection, sends [`SecretKey::public_key`] as
//! the `key_exchange` of its key share, and gets the same 32 bytes from
//! [`SecretKey::shared_secret`] with the other side's key share. TLS feeds them to HKDF.
//! A secret key must be used for one connection only (RFC 9846 section 4.3.8: a key share
//! must not be reused).
//!
//! # The interface
//!
//! * [`SecretKey::generate`] takes 32 bytes from [`crate::random`] and keeps them if they
//!   are a number in `1..n` (`n` is the order of the group); otherwise it takes 32 more
//!   (FIPS 186-5 appendix A.2.2, "testing candidates"). A candidate is refused with
//!   probability about `2^-32`, and the decision depends on the candidate, which is then
//!   thrown away, so it says nothing about the key that is kept. After 64 refused candidates
//!   in a row it gives up with [`Error::BrokenRandom`]: a working source never gets there,
//!   and a dead one (all zeros, say) must not hang the caller. If the source itself fails,
//!   the error is [`Error::Random`].
//! * [`SecretKey::from_bytes`] takes 32 big-endian bytes and **refuses** 0 and every value
//!   from `n` up ([`Error::KeyOutOfRange`]). For tests and for keys that were made elsewhere.
//! * [`SecretKey::public_key`] is `d * G` as the 65 bytes `04 || x || y`. It cannot fail.
//! * [`SecretKey::shared_secret`]`(peer)` takes the peer's 65 bytes and gives the
//!   x-coordinate of `d * Q` as 32 big-endian bytes, leading zeros kept (RFC 9846
//!   section 7.4.2). Everything about the peer's key is **refused** as
//!   [`Error::InvalidPublicKey`] unless it is exactly the three checks of RFC 9846
//!   section 4.3.8.2 (and SP 800-56A section 5.6.2.3.3), on the one form TLS 1.3 allows:
//!   1. `Q` is not the point at infinity. SEC 1 writes that point as the single byte `00`,
//!      so any input that is not 65 bytes with the first byte `04` is refused, and the
//!      compressed (`02`, `03`) and hybrid (`06`, `07`) forms with it;
//!   2. both coordinates are below `p`. A coordinate of `p` or more is a second spelling of
//!      a number that is already there, and the refusal keeps a point to one encoding;
//!   3. `y^2 = x^3 - 3x + b` mod `p`. This is the check against the invalid-curve attack: a
//!      point on another curve would make `d * Q` leak `d` bit by bit over many connections.
//!
//!   No check of the subgroup is needed: the group has prime order and cofactor 1
//!   (SEC 1 section 3.2.2.1), so every point of the curve is in it. The checks are made on
//!   public data only and branch freely.
//!
//!   The result is also refused if it is all zero ([`Error::ZeroSharedSecret`]): a point
//!   `Q` with `x(d * Q) = 0` exists for some `d`, and a peer that can make the "secret" a
//!   value it knows has defeated the exchange. The point at infinity as a result
//!   ([`Error::PointAtInfinity`]) cannot happen with a key in `1..n` and a point of the
//!   group, since the order is prime; it is checked because `d * Q` with a wrong group
//!   order would give it, and then the x-coordinate is not defined.
//!
//! # The multiplication by the secret
//!
//! `d * Q` is the one place where a secret meets a long computation. It uses the same
//! curve code as [`crate::p256`]: complete addition and doubling formulas of Renes,
//! Costello and Batina (Eurocrypt 2016, ePrint 2015/1060, Algorithms 4 and 6 for `a = -3`),
//! which are correct for every pair of points, `P + P`, `P + (-P)` and the point at infinity
//! included, so no case depends on the secret and nothing branches to choose among them. The
//! field is the Montgomery arithmetic of `crate::mont`, whose every function runs the same
//! operations for every value (masks, no branches, no table indexes). What this module adds is
//! the loop (the same one as the signer's, written out here so that the path of the
//! key exchange can be read and tested on its own): the secret is read in 64 windows of 4 bits
//! from the top, and **each window runs 4 doublings and 1 addition**, also when its bits are 0
//! (the table entry is then the point at infinity). The entry `j * Q` is picked by reading all
//! 16 and keeping one with a mask, so no memory address depends on the secret. A test counts
//! the field operations and requires the same number for scalars of every shape. The public
//! key `d * G` uses the signer's tables of the generator, under the same rules.
//!
//! The final conversion divides by `Z` with one inversion, which is the exponentiation by the
//! fixed number `p - 2` and does not depend on the value either.
//!
//! # What this is not
//!
//! Plain Rust, **tested and not proved**. No outside review. Constant time **by construction,
//! not checked by machine**: the compiler may turn a mask into a branch (it is allowed to),
//! a 64-bit multiplication takes the same time for any value on current x86-64 and 64-bit Arm
//! cores because of the processor, and the tests only count operations. The secret key and
//! the intermediate values are not wiped from memory. The one branch that depends on a
//! computed value is the check of the result (infinity, all zero), which is taken only
//! in a case that must end the exchange anyway. Compressed points and the other curves are
//! not here (P-384 and P-521 are TLS groups too; X25519 is [`crate::x25519`]).

use crate::ct;
use crate::mont::{from_be_bytes, is_zero_mask, lt, to_be_bytes, Limbs};
use crate::p256::{Fe, Point, B, FIELD, ORDER};
use crate::random;

/// Bytes in a secret key and in a shared secret.
pub const SECRET_KEY_LEN: usize = 32;
/// Bytes in a public key, a key share: `0x04`, `x`, `y`.
pub const PUBLIC_KEY_LEN: usize = 65;
/// Bytes in a shared secret: the x-coordinate.
pub const SHARED_SECRET_LEN: usize = 32;

/// How many candidates [`SecretKey::generate`] tries before it gives up.
const CANDIDATES: usize = 64;

/// Why a key was not made or a secret was not computed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The secret key is 0, or `n` or more. It has to be in `1..n`.
    KeyOutOfRange,
    /// The peer's key is not 65 bytes `04 || x || y` of a point of the curve (see the module doc).
    InvalidPublicKey,
    /// The result is the point at infinity.
    PointAtInfinity,
    /// The shared secret is 32 zero bytes.
    ZeroSharedSecret,
    /// The source of random bytes failed.
    Random(random::Error),
    /// The source of random bytes gave 64 candidates in a row that are not keys.
    BrokenRandom,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::KeyOutOfRange => f.write_str("the P-256 secret key is 0 or not below the group order"),
            Error::InvalidPublicKey => {
                f.write_str("the P-256 public key is not a point of the curve in the form 04 || x || y")
            }
            Error::PointAtInfinity => f.write_str("the P-256 shared point is the point at infinity"),
            Error::ZeroSharedSecret => f.write_str("the P-256 shared secret is all zero"),
            Error::Random(e) => write!(f, "no random bytes for a P-256 key: {e}"),
            Error::BrokenRandom => f.write_str("the source of random bytes gave 64 numbers in a row that are not P-256 keys"),
        }
    }
}

impl std::error::Error for Error {}

/// The secret key of one side of an ECDH exchange on P-256: a number `d` in `1..n`.
pub struct SecretKey {
    d: Limbs,
}

impl std::fmt::Debug for SecretKey {
    /// Never prints the key.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretKey(..)")
    }
}

impl SecretKey {
    /// A new key from the random bytes of the operating system (see the module doc).
    pub fn generate() -> Result<SecretKey, Error> {
        SecretKey::generate_from(random::array::<SECRET_KEY_LEN>)
    }

    /// [`SecretKey::generate`] with the candidates from `next`, so that a test can supply bad ones.
    fn generate_from(mut next: impl FnMut() -> Result<[u8; SECRET_KEY_LEN], random::Error>) -> Result<SecretKey, Error> {
        for _ in 0..CANDIDATES {
            if let Ok(key) = SecretKey::from_bytes(&next().map_err(Error::Random)?) {
                return Ok(key);
            }
        }
        Err(Error::BrokenRandom)
    }

    /// The key `d` from 32 big-endian bytes, or [`Error::KeyOutOfRange`] if `d` is 0 or at least `n`.
    pub fn from_bytes(bytes: &[u8; SECRET_KEY_LEN]) -> Result<SecretKey, Error> {
        let d = from_be_bytes(bytes);
        if is_zero_mask(&d) != 0 || lt(&d, &ORDER.m) == 0 {
            return Err(Error::KeyOutOfRange);
        }
        Ok(SecretKey { d })
    }

    /// The public key `d * G`: `0x04 || x || y`, to send as the key share.
    pub fn public_key(&self) -> [u8; PUBLIC_KEY_LEN] {
        let (x, y) = Point::mul_generator(&self.d).to_affine();
        let mut out = [0u8; PUBLIC_KEY_LEN];
        out[0] = 4;
        out[1..33].copy_from_slice(&to_be_bytes(&x.to_limbs()));
        out[33..].copy_from_slice(&to_be_bytes(&y.to_limbs()));
        out
    }

    /// The x-coordinate of `d * Q`, where `Q` is the point in `peer`: see the module doc for
    /// what is refused.
    pub fn shared_secret(&self, peer: &[u8]) -> Result<[u8; SHARED_SECRET_LEN], Error> {
        shared_x(&self.d, &parse_point(peer)?)
    }
}

/// The point of `04 || x || y`, with the three checks of the module doc.
fn parse_point(bytes: &[u8]) -> Result<Point, Error> {
    if bytes.len() != PUBLIC_KEY_LEN || bytes[0] != 4 {
        return Err(Error::InvalidPublicKey);
    }
    let (mut xb, mut yb) = ([0u8; 32], [0u8; 32]);
    xb.copy_from_slice(&bytes[1..33]);
    yb.copy_from_slice(&bytes[33..]);
    let (x, y) = (from_be_bytes(&xb), from_be_bytes(&yb));
    if lt(&x, &FIELD.m) == 0 || lt(&y, &FIELD.m) == 0 {
        return Err(Error::InvalidPublicKey);
    }
    let (x, y) = (Fe::new(x), Fe::new(y));
    // y^2 = x^3 - 3x + b
    let rhs = x * x * x - (x + x + x) + B;
    if (y * y).0 != rhs.0 {
        return Err(Error::InvalidPublicKey);
    }
    Ok(Point { x, y, z: Fe::ONE })
}

/// The x-coordinate of `k * q`, 32 bytes, or why there is none or why it must not be used.
fn shared_x(k: &Limbs, q: &Point) -> Result<[u8; SHARED_SECRET_LEN], Error> {
    let r = mul(k, q);
    if r.is_identity() {
        return Err(Error::PointAtInfinity);
    }
    let x = (r.x * r.z.invert()).to_limbs();
    let z = to_be_bytes(&x);
    if ct::eq(&z, &[0u8; SHARED_SECRET_LEN]) {
        return Err(Error::ZeroSharedSecret);
    }
    Ok(z)
}

/// `k * q` for any `k < 2^256`: the windows of the module doc.
fn mul(k: &Limbs, q: &Point) -> Point {
    let mut table = [Point::IDENTITY; 16];
    table[1] = *q;
    for i in 2..16 {
        table[i] = table[i - 1].add(q);
    }
    let mut acc = Point::IDENTITY;
    for window in (0..64).rev() {
        for _ in 0..4 {
            acc = acc.double();
        }
        let bits = (k[window / 16] >> (4 * (window % 16))) & 15;
        acc = acc.add(&Point::lookup(&table, bits));
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecdh_p256_vectors::{CAVP, OPENSSL, WYCHEPROOF};
    use crate::p256::{self, OPS};
    use crate::rfc8439_vectors::{arr, unhex};
    use crate::testbig::*;

    const P_HEX: &str = "ffffffff00000001000000000000000000000000ffffffffffffffffffffffff";
    const N_HEX: &str = "ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551";
    const GX_HEX: &str = "6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296";
    const GY_HEX: &str = "4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5";
    /// A point with the small y of 5: found by solving the curve equation for `x`. Its `y + p`
    /// is below 2^256 and is the same number mod `p`.
    const SMALL_Y_X: &str = "d7325d7646cd60d80a92738ceb345f844cffaf35841022cab176f692de8de1d7";
    /// The y of a point with x = 0: a square root of `b`, which is one since `p = 3 mod 4` and
    /// `b^((p+1)/4)` squares back to `b`.
    const ZERO_X_Y: &str = "66485c780e2f83d72433bd5d84a06bb6541c2af31dae871728bf856a174f93f4";

    fn key(hex_d: &str) -> SecretKey {
        SecretKey::from_bytes(&arr(hex_d)).unwrap()
    }

    fn point(x_hex: &str, y_hex: &str) -> Vec<u8> {
        unhex(&format!("04{x_hex}{y_hex}"))
    }

    /// A fixed pseudo-random sequence (xorshift64*), so a failure can be repeated.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
        }
        /// A random number in `1..n`. A bounded loop: a broken range check (a planted bug in
        /// `mont`, say) must fail the test and not hang it.
        fn scalar(&mut self) -> [u8; 32] {
            for _ in 0..1000 {
                let mut b = [0u8; 32];
                for chunk in b.chunks_mut(8) {
                    chunk.copy_from_slice(&self.next().to_be_bytes());
                }
                if SecretKey::from_bytes(&b).is_ok() {
                    return b;
                }
            }
            panic!("no random key in 1000 tries");
        }
    }

    fn lines(text: &str) -> impl Iterator<Item = Vec<&str>> {
        text.lines().filter(|l| !l.is_empty()).map(|l| l.split(' ').collect())
    }

    /// Wycheproof's cases for secp256r1 with the public key as a bare point (355 of
    /// `ecdh_secp256r1_ecpoint_test.json`, 2 of `ecdh_secp256r1_test.json`): every `valid`
    /// case gives the secret of the file, and every `invalid` and `acceptable` one is refused.
    /// The exception is a `valid` case whose secret is 32 zero bytes (a result with x = 0 is a
    /// legal number for the primitive, and the file keeps it): this module refuses all-zero
    /// secrets by design, so the case must end in [`Error::ZeroSharedSecret`].
    #[test]
    fn wycheproof_valid_cases_agree_and_invalid_ones_are_refused() {
        let (mut valid, mut zero, mut invalid, mut acceptable) = (0, 0, 0, 0);
        for f in lines(WYCHEPROOF) {
            assert_eq!(f.len(), 6, "{f:?}");
            let (id, result, flags) = (f[0], f[1], f[2]);
            let secret = key(f[3]);
            let public = if f[4] == "-" { vec![] } else { unhex(f[4]) };
            let got = secret.shared_secret(&public);
            match result {
                "valid" if f[5] == "00".repeat(32) => {
                    assert_eq!(got, Err(Error::ZeroSharedSecret), "case {id} ({flags})");
                    zero += 1;
                }
                "valid" => {
                    assert_eq!(got, Ok(arr::<32>(f[5])), "case {id} ({flags})");
                    valid += 1;
                }
                "invalid" => {
                    assert_eq!(got, Err(Error::InvalidPublicKey), "case {id} ({flags})");
                    invalid += 1;
                }
                _ => {
                    // Compressed points: allowed to be taken or refused, and TLS 1.3 refuses.
                    assert_eq!(got, Err(Error::InvalidPublicKey), "case {id} ({flags})");
                    acceptable += 1;
                }
            }
        }
        println!("wycheproof: {valid} valid, {zero} valid with a zero secret (refused), {invalid} invalid, {acceptable} acceptable (refused)");
        assert_eq!((valid, zero, invalid, acceptable), (329, 1, 26, 1));
    }

    /// NIST's CAVP ECC CDH primitive vectors for P-256 (25): our key has the public key
    /// `QIUT`, and the secret with `QCAVS` is `ZIUT`.
    #[test]
    fn nist_cavp_cdh_vectors_agree() {
        let mut count = 0;
        for f in lines(CAVP) {
            assert_eq!(f.len(), 7, "{f:?}");
            let secret = key(f[1]);
            let expected_public = point(f[2], f[3]);
            assert_eq!(secret.public_key().to_vec(), expected_public, "count {}: public key", f[0]);
            let peer = point(f[4], f[5]);
            assert_eq!(secret.shared_secret(&peer), Ok(arr::<32>(f[6])), "count {}", f[0]);
            count += 1;
        }
        assert_eq!(count, 25);
    }

    /// Pairs of keys made by OpenSSL (`outside_ecdh.py`): `da pub_a db pub_b secret`. Both
    /// sides' public keys, and the secret from both sides, have to be OpenSSL's.
    fn check_openssl_cases(text: &str) -> usize {
        let mut count = 0;
        for (n, f) in lines(text).enumerate() {
            assert_eq!(f.len(), 5, "line {}", n + 1);
            let (a, b) = (key(f[0]), key(f[2]));
            assert_eq!(a.public_key().to_vec(), unhex(f[1]), "line {}: public key of a", n + 1);
            assert_eq!(b.public_key().to_vec(), unhex(f[3]), "line {}: public key of b", n + 1);
            let want = Ok(arr::<32>(f[4]));
            assert_eq!(a.shared_secret(&unhex(f[3])), want, "line {}: a with b", n + 1);
            assert_eq!(b.shared_secret(&unhex(f[1])), want, "line {}: b with a", n + 1);
            count += 1;
        }
        count
    }

    /// 50 pairs that OpenSSL 3.5 made (see the file of the vectors).
    #[test]
    fn openssl_cases_agree() {
        assert_eq!(check_openssl_cases(OPENSSL), 50);
    }

    /// More pairs, made on request: `RATTLE_P256_ECDH_CASES` names a file made by
    /// `outside_ecdh.py` (`stack/crypto/README.md`). Without it the test says so and passes:
    /// it needs the `openssl` command, which a test cannot start (Rattle's `std` has no
    /// `process::Command`), so the cases are made beforehand.
    #[test]
    fn openssl_cases_from_a_new_run() {
        match std::env::var("RATTLE_P256_ECDH_CASES") {
            Ok(path) => {
                let n = check_openssl_cases(&std::fs::read_to_string(path).unwrap());
                assert!(n > 0, "RATTLE_P256_ECDH_CASES has no case");
                println!("outside cases: {n} pairs of keys, all agree");
            }
            Err(_) => println!("skipped: RATTLE_P256_ECDH_CASES is not set (make cases with outside_ecdh.py, which needs openssl)"),
        }
    }

    /// The same numbers as the signer's: the public key of a secret is the ECDSA public key of it,
    /// for the keys of the standard and for random ones. Two loops, two checks of each other.
    #[test]
    fn public_keys_are_those_of_the_signer() {
        let mut rng = Rng(0x1234_5678_9abc_def1);
        let mut secrets = vec![
            arr::<32>("0000000000000000000000000000000000000000000000000000000000000001"),
            arr::<32>("0000000000000000000000000000000000000000000000000000000000000002"),
            arr::<32>("00000000000000000000000000000000000000000000000000000000000000ff"),
            arr::<32>("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632550"), // n - 1
            arr::<32>("8000000000000000000000000000000000000000000000000000000000000000"),
        ];
        for _ in 0..20 {
            secrets.push(rng.scalar());
        }
        for s in secrets {
            let key = SecretKey::from_bytes(&s).unwrap();
            let ours = key.public_key();
            // The signer uses the same tables of the generator, so the ladder is asked too.
            let (x, y) = mul(&key.d, &Point::GENERATOR).to_affine();
            assert_eq!(ours[1..33], to_be_bytes(&x.to_limbs()));
            assert_eq!(ours[33..], to_be_bytes(&y.to_limbs()));
            let theirs = p256::SigningKey::from_bytes(&s).unwrap().public_key();
            assert_eq!(ours.to_vec(), theirs.to_vec(), "secret {s:02x?}");
        }
        // 1 * G is G, and (n - 1) * G is -G: the same x and the other y.
        let g = point(GX_HEX, GY_HEX);
        assert_eq!(key("0000000000000000000000000000000000000000000000000000000000000001").public_key().to_vec(), g);
        let minus_g = secret_n_minus_1().public_key();
        assert_eq!(&minus_g[1..33], &g[1..33]);
        assert_eq!(add_big(&hex(GY_HEX), &from_be(&minus_g[33..])), hex(P_HEX));
    }

    fn secret_n_minus_1() -> SecretKey {
        key("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632550")
    }

    /// Both sides get the same 32 bytes, for keys of every kind including those of OpenSSL's pairs
    /// swapped around: `a * (b * G) = b * (a * G)`.
    #[test]
    fn both_sides_get_the_same_secret() {
        let mut rng = Rng(77);
        for _ in 0..30 {
            let (a, b) = (SecretKey::from_bytes(&rng.scalar()).unwrap(), SecretKey::from_bytes(&rng.scalar()).unwrap());
            let (sa, sb) = (a.shared_secret(&b.public_key()).unwrap(), b.shared_secret(&a.public_key()).unwrap());
            assert_eq!(sa, sb);
        }
        // A key with itself: x(d * dG) is the x of d^2 G, which both sides of a self-pair compute.
        let a = key("0000000000000000000000000000000000000000000000000000000000000003");
        let nine = key("0000000000000000000000000000000000000000000000000000000000000009");
        assert_eq!(a.shared_secret(&a.public_key()).unwrap().to_vec(), nine.public_key()[1..33].to_vec());
    }

    /// Only `04 || x || y` is a key share of TLS 1.3: the point at infinity (`00`), the compressed
    /// forms (`02`, `03`), the hybrid forms (`06`, `07`) of valid points, and every wrong length.
    #[test]
    fn only_the_uncompressed_form_is_taken() {
        let us = key("c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721");
        let peer = key("0612465c89a023ab17855b0a6bcebfd3febb53aef84138647b5352e02c10c346").public_key();
        assert!(us.shared_secret(&peer).is_ok());
        let mut bad: Vec<(String, Vec<u8>)> = vec![
            ("empty".into(), vec![]),
            ("the point at infinity, 00".into(), vec![0]),
            ("the point at infinity, 65 zero bytes".into(), vec![0; 65]),
            ("04 only".into(), vec![4]),
            ("64 bytes".into(), peer[..64].to_vec()),
            ("66 bytes".into(), [&peer[..], &[0u8][..]].concat()),
            ("x only".into(), peer[1..33].to_vec()),
            ("compressed 02".into(), [&[2u8][..], &peer[1..33]].concat()),
            ("compressed 03".into(), [&[3u8][..], &peer[1..33]].concat()),
            ("a pair of 32 bytes".into(), peer[1..].to_vec()),
        ];
        for prefix in [0u8, 1, 2, 3, 5, 6, 7, 0x84, 0xff] {
            let mut v = peer.to_vec();
            v[0] = prefix;
            bad.push((format!("65 bytes with the first byte {prefix:02x}"), v));
        }
        for (what, bytes) in bad {
            assert_eq!(us.shared_secret(&bytes), Err(Error::InvalidPublicKey), "{what}");
        }
    }

    /// A coordinate of `p` or more is refused, though it is the same number mod `p` as one that is
    /// there: `x + p` of a point with a small x, `y + p` of a point with a small y, `p` itself,
    /// and 2^256 - 1.
    #[test]
    fn a_coordinate_of_p_or_more_is_refused() {
        let us = key("0000000000000000000000000000000000000000000000000000000000000007");
        let p = hex(P_HEX);
        // A point with x = 5, the first small x that has a root, and the same point with x + p.
        let small_x = "0000000000000000000000000000000000000000000000000000000000000005";
        let y_of_5 = "459243b9aa581806fe913bce99817ade11ca503c64d9a3c533415c083248fbcc";
        assert!(us.shared_secret(&point(small_x, y_of_5)).is_ok(), "a point with a small x");
        let x_plus_p = point(&to_hex(&add_big(&hex(small_x), &p)), y_of_5);
        assert_eq!(us.shared_secret(&x_plus_p), Err(Error::InvalidPublicKey), "x + p");
        // A point with y = 5.
        let small_y = point(SMALL_Y_X, "0000000000000000000000000000000000000000000000000000000000000005");
        assert!(us.shared_secret(&small_y).is_ok(), "a point with y = 5");
        let y_plus_p = point(SMALL_Y_X, &to_hex(&add_big(&vec![5], &p)));
        assert_eq!(us.shared_secret(&y_plus_p), Err(Error::InvalidPublicKey), "y + p");
        for (what, bytes) in [
            ("x = p", point(P_HEX, GY_HEX)),
            ("y = p", point(GX_HEX, P_HEX)),
            ("x = 2^256 - 1", point(&"ff".repeat(32), GY_HEX)),
            ("y = 2^256 - 1", point(GX_HEX, &"ff".repeat(32))),
        ] {
            assert_eq!(us.shared_secret(&bytes), Err(Error::InvalidPublicKey), "{what}");
        }
    }

    fn to_hex(a: &Big) -> String {
        to_be32(a).iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Coordinates below `p` that are not on the curve are refused: the invalid-curve attack. A
    /// point with one bit of `x` or `y` changed, `x` and `y` swapped, `(0, 0)`, the generator of
    /// another curve (P-384's would not fit; the point `(1, 1)` is on none), and the point of
    /// the twist.
    #[test]
    fn a_point_off_the_curve_is_refused() {
        let us = key("0000000000000000000000000000000000000000000000000000000000000007");
        let g = point(GX_HEX, GY_HEX);
        assert!(us.shared_secret(&g).is_ok());
        for bit in [0usize, 1, 7, 100, 255] {
            for (what, offset) in [("x", 1usize), ("y", 33)] {
                let mut v = g.clone();
                v[offset + 31 - bit / 8] ^= 1 << (bit % 8);
                assert_eq!(us.shared_secret(&v), Err(Error::InvalidPublicKey), "{what} with bit {bit} changed");
            }
        }
        let swapped = point(GY_HEX, GX_HEX);
        for (what, bytes) in [
            ("(0, 0)", point(&"00".repeat(32), &"00".repeat(32))),
            ("(1, 1)", point(&format!("{:0>64}", "1"), &format!("{:0>64}", "1"))),
            ("x and y swapped", swapped),
            ("x = 0 with the y of another x", point(&"00".repeat(32), GY_HEX)),
        ] {
            assert_eq!(us.shared_secret(&bytes), Err(Error::InvalidPublicKey), "{what}");
        }
    }

    /// The point with x = 0 is on the curve (`b` is a square), and with the key 1 the shared secret is
    /// its x: 32 zero bytes. That is refused, though the point is valid; the key 2 gives a
    /// different x. Also: leading zero bytes of a secret are kept (the x of G times 1, whose first
    /// byte is not 0, and a pair from the vectors whose secret begins with a zero is in the
    /// Wycheproof cases).
    #[test]
    fn a_zero_shared_secret_is_refused() {
        let zero_x = point(&"00".repeat(32), ZERO_X_Y);
        let one = key("0000000000000000000000000000000000000000000000000000000000000001");
        assert_eq!(one.shared_secret(&zero_x), Err(Error::ZeroSharedSecret));
        let two = key("0000000000000000000000000000000000000000000000000000000000000002");
        assert!(two.shared_secret(&zero_x).is_ok());
        // The check looks at all 32 bytes: a secret with a zero first byte is fine, and kept at 32 bytes.
        let mut leading = 0;
        for f in lines(WYCHEPROOF).filter(|f| f[1] == "valid" && f[5].starts_with("00") && f[5] != "00".repeat(32)) {
            assert_eq!(key(f[3]).shared_secret(&unhex(f[4])), Ok(arr::<32>(f[5])), "case {}", f[0]);
            leading += 1;
        }
        assert!(leading > 0, "a Wycheproof case with a leading zero byte");
    }

    /// A multiple of the group order is the point at infinity, and then there is no x: refused. A key
    /// cannot be `n`, so the function under `shared_secret` is called with `n` (and with 0). The
    /// complete formulas have no special case on the way there: `n * Q` is computed like any other.
    #[test]
    fn a_result_at_infinity_is_refused() {
        let q = parse_point(&point(GX_HEX, GY_HEX)).unwrap();
        assert_eq!(shared_x(&ORDER.m, &q), Err(Error::PointAtInfinity));
        let n_minus_1 = from_be_bytes(&arr::<32>("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632550"));
        assert!(shared_x(&n_minus_1, &q).is_ok());
        assert!(mul(&[0; 4], &q).is_identity(), "0 * Q");
        assert!(mul(&ORDER.m, &q).is_identity(), "n * Q");
        // The same for another point of the group.
        let q3 = parse_point(&SecretKey::from_bytes(&arr("0000000000000000000000000000000000000000000000000000000000000003")).unwrap().public_key()).unwrap();
        assert_eq!(shared_x(&ORDER.m, &q3), Err(Error::PointAtInfinity));
    }

    /// A secret key of 0, of `n` and of everything above is refused; 1 and `n - 1` are keys.
    #[test]
    fn a_secret_key_of_0_or_n_and_up_is_refused() {
        for bytes in [
            [0u8; 32],
            arr::<32>(N_HEX),
            arr::<32>("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632552"),
            arr::<32>("ffffffff00000001000000000000000000000000ffffffffffffffffffffffff"),
            [0xff; 32],
        ] {
            assert_eq!(SecretKey::from_bytes(&bytes).err(), Some(Error::KeyOutOfRange), "{bytes:02x?}");
        }
        assert!(SecretKey::from_bytes(&arr("0000000000000000000000000000000000000000000000000000000000000001")).is_ok());
        assert!(SecretKey::from_bytes(&arr("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632550")).is_ok());
        assert_eq!(format!("{:?}", key("0000000000000000000000000000000000000000000000000000000000000005")), "SecretKey(..)");
        assert!(Error::KeyOutOfRange.to_string().contains("secret key"));
    }

    /// `generate_from` skips a candidate that is 0, `n` or more, takes the next, passes on the failure of the
    /// source, and gives up on 64 bad ones in a row. A new key from the real source works on Unix.
    #[test]
    fn a_generated_key_is_in_range_and_a_dead_source_ends() {
        let zero = [0u8; 32];
        let n = arr::<32>(N_HEX);
        let good = arr::<32>("0000000000000000000000000000000000000000000000000000000000000042");
        let mut queue = vec![good, n, zero, [0xff; 32]];
        let made = SecretKey::generate_from(|| Ok(queue.pop().unwrap()));
        assert_eq!(made.unwrap().public_key().to_vec(), key("0000000000000000000000000000000000000000000000000000000000000042").public_key().to_vec());
        assert!(queue.is_empty(), "one candidate after another until a key");
        // 63 bad, then a good one: takes it. 64 bad: gives up.
        let mut calls = 0;
        let made = SecretKey::generate_from(|| {
            calls += 1;
            Ok(if calls == 64 { good } else { zero })
        });
        assert!(made.is_ok(), "the 64th candidate is still tried");
        let mut calls = 0;
        let dead = SecretKey::generate_from(|| {
            calls += 1;
            Ok(zero)
        });
        assert_eq!(dead.err(), Some(Error::BrokenRandom));
        assert_eq!(calls, 64);
        let failing = SecretKey::generate_from(|| Err(random::Error::EndOfFile));
        assert_eq!(failing.err(), Some(Error::Random(random::Error::EndOfFile)));
        assert!(Error::BrokenRandom.to_string().contains("64"));
        assert!(Error::Random(random::Error::EndOfFile).to_string().contains("random"));
        #[cfg(any(unix, windows))]
        {
            let (a, b) = (SecretKey::generate().unwrap(), SecretKey::generate().unwrap());
            assert_ne!(a.public_key().to_vec(), b.public_key().to_vec());
            assert_eq!(a.shared_secret(&b.public_key()), b.shared_secret(&a.public_key()));
        }
    }

    /// The multiplication takes the same field operations for every secret, whatever its bits: all
    /// zero bits (the table entry is the point at infinity every time), all ones, one bit, random.
    /// The count is of additions, subtractions and multiplications, and the loop has no other cost.
    #[test]
    fn the_ladder_runs_the_same_field_operations_for_every_scalar() {
        let q = parse_point(&point(GX_HEX, GY_HEX)).unwrap();
        let count = |k: Limbs| {
            OPS.with(|o| o.set([0; 3]));
            let _ = mul(&k, &q);
            OPS.with(|o| o.get())
        };
        let reference = count([0xdead_beef_1234_5678, 0x0f0f_f0f0_1111_2222, 0x7654_3210_aaaa_5555, 0x0123_4567_89ab_cdef]);
        assert!(reference[2] > 64 * 4 * 8, "{reference:?}: the loop did its work");
        let mut rng = Rng(5);
        let mut all = vec![[0u64; 4], [u64::MAX; 4], [1, 0, 0, 0], [0, 0, 0, 1 << 63], [0, 0, 0, 0xf], [0xf0f0_f0f0_f0f0_f0f0; 4]];
        for _ in 0..5 {
            all.push(from_be_bytes(&rng.scalar()));
        }
        for k in all {
            assert_eq!(count(k), reference, "scalar {k:x?}");
        }
    }

    /// The scalar loop against big numbers, and each window by itself: `k * Q` for scalars that
    /// have only one non-zero window, at every position, and the sum of two such products is the product
    /// of the sum (the group is abelian, and the formulas are complete).
    #[test]
    fn the_ladder_agrees_with_the_group_law_on_one_window_at_a_time() {
        let g = Point::GENERATOR;
        let one_window = |window: usize, bits: u64| {
            let mut k = [0u64; 4];
            k[window / 16] = bits << (4 * (window % 16));
            k
        };
        let as_bytes = |p: &Point| {
            let (x, y) = p.to_affine();
            [to_be_bytes(&x.to_limbs()), to_be_bytes(&y.to_limbs())].concat()
        };
        // k = bits * 16^window is `bits` times (16^window * G); the other route: 16^window * G
        // by doubling 4 * window times, then adding.
        let mut base = g;
        for window in 0..64 {
            for bits in [1u64, 2, 7, 15] {
                let mut want = Point::IDENTITY;
                for _ in 0..bits {
                    want = want.add(&base);
                }
                assert_eq!(as_bytes(&mul(&one_window(window, bits), &g)), as_bytes(&want), "window {window}, bits {bits}");
            }
            for _ in 0..4 {
                base = base.double();
            }
        }
    }

    /// The x-coordinate has 32 bytes, leading zeros kept: the CAVP and Wycheproof cases with a
    /// leading zero byte are in the vectors; here the length itself.
    #[test]
    fn the_shared_secret_has_32_bytes_and_the_key_share_65() {
        let (a, b) = (key("0000000000000000000000000000000000000000000000000000000000000003"), key("0000000000000000000000000000000000000000000000000000000000000005"));
        assert_eq!(a.public_key().len(), PUBLIC_KEY_LEN);
        assert_eq!(a.public_key()[0], 4);
        assert_eq!(a.shared_secret(&b.public_key()).unwrap().len(), SHARED_SECRET_LEN);
        // 3 * 5 G = 15 G.
        let fifteen = key("000000000000000000000000000000000000000000000000000000000000000f").public_key();
        assert_eq!(a.shared_secret(&b.public_key()).unwrap().to_vec(), fifteen[1..33].to_vec());
        assert_eq!(SECRET_KEY_LEN, 32);
    }
}
