use crate::algorithm::{Curve, PublicKey, SignatureAlgorithm, SignatureAlgorithmId, SubjectPublicKeyInfo};
use crate::error::Error;
use crate::{oid};
use super::*;

fn sig_alg(el: &[u8]) -> Result<SignatureAlgorithmId<'_>, Error> {
    SignatureAlgorithmId::parse(read_one(el).unwrap())
}

#[test]
fn each_signature_algorithm_has_exactly_the_parameters_of_its_rfc() {
    let table: [(&[u8], SignatureAlgorithm, bool); 7] = [
        (oid::ECDSA_WITH_SHA256, SignatureAlgorithm::EcdsaSha256, false),
        (oid::ECDSA_WITH_SHA384, SignatureAlgorithm::EcdsaSha384, false),
        (oid::ECDSA_WITH_SHA512, SignatureAlgorithm::EcdsaSha512, false),
        (oid::SHA256_WITH_RSA, SignatureAlgorithm::RsaPkcs1Sha256, true),
        (oid::SHA384_WITH_RSA, SignatureAlgorithm::RsaPkcs1Sha384, true),
        (oid::SHA512_WITH_RSA, SignatureAlgorithm::RsaPkcs1Sha512, true),
        (oid::ED25519, SignatureAlgorithm::Ed25519, false),
    ];
    for (id, expected, needs_null) in table {
        let (right, wrong) = if needs_null { (Some(null()), None) } else { (None, Some(null())) };
        let el = alg(id, right.as_deref());
        assert_eq!(sig_alg(&el).unwrap().algorithm, expected);
        assert_eq!(sig_alg(&el).unwrap().der, &el[..]);
        assert_eq!(sig_alg(&alg(id, wrong.as_deref())).unwrap_err(), Error::BadAlgorithm);
        // Parameters of another type or content.
        assert!(sig_alg(&alg(id, Some(&int(&[1])))).is_err());
        assert!(sig_alg(&alg(id, Some(&octets(&[])))).is_err());
    }
    assert_eq!(sig_alg(&alg(oid::SHA256_WITH_RSA, Some(&[0x05, 0x01, 0x00]))).unwrap_err(), Error::BadNull);
}

#[test]
fn an_algorithm_that_is_not_known_parses_as_unknown() {
    // sha1WithRSAEncryption, RSASSA-PSS with parameters, a made-up one.
    let sha1 = [0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x05];
    let pss = [0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0A];
    assert_eq!(sig_alg(&alg(&sha1, Some(&null()))).unwrap().algorithm, SignatureAlgorithm::Unknown);
    assert_eq!(sig_alg(&alg(&pss, Some(&seq(&[])))).unwrap().algorithm, SignatureAlgorithm::Unknown);
    assert_eq!(sig_alg(&alg(&[0x2A, 0x03], None)).unwrap().algorithm, SignatureAlgorithm::Unknown);
    // Still DER: two parameter elements, or a bad identifier, are refused.
    assert!(sig_alg(&seq(&[&oid_el(&sha1), &null(), &null()])).is_err());
    assert!(sig_alg(&seq(&[&oid_el(&[0x2A, 0x80, 1])])).is_err());
    assert!(sig_alg(&seq(&[])).is_err());
    assert!(sig_alg(&set(&[])).is_err());
}

fn spki(el: &[u8]) -> Result<SubjectPublicKeyInfo<'_>, Error> {
    SubjectPublicKeyInfo::parse(read_one(el).unwrap())
}

#[test]
fn an_ec_key_is_an_uncompressed_point_of_the_length_of_its_curve() {
    for (curve_oid, curve, len) in [(oid::SECP256R1, Curve::P256, 65), (oid::SECP384R1, Curve::P384, 97), (oid::SECP521R1, Curve::P521, 133)] {
        let el = ec_spki(curve_oid, len, 0x04);
        match spki(&el).unwrap().key {
            PublicKey::Ec { curve: c, point } => {
                assert_eq!(c, curve);
                assert_eq!(point.len(), len);
                assert_eq!(point[0], 4);
            }
            other => panic!("{other:?}"),
        }
        for bad in [len - 1, len + 1, 33, 1] {
            assert_eq!(spki(&ec_spki(curve_oid, bad, 0x04)).unwrap_err(), Error::BadPublicKey, "{len} {bad}");
        }
        // Compressed (02, 03) and hybrid (06, 07) forms are not taken.
        for first in [0x00, 0x02, 0x03, 0x05, 0x06, 0x07] {
            assert_eq!(spki(&ec_spki(curve_oid, len, first)).unwrap_err(), Error::BadPublicKey);
        }
    }
    assert_eq!(Curve::P256.point_len(), 65);
}

#[test]
fn a_key_of_an_unknown_curve_or_algorithm_is_unknown_and_not_an_error() {
    let weird_curve = [0x2B, 0x24, 0x03, 0x03, 0x02, 0x08, 0x01, 0x01, 0x07]; // brainpoolP256r1
    assert_eq!(spki(&ec_spki(&weird_curve, 65, 4)).unwrap().key, PublicKey::Unknown(&weird_curve));
    let other = seq(&[&alg(&[0x2A, 0x03], None), &bits(0, &[1, 2, 3])]);
    assert_eq!(spki(&other).unwrap().key, PublicKey::Unknown(&[0x2A, 0x03]));
}

#[test]
fn an_ec_key_needs_a_curve_parameter_and_a_whole_number_of_bytes() {
    let no_params = seq(&[&alg(oid::EC_PUBLIC_KEY, None), &bits(0, &[4; 65])]);
    assert_eq!(spki(&no_params).unwrap_err(), Error::BadAlgorithm);
    let null_params = seq(&[&alg(oid::EC_PUBLIC_KEY, Some(&null())), &bits(0, &[4; 65])]);
    assert_eq!(spki(&null_params).unwrap_err(), Error::BadAlgorithm);
    let unused = seq(&[&alg(oid::EC_PUBLIC_KEY, Some(&oid_el(oid::SECP256R1))), &bits(1, &[4; 65])]);
    assert_eq!(spki(&unused).unwrap_err(), Error::BadPublicKey);
    let trailing = seq(&[&alg(oid::EC_PUBLIC_KEY, Some(&oid_el(oid::SECP256R1))), &bits(0, &[4; 65]), &null()]);
    assert_eq!(spki(&trailing).unwrap_err(), Error::TrailingData);
}

#[test]
fn an_rsa_key_is_a_positive_odd_modulus_and_a_small_odd_exponent() {
    let n = modulus_2048();
    match spki(&rsa_spki(&n, &[1, 0, 1])).unwrap().key {
        PublicKey::Rsa { modulus, exponent } => {
            assert_eq!(modulus, &n[..]);
            assert_eq!(exponent, &[1, 0, 1]);
        }
        other => panic!("{other:?}"),
    }
    // Exponents: 3 and 2^33 - 1 are at the ends, and 2^33, 1, 2 and even ones are out.
    assert!(spki(&rsa_spki(&n, &[3])).is_ok());
    assert!(spki(&rsa_spki(&n, &[1, 0xFF, 0xFF, 0xFF, 0xFF])).is_ok());
    for e in [&[1u8][..], &[2], &[4], &[1, 0, 0, 0, 0, 0], &[2, 0, 0, 0, 0], &[2, 0, 0, 0, 1], &[1, 0, 0, 0, 0]] {
        assert_eq!(spki(&rsa_spki(&n, e)).unwrap_err(), Error::BadPublicKey, "{e:?}");
    }
    // Moduli: even, 511 bits, 512 bits (smallest), 16384 bits (largest), 16385 bits.
    let mut even = n.clone();
    even[255] &= !1;
    assert_eq!(spki(&rsa_spki(&even, &[1, 0, 1])).unwrap_err(), Error::BadPublicKey);
    let sized = |bits: usize| {
        let bytes = bits.div_ceil(8);
        let r = (bits - 1) % 8;
        let mut m = vec![0x55u8; bytes];
        m[0] = (1u8 << r) | (0x55 & ((1u8 << r) - 1));
        m[bytes - 1] |= 1;
        m
    };
    assert_eq!(spki(&rsa_spki(&sized(511), &[3])).unwrap_err(), Error::BadPublicKey);
    assert!(spki(&rsa_spki(&sized(512), &[3])).is_ok());
    assert!(spki(&rsa_spki(&sized(16384), &[3])).is_ok());
    assert_eq!(spki(&rsa_spki(&sized(16385), &[3])).unwrap_err(), Error::BadPublicKey);
}

#[test]
fn an_rsa_key_is_a_der_structure_with_a_null_parameter() {
    let n = modulus_2048();
    let key = |inner: &[u8]| seq(&[&alg(oid::RSA_ENCRYPTION, Some(&null())), &bits(0, inner)]);
    // Trailing data inside and after the key, and a third integer.
    let good = seq(&[&positive(&n), &positive(&[1, 0, 1])]);
    assert!(spki(&key(&good)).is_ok());
    assert!(spki(&key(&cat(&[&good, &[0]]))).is_err());
    assert!(spki(&key(&seq(&[&positive(&n), &positive(&[1, 0, 1]), &int(&[1])]))).is_err());
    assert!(spki(&key(&seq(&[&positive(&n)]))).is_err());
    assert!(spki(&key(&[])).is_err());
    // Parameters must be NULL.
    let no_null = seq(&[&alg(oid::RSA_ENCRYPTION, None), &bits(0, &good)]);
    assert_eq!(spki(&no_null).unwrap_err(), Error::BadAlgorithm);
    let oid_params = seq(&[&alg(oid::RSA_ENCRYPTION, Some(&oid_el(oid::SECP256R1))), &bits(0, &good)]);
    assert_eq!(spki(&oid_params).unwrap_err(), Error::BadAlgorithm);
}

#[test]
fn an_ed25519_key_is_32_bytes_and_has_no_parameters() {
    let make = |params: Option<&[u8]>, len: usize| seq(&[&alg(oid::ED25519, params), &bits(0, &vec![7u8; len])]);
    assert_eq!(spki(&make(None, 32)).unwrap().key, PublicKey::Ed25519(&[7u8; 32]));
    assert_eq!(spki(&make(None, 31)).unwrap_err(), Error::BadPublicKey);
    assert_eq!(spki(&make(None, 33)).unwrap_err(), Error::BadPublicKey);
    assert_eq!(spki(&make(Some(&null()), 32)).unwrap_err(), Error::BadPublicKey);
}
