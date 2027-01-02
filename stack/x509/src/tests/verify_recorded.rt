//! The recorded chains, checked as OpenSSL checked them (`src/testdata/openssl-verify.txt`).

use crate::verify::{ServerName, TrustAnchor, UnixTime, Verifier, VerifyError};
use std::collections::HashMap;
use super::recorded::{recorded, Recorded};

/// 2026-12-20 12:00 UTC, the day of the recording.
const RECORDED_AT: i64 = 1_797_768_000;

/// What OpenSSL said: (host, scenario) to "accepted".
fn openssl_words() -> HashMap<(String, String), bool> {
    let mut words = HashMap::new();
    for line in include_str!("../testdata/openssl-verify.txt").lines() {
        if line.starts_with('#') || line.starts_with("chain ") {
            continue;
        }
        let parts: Vec<&str> = line.split(' ').collect();
        assert_eq!(parts.len(), 3, "{line}");
        words.insert((parts[0].to_string(), parts[1].to_string()), parts[2] == "ok");
    }
    words
}

/// The first host name of the first certificate, a `*` read as `www`.
fn first_name(chain: &Recorded) -> String {
    let san = &chain.certs[0].1["san"];
    let first = san.split(',').find_map(|e| e.strip_prefix("dns:")).unwrap();
    first.replacen('*', "www", 1)
}

fn flip(der: &[u8]) -> Vec<u8> {
    let mut d = der.to_vec();
    let last = d.len() - 1;
    d[last] ^= 1;
    d
}

/// Verifies the chain as sent (all but the last certificate) against the last as the anchor.
/// `flip` changes the last byte of one certificate, `other` puts another certificate as the anchor.
fn verify(chain: &Recorded, name: &str, now: i64, flip_at: Option<usize>, other: Option<&[u8]>) -> Result<(), VerifyError> {
    let mut certs: Vec<Vec<u8>> = chain.certs.iter().map(|(d, _)| d.clone()).collect();
    if let Some(i) = flip_at {
        certs[i] = flip(&certs[i]);
    }
    let anchor_der = other.map(|o| o.to_vec()).unwrap_or_else(|| certs.last().unwrap().clone());
    let anchors = [TrustAnchor::from_certificate(&anchor_der).unwrap()];
    let sent: Vec<&[u8]> = certs[..certs.len() - 1].iter().map(|c| c.as_slice()).collect();
    Verifier::new(&anchors, &[]).verify_server(&sent, &ServerName::dns(name).unwrap(), UnixTime(now)).map(|_| ())
}

fn bound(chain: &Recorded, key: &str, pick: fn(i64, i64) -> i64) -> i64 {
    let used = &chain.certs[..chain.certs.len() - 1];
    used.iter().map(|(_, f)| f[key].parse::<i64>().unwrap()).reduce(pick).unwrap()
}

#[test]
fn the_recorded_chains_verify_at_the_time_they_were_recorded() {
    let chains = recorded();
    assert_eq!(chains.len(), 8);
    for chain in &chains {
        let name = first_name(chain);
        assert_eq!(verify(chain, &name, RECORDED_AT, None, None), Ok(()), "{}", chain.host);
    }
}

#[test]
fn each_recorded_chain_fails_in_each_way_that_is_changed_and_as_openssl_says() {
    let chains = recorded();
    let words = openssl_words();
    assert_eq!(words.len(), chains.len() * 7);
    for (n, chain) in chains.iter().enumerate() {
        let host = chain.host.clone();
        let name = first_name(chain);
        let early = bound(chain, "nb", i64::max) - 1;
        let late = bound(chain, "na", i64::min) + 1;
        let other = chains[if n == 0 { 1 } else { 0 }].certs.last().unwrap().0.clone();
        let last = chain.certs.len() - 1;
        // (scenario, our answer, the error that we give if it is a refusal)
        let ours = [
            ("ok", verify(chain, &name, RECORDED_AT, None, None)),
            ("name", verify(chain, "wrong.invalid", RECORDED_AT, None, None)),
            ("early", verify(chain, &name, early, None, None)),
            ("late", verify(chain, &name, late, None, None)),
            ("flip0", verify(chain, &name, RECORDED_AT, Some(0), None)),
            ("flip1", verify(chain, &name, RECORDED_AT, Some(1), None)),
            ("noroot", verify(chain, &name, RECORDED_AT, None, Some(&other))),
        ];
        for (scenario, answer) in ours {
            assert_eq!(answer.is_ok(), words[&(host.clone(), scenario.to_string())], "{host} {scenario}: {answer:?}");
            let want = match scenario {
                "ok" => None,
                "name" => Some(VerifyError::NotValidForName),
                "early" => Some(VerifyError::NotYetValid { in_seconds: 1 }),
                "late" => Some(VerifyError::Expired { by_seconds: 1 }),
                "flip0" => Some(VerifyError::BadSignature),
                // The anchor's own signature is not looked at (the last certificate is the anchor).
                "flip1" if last == 1 => None,
                "flip1" => Some(VerifyError::BadSignature),
                _ => Some(VerifyError::UnknownIssuer),
            };
            match want {
                None => assert_eq!(answer, Ok(()), "{host} {scenario}"),
                Some(VerifyError::NotYetValid { .. }) => assert!(matches!(answer, Err(VerifyError::NotYetValid { .. })), "{host} {answer:?}"),
                Some(VerifyError::Expired { .. }) => assert!(matches!(answer, Err(VerifyError::Expired { .. })), "{host} {answer:?}"),
                Some(e) => assert_eq!(answer, Err(e), "{host} {scenario}"),
            }
        }
    }
}

#[test]
fn no_changed_byte_makes_it_panic() {
    // A byte of each certificate of two chains, one at a time (an RSA and an ECDSA chain):
    // the answer is a verdict, whatever it is.
    let chains = recorded();
    let mut tried = 0;
    for chain in chains.iter().filter(|c| c.host == "github.com" || c.host == "www.amazon.com") {
        let name = first_name(chain);
        let anchor = chain.certs.last().unwrap().0.clone();
        for (i, (der, _)) in chain.certs[..chain.certs.len() - 1].iter().enumerate() {
            for at in (0..der.len()).step_by(11) {
                let mut sent: Vec<Vec<u8>> = chain.certs[..chain.certs.len() - 1].iter().map(|(d, _)| d.clone()).collect();
                sent[i][at] ^= 0x5A;
                let anchors = [TrustAnchor::from_certificate(&anchor).unwrap()];
                let refs: Vec<&[u8]> = sent.iter().map(|c| c.as_slice()).collect();
                let _ = Verifier::new(&anchors, &[]).verify_server(&refs, &ServerName::dns(&name).unwrap(), UnixTime(RECORDED_AT));
                tried += 1;
            }
        }
    }
    assert!(tried > 200, "{tried}");
}
