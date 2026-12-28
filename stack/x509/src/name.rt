//! Names: the distinguished `Name` of an issuer or a subject, and the
//! `GeneralName` of the subject alternative name and the name constraints.
//!
//! # Name
//!
//! `Name ::= SEQUENCE OF RelativeDistinguishedName`, an RDN is a non-empty
//! `SET OF AttributeTypeAndValue`, and that is `SEQUENCE { OID, value }`
//! (RFC 5280 section 4.1.2.4). The value must be one of the string types of
//! `DirectoryString` and the older ones that real certificates carry (UTF8String,
//! PrintableString, TeletexString, IA5String, NumericString, VisibleString,
//! BMPString, UniversalString), not empty, and its bytes must fit the type
//! (valid UTF-8, the PrintableString alphabet, ASCII for IA5String and
//! VisibleString, an even count of bytes for BMPString, a multiple of four for
//! UniversalString). A `Name` keeps its DER bytes: **two names are equal when
//! their bytes are equal.** That is the comparison of a chain (the issuer of a
//! certificate against the subject of the next one). It is stricter than the
//! matching rules of RFC 5280 section 7.1 (which fold case and white space),
//! and it is what rustls-webpki and Go's chain building do too.
//!
//! # GeneralName
//!
//! The nine choices of RFC 5280 section 4.2.1.6 are all read by their tag and
//! shape, and a tag that is not one of them is refused. A `dNSName` must be a
//! name that a host can have: ASCII letters, digits, `-` and `_` in labels of 1
//! to 63 bytes (no `-` at the start or the end), at most 253 bytes in all, no
//! trailing dot, and a `*` only as the whole first label, followed by at least
//! two more labels. An `iPAddress` is 4 or 16 bytes, and in a name constraint 8
//! or 32 bytes (the address and a mask of leading ones). `rfc822Name` and
//! `uniformResourceIdentifier` are IA5String without bytes of 0x00 to 0x1F or 0x7F. The four types
//! that this crate does not take apart (`otherName`, `x400Address`,
//! `ediPartyName`, `registeredID`) are kept as bytes under their own variant, so
//! that a verifier cannot mistake them for a type that it does check.

use crate::der::{self, context, context_primitive, tag, Reader, Tlv};
use crate::error::{Error, Result};

/// A distinguished name, as its DER bytes (with the SEQUENCE header).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Name<'a> {
    der: &'a [u8],
    content: &'a [u8],
}

impl<'a> Name<'a> {
    /// Checks the SEQUENCE and everything in it.
    pub fn parse(tlv: Tlv<'a>) -> Result<Name<'a>> {
        if tlv.tag != tag::SEQUENCE {
            return Err(Error::UnexpectedTag);
        }
        let mut rdns = Reader::new(tlv.content);
        while !rdns.is_empty() {
            let rdn = rdns.expect(tag::SET)?;
            if rdn.content.is_empty() {
                return Err(Error::BadName);
            }
            let mut attrs = Reader::new(rdn.content);
            while !attrs.is_empty() {
                let attr = attrs.expect(tag::SEQUENCE)?;
                let mut fields = Reader::new(attr.content);
                der::oid(fields.expect(tag::OID)?.content)?;
                let value = fields.read()?;
                fields.finish()?;
                check_string(value)?;
            }
        }
        Ok(Name { der: tlv.raw, content: tlv.content })
    }

    /// The whole encoding, header included. Equal names have equal bytes.
    pub fn der(&self) -> &'a [u8] {
        self.der
    }

    /// A name with no attributes. RFC 5280 allows it for a subject (with a
    /// critical subject alternative name) and never for an issuer.
    pub fn is_empty(&self) -> bool {
        self.content.is_empty()
    }

    /// The first value of an attribute, as the bytes of the string without its
    /// tag. For logs and tests: a name is matched by its bytes, not by this.
    pub fn attribute(&self, oid: &[u8]) -> Option<&'a [u8]> {
        let mut rdns = Reader::new(self.content);
        while !rdns.is_empty() {
            let rdn = rdns.read().ok()?;
            let mut attrs = Reader::new(rdn.content);
            while !attrs.is_empty() {
                let attr = attrs.read().ok()?;
                let mut fields = Reader::new(attr.content);
                let id = fields.read().ok()?;
                let value = fields.read().ok()?;
                if id.content == oid {
                    return Some(value.content);
                }
            }
        }
        None
    }
}

fn check_string(value: Tlv<'_>) -> Result<()> {
    let c = value.content;
    if c.is_empty() {
        return Err(Error::BadString);
    }
    let ok = match value.tag {
        tag::UTF8_STRING => std::str::from_utf8(c).is_ok(),
        tag::PRINTABLE_STRING => c.iter().all(|&b| {
            b.is_ascii_alphanumeric() || matches!(b, b' ' | b'\'' | b'(' | b')' | b'+' | b',' | b'-' | b'.' | b'/' | b':' | b'=' | b'?')
        }),
        tag::IA5_STRING | tag::VISIBLE_STRING => c.is_ascii(),
        tag::NUMERIC_STRING => c.iter().all(|&b| b.is_ascii_digit() || b == b' '),
        tag::TELETEX_STRING => true,
        tag::BMP_STRING => c.len() % 2 == 0,
        tag::UNIVERSAL_STRING => c.len() % 4 == 0,
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(Error::BadString)
    }
}

/// One `GeneralName` (RFC 5280 section 4.2.1.6). The bytes are views into the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneralName<'a> {
    /// `[0]`, kept as its content bytes: this crate does not take it apart.
    OtherName(&'a [u8]),
    /// `[1]`, IA5String.
    Rfc822Name(&'a [u8]),
    /// `[2]`, a host name, checked as the module doc says.
    DnsName(&'a [u8]),
    /// `[3]`, kept as its content bytes.
    X400Address(&'a [u8]),
    /// `[4]`, a Name.
    DirectoryName(Name<'a>),
    /// `[5]`, kept as its content bytes.
    EdiPartyName(&'a [u8]),
    /// `[6]`, IA5String.
    Uri(&'a [u8]),
    /// `[7]`, 4 or 16 bytes (8 or 32 in a name constraint).
    IpAddress(&'a [u8]),
    /// `[8]`, the content bytes of an OBJECT IDENTIFIER.
    RegisteredId(&'a [u8]),
}

/// Where a GeneralName is used. A name constraint has other rules for host
/// names (it may be empty, or start with a dot) and for addresses (a mask).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    Alternative,
    Constraint,
}

impl<'a> GeneralName<'a> {
    pub fn parse(tlv: Tlv<'a>, use_: Use) -> Result<GeneralName<'a>> {
        let c = tlv.content;
        let bad = Error::BadGeneralName;
        match tlv.tag {
            t if t == context(0) => Ok(GeneralName::OtherName(c)),
            t if t == context_primitive(1) => ia5(c).map(GeneralName::Rfc822Name),
            t if t == context_primitive(2) => match use_ {
                Use::Alternative if valid_dns_name(c, true) => Ok(GeneralName::DnsName(c)),
                Use::Constraint if valid_dns_constraint(c) => Ok(GeneralName::DnsName(c)),
                _ => Err(bad),
            },
            t if t == context(3) => Ok(GeneralName::X400Address(c)),
            // `[4]` is EXPLICIT because Name is a CHOICE: one Name inside.
            t if t == context(4) => {
                let mut inner = Reader::new(c);
                let name = Name::parse(inner.expect(tag::SEQUENCE)?)?;
                inner.finish()?;
                Ok(GeneralName::DirectoryName(name))
            }
            t if t == context(5) => Ok(GeneralName::EdiPartyName(c)),
            t if t == context_primitive(6) => ia5(c).map(GeneralName::Uri),
            t if t == context_primitive(7) => {
                let ok = match use_ {
                    Use::Alternative => c.len() == 4 || c.len() == 16,
                    Use::Constraint => (c.len() == 8 || c.len() == 32) && mask_is_prefix(&c[c.len() / 2..]),
                };
                if ok {
                    Ok(GeneralName::IpAddress(c))
                } else {
                    Err(bad)
                }
            }
            t if t == context_primitive(8) => der::oid(c).map(GeneralName::RegisteredId),
            _ => Err(bad),
        }
    }
}

/// IA5String with no control characters, the shape of an address or a URI.
fn ia5(c: &[u8]) -> Result<&[u8]> {
    if c.iter().all(|&b| (0x20..0x7F).contains(&b)) {
        Ok(c)
    } else {
        Err(Error::BadGeneralName)
    }
}

/// A mask is leading one bits and then zero bits (RFC 4632 section 3.1).
fn mask_is_prefix(mask: &[u8]) -> bool {
    let mut seen_zero = false;
    for &b in mask {
        let ones = b.leading_ones();
        if seen_zero && ones > 0 {
            return false;
        }
        // After the ones, the rest of the byte must be zeros.
        if ones < 8 {
            if (b << ones) != 0 {
                return false;
            }
            seen_zero = true;
        }
    }
    true
}

/// A host name as it may stand in a certificate (see the module doc). With
/// `wildcard`, the first label may be `*`.
pub fn valid_dns_name(name: &[u8], wildcard: bool) -> bool {
    if name.is_empty() || name.len() > 253 {
        return false;
    }
    let mut labels = name.split(|&b| b == b'.');
    let first = labels.next().unwrap_or(&[]);
    let rest: Vec<&[u8]> = labels.collect();
    if wildcard && first == b"*" {
        return rest.len() >= 2 && rest.iter().all(|l| valid_label(l));
    }
    valid_label(first) && rest.iter().all(|l| valid_label(l))
}

/// A name constraint on host names: empty (every name), or a name that may
/// start with one dot (`.example.com`), with no wildcard.
fn valid_dns_constraint(name: &[u8]) -> bool {
    match name.strip_prefix(b".") {
        Some(rest) => valid_dns_name(rest, false),
        None => name.is_empty() || valid_dns_name(name, false),
    }
}

fn valid_label(label: &[u8]) -> bool {
    !label.is_empty()
        && label.len() <= 63
        && label.iter().all(|&b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        && label[0] != b'-'
        && label[label.len() - 1] != b'-'
}
