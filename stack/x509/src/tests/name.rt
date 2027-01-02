use crate::error::Error;
use crate::name::{valid_dns_name, GeneralName, Name, Use};
use crate::{oid};
use super::*;

fn general(tag: u8, content: &[u8], use_: Use) -> Result<GeneralName<'static>, Error> {
    // Leak the bytes so that the result can be 'static in a test.
    let el: &'static [u8] = tlv(tag, content).leak();
    GeneralName::parse(read_one(el).unwrap(), use_)
}

#[test]
fn host_names_are_labels_of_letters_digits_hyphen_and_underscore() {
    for good in ["example.com", "a.b", "xn--bcher-kva.example", "a-b.c_d.example", "EXAMPLE.com", "1.2.3.example", "localhost"] {
        assert!(valid_dns_name(good.as_bytes(), false), "{good}");
    }
    for bad in ["", ".", "a..b", ".a.b", "a.b.", "-a.b", "a-.b", "a b.c", "a\0b.c", "bücher.de", "a*.b.c", "a.*.b"] {
        assert!(!valid_dns_name(bad.as_bytes(), true), "{bad:?}");
    }
    assert!(!valid_dns_name(&[b'a'; 64], false));
    assert!(valid_dns_name(&[b'a'; 63], false));
    // 253 bytes at most.
    let long = vec!["a".repeat(61); 4].join(".");
    assert_eq!(long.len(), 247);
    assert!(valid_dns_name(long.as_bytes(), false));
    assert!(valid_dns_name(format!("{long}.bbbbb").as_bytes(), false)); // 253
    assert!(!valid_dns_name(format!("{long}.bbbbbb").as_bytes(), false)); // 254
    assert!(!valid_dns_name(format!("{long}.bbbbbbb").as_bytes(), false));
}

#[test]
fn a_wildcard_is_the_whole_first_label_with_two_labels_after_it() {
    assert!(valid_dns_name(b"*.example.com", true));
    assert!(!valid_dns_name(b"*.example.com", false));
    assert!(!valid_dns_name(b"*.com", true));
    assert!(!valid_dns_name(b"*", true));
    assert!(!valid_dns_name(b"f*.example.com", true));
    assert!(!valid_dns_name(b"*.*.example.com", true));
    assert!(!valid_dns_name(b"www.*.example.com", true));
}

#[test]
fn general_names_are_read_by_tag_and_shape() {
    assert_eq!(general(0x82, b"example.com", Use::Alternative), Ok(GeneralName::DnsName(b"example.com")));
    assert_eq!(general(0x82, b"bad name", Use::Alternative).unwrap_err(), Error::BadGeneralName);
    assert_eq!(general(0x81, b"a@example.com", Use::Alternative), Ok(GeneralName::Rfc822Name(b"a@example.com")));
    assert_eq!(general(0x81, b"a\0@example.com", Use::Alternative).unwrap_err(), Error::BadGeneralName);
    assert_eq!(general(0x81, "ä@example.com".as_bytes(), Use::Alternative).unwrap_err(), Error::BadGeneralName);
    assert_eq!(general(0x86, b"https://example.com/", Use::Alternative), Ok(GeneralName::Uri(b"https://example.com/")));
    assert_eq!(general(0x86, b"https://a\n", Use::Alternative).unwrap_err(), Error::BadGeneralName);
    assert_eq!(general(0x88, &[0x2A, 0x03], Use::Alternative), Ok(GeneralName::RegisteredId(&[0x2A, 0x03])));
    assert_eq!(general(0x88, &[0x2A, 0x80], Use::Alternative).unwrap_err(), Error::BadOid);
    // The four types that are kept as bytes keep their own variant.
    assert_eq!(general(0xA0, &[1, 2], Use::Alternative), Ok(GeneralName::OtherName(&[1, 2])));
    assert_eq!(general(0xA3, &[1], Use::Alternative), Ok(GeneralName::X400Address(&[1])));
    assert_eq!(general(0xA5, &[1], Use::Alternative), Ok(GeneralName::EdiPartyName(&[1])));
    // A tag that is not one of the nine.
    assert_eq!(general(0x89, &[], Use::Alternative).unwrap_err(), Error::BadGeneralName);
    assert_eq!(general(0x80, &[], Use::Alternative).unwrap_err(), Error::BadGeneralName);
    assert_eq!(general(0x04, &[], Use::Alternative).unwrap_err(), Error::BadGeneralName);
}

#[test]
fn a_directory_name_holds_exactly_one_name() {
    let one = name("x");
    assert!(matches!(general(0xA4, &one, Use::Alternative), Ok(GeneralName::DirectoryName(_))));
    assert!(general(0xA4, &cat(&[&one, &one]), Use::Alternative).is_err());
    assert!(general(0xA4, &[], Use::Alternative).is_err());
}

#[test]
fn an_address_is_four_or_sixteen_bytes_and_a_constraint_has_a_mask() {
    assert!(general(0x87, &[1, 2, 3, 4], Use::Alternative).is_ok());
    assert!(general(0x87, &[0; 16], Use::Alternative).is_ok());
    for n in [0, 3, 5, 8, 15, 17, 32] {
        assert_eq!(general(0x87, &vec![0; n], Use::Alternative).unwrap_err(), Error::BadGeneralName, "{n}");
    }
    assert!(general(0x87, &[10, 0, 0, 0, 255, 0, 0, 0], Use::Constraint).is_ok());
    assert!(general(0x87, &[0, 0, 0, 0, 0, 0, 0, 0], Use::Constraint).is_ok());
    assert!(general(0x87, &[1, 2, 3, 4, 255, 255, 255, 255], Use::Constraint).is_ok());
    let mut v6 = vec![0u8; 16];
    v6.extend([0xFF; 8]);
    v6.extend([0; 8]);
    assert!(general(0x87, &v6, Use::Constraint).is_ok());
    assert_eq!(general(0x87, &[1, 2, 3, 4], Use::Constraint).unwrap_err(), Error::BadGeneralName);
    // The mask must be ones and then zeros.
    assert!(general(0x87, &[10, 0, 0, 0, 255, 0, 255, 0], Use::Constraint).is_err());
    assert!(general(0x87, &[10, 0, 0, 0, 255, 128, 0, 0], Use::Constraint).is_ok());
    assert!(general(0x87, &[10, 0, 0, 0, 255, 160, 0, 0], Use::Constraint).is_err());
    assert!(general(0x87, &[10, 0, 0, 0, 0, 255, 0, 0], Use::Constraint).is_err());
    assert!(general(0x87, &[10, 0, 0, 0, 255, 0, 128, 0], Use::Constraint).is_err());
}

#[test]
fn a_host_name_constraint_may_be_empty_or_start_with_a_dot() {
    assert!(general(0x82, b"", Use::Constraint).is_ok());
    assert!(general(0x82, b"example.com", Use::Constraint).is_ok());
    assert!(general(0x82, b".example.com", Use::Constraint).is_ok());
    assert!(general(0x82, b".", Use::Constraint).is_err());
    assert!(general(0x82, b"*.example.com", Use::Constraint).is_err());
    assert!(general(0x82, b"..example.com", Use::Constraint).is_err());
    assert!(general(0x82, b"", Use::Alternative).is_err());
}

fn parse_name(el: &[u8]) -> Result<Name<'_>, Error> {
    Name::parse(read_one(el).unwrap())
}

#[test]
fn a_name_keeps_its_bytes_and_equal_names_are_equal_bytes() {
    let a = name("Test CA");
    let n = parse_name(&a).unwrap();
    assert_eq!(n.der(), &a[..]);
    assert!(!n.is_empty());
    assert_eq!(n.attribute(oid::COMMON_NAME), Some(&b"Test CA"[..]));
    assert_eq!(n.attribute(oid::SECP256R1), None);
    // The same text in another string type is another name.
    let attr = seq(&[&oid_el(oid::COMMON_NAME), &tlv(0x13, b"Test CA")]);
    let other = seq(&[&set(&[&attr])]);
    assert_ne!(parse_name(&other).unwrap(), n);
    assert!(parse_name(&seq(&[])).unwrap().is_empty());
}

#[test]
fn a_name_is_a_list_of_sets_of_pairs_with_string_values() {
    let good = |v: &[u8]| seq(&[&set(&[&seq(&[&oid_el(oid::COMMON_NAME), v])])]);
    assert!(parse_name(&good(&tlv(0x0C, "bücher".as_bytes()))).is_ok());
    assert!(parse_name(&good(&tlv(0x13, b"Abc 1 '()+,-./:=?"))).is_ok());
    assert!(parse_name(&good(&tlv(0x16, b"a@b.c"))).is_ok());
    assert!(parse_name(&good(&tlv(0x14, &[0xE4, 0xF6]))).is_ok());
    assert!(parse_name(&good(&tlv(0x1E, &[0, 65]))).is_ok());
    assert!(parse_name(&good(&tlv(0x1C, &[0, 0, 0, 65]))).is_ok());
    assert!(parse_name(&good(&tlv(0x12, b"12 34"))).is_ok());
    // Content that does not fit its type.
    for v in [
        tlv(0x0C, &[0xFF, 0xFE]),
        tlv(0x13, b"a*b"),
        tlv(0x13, b"a@b"),
        tlv(0x16, &[0xC3, 0xA4]),
        tlv(0x1E, &[0, 65, 0]),
        tlv(0x1C, &[0, 0, 65]),
        tlv(0x1C, &[0, 65]),
        tlv(0x12, b"12a"),
        tlv(0x0C, b""),
        tlv(0x04, b"x"),
        int(&[1]),
    ] {
        assert_eq!(parse_name(&good(&v)).unwrap_err(), Error::BadString);
    }
    // An empty SET, an attribute with a third field, and a SEQUENCE where a SET goes.
    assert_eq!(parse_name(&seq(&[&set(&[])])).unwrap_err(), Error::BadName);
    let three = seq(&[&oid_el(oid::COMMON_NAME), &tlv(0x0C, b"x"), &tlv(0x0C, b"y")]);
    assert_eq!(parse_name(&seq(&[&set(&[&three])])).unwrap_err(), Error::TrailingData);
    assert_eq!(parse_name(&seq(&[&seq(&[])])).unwrap_err(), Error::UnexpectedTag);
    assert_eq!(parse_name(&set(&[])).unwrap_err(), Error::UnexpectedTag);
}
