// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `string`: texts, by Rust's `str`. It binds `String` of its module [`MODULE`], a checked
//! data type `[] | c ∷ s` over `char`'s `Char`, whose closed constructor terms are then literals. It computes
//! `++ len count compare char_at slice find` natively at literals; on anything else they are stuck, and their clauses are
//! lemmas.
//!
//! **The payload** is the text's UTF-8, canonical if it is valid (`str::from_utf8`, which refuses overlong forms,
//! surrogates and what is past 10FFFF). One byte string for one list of characters; there is no normalization.
//! A peel copies the rest of the text, and every operation validates the whole text first, so a walk by
//! pattern matching or repeated `char_at` is quadratic in the text's length.

use crate::nat::{Nat, encode_u64, ord, small};
use antt_terms::native::{Field, NativeExtension, NativeModule, Peeled, Produced, ScalarLiterals};
use antt_terms::{Error, ErrorKind};

/// The `string` extension.
#[derive(Debug)]
pub struct Text;

/// The module's name, as a file imports it.
pub const MODULE_NAME: &str = "Prim.Native.String";
/// The module's text, every definition checked by the kernel like a user's.
pub const MODULE: &str = include_str!("../modules/String.antt");
/// The module's children, in the order in which they are checked: one for each operation whose clauses are a family of lemmas.
pub const CHILDREN: [NativeModule; 7] = [
    NativeModule {
        name: "Prim.Native.String.append",
        source: include_str!("../modules/String/append.antt"),
    },
    NativeModule {
        name: "Prim.Native.String.len",
        source: include_str!("../modules/String/len.antt"),
    },
    NativeModule {
        name: "Prim.Native.String.count",
        source: include_str!("../modules/String/count.antt"),
    },
    NativeModule {
        name: "Prim.Native.String.compare",
        source: include_str!("../modules/String/compare.antt"),
    },
    NativeModule {
        name: "Prim.Native.String.char_at",
        source: include_str!("../modules/String/char_at.antt"),
    },
    NativeModule {
        name: "Prim.Native.String.slice",
        source: include_str!("../modules/String/slice.antt"),
    },
    NativeModule {
        name: "Prim.Native.String.find",
        source: include_str!("../modules/String/find.antt"),
    },
];
/// The kernel name of the data type the literals inhabit.
pub const SORT: &str = "Prim.Native.String.String";
/// `[]`'s and `◌∷◌`'s positions in the declaration, and their fields.
pub const NIL: u32 = 0;
pub const CONS: u32 = 1;
const SHAPE: [&[Field]; 2] = [&[], &[Field::Of("char"), Field::Own]];

/// The module's definitions that compute natively at literals. An index here is what `reduce`
/// and `cost` are handed.
pub const OPS: [&str; 7] = [
    "Prim.Native.String.◌++◌",
    "Prim.Native.String.len",
    "Prim.Native.String.count",
    "Prim.Native.String.compare",
    "Prim.Native.String.char_at",
    "Prim.Native.String.slice",
    "Prim.Native.String.find",
];
pub const APPEND: usize = 0;
pub const LEN: usize = 1;
pub const COUNT: usize = 2;
pub const COMPARE: usize = 3;
pub const CHAR_AT: usize = 4;
pub const SLICE: usize = 5;
pub const FIND: usize = 6;

/// The text of a canonical payload.
fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("string: a payload that is not UTF-8")
}

fn bad_payload(op: usize, k: usize) -> Error {
    Error::new(
        ErrorKind::InvalidLiteral,
        format!(
            "string: operation #{op} got a non-canonical payload as argument {}",
            k + 1
        ),
    )
}

/// Whether a character of the canonical payload `s` begins at byte `i`, or `s` ends there: Rust's `is_char_boundary`.
/// It looks at one byte.
fn boundary(s: &[u8], i: usize) -> bool {
    // (a byte `10xxxxxx` goes on with a character)
    i == 0 || i == s.len() || s.get(i).is_some_and(|b| b & 0xC0 != 0x80)
}

/// A payload of `nat` as a byte position. `None`: it is past every text's end.
fn position(i: &[u8]) -> Option<usize> {
    small(i).and_then(|i| usize::try_from(i).ok())
}

/// The characters of the canonical payload `s` that lie whole between the byte positions `a` and `b`, two payloads of
/// `nat`. It looks at no more than three bytes beside each position.
fn between<'s>(s: &'s [u8], a: &[u8], b: &[u8]) -> &'s [u8] {
    // (a position past the text's end counts as the end)
    let within = |i: &[u8]| position(i).map_or(s.len(), |i| i.min(s.len()));
    let (mut a, mut b) = (within(a), within(b));
    while !boundary(s, a) {
        a += 1;
    }
    while !boundary(s, b) {
        b -= 1;
    }
    s.get(a..b).unwrap_or(&[])
}

/// How many arguments an operation of [`OPS`] takes, and which of them are strings: the others are numbers.
/// `None` for a number that is no operation.
fn signature(op: usize) -> Option<(usize, &'static [usize])> {
    match op {
        APPEND | COMPARE | FIND => Some((2, &[0, 1])),
        LEN | COUNT => Some((1, &[0])),
        CHAR_AT => Some((2, &[0])),
        SLICE => Some((3, &[0])),
        _ => None,
    }
}

impl NativeExtension for Text {
    fn name(&self) -> &'static str {
        "string"
    }
    fn comes_with_antt(&self) -> bool {
        true
    }
    fn requires(&self) -> &'static [&'static str] {
        &["nat", "char"]
    }
    fn summary(&self) -> &'static str {
        "texts (Rust's str): `from Prim.Native.String use String` brings its String, a list of Chars, whose closed terms are literals, with ++ len count compare char_at slice find computed by Rust at literals and stuck on anything else, where their clauses are lemmas (trusted: Rust's str agrees with the checked bodies)"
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
    fn children(&self) -> &'static [NativeModule] {
        &CHILDREN
    }
}

impl ScalarLiterals for Text {
    fn sort(&self) -> &'static str {
        SORT
    }
    fn shape(&self) -> &'static [&'static [Field]] {
        &SHAPE
    }
    /// The empty text.
    fn witness(&self) -> Vec<u8> {
        Vec::new()
    }
    /// `"" ↦ ([], [])`, `"cs" ↦ (◌∷◌, ["c", "s"])`.
    fn peel(&self, bytes: &[u8]) -> Peeled {
        match text(bytes).chars().next() {
            None => Peeled {
                con: NIL,
                fields: Vec::new(),
            },
            Some(c) => {
                let (head, rest) = bytes.split_at(c.len_utf8());
                Peeled {
                    con: CONS,
                    fields: vec![head.to_vec(), rest.to_vec()],
                }
            }
        }
    }
    fn construct(&self, con: u32, fields: &[&[u8]]) -> Vec<u8> {
        match (con, fields) {
            (NIL, []) => Vec::new(),
            (CONS, [head, rest]) => [*head, *rest].concat(),
            _ => panic!(
                "string: construct outside the shape [[], c ∷ s]: constructor #{con} with {} field(s)",
                fields.len()
            ),
        }
    }
    /// Valid UTF-8.
    fn is_canonical(&self, bytes: &[u8]) -> bool {
        std::str::from_utf8(bytes).is_ok()
    }
    /// A quoted text.
    fn print(&self, bytes: &[u8]) -> String {
        antt_text::quoted::write(text(bytes))
    }
    fn parse(&self, written: &str) -> Option<Vec<u8>> {
        antt_text::quoted::read(written).map(String::into_bytes)
    }
    fn ops(&self) -> &'static [&'static str] {
        &OPS
    }
    fn reduce(&self, op: usize, args: &[&[u8]]) -> Result<Produced, Error> {
        let Some((arity, strings)) = signature(op) else {
            return Err(Error::new(
                ErrorKind::Internal,
                format!("string: no operation #{op} of {} argument(s)", args.len()),
            ));
        };
        if args.len() != arity {
            return Err(Error::new(
                ErrorKind::Internal,
                format!(
                    "string: operation #{op} takes {arity} argument(s), got {}",
                    args.len()
                ),
            ));
        }
        // (every argument is checked before the operation reads it; the cost charges for the scan)
        for (k, arg) in args.iter().enumerate() {
            let canonical = if strings.contains(&k) {
                self.is_canonical(arg)
            } else {
                Nat.is_canonical(arg)
            };
            if !canonical {
                return Err(bad_payload(op, k));
            }
        }
        Ok(match (op, args) {
            (APPEND, [s, t]) => Produced::Lit([*s, *t].concat()),
            (LEN, [s]) => Produced::Lit(encode_u64(s.len() as u64)),
            (COUNT, [s]) => Produced::Lit(encode_u64(text(s).chars().count() as u64)),
            // ("strings are ordered lexicographically by their byte values. This orders Unicode code
            // points based on their positions in the code charts": Rust's str)
            (COMPARE, [s, t]) => ord(s.cmp(t)),
            (CHAR_AT, [s, i]) => {
                let from = position(i).filter(|&i| i < s.len() && boundary(s, i));
                let c = match from {
                    Some(i) => {
                        let mut end = i + 1;
                        while !boundary(s, end) {
                            end += 1;
                        }
                        s[i..end].to_vec()
                    }
                    None => crate::char::encode('\0'),
                };
                Produced::Lit(c)
            }
            (SLICE, [s, a, b]) => Produced::Lit(between(s, a, b).to_vec()),
            (FIND, [s, t]) => {
                let at = text(s).find(text(t)).unwrap_or(s.len() + 1);
                Produced::Lit(encode_u64(at as u64))
            }
            _ => {
                return Err(Error::new(
                    ErrorKind::Internal,
                    format!("string: no operation #{op} of {} argument(s)", args.len()),
                ));
            }
        })
    }
    /// Steps charged: one, and one more for each 64 bytes that the operation validates, reads or writes.
    /// Every operation first validates all of its string arguments (a full UTF-8 scan), so `len`,
    /// `char_at` and `slice` are charged for the whole text they validate; `slice` also adds the
    /// length of its result.
    fn cost(&self, op: usize, args: &[&[u8]]) -> u64 {
        if signature(op).map(|it| it.0) != Some(args.len()) {
            return 1;
        }
        let bytes = match op {
            APPEND => args[0].len() + args[1].len(),
            LEN | COUNT => args[0].len(),
            COMPARE => args[0].len() + args[1].len(),
            CHAR_AT => args[0].len(),
            SLICE => args[0].len() + between(args[0], args[1], args[2]).len(),
            FIND => args[0].len() + args[1].len(),
            _ => 0,
        };
        1 + bytes as u64 / 64
    }
}

#[cfg(test)]
mod tests {
    //! The laws the kernel relies on and cannot check, and each operation against the module's clauses, written
    //! again here over `Vec<char>`.
    use super::*;

    fn corpus() -> Vec<String> {
        let mut v: Vec<String> = [
            "",
            "a",
            "ab",
            "é",
            "e\u{301}",
            "λx→y",
            "𝕀𝔽",
            "\0",
            "a\0b",
            "\u{7f}\u{80}",
            "\u{7ff}\u{800}",
            "\u{ffff}\u{10000}",
            "\u{d7ff}\u{e000}\u{10ffff}",
            "--",
            "\"\\\n",
        ]
        .map(String::from)
        .to_vec();
        // a simple LCG walk over the scalar values, reproducible
        let mut x = 12345u64;
        for len in 0..40 {
            let mut s = String::new();
            for _ in 0..len {
                x = x
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let span = [0x80, 0x800, 0x1_0000, 0x11_0000][(x >> 60) as usize % 4];
                s.extend(char::from_u32((x >> 20) as u32 % span));
            }
            v.push(s);
        }
        v
    }

    #[test]
    fn peel_and_construct_are_inverse_and_the_expansion_is_the_list_of_characters() {
        for s in corpus() {
            let (mut b, mut spelled) = (s.clone().into_bytes(), Vec::new());
            assert!(Text.is_canonical(&b));
            assert_eq!(Text.parse(&Text.print(&b)), Some(b.clone()));
            loop {
                let p = Text.peel(&b);
                let fields: Vec<&[u8]> = p.fields.iter().map(|f| &**f).collect();
                assert_eq!(Text.construct(p.con, &fields), b);
                let [head, rest] = &p.fields[..] else {
                    assert_eq!((p.con, p.fields.len()), (NIL, 0));
                    break;
                };
                assert!(p.con == CONS && crate::char::Char.is_canonical(head));
                spelled.push(crate::char::decode(head));
                b = rest.clone();
            }
            assert_eq!(spelled, s.chars().collect::<Vec<_>>());
        }
        for bytes in [
            &b"\x80"[..],
            b"a\xc0\x80",
            b"\xed\xa0\x80",
            b"\xf4\x90\x80\x80",
            b"ab\xe2\x82",
        ] {
            assert!(!Text.is_canonical(bytes), "{bytes:?}");
        }
    }

    /// `char_at` by the module's three clauses.
    fn char_at(s: &[char], i: u64) -> char {
        match (s, i) {
            ([], _) => '\0',
            ([c, ..], 0) => *c,
            ([c, rest @ ..], i) if i >= c.len_utf8() as u64 => {
                char_at(rest, i - c.len_utf8() as u64)
            }
            _ => '\0',
        }
    }

    /// `slice` by the module's three clauses.
    fn slice(s: &[char], a: u64, b: u64) -> Vec<char> {
        match (s, a) {
            ([], _) => Vec::new(),
            ([c, rest @ ..], 0) if c.len_utf8() as u64 <= b => {
                let mut kept = vec![*c];
                kept.extend(slice(rest, 0, b - c.len_utf8() as u64));
                kept
            }
            ([_, ..], 0) => Vec::new(),
            ([c, rest @ ..], a) => {
                let w = c.len_utf8() as u64;
                slice(rest, a.saturating_sub(w), b.saturating_sub(w))
            }
        }
    }

    /// `find` by the module's two clauses, and `begins` by its three.
    fn find(s: &[char], t: &[char]) -> u64 {
        fn begins(s: &[char], t: &[char]) -> bool {
            match (s, t) {
                (_, []) => true,
                ([], _) => false,
                ([c, s @ ..], [d, t @ ..]) => c == d && begins(s, t),
            }
        }
        match s {
            _ if begins(s, t) => 0,
            [] => 1,
            [c, rest @ ..] => c.len_utf8() as u64 + find(rest, t),
        }
    }

    #[test]
    fn slice_and_find_are_the_modules_clauses_and_rusts_where_rust_answers() {
        let lit = |s: &str| Produced::Lit(s.as_bytes().to_vec());
        let texts = corpus();
        for s in &texts {
            let (bytes, chars) = (s.as_bytes(), s.chars().collect::<Vec<_>>());
            for a in 0..=bytes.len() as u64 + 2 {
                for b in 0..=bytes.len() as u64 + 2 {
                    let got = Text
                        .reduce(SLICE, &[bytes, &encode_u64(a), &encode_u64(b)])
                        .unwrap();
                    let want: String = slice(&chars, a, b).into_iter().collect();
                    assert_eq!(got, lit(&want), "{s:?} from {a} to {b}");
                    if let Some(rusts) = s.get(a as usize..b as usize) {
                        assert_eq!(got, lit(rusts), "{s:?} from {a} to {b}");
                    }
                }
            }
            // positions past 2⁶⁴
            let far: &[u8] = &[1; 20];
            assert_eq!(
                Text.reduce(SLICE, &[bytes, &encode_u64(0), far]).unwrap(),
                lit(s)
            );
            assert_eq!(Text.reduce(SLICE, &[bytes, far, far]).unwrap(), lit(""));
            // what is looked for: every text of the corpus, and every run of up to three characters of `s` itself
            let runs =
                (0..chars.len()).flat_map(|i| (i..=chars.len().min(i + 3)).map(move |j| (i, j)));
            let own = runs.map(|(i, j)| chars[i..j].iter().collect::<String>());
            for t in texts.iter().cloned().chain(own) {
                let got = Text.reduce(FIND, &[bytes, t.as_bytes()]).unwrap();
                let want = find(&chars, &t.chars().collect::<Vec<_>>());
                assert_eq!(got, Produced::Lit(encode_u64(want)), "{t:?} in {s:?}");
                let rusts = s.find(&t).map_or(bytes.len() as u64 + 1, |at| at as u64);
                assert_eq!(want, rusts, "{t:?} in {s:?}");
            }
        }
    }

    /// Validating a text reads all of it and is charged for; `char_at` and `slice` still return
    /// the character and bytes they always did.
    #[test]
    fn a_character_or_a_short_slice_charges_for_validating_the_text() {
        let long = "aλ→𝕀".repeat(400_000).into_bytes();
        let charged = 1 + long.len() as u64 / 64;
        for i in 0..20u64 {
            let (a, b) = (encode_u64(i * 200), encode_u64(i * 200 + 10));
            assert_eq!(Text.cost(CHAR_AT, &[&long, &a]), charged);
            assert_eq!(Text.cost(SLICE, &[&long, &a, &b]), charged);
            assert_eq!(
                Text.reduce(CHAR_AT, &[&long, &a]).unwrap(),
                Produced::Lit(b"a".to_vec())
            );
            let ten = Produced::Lit("aλ→𝕀".as_bytes().to_vec());
            assert_eq!(Text.reduce(SLICE, &[&long, &a, &b]).unwrap(), ten);
        }
    }

    #[test]
    fn the_operations_are_the_modules_clauses() {
        let lit = |s: &str| Produced::Lit(s.as_bytes().to_vec());
        let num = |n: usize| Produced::Lit(encode_u64(n as u64));
        for s in corpus() {
            let (b, chars) = (s.as_bytes(), s.chars().collect::<Vec<_>>());
            assert_eq!(
                Text.reduce(LEN, &[b]).unwrap(),
                num(chars.iter().map(|c| c.len_utf8()).sum())
            );
            assert_eq!(Text.reduce(COUNT, &[b]).unwrap(), num(chars.len()));
            for i in 0..=b.len() as u64 + 2 {
                let want = lit(char_at(&chars, i).encode_utf8(&mut [0; 4]));
                assert_eq!(
                    Text.reduce(CHAR_AT, &[b, &encode_u64(i)]).unwrap(),
                    want,
                    "{s:?} at {i}"
                );
            }
            assert_eq!(
                Text.reduce(CHAR_AT, &[b, &[1; 20]]).unwrap(),
                lit("\0"),
                "a position past 2⁶⁴"
            );
            for t in corpus() {
                let both: String = chars.iter().copied().chain(t.chars()).collect();
                assert_eq!(Text.reduce(APPEND, &[b, t.as_bytes()]).unwrap(), lit(&both));
                // lexicographic by the characters' numbers
                let by_numbers = chars
                    .iter()
                    .map(|&c| u32::from(c))
                    .cmp(t.chars().map(u32::from));
                assert_eq!(
                    Text.reduce(COMPARE, &[b, t.as_bytes()]).unwrap(),
                    ord(by_numbers)
                );
            }
        }
    }

    #[test]
    fn wrong_operation_or_arity_and_bad_payload_are_refused() {
        let s: &[u8] = b"a";
        let bad: &[u8] = b"\xff";
        let bad_text: &[u8] = b"a\xff";
        let zero: &[u8] = &[0];
        let zero_nat: &[u8] = &[];
        let one = encode_u64(1);
        let ten = encode_u64(10);
        let cases: [(usize, Vec<&[u8]>); 5] = [
            (OPS.len(), vec![s]),
            (APPEND, vec![s]),
            (LEN, vec![]),
            (SLICE, vec![s, s]),
            (CHAR_AT, vec![s, s, s]),
        ];
        for (op, args) in cases {
            let err = Text.reduce(op, &args).unwrap_err();
            assert_eq!(err.kind, ErrorKind::Internal, "{op} {args:?}");
        }
        let bad_payloads: [(usize, Vec<&[u8]>); 7] = [
            (APPEND, vec![s, bad]),
            (LEN, vec![bad]),
            (COUNT, vec![bad]),
            (COMPARE, vec![s, bad]),
            (CHAR_AT, vec![bad_text, &ten]),
            (SLICE, vec![bad_text, zero_nat, &one]),
            (FIND, vec![bad, s]),
        ];
        for (op, args) in bad_payloads {
            let err = Text.reduce(op, &args).unwrap_err();
            assert_eq!(err.kind, ErrorKind::InvalidLiteral, "{op} {args:?}");
            assert!(
                err.to_string().contains("non-canonical payload"),
                "{op}: {err}"
            );
        }
        let err = Text.reduce(SLICE, &[s, zero, &one]).unwrap_err();
        assert_eq!(err.kind, ErrorKind::InvalidLiteral);
        assert_eq!(Text.cost(APPEND, &[s]), 1);
        assert_eq!(Text.cost(OPS.len(), &[]), 1);
        assert_eq!(Text.cost(SLICE, &[s]), 1);
    }
}
