use crate::{Certificate};
use super::recorded::{recorded, unhex};
use super::*;

/// A small generator that gives the same numbers for the same seed.
struct Xorshift(u64);

impl Xorshift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[test]
fn a_certificate_cut_anywhere_is_refused() {
    for chain in recorded().iter().take(3) {
        for (der, _) in &chain.certs {
            for cut in 0..der.len() {
                assert!(Certificate::parse(&der[..cut]).is_err(), "{} at {cut}", chain.host);
            }
        }
    }
}

#[test]
fn mutated_certificates_never_panic() {
    let chains = recorded();
    let mut ders: Vec<Vec<u8>> = chains.iter().flat_map(|c| c.certs.iter().map(|(d, _)| d.clone())).collect();
    ders.push(Parts::new().build());
    let rounds: usize = std::env::var("X509_MUTATIONS").ok().and_then(|v| v.parse().ok()).unwrap_or(40_000);
    let mut rng = Xorshift(std::env::var("X509_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x9E37_79B9_7F4A_7C15));
    let (mut accepted, mut refused) = (0usize, 0usize);
    for _ in 0..rounds {
        let mut d = ders[rng.below(ders.len())].clone();
        for _ in 0..1 + rng.below(3) {
            let at = rng.below(d.len());
            match rng.below(7) {
                0 => d[at] ^= 1 << rng.below(8),
                1 => d[at] = rng.next() as u8,
                2 => d.truncate(at),
                3 => d.insert(at, rng.next() as u8),
                4 => {
                    d.remove(at);
                }
                // Make a byte a length that is too large, or a likely tag.
                5 => d[at] = [0x80, 0x81, 0x82, 0x84, 0xFF, 0x1F, 0x30, 0x31, 0x00][rng.below(9)],
                _ => {
                    let end = (at + 1 + rng.below(8)).min(d.len());
                    let copy = d[at..end].to_vec();
                    let to = rng.below(d.len());
                    d.splice(to..to, copy);
                }
            }
            if d.is_empty() {
                d.push(0);
            }
        }
        match Certificate::parse(&d) {
            Ok(c) => {
                accepted += 1;
                // Every view lies inside the input.
                let (lo, hi) = (d.as_ptr() as usize, d.as_ptr() as usize + d.len());
                for part in [c.tbs, c.serial, c.signature, c.issuer.der(), c.subject.der(), c.public_key.der] {
                    let p = part.as_ptr() as usize;
                    assert!(p >= lo && p + part.len() <= hi);
                }
            }
            Err(_) => refused += 1,
        }
    }
    // Most changes are caught (a change inside a signature or a name value is not).
    assert!(refused > accepted, "{refused} refused, {accepted} accepted");
}

#[test]
#[ignore]
fn the_system_roots_all_parse() {
    // `x509-tests --ignored` on a machine with a bundle: every root in it is read.
    let path = std::env::var("X509_ROOTS").unwrap_or_else(|_| "/etc/ssl/certs/ca-certificates.crt".to_string());
    let text = std::fs::read_to_string(&path).expect("no bundle at X509_ROOTS or /etc/ssl/certs/ca-certificates.crt");
    let mut n = 0;
    let mut failures = Vec::new();
    for block in text.split("-----BEGIN CERTIFICATE-----").skip(1) {
        let body = block.split("-----END CERTIFICATE-----").next().unwrap();
        let b64: String = body.chars().filter(|c| !c.is_whitespace()).collect();
        let der = base64(&b64);
        n += 1;
        if let Err(e) = Certificate::parse(&der) {
            failures.push(format!("#{n}: {e}"));
        }
    }
    println!("{n} roots, {} refused", failures.len());
    assert!(failures.is_empty(), "{failures:?}");
    assert!(n > 50);
}

#[test]
#[ignore]
fn a_corpus_of_certificates_is_read_without_a_panic() {
    // X509_CORPUS is a file with a line `NAME HEX` for each certificate (the notes of the
    // plan say how to make one from the x509-limbo suite). Prints how many are read and why the
    // others are refused. Nothing is asserted about the counts: the corpus has bad certificates on purpose.
    let path = std::env::var("X509_CORPUS").expect("set X509_CORPUS to a file of `NAME HEX` lines");
    let text = std::fs::read_to_string(path).unwrap();
    let mut by_error: std::collections::BTreeMap<&'static str, (usize, String)> = std::collections::BTreeMap::new();
    let (mut ok, mut total) = (0usize, 0usize);
    for line in text.lines() {
        let (name, hex_bytes) = line.split_once(' ').unwrap();
        let der = unhex(hex_bytes);
        total += 1;
        match Certificate::parse(&der) {
            Ok(_) => ok += 1,
            Err(e) => by_error.entry(e.text()).or_insert((0, name.to_string())).0 += 1,
        }
    }
    println!("{total} certificates, {ok} read");
    for (text, (n, first)) in &by_error {
        println!("{n:6} {text} (first: {first})");
    }
}

fn base64(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let (mut acc, mut nbits) = (0u32, 0);
    for c in s.bytes().filter(|&c| c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => panic!("not base64"),
        };
        acc = (acc << 6) | u32::from(v);
        nbits += 6;
        if nbits >= 8 {
            nbits -= 8;
            out.push((acc >> nbits) as u8);
            acc &= (1 << nbits) - 1;
        }
    }
    out
}
