use crate::error::Error;
use crate::extensions::{MAX_EXTENSIONS};
use crate::name::GeneralName;
use crate::{oid, Certificate};
use super::*;

fn ext_err(exts: Vec<Vec<u8>>) -> Error {
    parse_err(&with_exts(exts))
}

fn bc(ca: Option<bool>, path_len: Option<u8>, critical: bool) -> Vec<u8> {
    let mut parts = Vec::new();
    if let Some(v) = ca {
        parts.push(boolean(v));
    }
    if let Some(n) = path_len {
        parts.push(int(&[n]));
    }
    let refs: Vec<&[u8]> = parts.iter().map(|p| p.as_slice()).collect();
    ext(oid::BASIC_CONSTRAINTS, critical, &seq(&refs))
}

#[test]
fn basic_constraints_say_ca_and_path_length() {
    let read = |e: Vec<u8>| Certificate::parse(leak(with_exts(vec![e]).build())).map(|c| c.extensions.basic_constraints.unwrap());
    let b = read(bc(Some(true), Some(3), true)).unwrap();
    assert_eq!((b.ca, b.path_len), (true, Some(3)));
    let b = read(bc(Some(true), None, true)).unwrap();
    assert_eq!((b.ca, b.path_len), (true, None));
    let b = read(bc(None, None, false)).unwrap();
    assert_eq!((b.ca, b.path_len), (false, None));
    let b = read(bc(Some(true), Some(0), true)).unwrap();
    assert_eq!(b.path_len, Some(0));
    // A written-out FALSE, a path length without cA, a bad boolean, a negative length.
    assert_eq!(read(bc(Some(false), None, true)).unwrap_err(), Error::BadBoolean);
    assert_eq!(read(bc(None, Some(1), true)).unwrap_err(), Error::BadExtension);
    assert_eq!(read(bc(Some(false), Some(1), true)).unwrap_err(), Error::BadBoolean);
    let neg = ext(oid::BASIC_CONSTRAINTS, true, &seq(&[&boolean(true), &int(&[0x80])]));
    assert_eq!(read(neg).unwrap_err(), Error::BadInteger);
    let extra = ext(oid::BASIC_CONSTRAINTS, true, &seq(&[&boolean(true), &int(&[1]), &int(&[1])]));
    assert_eq!(read(extra).unwrap_err(), Error::TrailingData);
    let trailing_in_value = ext(oid::BASIC_CONSTRAINTS, true, &cat(&[&seq(&[]), &[0]]));
    assert_eq!(read(trailing_in_value).unwrap_err(), Error::TrailingData);
}

fn ku(unused: u8, bytes: &[u8]) -> Vec<u8> {
    ext(oid::KEY_USAGE, true, &bits(unused, bytes))
}

#[test]
fn key_usage_is_a_named_bit_list() {
    let read = |e: Vec<u8>| Certificate::parse(leak(with_exts(vec![e]).build())).map(|c| c.extensions.key_usage.unwrap());
    let u = read(ku(7, &[0x80])).unwrap();
    assert!(u.digital_signature() && !u.key_encipherment() && !u.key_cert_sign());
    // keyEncipherment is bit 2, keyAgreement bit 4, keyCertSign 5, cRLSign 6.
    let u = read(ku(1, &[0x86])).unwrap(); // 1000 0110: bits 0, 5, 6
    assert!(u.digital_signature() && u.key_cert_sign() && u.crl_sign());
    assert!(!u.key_encipherment() && !u.key_agreement());
    let u = read(ku(3, &[0x28])).unwrap(); // 0010 1000: bits 2 and 4
    assert!(u.key_encipherment() && u.key_agreement() && !u.digital_signature());
    // decipherOnly is bit 8: the top bit of the second byte.
    assert_eq!(read(ku(7, &[0x00, 0x80])).unwrap().0, 1 << 8);
    // No bit set, trailing zero bits that DER would have dropped, bits past the ninth.
    assert_eq!(read(ku(0, &[0x00])).unwrap_err(), Error::BadExtension);
    assert_eq!(read(ku(0, &[0x80, 0x00])).unwrap_err(), Error::BadExtension);
    assert_eq!(read(ku(0, &[0x80])).unwrap_err(), Error::BadExtension);
    assert_eq!(read(ku(6, &[0x80])).unwrap_err(), Error::BadExtension);
    assert_eq!(read(ku(0, &[0x00, 0x40])).unwrap_err(), Error::BadExtension);
    assert_eq!(read(ku(0, &[0x80, 0x40, 0x80])).unwrap_err(), Error::BadExtension);
    assert_eq!(read(ku(0, &[0x80, 0x01])).unwrap_err(), Error::BadExtension); // 16 bits
    assert_eq!(read(ku(0, &[])).unwrap_err(), Error::BadExtension);
}

#[test]
fn extended_key_usage_is_a_non_empty_list_of_identifiers() {
    let read = |purposes: &[&[u8]]| {
        let items: Vec<Vec<u8>> = purposes.iter().map(|p| oid_el(p)).collect();
        let refs: Vec<&[u8]> = items.iter().map(|i| i.as_slice()).collect();
        Certificate::parse(leak(with_exts(vec![ext(oid::EXT_KEY_USAGE, false, &seq(&refs))]).build())).map(|c| c.extensions.ext_key_usage.unwrap())
    };
    assert!(read(&[oid::SERVER_AUTH]).unwrap().allows_server_auth());
    assert!(read(&[oid::CLIENT_AUTH, oid::SERVER_AUTH]).unwrap().allows_server_auth());
    assert!(read(&[oid::ANY_EXTENDED_KEY_USAGE]).unwrap().allows_server_auth());
    assert!(!read(&[oid::CLIENT_AUTH]).unwrap().allows_server_auth());
    assert_eq!(read(&[]).unwrap_err(), Error::BadExtension);
    assert_eq!(read(&[&[0x2A, 0x80]]).unwrap_err(), Error::BadOid);
    let not_oid = ext(oid::EXT_KEY_USAGE, false, &seq(&[&int(&[1])]));
    assert_eq!(ext_err(vec![not_oid]), Error::UnexpectedTag);
}

#[test]
fn the_alternative_name_is_a_non_empty_list_of_general_names() {
    let read = |names: &[&[u8]], critical: bool| {
        Certificate::parse(leak(with_exts(vec![ext(oid::SUBJECT_ALT_NAME, critical, &seq(names))]).build())).map(|c| (c.extensions.subject_alt_name.unwrap(), c.extensions.subject_alt_name_critical))
    };
    let (names, _) = read(&[&dns("a.example"), &tlv(0x87, &[1, 2, 3, 4])], true).unwrap();
    assert_eq!(names, vec![GeneralName::DnsName(b"a.example"), GeneralName::IpAddress(&[1, 2, 3, 4])]);
    assert_eq!(read(&[], false).unwrap_err(), Error::BadExtension);
    assert_eq!(read(&[&dns("bad name")], false).unwrap_err(), Error::BadGeneralName);
    assert_eq!(read(&[&tlv(0x87, &[1, 2, 3])], false).unwrap_err(), Error::BadGeneralName);
    // A name with a NUL in it (the old attack on host name checks) is refused, not shortened.
    assert_eq!(read(&[&dns("example.com\0.evil.example")], false).unwrap_err(), Error::BadGeneralName);
}

#[test]
fn lists_are_capped() {
    let many: Vec<Vec<u8>> = (0..1025).map(|i| dns(&format!("h{i}.example"))).collect();
    let refs: Vec<&[u8]> = many.iter().map(|m| m.as_slice()).collect();
    assert_eq!(ext_err(vec![ext(oid::SUBJECT_ALT_NAME, false, &seq(&refs))]), Error::TooLarge);
    let refs: Vec<&[u8]> = many[..1024].iter().map(|m| m.as_slice()).collect();
    assert!(Certificate::parse(leak(with_exts(vec![ext(oid::SUBJECT_ALT_NAME, false, &seq(&refs))]).build())).is_ok());
    // Extensions: 32 are read, 33 are not.
    let make = |n: usize| -> Vec<Vec<u8>> { (0..n).map(|i| ext(&[0x2A, 0x03, i as u8], false, &null())).collect() };
    assert!(Certificate::parse(leak(with_exts(make(MAX_EXTENSIONS)).build())).is_ok());
    assert_eq!(ext_err(make(MAX_EXTENSIONS + 1)), Error::TooLarge);
}

fn subtree(base: &[u8]) -> Vec<u8> {
    seq(&[base])
}

fn nc(permitted: &[Vec<u8>], excluded: &[Vec<u8>]) -> Vec<u8> {
    let list = |tag: u8, items: &[Vec<u8>]| -> Vec<u8> {
        if items.is_empty() {
            Vec::new()
        } else {
            let refs: Vec<&[u8]> = items.iter().map(|i| i.as_slice()).collect();
            tlv(tag, &cat(&refs))
        }
    };
    ext(oid::NAME_CONSTRAINTS, true, &seq(&[&list(0xA0, permitted), &list(0xA1, excluded)]))
}

#[test]
fn name_constraints_have_subtrees_with_no_minimum_and_no_maximum() {
    let read = |e: Vec<u8>| Certificate::parse(leak(with_exts(vec![e]).build())).map(|c| c.extensions.name_constraints.unwrap());
    let c = read(nc(&[subtree(&dns("example.com"))], &[subtree(&dns("bad.example.com")), subtree(&tlv(0x87, &[10, 0, 0, 0, 255, 0, 0, 0]))])).unwrap();
    assert_eq!(c.permitted, vec![GeneralName::DnsName(b"example.com")]);
    assert_eq!(c.excluded.len(), 2);
    assert_eq!(read(nc(&[], &[subtree(&dns("x.example"))])).unwrap().permitted, vec![]);
    // Nothing in either list.
    assert_eq!(read(nc(&[], &[])).unwrap_err(), Error::BadExtension);
    let empty_list = ext(oid::NAME_CONSTRAINTS, true, &seq(&[&tlv(0xA0, &[])]));
    assert_eq!(read(empty_list).unwrap_err(), Error::BadExtension);
    // An empty list beside a good one is as bad.
    let one_empty = ext(oid::NAME_CONSTRAINTS, true, &seq(&[&tlv(0xA0, &[]), &tlv(0xA1, &subtree(&dns("a.example")))]));
    assert_eq!(read(one_empty).unwrap_err(), Error::BadExtension);
    // A minimum or a maximum, even written as the default 0, is refused.
    let with_min = seq(&[&dns("example.com"), &tlv(0x80, &[0])]);
    assert_eq!(read(nc(&[with_min], &[])).unwrap_err(), Error::TrailingData);
    let with_max = seq(&[&dns("example.com"), &tlv(0x81, &[3])]);
    assert_eq!(read(nc(&[with_max], &[])).unwrap_err(), Error::TrailingData);
    // The base is read as a constraint: an address has a mask.
    assert_eq!(read(nc(&[subtree(&tlv(0x87, &[10, 0, 0, 0]))], &[])).unwrap_err(), Error::BadGeneralName);
    // A type that is not understood is kept as its own variant, not dropped.
    let c = read(nc(&[subtree(&tlv(0x86, b".example.com"))], &[])).unwrap();
    assert_eq!(c.permitted, vec![GeneralName::Uri(b".example.com")]);
    // The two lists in the wrong order.
    let swapped = ext(oid::NAME_CONSTRAINTS, true, &seq(&[&tlv(0xA1, &subtree(&dns("a.example"))), &tlv(0xA0, &subtree(&dns("b.example")))]));
    assert!(read(swapped).is_err());
}

#[test]
fn key_identifiers_are_read_and_must_not_be_critical() {
    let aki = |critical: bool, inner: &[u8]| ext(oid::AUTHORITY_KEY_IDENTIFIER, critical, &seq(&[inner]));
    let c = Certificate::parse(leak(with_exts(vec![aki(false, &tlv(0x80, &[1, 2, 3])), ext(oid::SUBJECT_KEY_IDENTIFIER, false, &octets(&[9, 9]))]).build())).unwrap();
    assert_eq!(c.extensions.authority_key_id, Some(&[1u8, 2, 3][..]));
    assert_eq!(c.extensions.subject_key_id, Some(&[9u8, 9][..]));
    // Without a key identifier, with the two other fields.
    let c = Certificate::parse(leak(with_exts(vec![ext(oid::AUTHORITY_KEY_IDENTIFIER, false, &seq(&[&tlv(0xA1, &dns("x.example")), &tlv(0x82, &[5])]))]).build())).unwrap();
    assert_eq!(c.extensions.authority_key_id, None);
    assert_eq!(ext_err(vec![aki(true, &tlv(0x80, &[1]))]), Error::BadExtension);
    assert_eq!(ext_err(vec![ext(oid::SUBJECT_KEY_IDENTIFIER, true, &octets(&[1]))]), Error::BadExtension);
    assert_eq!(ext_err(vec![ext(oid::SUBJECT_KEY_IDENTIFIER, false, &octets(&[]))]), Error::BadExtension);
    assert_eq!(ext_err(vec![aki(false, &tlv(0x80, &[]))]), Error::BadExtension);
}

#[test]
fn a_critical_extension_that_is_not_processed_fails_the_certificate() {
    let unknown = [0x2A, 0x03, 0x04];
    assert_eq!(ext_err(vec![ext(&unknown, true, &null())]), Error::UnknownCriticalExtension);
    // The same extension, not critical, is skipped without a look at its value.
    let c = Certificate::parse(leak(with_exts(vec![ext(&unknown, false, &[0xFF, 0xFF])]).build())).unwrap();
    assert_eq!(c.extensions.basic_constraints, None);
    // The poison of a precertificate (RFC 6962 3.1), and the extensions of policies.
    let poison = [0x2B, 0x06, 0x01, 0x04, 0x01, 0xD6, 0x79, 0x02, 0x04, 0x03];
    assert_eq!(ext_err(vec![ext(&poison, true, &null())]), Error::UnknownCriticalExtension);
    let policies = [0x55, 0x1D, 0x20];
    assert_eq!(ext_err(vec![ext(&policies, true, &seq(&[]))]), Error::UnknownCriticalExtension);
    assert!(Certificate::parse(leak(with_exts(vec![ext(&policies, false, &seq(&[]))]).build())).is_ok());
}

#[test]
fn an_extension_is_a_triple_with_no_written_out_default_and_no_repeat() {
    // `critical FALSE` written out.
    let explicit = seq(&[&oid_el(&[0x2A, 3]), &boolean(false), &octets(&[])]);
    assert_eq!(ext_err(vec![explicit]), Error::BadBoolean);
    // The same extension twice, with different values.
    assert_eq!(ext_err(vec![bc(Some(true), None, true), bc(None, None, false)]), Error::DuplicateExtension);
    assert_eq!(ext_err(vec![ext(&[0x2A, 3], false, &null()), ext(&[0x2A, 3], false, &null())]), Error::DuplicateExtension);
    // Not next to each other.
    assert_eq!(
        ext_err(vec![ext(&[0x2A, 3], false, &null()), ext(&[0x2A, 4], false, &null()), ext(&[0x2A, 3], false, &null())]),
        Error::DuplicateExtension
    );
    // An empty list, a missing value, a value that is not an OCTET STRING, a fourth field.
    assert_eq!(ext_err(vec![]), Error::BadExtension);
    assert_eq!(ext_err(vec![seq(&[&oid_el(&[0x2A, 3])])]), Error::Truncated);
    assert_eq!(ext_err(vec![seq(&[&oid_el(&[0x2A, 3]), &null()])]), Error::UnexpectedTag);
    assert_eq!(ext_err(vec![seq(&[&oid_el(&[0x2A, 3]), &octets(&[]), &null()])]), Error::TrailingData);
    assert_eq!(ext_err(vec![seq(&[&oid_el(&[0x2A, 0x80]), &octets(&[])])]), Error::BadOid);
    // The extension list holds sequences.
    assert_eq!(ext_err(vec![null()]), Error::UnexpectedTag);
}

#[test]
fn the_extensions_element_holds_one_sequence_and_nothing_else() {
    let mut p = Parts::new();
    p.exts = None;
    p.tbs_tail = tlv(0xA3, &cat(&[&seq(&[&ext(&[0x2A, 3], false, &null())]), &null()]));
    assert_eq!(parse_err(&p), Error::TrailingData);
    p.tbs_tail = tlv(0xA3, &int(&[1]));
    assert_eq!(parse_err(&p), Error::UnexpectedTag);
}

#[test]
fn name_constraints_say_whether_they_were_critical() {
    let make = |critical: bool| {
        let value = seq(&[&tlv(0xA1, &subtree(&dns("bad.example")))]);
        let cert = leak(with_exts(vec![ext(oid::NAME_CONSTRAINTS, critical, &value)]).build());
        Certificate::parse(cert).unwrap().extensions
    };
    assert!(make(true).name_constraints_critical);
    assert!(!make(false).name_constraints_critical);
    // And a certificate that has none does not say it is critical.
    let plain = Certificate::parse(leak(Parts::new().build())).unwrap().extensions;
    assert!(plain.name_constraints.is_none() && !plain.name_constraints_critical);
}
