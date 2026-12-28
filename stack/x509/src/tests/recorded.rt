use crate::algorithm::{Curve, PublicKey, SignatureAlgorithm};
use crate::name::GeneralName;
use crate::{oid, Certificate, Version};

pub(super) struct Recorded {
    pub(super) host: String,
    pub(super) certs: Vec<(Vec<u8>, std::collections::HashMap<String, String>)>,
}

pub(super) fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

pub(super) fn recorded() -> Vec<Recorded> {
    let text = include_str!("../testdata/chains.txt");
    let mut chains: Vec<Recorded> = Vec::new();
    let mut pending: Option<Vec<u8>> = None;
    for line in text.lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let (kind, rest) = line.split_once(' ').unwrap();
        match kind {
            "chain" => chains.push(Recorded { host: rest.split(' ').next().unwrap().to_string(), certs: Vec::new() }),
            "cert" => pending = Some(unhex(rest)),
            "fact" => {
                let facts = rest.split(' ').map(|kv| kv.split_once('=').unwrap()).map(|(k, v)| (k.to_string(), v.to_string())).collect();
                chains.last_mut().unwrap().certs.push((pending.take().unwrap(), facts));
            }
            _ => panic!("{line}"),
        }
    }
    assert!(pending.is_none());
    chains
}

fn sig_name(a: SignatureAlgorithm) -> &'static str {
    match a {
        SignatureAlgorithm::EcdsaSha256 => "ecdsa-with-SHA256",
        SignatureAlgorithm::EcdsaSha384 => "ecdsa-with-SHA384",
        SignatureAlgorithm::EcdsaSha512 => "ecdsa-with-SHA512",
        SignatureAlgorithm::RsaPkcs1Sha256 => "sha256WithRSAEncryption",
        SignatureAlgorithm::RsaPkcs1Sha384 => "sha384WithRSAEncryption",
        SignatureAlgorithm::RsaPkcs1Sha512 => "sha512WithRSAEncryption",
        SignatureAlgorithm::Ed25519 => "ED25519",
        SignatureAlgorithm::Unknown => "unknown",
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

const KU_NAMES: [&str; 5] = ["cRLSign", "digitalSignature", "keyAgreement", "keyCertSign", "keyEncipherment"];

#[test]
fn real_chains_read_as_openssl_reads_them() {
    let chains = recorded();
    assert!(chains.len() >= 7);
    let mut count = 0;
    for chain in &chains {
        for (der, facts) in &chain.certs {
            let c = Certificate::parse(der).unwrap_or_else(|e| panic!("{}: {e}", chain.host));
            count += 1;
            assert_eq!(sig_name(c.signature_algorithm.algorithm), facts["sigalg"], "{}", chain.host);
            assert_eq!(hex(c.serial).trim_start_matches('0'), facts["serial"], "{}", chain.host);
            assert_eq!(c.not_before.to_string(), facts["nb"]);
            assert_eq!(c.not_after.to_string(), facts["na"]);
            assert_eq!(if c.version == Version::V3 { "3" } else { "1" }, facts["v"]);
            let key = match c.public_key.key {
                PublicKey::Rsa { modulus, .. } => format!("rsa:{}", modulus.len() * 8 - modulus[0].leading_zeros() as usize),
                PublicKey::Ec { curve, .. } => format!("ec:{}", match curve { Curve::P256 => "P-256", Curve::P384 => "P-384", Curve::P521 => "P-521" }),
                other => panic!("{other:?}"),
            };
            assert_eq!(key, facts["key"], "{}", chain.host);
            let bc = c.extensions.basic_constraints;
            assert_eq!(bc.map_or("-".to_string(), |b| b.ca.to_string()), facts["ca"], "{}", chain.host);
            assert_eq!(bc.and_then(|b| b.path_len).map_or("-".to_string(), |n| n.to_string()), facts["pathlen"]);
            let mut ku = Vec::new();
            if let Some(u) = c.extensions.key_usage {
                for (name, set) in [("digitalSignature", u.digital_signature()), ("keyEncipherment", u.key_encipherment()), ("keyAgreement", u.key_agreement()), ("keyCertSign", u.key_cert_sign()), ("cRLSign", u.crl_sign())] {
                    if set {
                        ku.push(name);
                    }
                }
            }
            ku.sort();
            let want_ku: Vec<&str> = facts["ku"].split(',').filter(|k| KU_NAMES.contains(k)).collect();
            assert_eq!(ku, want_ku, "{}", chain.host);
            let eku = c.extensions.ext_key_usage.as_ref().map_or("-".to_string(), |e| {
                let mut v: Vec<&str> = e.purposes.iter().map(|p| if *p == oid::SERVER_AUTH { "serverAuth" } else if *p == oid::CLIENT_AUTH { "clientAuth" } else { "other" }).collect();
                v.sort();
                v.join(",")
            });
            assert_eq!(eku, facts["eku"], "{}", chain.host);
            // The host names, in order (addresses and other types are not compared).
            let dns_names: Vec<String> = c
                .extensions
                .subject_alt_name
                .iter()
                .flatten()
                .filter_map(|n| if let GeneralName::DnsName(d) = n { Some(format!("dns:{}", String::from_utf8_lossy(d))) } else { None })
                .collect();
            let want: Vec<String> = facts["san"].split(',').filter(|n| n.starts_with("dns:")).map(|s| s.to_string()).collect();
            assert_eq!(dns_names, want, "{}", chain.host);
        }
    }
    assert!(count >= 20, "{count}");
}

#[test]
fn in_a_real_chain_the_issuer_of_each_certificate_is_the_subject_of_the_next() {
    for chain in recorded() {
        let parsed: Vec<Certificate> = chain.certs.iter().map(|(d, _)| Certificate::parse(d).unwrap()).collect();
        for pair in parsed.windows(2) {
            assert_eq!(pair[0].issuer.der(), pair[1].subject.der(), "{}", chain.host);
            assert_ne!(pair[0].subject.der(), pair[1].subject.der());
        }
        // A leaf has names, the others are CAs and may sign certificates.
        assert!(parsed[0].extensions.subject_alt_name.is_some() || chain.host.contains("supabase"), "{}", chain.host);
        for ca in &parsed[1..] {
            assert!(ca.extensions.basic_constraints.is_some_and(|b| b.ca), "{}", chain.host);
            assert!(ca.extensions.key_usage.is_none_or(|k| k.key_cert_sign()), "{}", chain.host);
        }
    }
}

#[test]
fn a_chain_with_no_extended_key_usage_is_read_as_having_none() {
    // The PostgreSQL pooler of one provider signs with a private CA and has neither
    // key usage nor extended key usage: absence is not an error.
    let chains = recorded();
    let supabase = chains.iter().find(|c| c.host.contains("supabase")).unwrap();
    let leaf = Certificate::parse(&supabase.certs[0].0).unwrap();
    assert_eq!(leaf.extensions.ext_key_usage, None);
    assert_eq!(leaf.extensions.key_usage, None);
}
