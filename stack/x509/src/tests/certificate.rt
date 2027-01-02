use crate::algorithm::{Curve, PublicKey, SignatureAlgorithm};
use crate::error::Error;
use crate::name::GeneralName;
use crate::{oid, Certificate, Version, MAX_CERT_LEN};
use super::*;

#[test]
fn a_valid_certificate_is_read_into_its_fields() {
    let der = Parts::new().build();
    let c = Certificate::parse(&der).unwrap();
    assert_eq!(c.der, &der[..]);
    assert_eq!(c.version, Version::V3);
    assert_eq!(c.serial, &[0x01, 0x23]);
    assert_eq!(c.signature_algorithm.algorithm, SignatureAlgorithm::EcdsaSha256);
    assert_eq!(c.issuer.attribute(oid::COMMON_NAME), Some(&b"Test CA"[..]));
    assert_eq!(c.subject.attribute(oid::COMMON_NAME), Some(&b"example.com"[..]));
    assert_eq!(c.not_before, 1_767_225_600);
    assert_eq!(c.not_after, 1_798_761_600);
    assert!(matches!(c.public_key.key, PublicKey::Ec { curve: Curve::P256, .. }));
    assert_eq!(c.signature, &[0x30, 0x06, 0x02, 0x01, 0x01, 0x02, 0x01, 0x01]);
    let names = c.extensions.subject_alt_name.as_ref().unwrap();
    assert_eq!(names, &[GeneralName::DnsName(b"example.com"), GeneralName::DnsName(b"*.example.com")]);
    assert!(c.extensions.key_usage.unwrap().digital_signature());
    assert!(c.extensions.ext_key_usage.as_ref().unwrap().allows_server_auth());
    // The signed bytes are the TBS element: header and all, and the signature is not in them.
    let tbs = c.tbs;
    assert_eq!(tbs[0], 0x30);
    assert_eq!(&der[4..4 + tbs.len()], tbs);
    assert!(tbs.len() < der.len());
}

#[test]
fn the_certificate_is_one_sequence_of_three_and_nothing_after_it() {
    let mut der = Parts::new().build();
    der.push(0);
    assert_eq!(Certificate::parse(&der).unwrap_err(), Error::TrailingData);
    let good = Parts::new().build();
    // Inside: a fourth element, or a missing signature.
    let inner = read_one(&good).unwrap().content;
    let four = seq(&[inner, &null()]);
    assert_eq!(Certificate::parse(&four).unwrap_err(), Error::TrailingData);
    let tbs = read_one(inner).unwrap();
    let two = seq(&[tbs.raw, &ecdsa_sha256()]);
    assert!(Certificate::parse(&two).is_err());
    assert_eq!(Certificate::parse(&[]).unwrap_err(), Error::Truncated);
    assert_eq!(Certificate::parse(&set(&[])).unwrap_err(), Error::UnexpectedTag);
}

#[test]
fn a_certificate_over_the_size_limit_is_refused_before_it_is_read() {
    let big = vec![0u8; MAX_CERT_LEN + 1];
    assert_eq!(Certificate::parse(&big).unwrap_err(), Error::TooLarge);
    // One at the limit is read (and fails on its content, not its size).
    let at = vec![0u8; MAX_CERT_LEN];
    assert_ne!(Certificate::parse(&at).unwrap_err(), Error::TooLarge);
}

#[test]
fn the_version_is_v1_by_default_or_v3_and_nothing_else() {
    let mut p = Parts::new();
    p.version = None;
    p.exts = None;
    assert_eq!(Certificate::parse(&p.build()).unwrap().version, Version::V1);
    for n in [0u8, 1, 3, 0x7F] {
        let mut p = Parts::new();
        p.version = Some(tlv(0xA0, &int(&[n])));
        assert_eq!(parse_err(&p), Error::BadVersion, "version {n}");
    }
    let mut p = Parts::new();
    p.version = Some(tlv(0xA0, &cat(&[&int(&[2]), &int(&[2])])));
    assert_eq!(parse_err(&p), Error::TrailingData);
    p.version = Some(tlv(0xA0, &[]));
    assert!(Certificate::parse(&p.build()).is_err());
}

#[test]
fn a_v1_certificate_has_no_extensions() {
    let mut p = Parts::new();
    p.version = None;
    assert_eq!(parse_err(&p), Error::BadExtension);
}

#[test]
fn a_serial_is_positive_and_at_most_20_bytes() {
    let serial = |digits: &[u8]| {
        let mut p = Parts::new();
        p.serial = int(digits);
        Certificate::parse(&p.build()).map(|c| c.serial.to_vec())
    };
    assert_eq!(serial(&[1]), Ok(vec![1]));
    assert_eq!(serial(&[0x00, 0x80]), Ok(vec![0x80]));
    // Zero is read: a real root has it (see the module doc of `certificate`).
    assert_eq!(serial(&[0x00]), Ok(vec![0]));
    assert_eq!(serial(&[0x80]), Err(Error::BadSerial)); // negative
    assert_eq!(serial(&[0xFF]), Err(Error::BadSerial));
    assert_eq!(serial(&[]), Err(Error::BadSerial));
    let twenty: Vec<u8> = (1..=20).collect();
    assert_eq!(serial(&twenty), Ok(twenty.clone()));
    let mut with_sign = vec![0u8];
    with_sign.extend(twenty.iter().map(|b| b | 0x80));
    assert_eq!(serial(&with_sign).map(|s| s.len()), Ok(20));
    let twenty_one: Vec<u8> = (1..=21).collect();
    assert_eq!(serial(&twenty_one), Err(Error::BadSerial));
}

#[test]
fn the_two_signature_algorithm_fields_must_be_the_same_bytes() {
    let mut p = Parts::new();
    p.outer_alg = alg(oid::ECDSA_WITH_SHA384, None);
    assert_eq!(parse_err(&p), Error::AlgorithmMismatch);
    // Even two spellings of one algorithm (with and without NULL for RSA) differ: one of
    // them is not a valid RSA identifier at all.
    let mut p = Parts::new();
    p.inner_alg = rsa_sha256();
    p.outer_alg = alg(oid::SHA256_WITH_RSA, None);
    assert_eq!(parse_err(&p), Error::BadAlgorithm);
    let mut p = Parts::new();
    p.inner_alg = alg(&[0x2A, 3], Some(&null()));
    p.outer_alg = alg(&[0x2A, 3], None);
    assert_eq!(parse_err(&p), Error::AlgorithmMismatch);
    // Equal, and unknown: fine.
    p.outer_alg = p.inner_alg.clone();
    assert_eq!(Certificate::parse(&p.build()).unwrap().signature_algorithm.algorithm, SignatureAlgorithm::Unknown);
}

#[test]
fn the_issuer_is_not_empty_and_an_empty_subject_needs_a_critical_alternative_name() {
    let mut p = Parts::new();
    p.issuer = seq(&[]);
    assert_eq!(parse_err(&p), Error::BadName);
    let mut p = Parts::new();
    p.subject = seq(&[]);
    assert_eq!(parse_err(&p), Error::BadName); // the default one is not critical
    p.exts = Some(vec![ext(oid::SUBJECT_ALT_NAME, true, &seq(&[&dns("example.com")]))]);
    let der = p.build();
    let c = Certificate::parse(&der).unwrap();
    assert!(c.subject.is_empty());
    p.exts = Some(vec![eku_server_auth()]);
    assert_eq!(parse_err(&p), Error::BadName);
    p.exts = None;
    assert_eq!(parse_err(&p), Error::BadName);
}

#[test]
fn the_validity_is_two_times_in_order() {
    let mut p = Parts::new();
    p.validity = seq(&[&utc("270101000000Z"), &utc("260101000000Z")]);
    assert_eq!(parse_err(&p), Error::BadValidity);
    p.validity = seq(&[&utc("260101000000Z"), &utc("260101000000Z")]);
    assert!(Certificate::parse(&p.build()).is_ok());
    p.validity = seq(&[&utc("260101000000Z"), &generalized("20500101000000Z")]);
    assert_eq!(Certificate::parse(&p.build()).unwrap().not_after, 2_524_608_000);
    p.validity = seq(&[&utc("260101000000Z")]);
    assert_eq!(parse_err(&p), Error::Truncated);
    p.validity = seq(&[&utc("260101000000Z"), &utc("270101000000Z"), &utc("270101000000Z")]);
    assert_eq!(parse_err(&p), Error::TrailingData);
    p.validity = seq(&[&utc("260101000000Z"), &int(&[1])]);
    assert_eq!(parse_err(&p), Error::UnexpectedTag);
    p.validity = seq(&[&utc("261301000000Z"), &utc("270101000000Z")]);
    assert_eq!(parse_err(&p), Error::BadTime);
}

#[test]
fn a_unique_identifier_is_refused() {
    for tag in [0x81, 0x82] {
        let mut p = Parts::new();
        p.unique_ids = bits(0, &[1]);
        p.unique_ids[0] = tag;
        assert_eq!(parse_err(&p), Error::UniqueIdentifier);
    }
}

#[test]
fn the_signature_is_a_non_empty_whole_byte_string() {
    let mut p = Parts::new();
    p.signature = bits(1, &[0x80]);
    assert_eq!(parse_err(&p), Error::BadBitString);
    p.signature = bits(0, &[]);
    assert_eq!(parse_err(&p), Error::BadBitString);
    p.signature = octets(&[1, 2]);
    assert_eq!(parse_err(&p), Error::UnexpectedTag);
}

#[test]
fn the_tbs_has_nothing_after_the_extensions_and_nothing_out_of_order() {
    let mut p = Parts::new();
    p.tbs_tail = null();
    assert_eq!(parse_err(&p), Error::TrailingData);
    // A second extensions element.
    p.exts = None;
    let one = tlv(0xA3, &seq(&[&ext(&[0x2A, 3], false, &null())]));
    p.tbs_tail = cat(&[&one, &one]);
    assert_eq!(parse_err(&p), Error::TrailingData);
    // The certificate and its fields in the wrong order.
    let mut p = Parts::new();
    std::mem::swap(&mut p.issuer, &mut p.validity);
    assert!(Certificate::parse(&p.build()).is_err());
}
