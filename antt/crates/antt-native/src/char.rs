// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `char`: Unicode scalar values, by Rust's `char`. It binds `Char` of its module [`MODULE`], a
//! checked data type `char : (n : ℕ) → IsScalar n → Char`, whose closed constructor terms are then literals. It
//! computes `len_utf8` natively at a literal.
//!
//! **The payload** is the character's UTF-8, one to four bytes. It is canonical if it is valid UTF-8 of exactly
//! one character, so a surrogate and a number past 10FFFF have no payload: "Unicode scalar values are also the
//! exact set of values that may be encoded in UTF-8" (Rust's `char`). That set has to be the module's
//! `IsScalar`: the kernel asserts it of every literal that is opened.

use crate::nat::{encode_u64, small};
use antt_terms::native::{Field, NativeExtension, NativeModule, Peeled, Produced, ScalarLiterals};
use antt_terms::{Error, ErrorKind};

/// The `char` extension.
#[derive(Debug)]
pub struct Char;

/// The module's name, as a file imports it.
pub const MODULE_NAME: &str = "Prim.Native.Char";
/// The module's text, every definition checked by the kernel like a user's.
pub const MODULE: &str = include_str!("../modules/Char.antt");
/// The kernel name of the data type the literals inhabit.
pub const SORT: &str = "Prim.Native.Char.Char";
/// `char`'s fields: the number, and the proof that it is a scalar value.
const SHAPE: [&[Field]; 1] = [&[Field::Of("nat"), Field::Proof]];
/// The module's definitions that compute natively at literals.
pub const OPS: [&str; 1] = ["Prim.Native.Char.len_utf8"];

/// The character of a canonical payload.
pub(crate) fn decode(bytes: &[u8]) -> char {
    let mut chars = std::str::from_utf8(bytes).unwrap_or("").chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => c,
        _ => panic!("char: a payload that is not the UTF-8 of one character"),
    }
}

pub(crate) fn encode(c: char) -> Vec<u8> {
    c.encode_utf8(&mut [0; 4]).as_bytes().to_vec()
}

impl NativeExtension for Char {
    fn name(&self) -> &'static str {
        "char"
    }
    fn comes_with_antt(&self) -> bool {
        true
    }
    fn requires(&self) -> &'static [&'static str] {
        &["nat"]
    }
    fn summary(&self) -> &'static str {
        "characters (Rust's char): `from Prim.Native.Char use Char` brings its Char, a Unicode scalar value, whose closed terms are literals, with len_utf8 computed by Rust at a literal and stuck on anything else (trusted: Rust's char agrees with the checked module)"
    }
    fn scalar(&self) -> Option<&dyn ScalarLiterals> {
        Some(self)
    }
    fn module(&self) -> Option<NativeModule> {
        Some(NativeModule {
            name: MODULE_NAME,
            source: MODULE,
        })
    }
}

impl ScalarLiterals for Char {
    fn sort(&self) -> &'static str {
        SORT
    }
    fn shape(&self) -> &'static [&'static [Field]] {
        &SHAPE
    }
    /// U+0000.
    fn witness(&self) -> Vec<u8> {
        encode('\0')
    }
    /// `c ↦ (char, [c's number])`.
    fn peel(&self, bytes: &[u8]) -> Peeled {
        Peeled {
            con: 0,
            fields: vec![encode_u64(u64::from(u32::from(decode(bytes))))],
        }
    }
    /// `(char, [n]) ↦` the character of number `n`. The kernel asks only where the module's `IsScalar n` has
    /// computed to the record type with no fields.
    fn construct(&self, con: u32, fields: &[&[u8]]) -> Vec<u8> {
        let (0, [n]) = (con, fields) else {
            panic!(
                "char: construct outside the shape [char n]: constructor #{con} with {} field(s)",
                fields.len()
            );
        };
        let scalar = small(n).and_then(|n| char::from_u32(u32::try_from(n).ok()?));
        encode(scalar.expect("char: the module took for a scalar value a number that is none"))
    }
    /// Valid UTF-8 of exactly one character.
    fn is_canonical(&self, bytes: &[u8]) -> bool {
        std::str::from_utf8(bytes).is_ok_and(|s| s.chars().count() == 1)
    }
    /// A quoted text of the one character.
    fn print(&self, bytes: &[u8]) -> String {
        antt_text::quoted::write(decode(bytes).encode_utf8(&mut [0; 4]))
    }
    fn parse(&self, text: &str) -> Option<Vec<u8>> {
        (antt_text::quoted::read(text).map(String::into_bytes)).filter(|b| self.is_canonical(b))
    }
    fn ops(&self) -> &'static [&'static str] {
        &OPS
    }
    fn reduce(&self, op: usize, args: &[&[u8]]) -> Result<Produced, Error> {
        let (0, [c]) = (op, args) else {
            return Err(Error::new(
                ErrorKind::Internal,
                format!("char: no operation #{op} of {} argument(s)", args.len()),
            ));
        };
        if !self.is_canonical(c) {
            return Err(Error::new(
                ErrorKind::InvalidLiteral,
                "char: reduce of a non-canonical payload",
            ));
        }
        Ok(Produced::Lit(encode_u64(decode(c).len_utf8() as u64)))
    }
}

#[cfg(test)]
mod tests {
    //! The laws the kernel relies on and cannot check, over every scalar value.
    use super::*;

    #[test]
    fn the_payloads_are_the_scalar_values_and_peel_and_construct_are_inverse() {
        let mut seen = 0;
        for n in 0..=0x11_0000u32 {
            let Some(c) = char::from_u32(n) else {
                continue;
            };
            seen += 1;
            let b = encode(c);
            assert!(Char.is_canonical(&b));
            let p = Char.peel(&b);
            assert_eq!((p.con, &*p.fields), (0, &[encode_u64(u64::from(n))][..]));
            assert_eq!(Char.construct(0, &[&p.fields[0]]), b);
            assert_eq!(Char.parse(&Char.print(&b)), Some(b));
        }
        assert_eq!(seen, 0x11_0000 - 0x800);
    }

    #[test]
    fn what_is_no_payload() {
        for bytes in [
            &b""[..],
            b"ab",
            b"\x80",
            b"\xc0\x80",         // an overlong form of U+0000
            b"\xed\xa0\x80",     // the surrogate D800
            b"\xf4\x90\x80\x80", // 110000
            b"\xe2\x82",
        ] {
            assert!(!Char.is_canonical(bytes), "{bytes:?}");
        }
        for text in ["\"\"", "\"ab\"", "a", "97", "\"a"] {
            assert_eq!(Char.parse(text), None, "{text}");
        }
    }

    #[test]
    #[should_panic(expected = "a number that is none")]
    fn a_surrogate_is_not_constructed() {
        Char.construct(0, &[&encode_u64(0xD800)]);
    }

    #[test]
    fn wrong_operation_or_arity_and_bad_payload_are_refused() {
        let a = encode('a');
        let a = &a[..];
        let cases: [(usize, Vec<&[u8]>); 3] = [(1, vec![a]), (0, vec![]), (0, vec![a, a])];
        for (op, args) in cases {
            let err = Char.reduce(op, &args).unwrap_err();
            assert_eq!(err.kind, ErrorKind::Internal, "{op} {args:?}");
        }
        let err = Char.reduce(0, &[b"\x80"]).unwrap_err();
        assert_eq!(err.kind, ErrorKind::InvalidLiteral);
        assert_eq!(Char.reduce(0, &[a]).unwrap(), Produced::Lit(encode_u64(1)));
    }
}
