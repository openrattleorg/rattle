use crate::hostname::{dns_matches, matches};
use crate::verify::{ServerName, VerifyError};
use crate::Certificate;
use super::*;
use std::net::IpAddr;

fn with_san(entries: &[&[u8]]) -> &'static [u8] {
    leak(with_exts(vec![san(entries)]).build())
}

fn named(cert: &'static [u8], name: &str) -> bool {
    matches(&Certificate::parse(cert).unwrap(), &ServerName::dns(name).unwrap())
}

#[test]
fn a_name_is_matched_in_the_alternative_names_only() {
    // The subject's common name is example.com (Parts::new), and no entry names it.
    let other = with_san(&[&dns("other.example")]);
    assert!(!named(other, "example.com"));
    assert!(named(other, "other.example"));
    // No subjectAltName at all: nothing matches, though the common name is there.
    let none = leak(with_exts(vec![key_usage_digital_signature()]).build());
    let cert = Certificate::parse(none).unwrap();
    assert_eq!(cert.subject.attribute(crate::oid::COMMON_NAME), Some(&b"example.com"[..]));
    assert!(!named(none, "example.com"));
}

#[test]
fn an_entry_of_another_kind_that_holds_the_text_of_the_name_does_not_name_the_server() {
    // An e-mail name ([1]) and a URI ([6]) with the host's own text: only a `dNSName` names a host.
    for tag in [0x81u8, 0x86] {
        let alone = with_san(&[&tlv(tag, b"example.com")]);
        assert!(!named(alone, "example.com"), "entry of tag {tag:#x}");
        let with_real = with_san(&[&tlv(tag, b"example.com"), &dns("other.example")]);
        assert!(!named(with_real, "example.com") && named(with_real, "other.example"), "entry of tag {tag:#x}");
    }
}

#[test]
fn a_dns_name_is_matched_label_by_label() {
    let cases: [(&str, &str, bool); 14] = [
        ("example.com", "example.com", true),
        ("example.com", "EXAMPLE.Com", true),
        ("Example.COM", "example.com", true),
        ("example.com", "www.example.com", false),
        ("example.com", "example.org", false),
        ("*.example.com", "www.example.com", true),
        ("*.example.com", "WWW.example.COM", true),
        ("*.example.com", "example.com", false),
        ("*.example.com", "a.b.example.com", false),
        ("*.example.com", "wwwexample.com", false),
        ("*.example.com", "evilexample.com", false),
        ("*.example.com", "www.example.com.evil", false),
        ("*.example.com", "x.example.org", false),
        ("*.example.com", "xn--bcher-kva.example.com", true),
    ];
    for (pattern, host, want) in cases {
        assert_eq!(dns_matches(pattern.as_bytes(), host.as_bytes()), want, "{pattern} against {host}");
    }
    // The same through a certificate, so that the entry is read as the parser reads it.
    let cert = with_san(&[&dns("*.example.com"), &dns("example.com")]);
    assert!(named(cert, "www.example.com") && named(cert, "example.com") && !named(cert, "a.b.example.com"));
    // An empty first label is not a label.
    assert!(!dns_matches(b"*.example.com", b".example.com"));
}

#[test]
fn an_ip_address_is_matched_to_ip_entries_only() {
    let v4: IpAddr = "192.0.2.1".parse().unwrap();
    let v6: IpAddr = "2001:db8::1".parse().unwrap();
    let mapped: IpAddr = "::ffff:192.0.2.1".parse().unwrap();
    let ip = |cert: &'static [u8], a: IpAddr| matches(&Certificate::parse(cert).unwrap(), &ServerName::ip(a));
    let both = with_san(&[&ip_entry(&[192, 0, 2, 1]), &ip_entry(&[0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1])]);
    assert!(ip(both, v4) && ip(both, v6));
    assert!(!ip(both, "192.0.2.2".parse().unwrap()));
    assert!(!ip(both, mapped), "an IPv4-mapped address is not the IPv4 address");
    // A host name entry that reads like an address is not an address entry, and the other way round.
    let text = with_san(&[&dns("192.0.2.1")]);
    assert!(!ip(text, v4));
    let bytes = with_san(&[&ip_entry(&[192, 0, 2, 1])]);
    assert!(!named(bytes, "example.com"));
}

#[test]
fn a_host_name_that_could_be_an_address_is_refused_by_the_constructor() {
    for bad in ["127.0.0.1", "127.1", "1", "0x7f.1", "a.0x7f", "", "a..b", "a.b.", "-a.com", "a b", "exämple.com", "*.example.com"] {
        assert_eq!(ServerName::dns(bad), Err(VerifyError::InvalidName), "{bad:?}");
    }
    for good in ["example.com", "a-b.example.com", "xn--bcher-kva.example", "localhost", "1password.com", "a_b.example.com"] {
        assert!(ServerName::dns(good).is_ok(), "{good:?}");
    }
}
