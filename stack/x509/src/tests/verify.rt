use crate::algorithm::PublicKey;
use crate::error::Error;
use crate::verify::{ServerName, TrustAnchor, UnixTime, VerifyError, Verifier, MAX_INTERMEDIATES, MAX_SIGNATURE_CHECKS};
use crate::{oid, Certificate};
use super::*;
use crypto::p256::SigningKey;

/// 2026-06-01, inside the validity of everything that `Parts::new` builds.
pub(super) const NOW: UnixTime = UnixTime(1_780_272_000);
pub(super) const NOT_BEFORE: i64 = 1_767_225_600;
pub(super) const NOT_AFTER: i64 = 1_798_761_600;

pub(super) fn key(n: u8) -> SigningKey {
    SigningKey::from_bytes(&[n; 32]).unwrap()
}

pub(super) fn spki(k: &SigningKey) -> Vec<u8> {
    seq(&[&alg(oid::EC_PUBLIC_KEY, Some(&oid_el(oid::SECP256R1))), &bits(0, &k.public_key())])
}

/// Signs the certificate with `issuer` and returns its DER.
pub(super) fn sign(parts: &mut Parts, issuer: &SigningKey) -> Vec<u8> {
    let der = parts.build();
    let sig = issuer.sign(Certificate::parse(&der).unwrap().tbs).to_der();
    parts.signature = bits(0, &sig);
    parts.build()
}

pub(super) fn ca_exts(path_len: Option<u8>) -> Vec<Vec<u8>> {
    vec![basic_constraints(true, path_len), key_usage_cert_sign()]
}

/// A CA certificate `subject`, made by `issuer_name` with `issuer_key`, for `subject_key`.
pub(super) fn ca(subject: &str, issuer_name: &str, subject_key: &SigningKey, issuer_key: &SigningKey, exts: Vec<Vec<u8>>) -> Vec<u8> {
    let mut p = Parts::new();
    p.subject = name(subject);
    p.issuer = name(issuer_name);
    p.spki = spki(subject_key);
    p.exts = Some(exts);
    sign(&mut p, issuer_key)
}

pub(super) fn server(issuer_name: &str, issuer_key: &SigningKey, exts: Vec<Vec<u8>>) -> Vec<u8> {
    let mut p = Parts::new();
    p.issuer = name(issuer_name);
    p.spki = spki(&key(9));
    p.exts = Some(exts);
    sign(&mut p, issuer_key)
}

pub(super) fn good_server_exts() -> Vec<Vec<u8>> {
    vec![san(&[&dns("example.com")]), key_usage_digital_signature(), eku_server_auth()]
}

/// The root's name and key, as a verifier takes them.
pub(super) fn anchor_of(root: &[u8]) -> TrustAnchor<'_> {
    TrustAnchor::from_certificate(root).unwrap()
}

pub(super) struct Pki {
    pub(super) root: Vec<u8>,
    pub(super) chain: Vec<Vec<u8>>,
}

/// root (key 1) - intermediate (key 2) - server.
pub(super) fn pki() -> Pki {
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let inter = ca("Inter", "Root", &key(2), &key(1), ca_exts(Some(0)));
    let leaf = server("Inter", &key(2), good_server_exts());
    Pki { root, chain: vec![leaf, inter] }
}

pub(super) fn run(root: &[u8], chain: &[Vec<u8>], host: &str, now: UnixTime) -> Result<crate::verify::Verified, VerifyError> {
    let anchors = [anchor_of(root)];
    let refs: Vec<&[u8]> = chain.iter().map(|c| c.as_slice()).collect();
    Verifier::new(&anchors, &[]).verify_server(&refs, &ServerName::dns(host).unwrap(), now)
}

fn check(p: &Pki) -> Result<crate::verify::Verified, VerifyError> {
    run(&p.root, &p.chain, "example.com", NOW)
}

#[test]
fn a_chain_in_the_order_sent_verifies_and_gives_the_key_of_the_server() {
    let p = pki();
    let v = check(&p).unwrap();
    assert_eq!(v.leaf_spki(), &spki(&key(9))[..]);
    assert!(matches!(v.leaf_key().unwrap(), PublicKey::Ec { .. }));
    // A server that is signed by the root itself.
    let leaf = server("Root", &key(1), good_server_exts());
    assert!(run(&p.root, &[leaf], "example.com", NOW).is_ok());
    // Certificates after the one that the anchor signed are not read.
    let mut more = p.chain.clone();
    more.push(vec![1, 2, 3]);
    assert!(run(&p.root, &more, "example.com", NOW).is_ok());
}

#[test]
fn a_changed_signature_byte_is_refused() {
    for which in 0..2 {
        let mut p = pki();
        let last = p.chain[which].len() - 1;
        p.chain[which][last] ^= 1;
        assert_eq!(check(&p).unwrap_err(), VerifyError::BadSignature, "certificate {which}");
    }
}

#[test]
fn a_changed_byte_in_the_signed_part_is_refused() {
    let mut p = pki();
    // The serial number is inside the signed part and changes no structure.
    let at = p.chain[1].windows(2).position(|w| w == [0x01, 0x23]).unwrap();
    p.chain[1][at + 1] ^= 1;
    assert_eq!(check(&p).unwrap_err(), VerifyError::BadSignature);
}

#[test]
fn a_chain_that_ends_in_no_anchor_is_refused() {
    let p = pki();
    let other = ca("Other Root", "Other Root", &key(1), &key(1), ca_exts(None));
    assert_eq!(run(&other, &p.chain, "example.com", NOW).unwrap_err(), VerifyError::UnknownIssuer);
    // No anchors at all.
    let refs: Vec<&[u8]> = p.chain.iter().map(|c| c.as_slice()).collect();
    let none = Verifier::new(&[], &[]);
    assert_eq!(none.verify_server(&refs, &ServerName::dns("example.com").unwrap(), NOW).unwrap_err(), VerifyError::UnknownIssuer);
    // The intermediate is missing: the server's issuer is "Inter" and the anchor is "Root".
    assert_eq!(run(&p.root, &p.chain[..1], "example.com", NOW).unwrap_err(), VerifyError::UnknownIssuer);
    assert_eq!(run(&p.root, &[], "example.com", NOW).unwrap_err(), VerifyError::EmptyChain);
}

#[test]
fn an_anchor_with_another_key_is_refused() {
    let p = pki();
    // The right name and a key that did not sign.
    let imposter = ca("Root", "Root", &key(5), &key(5), ca_exts(None));
    assert_eq!(run(&imposter, &p.chain, "example.com", NOW).unwrap_err(), VerifyError::BadSignature);
    // The anchor is found by its name, and the right one among several of the same name is used.
    let anchors = [anchor_of(&imposter), anchor_of(&p.root)];
    let refs: Vec<&[u8]> = p.chain.iter().map(|c| c.as_slice()).collect();
    assert!(Verifier::new(&anchors, &[]).verify_server(&refs, &ServerName::dns("example.com").unwrap(), NOW).is_ok());
}

#[test]
fn the_name_is_checked() {
    let p = pki();
    assert_eq!(run(&p.root, &p.chain, "other.example", NOW).unwrap_err(), VerifyError::NotValidForName);
    assert_eq!(run(&p.root, &p.chain, "www.example.com", NOW).unwrap_err(), VerifyError::NotValidForName);
    assert_eq!(check(&p).map(|_| ()), Ok(()));
}

#[test]
fn a_certificate_is_valid_from_its_first_to_its_last_second() {
    let p = pki();
    let at = |t: i64| run(&p.root, &p.chain, "example.com", UnixTime(t));
    assert!(at(NOT_BEFORE).is_ok());
    assert!(at(NOT_AFTER).is_ok());
    assert_eq!(at(NOT_BEFORE - 1).unwrap_err(), VerifyError::NotYetValid { in_seconds: 1 });
    assert_eq!(at(NOT_AFTER + 1).unwrap_err(), VerifyError::Expired { by_seconds: 1 });
    assert_eq!(at(NOT_AFTER + 3600).unwrap_err(), VerifyError::Expired { by_seconds: 3600 });
    assert_eq!(at(i64::MIN).unwrap_err(), VerifyError::NotYetValid { in_seconds: i64::MAX });
    assert!(VerifyError::Expired { by_seconds: 5 }.to_string().contains("5 seconds"));
}

#[test]
fn every_certificate_of_the_chain_has_to_be_valid_but_the_anchor_need_not_be() {
    let p = pki();
    // An intermediate that has run out, with a server that has not.
    let mut short = Parts::new();
    short.subject = name("Inter");
    short.issuer = name("Root");
    short.spki = spki(&key(2));
    short.validity = seq(&[&utc("260101000000Z"), &utc("260301000000Z")]);
    short.exts = Some(ca_exts(Some(0)));
    let inter = sign(&mut short, &key(1));
    assert_eq!(run(&p.root, &[p.chain[0].clone(), inter], "example.com", NOW).unwrap_err(), VerifyError::Expired { by_seconds: 1_780_272_000 - 1_772_323_200 });
    // A root that has run out is still a root.
    let mut old = Parts::new();
    old.subject = name("Root");
    old.issuer = name("Root");
    old.spki = spki(&key(1));
    old.validity = seq(&[&utc("200101000000Z"), &utc("210101000000Z")]);
    old.exts = Some(ca_exts(None));
    let root = sign(&mut old, &key(1));
    assert!(run(&root, &p.chain, "example.com", NOW).is_ok());
}

#[test]
fn a_certificate_that_is_not_a_ca_is_refused_as_an_issuer() {
    let cases: [(&str, Vec<Vec<u8>>); 4] = [
        ("no basicConstraints", vec![key_usage_cert_sign()]),
        ("cA false", vec![basic_constraints(false, None), key_usage_cert_sign()]),
        ("no keyCertSign", vec![basic_constraints(true, None), key_usage_digital_signature()]),
        ("only a name", vec![san(&[&dns("inter.example")])]),
    ];
    for (what, exts) in cases {
        let mut p = pki();
        p.chain[1] = ca("Inter", "Root", &key(2), &key(1), exts);
        assert_eq!(check(&p).unwrap_err(), VerifyError::NotACa, "{what}");
    }
    // A CA without a key usage is allowed to sign.
    let mut p = pki();
    p.chain[1] = ca("Inter", "Root", &key(2), &key(1), vec![basic_constraints(true, None)]);
    assert!(check(&p).is_ok());
}

#[test]
fn a_path_length_limit_is_kept() {
    // root - a (limit n) - b - server: one intermediate below a.
    let build = |limit: Option<u8>| {
        let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
        let a = ca("A", "Root", &key(2), &key(1), ca_exts(limit));
        let b = ca("B", "A", &key(3), &key(2), ca_exts(None));
        let leaf = server("B", &key(3), good_server_exts());
        Pki { root, chain: vec![leaf, b, a] }
    };
    assert_eq!(check(&build(Some(0))).unwrap_err(), VerifyError::PathTooLong);
    assert!(check(&build(Some(1))).is_ok());
    assert!(check(&build(None)).is_ok());
    // An intermediate that is self-issued is not counted: b is a second certificate of the same name.
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let a = ca("A", "Root", &key(2), &key(1), ca_exts(Some(0)));
    let a2 = ca("A", "A", &key(3), &key(2), ca_exts(None));
    let leaf = server("A", &key(3), good_server_exts());
    let p = Pki { root, chain: vec![leaf, a2, a] };
    assert!(check(&p).is_ok());
}

#[test]
fn the_usages_are_checked_when_they_are_there() {
    let some = |exts: Vec<Vec<u8>>| {
        let mut p = pki();
        p.chain[0] = server("Inter", &key(2), exts);
        check(&p)
    };
    let name = san(&[&dns("example.com")]);
    assert!(some(vec![name.clone()]).is_ok(), "no usage extension at all");
    assert!(some(vec![name.clone(), eku(&[oid::ANY_EXTENDED_KEY_USAGE])]).is_ok());
    assert!(some(vec![name.clone(), eku(&[oid::CLIENT_AUTH, oid::SERVER_AUTH])]).is_ok());
    assert_eq!(some(vec![name.clone(), eku(&[oid::CLIENT_AUTH])]).unwrap_err(), VerifyError::WrongUsage);
    assert_eq!(some(vec![name.clone(), key_usage_key_encipherment()]).unwrap_err(), VerifyError::WrongUsage);
    assert!(some(vec![name, key_usage_digital_signature()]).is_ok());
    // An intermediate that is limited to another purpose.
    let mut p = pki();
    let mut limited = ca_exts(Some(0));
    limited.push(eku(&[oid::CLIENT_AUTH]));
    p.chain[1] = ca("Inter", "Root", &key(2), &key(1), limited);
    assert_eq!(check(&p).unwrap_err(), VerifyError::WrongUsage);
    let mut open = ca_exts(Some(0));
    open.push(eku(&[oid::SERVER_AUTH]));
    p.chain[1] = ca("Inter", "Root", &key(2), &key(1), open);
    assert!(check(&p).is_ok());
}

#[test]
fn a_server_certificate_with_name_constraints_is_refused() {
    let mut p = pki();
    let mut exts = good_server_exts();
    exts.push(name_constraints_excluding("bad.example"));
    p.chain[0] = server("Inter", &key(2), exts);
    assert_eq!(check(&p).unwrap_err(), VerifyError::UnsupportedConstraint);
}

#[test]
fn other_signature_algorithms_are_refused() {
    let with_alg = |a: Vec<u8>| {
        let mut p = pki();
        let mut parts = Parts::new();
        parts.issuer = name("Inter");
        parts.spki = spki(&key(9));
        parts.exts = Some(good_server_exts());
        parts.inner_alg = a.clone();
        parts.outer_alg = a;
        p.chain[0] = sign(&mut parts, &key(2));
        check(&p).unwrap_err()
    };
    assert_eq!(with_alg(alg(oid::ECDSA_WITH_SHA512, None)), VerifyError::UnsupportedAlgorithm);
    // P-256 with SHA-384 is not offered by the crypto crate.
    assert_eq!(with_alg(alg(oid::ECDSA_WITH_SHA384, None)), VerifyError::UnsupportedAlgorithm);
    assert_eq!(with_alg(alg(oid::ED25519, None)), VerifyError::UnsupportedAlgorithm);
    // sha1WithRSAEncryption, and RSASSA-PSS (1.2.840.113549.1.1.10).
    assert_eq!(with_alg(alg(&[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x05], Some(&null()))), VerifyError::UnsupportedAlgorithm);
    assert_eq!(with_alg(alg(&[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0A], Some(&seq(&[])))), VerifyError::UnsupportedAlgorithm);
    // A signature of one family under a key of the other cannot match.
    assert_eq!(with_alg(rsa_sha256()), VerifyError::BadSignature);
    // A P-521 key of an issuer.
    let p521 = ec_spki(oid::SECP521R1, 133, 0x04);
    let mut p = pki();
    let mut parts = Parts::new();
    parts.issuer = name("Inter");
    parts.exts = Some(good_server_exts());
    let leaf = sign(&mut parts, &key(2));
    let mut inter = Parts::new();
    inter.subject = name("Inter");
    inter.issuer = name("Root");
    inter.spki = p521;
    inter.exts = Some(ca_exts(Some(0)));
    p.chain = vec![leaf, sign(&mut inter, &key(1))];
    assert_eq!(check(&p).unwrap_err(), VerifyError::UnsupportedAlgorithm);
}

#[test]
fn an_rsa_key_below_2048_bits_is_refused() {
    let signed_by = |modulus: &[u8]| {
        let mut parts = Parts::new();
        parts.issuer = name("Rsa Root");
        parts.inner_alg = rsa_sha256();
        parts.outer_alg = rsa_sha256();
        parts.signature = bits(0, &vec![7u8; modulus.len()]);
        let leaf = parts.build();
        let mut root = Parts::new();
        root.subject = name("Rsa Root");
        root.issuer = name("Rsa Root");
        root.spki = rsa_spki(modulus, &[1, 0, 1]);
        root.exts = Some(ca_exts(None));
        let root = root.build();
        run(&root, &[leaf], "example.com", NOW).unwrap_err()
    };
    let big = modulus_2048();
    assert_eq!(signed_by(&big), VerifyError::BadSignature);
    let mut small = big[..128].to_vec();
    small[127] |= 1;
    assert_eq!(signed_by(&small), VerifyError::UnsupportedAlgorithm);
}

#[test]
fn an_rsa_exponent_below_65537_is_refused_below_the_anchor() {
    let small: [&[u8]; 4] = [&[3], &[17], &[0x01, 0x01], &[0xFF, 0xFF]];
    let good: [&[u8]; 2] = [&[1, 0, 1], &[1, 0, 3]];
    // The server's own key, in a certificate that a trusted CA signed.
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let leaf_with = |exponent: &[u8]| {
        let mut parts = Parts::new();
        parts.issuer = name("Root");
        parts.spki = rsa_spki(&modulus_2048(), exponent);
        parts.exts = Some(good_server_exts());
        run(&root, &[sign(&mut parts, &key(1))], "example.com", NOW).err()
    };
    // The key of an intermediate, whose signature on the server's certificate is made up.
    let issuer_with = |exponent: &[u8]| {
        let mut inter = Parts::new();
        inter.subject = name("Inter");
        inter.issuer = name("Root");
        inter.spki = rsa_spki(&modulus_2048(), exponent);
        inter.exts = Some(ca_exts(None));
        let mut leaf = Parts::new();
        leaf.issuer = name("Inter");
        leaf.inner_alg = rsa_sha256();
        leaf.outer_alg = rsa_sha256();
        leaf.signature = bits(0, &[7u8; 256]);
        run(&root, &[leaf.build(), sign(&mut inter, &key(1))], "example.com", NOW).err()
    };
    for exponent in good {
        assert_eq!(leaf_with(exponent), None, "{exponent:?}");
        assert_eq!(issuer_with(exponent), Some(VerifyError::BadSignature), "{exponent:?}");
    }
    for exponent in small {
        assert_eq!(leaf_with(exponent), Some(VerifyError::UnsupportedAlgorithm), "the server's {exponent:?}");
        assert_eq!(issuer_with(exponent), Some(VerifyError::UnsupportedAlgorithm), "the issuer's {exponent:?}");
    }
}

#[test]
fn the_exponent_of_a_trust_anchor_is_the_callers_choice() {
    // A root in the public lists has 43147. The made-up signature is all that is wrong here.
    let mut root = Parts::new();
    root.subject = name("Rsa Root");
    root.issuer = name("Rsa Root");
    root.spki = rsa_spki(&modulus_2048(), &[0xA8, 0x8B]);
    root.exts = Some(ca_exts(None));
    let mut leaf = Parts::new();
    leaf.issuer = name("Rsa Root");
    leaf.inner_alg = rsa_sha256();
    leaf.outer_alg = rsa_sha256();
    leaf.signature = bits(0, &[7u8; 256]);
    assert_eq!(run(&root.build(), &[leaf.build()], "example.com", NOW).err(), Some(VerifyError::BadSignature));
}

#[test]
fn a_server_certificate_with_serial_zero_is_refused_and_a_ca_with_it_is_not() {
    let with_serial = |digits: &[u8], subject: &str, issuer: &str, of: u8, by: u8, exts: Vec<Vec<u8>>| {
        let mut parts = Parts::new();
        parts.serial = int(digits);
        parts.subject = name(subject);
        parts.issuer = name(issuer);
        parts.spki = spki(&key(of));
        parts.exts = Some(exts);
        sign(&mut parts, &key(by))
    };
    // Real roots have serial 0.
    let root = with_serial(&[0], "Root", "Root", 1, 1, ca_exts(None));
    let inter = with_serial(&[0], "Inter", "Root", 2, 1, ca_exts(None));
    let leaf = |digits: &[u8]| with_serial(digits, "example.com", "Inter", 9, 2, good_server_exts());
    assert!(run(&root, &[leaf(&[1]), inter.clone()], "example.com", NOW).is_ok());
    assert_eq!(run(&root, &[leaf(&[0]), inter], "example.com", NOW), Err(VerifyError::Malformed(Error::BadSerial)));
}

/// root - i1 - ... - in - server, all with the one key 2 below the root.
pub(super) fn long_pki(n: usize) -> Pki {
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let mut chain = Vec::new();
    let mut issuer = "Root".to_string();
    let mut issuer_key = key(1);
    let mut intermediates = Vec::new();
    for i in 1..=n {
        let subject = format!("I{i}");
        intermediates.push(ca(&subject, &issuer, &key(2), &issuer_key, ca_exts(None)));
        issuer = subject;
        issuer_key = key(2);
    }
    chain.push(server(&issuer, &issuer_key, good_server_exts()));
    intermediates.reverse();
    chain.extend(intermediates);
    Pki { root, chain }
}

#[test]
fn too_many_intermediates_are_refused() {
    assert!(check(&long_pki(MAX_INTERMEDIATES)).is_ok());
    assert_eq!(check(&long_pki(MAX_INTERMEDIATES + 1)).unwrap_err(), VerifyError::TooMuchWork);
}

#[test]
fn the_signature_checks_of_one_call_are_limited() {
    let p = pki();
    // Anchors of the right name and the wrong key, as many as the limit allows and one more.
    let impostors: Vec<Vec<u8>> = (0..=MAX_SIGNATURE_CHECKS).map(|i| ca("Inter", "Inter", &key(10 + (i % 200) as u8), &key(10), ca_exts(None))).collect();
    let refs: Vec<&[u8]> = p.chain.iter().map(|c| c.as_slice()).collect();
    let name = ServerName::dns("example.com").unwrap();
    let anchors: Vec<TrustAnchor<'_>> = impostors.iter().map(|c| anchor_of(c)).collect();
    // Only the server's certificate is sent, so that all that is left to try are the anchors.
    assert_eq!(Verifier::new(&anchors[..MAX_SIGNATURE_CHECKS], &[]).verify_server(&refs[..1], &name, NOW).unwrap_err(), VerifyError::BadSignature);
    assert_eq!(Verifier::new(&anchors, &[]).verify_server(&refs[..1], &name, NOW).unwrap_err(), VerifyError::TooMuchWork);
}

#[test]
fn what_cannot_be_read_is_malformed_and_never_a_panic() {
    let p = pki();
    let bad = vec![vec![0x30, 0x03, 0x01, 0x01, 0x01]];
    assert_eq!(run(&p.root, &bad, "example.com", NOW).unwrap_err(), VerifyError::Malformed(Error::UnexpectedTag));
    // One in the pool that cannot be read is left out; the one that is the server's cannot be.
    let mut cut = p.chain.clone();
    cut[1].truncate(30);
    assert_eq!(check_with(&p.root, &cut).unwrap_err(), VerifyError::UnknownIssuer);
    let mut leaf_cut = p.chain.clone();
    leaf_cut[0].truncate(30);
    assert!(matches!(check_with(&p.root, &leaf_cut).unwrap_err(), VerifyError::Malformed(_)));
    // An anchor whose key bytes are not a key.
    let junk = [TrustAnchor { subject: &name("Inter"), spki: &[1, 2, 3], name_constraints: None }];
    let refs: Vec<&[u8]> = p.chain[..1].iter().map(|c| c.as_slice()).collect();
    let err = Verifier::new(&junk, &[]).verify_server(&refs, &ServerName::dns("example.com").unwrap(), NOW).unwrap_err();
    assert!(matches!(err, VerifyError::Malformed(_)), "{err}");
}

fn check_with(root: &[u8], chain: &[Vec<u8>]) -> Result<crate::verify::Verified, VerifyError> {
    run(root, chain, "example.com", NOW)
}

#[test]
fn every_error_has_its_own_fixed_text() {
    let all = [
        VerifyError::EmptyChain,
        VerifyError::InvalidName,
        VerifyError::Malformed(Error::Truncated),
        VerifyError::UnknownIssuer,
        VerifyError::NotValidForName,
        VerifyError::Expired { by_seconds: 1 },
        VerifyError::NotYetValid { in_seconds: 1 },
        VerifyError::BadSignature,
        VerifyError::UnsupportedAlgorithm,
        VerifyError::NotACa,
        VerifyError::PathTooLong,
        VerifyError::ConstraintViolated,
        VerifyError::UnsupportedConstraint,
        VerifyError::Distrusted,
        VerifyError::WrongUsage,
        VerifyError::TooMuchWork,
    ];
    let texts: std::collections::HashSet<&str> = all.iter().map(|e| e.text()).collect();
    assert_eq!(texts.len(), all.len());
    assert!(all.iter().all(|e| !e.text().is_empty() && e.to_string().starts_with(e.text())));
}
