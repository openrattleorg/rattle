//! Does a certificate name a server? RFC 6125 and 9525, as far as a TLS client needs.
//!
//! Only the `subjectAltName` extension is read, and only its `dNSName` and `iPAddress`
//! entries: a certificate without that extension names nothing, and the common name of the
//! subject is never looked at. A host name matches a `dNSName` if the two are equal
//! without regard to ASCII case, or if the entry is `*.` and a name, and the host is any
//! one non-empty label, a dot and that same name. A wildcard stands for one whole label
//! and nothing else, so `*.example.com` does not match `example.com`, `a.b.example.com`
//! or `.example.com`. An address matches an `iPAddress` entry of the same length with
//! the same bytes, and a host name never matches an address entry or the other way around.
//! The wildcard rules of the parser (`name::valid_dns_name`) keep a pattern such as `*.com` or
//! `f*.example.com` out of a certificate that is read at all.

use std::net::IpAddr;

use crate::name::GeneralName;
use crate::verify::{Kind, ServerName};
use crate::Certificate;

pub(crate) fn matches(cert: &Certificate<'_>, name: &ServerName<'_>) -> bool {
    let Some(names) = &cert.extensions.subject_alt_name else {
        return false;
    };
    match name.kind() {
        Kind::Dns(host) => names.iter().any(|n| matches!(n, GeneralName::DnsName(pattern) if dns_matches(pattern, host.as_bytes()))),
        Kind::Ip(address) => {
            let octets: Vec<u8> = match address {
                IpAddr::V4(a) => a.octets().to_vec(),
                IpAddr::V6(a) => a.octets().to_vec(),
            };
            names.iter().any(|n| matches!(n, GeneralName::IpAddress(bytes) if *bytes == &octets[..]))
        }
    }
}

pub(crate) fn dns_matches(pattern: &[u8], host: &[u8]) -> bool {
    match pattern.strip_prefix(b"*.") {
        Some(rest) => match host.iter().position(|&b| b == b'.') {
            Some(dot) if dot > 0 => host[dot + 1..].eq_ignore_ascii_case(rest),
            _ => false,
        },
        None => pattern.eq_ignore_ascii_case(host),
    }
}
