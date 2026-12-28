//! A builder for DER and for whole certificates, so that a test can make a
//! valid certificate and then break exactly one thing in it.

use crate::oid;

/// Keeps the bytes for the rest of the test run, so that a parsed certificate can be returned from a closure.
pub fn leak(bytes: Vec<u8>) -> &'static [u8] {
    bytes.leak()
}

/// A DER length.
pub fn length(n: usize) -> Vec<u8> {
    if n < 0x80 {
        vec![n as u8]
    } else if n < 0x100 {
        vec![0x81, n as u8]
    } else if n < 0x1_0000 {
        vec![0x82, (n >> 8) as u8, n as u8]
    } else {
        vec![0x83, (n >> 16) as u8, (n >> 8) as u8, n as u8]
    }
}

pub fn tlv(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    out.extend(length(content.len()));
    out.extend_from_slice(content);
    out
}

pub fn cat(items: &[&[u8]]) -> Vec<u8> {
    items.concat()
}

pub fn seq(items: &[&[u8]]) -> Vec<u8> {
    tlv(0x30, &cat(items))
}

pub fn set(items: &[&[u8]]) -> Vec<u8> {
    tlv(0x31, &cat(items))
}

pub fn oid_el(content: &[u8]) -> Vec<u8> {
    tlv(0x06, content)
}

pub fn int(content: &[u8]) -> Vec<u8> {
    tlv(0x02, content)
}

pub fn octets(content: &[u8]) -> Vec<u8> {
    tlv(0x04, content)
}

pub fn bits(unused: u8, bytes: &[u8]) -> Vec<u8> {
    let mut c = vec![unused];
    c.extend_from_slice(bytes);
    tlv(0x03, &c)
}

pub fn boolean(v: bool) -> Vec<u8> {
    tlv(0x01, &[if v { 0xFF } else { 0x00 }])
}

pub fn null() -> Vec<u8> {
    vec![0x05, 0x00]
}

pub fn utc(s: &str) -> Vec<u8> {
    tlv(0x17, s.as_bytes())
}

pub fn generalized(s: &str) -> Vec<u8> {
    tlv(0x18, s.as_bytes())
}

/// `SEQUENCE { SET { SEQUENCE { commonName, UTF8String cn } } }`
pub fn name(cn: &str) -> Vec<u8> {
    let attr = seq(&[&oid_el(oid::COMMON_NAME), &tlv(0x0C, cn.as_bytes())]);
    seq(&[&set(&[&attr])])
}

pub fn alg(id: &[u8], params: Option<&[u8]>) -> Vec<u8> {
    match params {
        Some(p) => seq(&[&oid_el(id), p]),
        None => seq(&[&oid_el(id)]),
    }
}

pub fn ecdsa_sha256() -> Vec<u8> {
    alg(oid::ECDSA_WITH_SHA256, None)
}

pub fn rsa_sha256() -> Vec<u8> {
    alg(oid::SHA256_WITH_RSA, Some(&null()))
}

/// An EC `SubjectPublicKeyInfo` with a made-up point of the given length.
pub fn ec_spki(curve: &[u8], point_len: usize, first: u8) -> Vec<u8> {
    let mut point = vec![first];
    point.extend((1..point_len).map(|i| i as u8));
    seq(&[&alg(oid::EC_PUBLIC_KEY, Some(&oid_el(curve))), &bits(0, &point)])
}

pub fn p256_spki() -> Vec<u8> {
    ec_spki(oid::SECP256R1, 65, 0x04)
}

/// A DER INTEGER of big-endian digits that is positive (a `0x00` is put in front
/// if the top bit is set).
pub fn positive(digits: &[u8]) -> Vec<u8> {
    let mut c = Vec::new();
    if digits[0] & 0x80 != 0 {
        c.push(0);
    }
    c.extend_from_slice(digits);
    int(&c)
}

/// An RSA `SubjectPublicKeyInfo`.
pub fn rsa_spki(modulus: &[u8], exponent: &[u8]) -> Vec<u8> {
    let key = seq(&[&positive(modulus), &positive(exponent)]);
    seq(&[&alg(oid::RSA_ENCRYPTION, Some(&null())), &bits(0, &key)])
}

/// A 2048-bit odd modulus with the top bit set.
pub fn modulus_2048() -> Vec<u8> {
    let mut m: Vec<u8> = (0..256).map(|i| (i * 7 + 3) as u8).collect();
    m[0] |= 0x80;
    m[255] |= 1;
    m
}

/// One `Extension`, with `value` the DER of its content.
pub fn ext(id: &[u8], critical: bool, value: &[u8]) -> Vec<u8> {
    if critical {
        seq(&[&oid_el(id), &boolean(true), &octets(value)])
    } else {
        seq(&[&oid_el(id), &octets(value)])
    }
}

/// `[2] dNSName`
pub fn dns(name: &str) -> Vec<u8> {
    tlv(0x82, name.as_bytes())
}

pub fn san(names: &[&[u8]]) -> Vec<u8> {
    ext(oid::SUBJECT_ALT_NAME, false, &seq(names))
}

pub fn key_usage_digital_signature() -> Vec<u8> {
    ext(oid::KEY_USAGE, true, &bits(7, &[0x80]))
}

pub fn eku_server_auth() -> Vec<u8> {
    ext(oid::EXT_KEY_USAGE, false, &seq(&[&oid_el(oid::SERVER_AUTH)]))
}

/// The parts of a certificate, each already encoded. `new` is a valid v3
/// leaf; a test changes one field and calls `build`.
#[derive(Clone)]
pub struct Parts {
    /// The whole `[0]` element, or none for v1.
    pub version: Option<Vec<u8>>,
    pub serial: Vec<u8>,
    pub inner_alg: Vec<u8>,
    pub outer_alg: Vec<u8>,
    pub issuer: Vec<u8>,
    pub validity: Vec<u8>,
    pub subject: Vec<u8>,
    pub spki: Vec<u8>,
    /// Bytes put between the key and the extensions (a unique identifier).
    pub unique_ids: Vec<u8>,
    /// The `Extension` elements, or none for no `[3]` at all. `Some(vec![])` is an empty list.
    pub exts: Option<Vec<Vec<u8>>>,
    pub signature: Vec<u8>,
    /// Bytes put inside the TBS after everything else.
    pub tbs_tail: Vec<u8>,
}

impl Parts {
    pub fn new() -> Parts {
        Parts {
            version: Some(tlv(0xA0, &int(&[2]))),
            serial: int(&[0x01, 0x23]),
            inner_alg: ecdsa_sha256(),
            outer_alg: ecdsa_sha256(),
            issuer: name("Test CA"),
            validity: seq(&[&utc("260101000000Z"), &utc("270101000000Z")]),
            subject: name("example.com"),
            spki: p256_spki(),
            unique_ids: Vec::new(),
            exts: Some(vec![san(&[&dns("example.com"), &dns("*.example.com")]), key_usage_digital_signature(), eku_server_auth()]),
            signature: bits(0, &[0x30, 0x06, 0x02, 0x01, 0x01, 0x02, 0x01, 0x01]),
            tbs_tail: Vec::new(),
        }
    }

    pub fn build(&self) -> Vec<u8> {
        let mut tbs = Vec::new();
        if let Some(v) = &self.version {
            tbs.extend_from_slice(v);
        }
        for part in [&self.serial, &self.inner_alg, &self.issuer, &self.validity, &self.subject, &self.spki, &self.unique_ids] {
            tbs.extend_from_slice(part);
        }
        if let Some(exts) = &self.exts {
            let list: Vec<&[u8]> = exts.iter().map(|e| e.as_slice()).collect();
            tbs.extend(tlv(0xA3, &seq(&list)));
        }
        tbs.extend_from_slice(&self.tbs_tail);
        seq(&[&tlv(0x30, &tbs), &self.outer_alg, &self.signature])
    }
}

/// `basicConstraints`, critical as a CA must have it.
pub fn basic_constraints(ca: bool, path_len: Option<u8>) -> Vec<u8> {
    let mut items = Vec::new();
    if ca {
        items.push(boolean(true));
    }
    if let Some(n) = path_len {
        items.push(int(&[n]));
    }
    let refs: Vec<&[u8]> = items.iter().map(|i| i.as_slice()).collect();
    ext(oid::BASIC_CONSTRAINTS, true, &seq(&refs))
}

/// `keyUsage` with `keyCertSign` (bit 5) and nothing else.
pub fn key_usage_cert_sign() -> Vec<u8> {
    ext(oid::KEY_USAGE, true, &bits(2, &[0x04]))
}

/// `keyUsage` with `keyEncipherment` (bit 2) and nothing else.
pub fn key_usage_key_encipherment() -> Vec<u8> {
    ext(oid::KEY_USAGE, true, &bits(5, &[0x20]))
}

/// `extKeyUsage` with the given purposes.
pub fn eku(purposes: &[&[u8]]) -> Vec<u8> {
    let items: Vec<Vec<u8>> = purposes.iter().map(|p| oid_el(p)).collect();
    let refs: Vec<&[u8]> = items.iter().map(|i| i.as_slice()).collect();
    ext(oid::EXT_KEY_USAGE, false, &seq(&refs))
}

/// `nameConstraints` that exclude one host name.
pub fn name_constraints_excluding(name: &str) -> Vec<u8> {
    ext(oid::NAME_CONSTRAINTS, true, &seq(&[&tlv(0xA1, &seq(&[&dns(name)]))]))
}

/// `[7] iPAddress`
pub fn ip_entry(octets: &[u8]) -> Vec<u8> {
    tlv(0x87, octets)
}
