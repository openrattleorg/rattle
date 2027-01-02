// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `nat`: arbitrary-precision natural numbers by the crate `num-bigint`.
//! It binds `ℕ` of its module [`MODULE`], a checked
//! data type `zero | suc n`, whose closed constructor terms are then numerals. It computes
//! `+ * - / % ^ min max compare bit_and bit_or bit_xor shift_left shift_right log2` natively on numerals; on anything else they are stuck, and their clauses are lemmas.
//!
//! **The payload.** What the kernel interns, compares byte for byte and hashes is the number's
//! magnitude in LITTLE-ENDIAN BYTES WITH NO TRAILING ZERO BYTE; zero is the empty string. One
//! byte string per natural. It crosses to `BigUint` and back in words. Numerals
//! below 2⁶⁴, nearly all of them, take the machine path here and never reach the library.

use antt_terms::native::{Field, NativeExtension, NativeModule, Peeled, Produced, ScalarLiterals};
use antt_terms::{Error, ErrorKind};
use num_bigint::BigUint;

/// The `nat` extension. Programs outside antt may name this item, [`MODULE_NAME`] and [`MODULE`]: their owners are told
/// before one of the three is renamed or removed.
#[derive(Debug)]
pub struct Nat;

/// The module's name, as a file imports it. Named from outside antt: see [`Nat`].
pub const MODULE_NAME: &str = "Prim.Native.Nat";
/// The module's text: ℕ and its arithmetic, every definition checked by the kernel like a user's. Named from outside
/// antt (see [`Nat`]), where a hash of it may be pinned: their owners are told before the file's bytes change too.
pub const MODULE: &str = include_str!("../modules/Nat.antt");
/// The module's children, in the order in which they are checked: one for each operation whose clauses are a family of lemmas, `layers`, and `Arith`, the theorems of the tactics for arithmetic, with its core text.
pub const CHILDREN: [NativeModule; 12] = [
    NativeModule {
        name: "Prim.Native.Nat.layers",
        source: include_str!("../modules/Nat/layers.antt"),
    },
    NativeModule {
        name: "Prim.Native.Nat.add",
        source: include_str!("../modules/Nat/add.antt"),
    },
    NativeModule {
        name: "Prim.Native.Nat.mul",
        source: include_str!("../modules/Nat/mul.antt"),
    },
    NativeModule {
        name: "Prim.Native.Nat.sub",
        source: include_str!("../modules/Nat/sub.antt"),
    },
    NativeModule {
        name: "Prim.Native.Nat.min",
        source: include_str!("../modules/Nat/min.antt"),
    },
    NativeModule {
        name: "Prim.Native.Nat.max",
        source: include_str!("../modules/Nat/max.antt"),
    },
    NativeModule {
        name: "Prim.Native.Nat.pow",
        source: include_str!("../modules/Nat/pow.antt"),
    },
    NativeModule {
        name: "Prim.Native.Nat.compare",
        source: include_str!("../modules/Nat/compare.antt"),
    },
    NativeModule {
        name: "Prim.Native.Nat.div",
        source: include_str!("../modules/Nat/div.antt"),
    },
    NativeModule {
        name: "Prim.Native.Nat.mod",
        source: include_str!("../modules/Nat/mod.antt"),
    },
    NativeModule {
        name: "Prim.Native.Nat.Arith.core",
        source: include_str!("../modules/Nat/Arith.core.antt"),
    },
    NativeModule {
        name: "Prim.Native.Nat.Arith",
        source: include_str!("../modules/Nat/Arith.antt"),
    },
];
/// The kernel name of the data type the numerals inhabit.
pub const SORT: &str = "Prim.Native.Nat.ℕ";
/// `zero`'s and `suc`'s positions in the declaration, and their fields.
pub const ZERO: u32 = 0;
pub const SUC: u32 = 1;
const SHAPE: [&[Field]; 2] = [&[], &[Field::Own]];

/// The module's definitions that compute natively on numerals. An index here is what `reduce`
/// and `cost` are handed.
pub const OPS: [&str; 15] = [
    "Prim.Native.Nat.◌+◌",
    "Prim.Native.Nat.◌*◌",
    "Prim.Native.Nat.◌-◌",
    "Prim.Native.Nat.◌/◌",
    "Prim.Native.Nat.◌%◌",
    "Prim.Native.Nat.compare",
    "Prim.Native.Nat.◌^◌",
    "Prim.Native.Nat.min",
    "Prim.Native.Nat.max",
    "Prim.Native.Nat.bit_and",
    "Prim.Native.Nat.bit_or",
    "Prim.Native.Nat.bit_xor",
    "Prim.Native.Nat.shift_left",
    "Prim.Native.Nat.shift_right",
    "Prim.Native.Nat.log2",
];
pub const ADD: usize = 0;
pub const MUL: usize = 1;
pub const MONUS: usize = 2;
pub const DIV: usize = 3;
pub const MOD: usize = 4;
pub const COMPARE: usize = 5;
pub const POW: usize = 6;
pub const MIN: usize = 7;
pub const MAX: usize = 8;
pub const AND: usize = 9;
pub const OR: usize = 10;
pub const XOR: usize = 11;
pub const SHIFT_LEFT: usize = 12;
pub const SHIFT_RIGHT: usize = 13;
pub const LOG2: usize = 14;

/// `Ordering`'s constructor for an ordering, by position: `Ordering.lt`, `.eq`, `.gt`.
pub(crate) fn ord(o: std::cmp::Ordering) -> Produced {
    Produced::Con(match o {
        std::cmp::Ordering::Less => 0,
        std::cmp::Ordering::Equal => 1,
        std::cmp::Ordering::Greater => 2,
    })
}

impl NativeExtension for Nat {
    fn name(&self) -> &'static str {
        "nat"
    }
    fn comes_with_antt(&self) -> bool {
        true
    }
    fn summary(&self) -> &'static str {
        "arbitrary-precision naturals (num-bigint): `from Prim.Native.Nat use ℕ` brings its ℕ, whose closed terms are numerals, with + * - / % ^ min max compare bit_and bit_or bit_xor shift_left shift_right log2 computed natively on numerals and stuck on anything else, where their clauses are lemmas (trusted: the native answers agree with the checked bodies)"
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

/// How many arguments an operation of [`OPS`] takes; `None` for a number that is none of them.
fn arity(op: usize) -> Option<usize> {
    match op {
        LOG2 => Some(1),
        _ if op < OPS.len() => Some(2),
        _ => None,
    }
}

impl ScalarLiterals for Nat {
    fn sort(&self) -> &'static str {
        SORT
    }
    fn shape(&self) -> &'static [&'static [Field]] {
        &SHAPE
    }
    /// The kernel asks for this once, when it binds the extension, whatever program opened the session. So the arithmetic is
    /// tested here, before a verdict can rest on it: panics if it gets a known answer wrong ([`assert_known_answers`]).
    fn witness(&self) -> Vec<u8> {
        assert_known_answers(&KNOWN_ANSWERS);
        vec![]
    }
    /// `0 ↦ (zero, [])`, `n+1 ↦ (suc, [n])`.
    fn peel(&self, bytes: &[u8]) -> Peeled {
        assert!(
            self.is_canonical(bytes),
            "nat: peel of a non-canonical payload"
        );
        if bytes.is_empty() {
            return Peeled {
                con: ZERO,
                fields: Vec::new(),
            };
        }
        let pred = match small(bytes) {
            Some(n) => encode_u64(n - 1),
            None => encode(&(decode(bytes) - 1u32)),
        };
        Peeled {
            con: SUC,
            fields: vec![pred],
        }
    }
    /// `(zero, []) ↦ 0`, `(suc, [n]) ↦ n+1`.
    fn construct(&self, con: u32, fields: &[&[u8]]) -> Vec<u8> {
        match (con, fields) {
            (ZERO, []) => Vec::new(),
            (SUC, [n]) => match small(n) {
                Some(k) if k < u64::MAX => encode_u64(k + 1),
                _ => encode(&(decode(n) + 1u32)),
            },
            _ => panic!(
                "nat: construct outside the shape [zero, suc n]: constructor #{con} with {} field(s)",
                fields.len()
            ),
        }
    }
    /// No trailing zero byte (zero is the empty string).
    fn is_canonical(&self, bytes: &[u8]) -> bool {
        bytes.last() != Some(&0)
    }
    /// Decimal.
    fn print(&self, bytes: &[u8]) -> String {
        match small(bytes) {
            Some(n) => n.to_string(),
            None => decode(bytes).to_string(),
        }
    }
    /// A decimal numeral: ASCII digits only, no sign, no separators, no leading `+`; leading zeros
    /// are accepted and mean nothing (`007` is `7`).
    fn parse(&self, text: &str) -> Option<Vec<u8>> {
        if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        match text.parse::<u64>() {
            Ok(n) => Some(encode_u64(n)),
            Err(_) => BigUint::parse_bytes(text.as_bytes(), 10).map(|n| encode(&n)),
        }
    }
    fn ops(&self) -> &'static [&'static str] {
        &OPS
    }
    /// [`OPS`] on numerals: by machine words when both fit and the result does, else [`in_one_pass`] or by `BigUint`.
    fn reduce(&self, op: usize, args: &[&[u8]]) -> Result<Produced, Error> {
        let Some(arity) = arity(op) else {
            return Err(Error::new(
                ErrorKind::Internal,
                format!("nat: no operation #{op}"),
            ));
        };
        if args.len() != arity {
            return Err(Error::new(
                ErrorKind::Internal,
                format!(
                    "nat: operation #{op} takes {arity} argument(s), got {}",
                    args.len()
                ),
            ));
        }
        if let Some(at) = args.iter().position(|a| !self.is_canonical(a)) {
            return Err(Error::new(
                ErrorKind::InvalidLiteral,
                format!(
                    "nat: operation #{op} got a non-canonical payload as argument {}",
                    at + 1
                ),
            ));
        }
        if op == LOG2 {
            return Ok(Produced::Lit(encode_u64(bits(args[0]).saturating_sub(1))));
        }
        let (a, b) = (args[0], args[1]);
        if let (Some(x), Some(y)) = (small(a), small(b)) {
            match op {
                ADD => {
                    if let Some(s) = x.checked_add(y) {
                        return Ok(Produced::Lit(encode_u64(s)));
                    }
                }
                MUL => {
                    if let Some(p) = x.checked_mul(y) {
                        return Ok(Produced::Lit(encode_u64(p)));
                    }
                }
                MONUS => return Ok(Produced::Lit(encode_u64(x.saturating_sub(y)))),
                // by zero: quotient 0, remainder the dividend (the module's first clauses)
                DIV => return Ok(Produced::Lit(encode_u64(x.checked_div(y).unwrap_or(0)))),
                MOD => return Ok(Produced::Lit(encode_u64(x.checked_rem(y).unwrap_or(x)))),
                COMPARE => return Ok(ord(x.cmp(&y))),
                MIN => return Ok(Produced::Lit(encode_u64(x.min(y)))),
                MAX => return Ok(Produced::Lit(encode_u64(x.max(y)))),
                AND => return Ok(Produced::Lit(encode_u64(x & y))),
                OR => return Ok(Produced::Lit(encode_u64(x | y))),
                XOR => return Ok(Produced::Lit(encode_u64(x ^ y))),
                POW => {
                    if let Some(p) = u32::try_from(y).ok().and_then(|y| x.checked_pow(y)) {
                        return Ok(Produced::Lit(encode_u64(p)));
                    }
                }
                _ => {}
            }
        }
        if let Some(answer) = in_one_pass(op, a, b) {
            return Ok(answer);
        }
        let (x, y) = (decode(a), decode(b));
        Ok(match op {
            MUL => Produced::Lit(encode(&(x * y))),
            DIV if b.is_empty() => Produced::Lit(Vec::new()),
            MOD if b.is_empty() => Produced::Lit(a.to_vec()),
            DIV => Produced::Lit(encode(&(x / y))),
            MOD => Produced::Lit(encode(&(x % y))),
            POW if b.is_empty() || *a == [1] => Produced::Lit(encode_u64(1)),
            POW if a.is_empty() => Produced::Lit(Vec::new()),
            POW => {
                if power_bits(a, b).is_none() {
                    return Err(Error::new(
                        ErrorKind::ResourceLimit,
                        "nat: a power of more than 2^30 bits, which `cost` puts past every step limit",
                    ));
                }
                let y = u32::try_from(y).map_err(|_| {
                    Error::new(
                        ErrorKind::ResourceLimit,
                        "nat: an exponent past the bound that `cost` charges for",
                    )
                })?;
                // (the factors of two come back as a shift, as `cost` charges them)
                let twos = x.trailing_zeros().ok_or_else(|| {
                    Error::new(ErrorKind::Internal, "nat: the base of a power is zero")
                })?;
                Produced::Lit(encode(&((x >> twos).pow(y) << (twos * u64::from(y)))))
            }
            SHIFT_LEFT => {
                return Err(Error::new(
                    ErrorKind::ResourceLimit,
                    "nat: a shift to more than 2^30 bits, which `cost` puts past every step limit",
                ));
            }
            _ => {
                return Err(Error::new(
                    ErrorKind::Internal,
                    format!("nat: no operation #{op}"),
                ));
            }
        })
    }
    /// Steps charged: one per 8 bytes of operand (and, for multiplication and division, of the
    /// schoolbook product of the operand sizes), at least 1 — no less than the library's work
    /// up to a constant, and a function of the numerals alone. A multiplication or a division by a power of two is a shift or a mask, charged the sum of the operand sizes where that is less. A power is charged
    /// for its operands and as `reduce` computes it: the factors of two are taken out of the
    /// base and come back as a shift. The power of the odd part that is left is charged by its size
    /// ([`PowerBits::of_the_odd_part`]): a third of that size's schoolbook square, which is what the
    /// multiplications of a repeated squaring would be charged together. The shift is charged one step per 8
    /// bytes that it brings in. So `2 ^ k` costs `k / 64` steps beside its operands.
    ///
    /// That holds up to a result of [`MOST_BITS_BY_A_SHIFT`]. Past it a product is charged as any other, and the whole power by the square of its
    /// whole size, shift and all. The square has a second job: it keeps a numeral small enough for antt's printing,
    /// which counts no steps of its own.
    ///
    /// The kernel charges before it calls `reduce`, so a power too dear for the step limit is never
    /// computed. A power whose bound passes [`MAX_POWER_BITS`] costs `u64::MAX`: more than any
    /// limit leaves, since the kernel has by then counted a step for the unfolding. A direct
    /// `reduce` call for such a power or shift returns [`ErrorKind::ResourceLimit`].
    ///
    /// `shift_left` is charged by the size of its result, under the same two bounds, and `log2` one step.
    fn cost(&self, op: usize, args: &[&[u8]]) -> u64 {
        if arity(op) != Some(args.len()) || args.iter().any(|a| !self.is_canonical(a)) {
            return 1;
        }
        if op == LOG2 {
            return 1;
        }
        let (m, n) = (args[0].len() as u64 / 8 + 1, args[1].len() as u64 / 8 + 1);
        let square = |bits: u64| (bits / 64 + 1) * (bits / 64 + 1) / 3;
        match op {
            DIV | MOD if power_of_two(args[1]).is_some() => (m * n).min(m + n),
            MUL if 64 * (m + n) <= MOST_BITS_BY_A_SHIFT
                && args.iter().any(|it| power_of_two(it).is_some()) =>
            {
                (m * n).min(m + n)
            }
            MUL | DIV | MOD => m * n,
            POW if matches!(args[0], [] | [1]) => m + n,
            POW => power_bits(args[0], args[1]).map_or(u64::MAX, |bits| {
                let all = bits.of_the_odd_part + bits.shifted_in;
                m + n
                    + match all <= MOST_BITS_BY_A_SHIFT {
                        true => square(bits.of_the_odd_part) + bits.shifted_in / 64,
                        false => square(all),
                    }
            }),
            SHIFT_LEFT if !args[0].is_empty() => match bits_of_a_shift(args[0], args[1]) {
                Some(all) if all <= MOST_BITS_BY_A_SHIFT => n + all / 64,
                all => all.map_or(u64::MAX, square),
            },
            _ => m + n,
        }
    }
}

/// The payload as a machine word, if it fits (≤ 8 bytes): the common case, kept off the library.
pub(crate) fn small(bytes: &[u8]) -> Option<u64> {
    (bytes.len() <= 8).then(|| {
        let mut le = [0u8; 8];
        le[..bytes.len()].copy_from_slice(bytes);
        u64::from_le_bytes(le)
    })
}

/// `k`, if the payload is `2 ^ k`.
fn power_of_two(bytes: &[u8]) -> Option<u64> {
    let (last, below) = bytes.split_last()?;
    (last.is_power_of_two() && below.iter().fold(0, |all, b| all | b) == 0)
        .then(|| 8 * below.len() as u64 + u64::from(last.trailing_zeros()))
}

/// The answers that take one pass over the payloads, which is less work than to hand the numbers to the library.
fn in_one_pass(op: usize, a: &[u8], b: &[u8]) -> Option<Produced> {
    let order = || (a.len().cmp(&b.len())).then_with(|| a.iter().rev().cmp(b.iter().rev()));
    let (long, short) = if a.len() < b.len() { (b, a) } else { (a, b) };
    let into_long = |f: fn(u8, u8) -> u8| {
        let mut all = long.to_vec();
        all.iter_mut().zip(short).for_each(|(x, y)| *x = f(*x, *y));
        all
    };
    // `f` gives a word of the result in its low half, and in its high half what it is handed at the next word
    let carrying = |mut carry: u128, f: fn(u128, u128, u128) -> u128| {
        let both = words(a).zip(words(b)).take(long.len() / 8 + 1);
        payload(both.map(|(x, y)| {
            let here = f(x.into(), y.into(), carry);
            carry = here >> 64;
            here as u64
        }))
    };
    Some(Produced::Lit(trimmed(match op {
        ADD => carrying(0, |x, y, carry| x + y + carry),
        MONUS if order().is_le() => Vec::new(),
        // (`a`, the complement of `b`, and one)
        MONUS => carrying(1, |x, y, carry| x + (u128::from(u64::MAX) - y) + carry),
        MUL if let Some(k) = power_of_two(b) => shifted_left(a, k),
        MUL if let Some(k) = power_of_two(a) => shifted_left(b, k),
        DIV => shifted_right(a, power_of_two(b)?),
        MOD if power_of_two(b).is_some() && a.len() < b.len() => a.to_vec(),
        MOD if power_of_two(b).is_some() => {
            let mut low = a[..b.len()].to_vec();
            low[b.len() - 1] &= b[b.len() - 1] - 1;
            low
        }
        COMPARE => return Some(ord(order())),
        MIN => if order().is_le() { a } else { b }.to_vec(),
        MAX => if order().is_ge() { a } else { b }.to_vec(),
        AND => a.iter().zip(b).map(|(x, y)| x & y).collect(),
        OR => into_long(|x, y| x | y),
        XOR => into_long(|x, y| x ^ y),
        POW if power_of_two(a).is_some() => shifted_left(&[1], power_bits(a, b)?.shifted_in),
        SHIFT_LEFT if a.is_empty() => Vec::new(),
        SHIFT_LEFT => {
            let all = bits_of_a_shift(a, b)?;
            shifted_left(a, all - bits(a))
        }
        SHIFT_RIGHT => small(b).map_or(Vec::new(), |k| shifted_right(a, k)),
        _ => return None,
    })))
}

/// The bytes of `a * 2 ^ k`, the highest of which may be zero.
fn shifted_left(a: &[u8], k: u64) -> Vec<u8> {
    let (mut all, bits) = (vec![0; (k / 8) as usize], k % 8);
    all.reserve_exact(a.len() + 1);
    let pair =
        move |(low, high): (&u8, &u8)| (u16::from_le_bytes([*low, *high]) << bits >> 8) as u8;
    all.extend(a.first().map(|first| pair((&0, first))));
    all.extend(a.iter().zip(&a[a.len().min(1)..]).map(pair));
    all.extend(a.last().map(|last| pair((last, &0))));
    all
}

/// The bytes of `a / 2 ^ k`, the highest of which may be zero.
fn shifted_right(a: &[u8], k: u64) -> Vec<u8> {
    let (a, bits) = (&a[a.len().min((k / 8) as usize)..], k % 8);
    let pair = move |(low, high): (&u8, &u8)| (u16::from_le_bytes([*low, *high]) >> bits) as u8;
    let mut all = Vec::with_capacity(a.len());
    all.extend(a.iter().zip(&a[a.len().min(1)..]).map(pair));
    all.extend(a.last().map(|last| pair((last, &0))));
    all
}

/// The most bits that [`power_bits`] may bound a power by: 128 MiB. The library allocates outside the kernel's byte budget.
const MAX_POWER_BITS: u64 = 1 << 30;

/// The largest result, in bits, whose factors of two [`ScalarLiterals::cost`] charges as a shift: 1 MiB. At the default limit of
/// fifty million steps it is the largest numeral that a short text can make (by the square alone that was some 98 KB). It
/// bounds the size of one numeral, and so what printing one may cost: `antt nf` takes some 15 s to write out one of this size.
/// A limit of its own on a numeral's size would do that job
/// better.
const MOST_BITS_BY_A_SHIFT: u64 = 1 << 23;

/// The size of `base ^ exponent`, where the base is `2 ^ t * b` with `b` odd: [`power_bits`].
struct PowerBits {
    /// an upper bound on the bits of `b ^ exponent`: the bits of `b` times the exponent; none if `b` is 1
    of_the_odd_part: u64,
    /// the zero bits below that: `t` times the exponent
    shifted_in: u64,
}

/// How many binary digits the payload has.
fn bits(bytes: &[u8]) -> u64 {
    (bytes.last()).map_or(0, |top| {
        8 * bytes.len() as u64 - u64::from(top.leading_zeros())
    })
}

/// How many binary digits `a * 2 ^ k` has, for `a` other than 0. `None` past [`MAX_POWER_BITS`].
fn bits_of_a_shift(a: &[u8], k: &[u8]) -> Option<u64> {
    (small(k)?.checked_add(bits(a))).filter(|all| *all <= MAX_POWER_BITS)
}

/// [`PowerBits`] of a base that is not 0. `None` if the two together, and with them the one bit of a `b` that is 1, are
/// more than [`MAX_POWER_BITS`].
fn power_bits(base: &[u8], exponent: &[u8]) -> Option<PowerBits> {
    let zero_bytes = base.iter().take_while(|byte| **byte == 0).count();
    let twos = zero_bytes as u64 * 8 + u64::from(base[zero_bytes].trailing_zeros());
    let exponent = small(exponent)?;
    let of_the_odd_part = match bits(base) - twos {
        1 => 0,
        odd => odd.checked_mul(exponent)?,
    };
    let shifted_in = twos.checked_mul(exponent)?;
    let all = of_the_odd_part
        .checked_add(shifted_in)?
        .checked_add(u64::from(of_the_odd_part == 0))?;
    (all <= MAX_POWER_BITS).then_some(PowerBits {
        of_the_odd_part,
        shifted_in,
    })
}

pub(crate) fn encode_u64(n: u64) -> Vec<u8> {
    let le = n.to_le_bytes();
    let len = 8 - (n.leading_zeros() / 8) as usize;
    le[..len].to_vec()
}

/// The payload of the number with these words, the least significant first.
fn payload(words: impl Iterator<Item = u64>) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(8 * words.size_hint().0);
    for word in words {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    trimmed(bytes)
}

fn trimmed(mut bytes: Vec<u8>) -> Vec<u8> {
    while bytes.last() == Some(&0) {
        bytes.pop();
    }
    bytes
}

/// The words of the payload, the least significant first, and then zeros without end.
fn words(bytes: &[u8]) -> impl Iterator<Item = u64> {
    let (whole, rest) = bytes.as_chunks::<8>();
    let whole = whole.iter().map(|word| u64::from_le_bytes(*word));
    whole.chain(small(rest)).chain(std::iter::repeat(0))
}

fn encode(n: &BigUint) -> Vec<u8> {
    payload(n.iter_u64_digits())
}

/// By 32-bit words, the widest that the library takes in: by bytes a check that computes with numbers of some kilobytes took a tenth longer.
fn decode(bytes: &[u8]) -> BigUint {
    // (the last word is 0 if the bytes end on a word, and the library drops it)
    let (whole, rest) = bytes.as_chunks::<4>();
    let words = whole.iter().map(|word| u32::from_le_bytes(*word));
    BigUint::new(words.chain(small(rest).map(|last| last as u32)).collect())
}

/// An operation of [`OPS`] with two arguments and the answer. Each number is written in 64-bit words, the least
/// significant first.
#[derive(Clone, Copy)]
struct Calculation {
    op: usize,
    args: [&'static [u64]; 2],
    answer: &'static [u64],
}

/// Calculations that take the library through its powers and its long division. The answers were worked out with Python's integers.
const KNOWN_ANSWERS: [Calculation; 7] = [
    Calculation {
        op: ADD,
        args: [&DIVIDEND, &[]],
        answer: &DIVIDEND,
    },
    Calculation {
        op: POW,
        args: [&BASE, &[7]],
        answer: &POWER,
    },
    Calculation {
        op: DIV,
        args: [&DIVIDEND, &DIVISOR],
        answer: &QUOTIENT,
    },
    Calculation {
        op: MOD,
        args: [&DIVIDEND, &DIVISOR],
        answer: &REMAINDER,
    },
    Calculation {
        op: AND,
        args: [&DIVIDEND, &DIVISOR],
        answer: &[
            0x0021_0467_88aa_c00d,
            0x0000_0000_0000_0000,
            0x0000_0000_000a_4040,
        ],
    },
    Calculation {
        op: OR,
        args: [&DIVISOR, &BASE],
        answer: &[
            0xdebf_ffff_fffe_fc1d,
            0x0123_4567_89ab_cdef,
            0x0000_0000_000f_4240,
        ],
    },
    // (the highest word cancels)
    Calculation {
        op: XOR,
        args: [&DIVISOR, &[0, 0x0123_4567_89ab_cdee, 0x0000_0000_000f_4240]],
        answer: &[0xdead_beef_cafe_f00d, 1],
    },
];
const DIVIDEND: [u64; 5] = [
    0x0123_4567_89ab_cdef,
    0xfedc_ba98_7654_3210,
    0x0f1e_2d3c_4b5a_6978,
    0x8796_a5b4_c3d2_e1f0,
    0x0000_0000_0bad_c0de,
];
const DIVISOR: [u64; 3] = [
    0xdead_beef_cafe_f00d,
    0x0123_4567_89ab_cdef,
    0x0000_0000_000f_4240,
];
const BASE: [u64; 2] = [0x9e37_79b9_7f4a_7c15, 0x0000_0000_0000_0003];
const QUOTIENT: [u64; 3] = [
    0xfe3e_aa99_9f20_8c08,
    0xefbc_fff6_0a0f_5eee,
    0x0000_0000_0000_00c3,
];
const REMAINDER: [u64; 3] = [
    0x9350_5a2a_b1cd_3187,
    0xa4a1_4ca7_f303_6d5c,
    0x0000_0000_000c_9cd3,
];
const POWER: [u64; 8] = [
    0x5ecb_31e4_ccd2_721d,
    0x646a_19f7_a88e_8b8c,
    0x619a_eb1b_048c_9673,
    0x5573_d0fe_51d0_9d05,
    0x1e52_58ef_bd4b_d845,
    0x1fc7_5815_819d_1e9e,
    0x5f8a_a3ab_75b6_d879,
    0x0000_0000_0000_1fb3,
];

/// Panics unless each of `known` is answered as written. A program that was compiled for one kind of processor can count
/// leading zeros wrongly on another, and the processor reports no error.
fn assert_known_answers(known: &[Calculation]) {
    for Calculation { op, args, answer } in known {
        let [a, b, answer] = [args[0], args[1], answer].map(|words| payload(words.iter().copied()));
        assert!(
            Nat.reduce(*op, &[&a, &b])
                .expect("a known answer is an operation of nat")
                == Produced::Lit(answer),
            "the native extension `nat` gave a wrong answer to a calculation whose answer is known (`{}` on numbers of \
             several machine words). Most likely this program was built for another kind of processor than this one. \
             No file that uses `nat` was checked. Run the program on the kind that it was built for, or build it with \
             a lower -Ctarget-cpu.",
            OPS[*op]
        );
    }
}

#[cfg(test)]
mod tests {
    //! The laws the kernel relies on and cannot check (`ScalarLiterals`' doc; the design note's
    //! §6.1: "property tests at build time … and only those"): the encoding is canonical and
    //! injective; `peel` and `construct` are mutually inverse and stay within the shape; `print`
    //! and `parse` are mutually inverse; the machine path and the library's path agree across the
    //! 2⁶⁴ boundary; everything is total on canonical input (no panics), but
    //! for a power or a shift that `cost` puts past every step limit.
    use super::*;

    fn two_to_the(k: u32) -> BigUint {
        BigUint::from(1u32) << k
    }

    /// A deterministic spread of naturals: every small one, the word boundaries, and big ones.
    fn corpus() -> Vec<BigUint> {
        let mut v: Vec<BigUint> = (0u32..300).map(BigUint::from).collect();
        for k in [
            7u32, 8, 15, 16, 31, 32, 63, 64, 65, 127, 128, 129, 255, 256, 1000, 4096,
        ] {
            let p = two_to_the(k);
            v.push(&p - 1u32);
            v.push(p.clone());
            v.push(&p + 1u32);
        }
        // a simple LCG walk for variety, reproducible
        let mut x = BigUint::from(0x9e37_79b9_7f4a_7c15u64);
        for _ in 0..200 {
            x = &x * 6_364_136_223_846_793_005u64 + 1_442_695_040_888_963_407u64;
            x %= two_to_the(190);
            v.push(x.clone());
        }
        v
    }

    #[test]
    fn the_encoding_is_canonical_and_injective() {
        let nat = Nat;
        let mut seen = std::collections::HashMap::new();
        for n in corpus() {
            let b = encode(&n);
            assert!(nat.is_canonical(&b), "{n}");
            assert_eq!(decode(&b), n);
            if let Some(prev) = seen.insert(b.clone(), n.clone()) {
                assert_eq!(prev, n, "two naturals, one payload");
            }
            // the machine path agrees with the library's where both apply
            if let Ok(k) = u64::try_from(&n) {
                assert_eq!(encode_u64(k), b, "{n}");
                assert_eq!(small(&b), Some(k));
            } else {
                assert_eq!(small(&b), None);
            }
        }
        assert!(encode(&BigUint::ZERO).is_empty());
        assert!(!nat.is_canonical(&[0]) && !nat.is_canonical(&[5, 0]) && nat.is_canonical(&[]));
    }

    /// The crossing by words against the library's own by bytes: at every length round the first word boundaries and at 5 KB, with zero bytes and zero words at either end and inside.
    #[test]
    fn words_cross_as_bytes_do() {
        // (the library writes zero as one byte)
        let by_bytes = |n: &BigUint| n.to_bytes_le()[..n.bits().div_ceil(8) as usize].to_vec();
        let fills: [fn(usize, usize) -> u8; 6] = [
            |_, _| 0,
            |_, _| 0xff,
            |k, _| (k * 37 + 1) as u8,
            |k, len| u8::from(k + 1 == len),
            |k, _| u8::from(k == 0),
            |k, _| if k / 8 % 2 == 0 { 0x80 } else { 0 },
        ];
        for len in (0..=41).chain(4_999..=5_009) {
            for fill in fills {
                let bytes: Vec<u8> = (0..len).map(|k| fill(k, len)).collect();
                let n = BigUint::from_bytes_le(&bytes);
                assert_eq!(decode(&bytes), n, "{len} bytes");
                assert_eq!(encode(&n), by_bytes(&n), "{len} bytes");
            }
        }
        for n in corpus() {
            assert_eq!(encode(&n), by_bytes(&n), "{n}");
        }
    }

    #[test]
    fn peel_and_construct_are_mutually_inverse_within_the_shape() {
        let nat = Nat;
        for n in corpus() {
            let b = encode(&n);
            let p = nat.peel(&b);
            assert!(
                (p.con as usize) < SHAPE.len() && p.fields.len() == SHAPE[p.con as usize].len()
            );
            if b.is_empty() {
                assert_eq!(
                    p,
                    Peeled {
                        con: ZERO,
                        fields: vec![]
                    }
                );
            } else {
                assert_eq!(p.con, SUC);
                assert_eq!(decode(&p.fields[0]), &n - 1u32, "peel {n}");
                assert!(nat.is_canonical(&p.fields[0]));
            }
            let fields: Vec<&[u8]> = p.fields.iter().map(|f| &**f).collect();
            assert_eq!(nat.construct(p.con, &fields), b, "construct ∘ peel at {n}");
            // and the other way: suc n peels back to n
            let s = nat.construct(SUC, &[&b]);
            assert!(nat.is_canonical(&s));
            assert_eq!(decode(&s), &n + 1u32);
            assert_eq!(
                nat.peel(&s),
                Peeled {
                    con: SUC,
                    fields: vec![b.clone()]
                }
            );
        }
        assert_eq!(nat.construct(ZERO, &[]), Vec::<u8>::new());
        // the word boundary exactly: 2⁶⁴ − 1 + 1 leaves the machine path
        let max = encode_u64(u64::MAX);
        let over = nat.construct(SUC, &[&max]);
        assert_eq!(decode(&over), two_to_the(64));
        assert_eq!(nat.peel(&over).fields[0], max);
    }

    #[test]
    fn print_and_parse_are_mutually_inverse_and_parse_refuses_non_numerals() {
        let nat = Nat;
        for n in corpus() {
            let b = encode(&n);
            let s = nat.print(&b);
            assert_eq!(s, n.to_string());
            assert_eq!(nat.parse(&s), Some(b.clone()), "{s}");
        }
        assert_eq!(nat.parse("007"), Some(vec![7]));
        assert_eq!(nat.parse("0"), Some(vec![]));
        for bad in [
            "", "-1", "+1", "1.0", "1e3", "0x10", "１２", "12 ", " 12", "1_000", "one",
        ] {
            assert_eq!(nat.parse(bad), None, "{bad:?}");
        }
        let big = "1".repeat(200);
        assert_eq!(nat.print(&nat.parse(&big).unwrap()), big);
    }

    #[test]
    #[should_panic(expected = "outside the shape")]
    fn construct_outside_the_shape_panics() {
        Nat.construct(2, &[]);
    }

    /// `^` against `BigUint::pow` at small exponents across the word boundary; the two bases that take
    /// any exponent; and the cost that keeps every other large power from being computed.
    #[test]
    fn power_agrees_with_an_integer_reference_and_is_charged_by_its_result() {
        let nat = Nat;
        for x in corpus().into_iter().filter(|n| n.bits() <= 130) {
            for y in [0u32, 1, 2, 3, 5, 8, 13, 31, 32, 33, 63, 64, 65] {
                let (a, b) = (encode(&x), encode_u64(u64::from(y)));
                let args: [&[u8]; 2] = [&a, &b];
                assert!(nat.cost(POW, &args) >= 1);
                let want = Produced::Lit(encode(&x.pow(y)));
                assert_eq!(nat.reduce(POW, &args).unwrap(), want, "{x} ^ {y}");
            }
        }
        let huge = encode(&two_to_the(200));
        assert_eq!(
            nat.reduce(POW, &[&[], &huge]).unwrap(),
            Produced::Lit(vec![])
        );
        assert_eq!(
            nat.reduce(POW, &[&[1], &huge]).unwrap(),
            Produced::Lit(vec![1])
        );
        // 0 ^ 0 is 1: the body's first clause
        assert_eq!(
            nat.reduce(POW, &[&[], &[]]).unwrap(),
            Produced::Lit(vec![1])
        );
        assert!(nat.cost(POW, &[&[1], &huge]) < 16);
        // past the bound on the result's size, whether or not the exponent is a machine word
        assert_eq!(nat.cost(POW, &[&[2], &huge]), u64::MAX);
        assert_eq!(nat.cost(POW, &[&[2], &encode_u64(1 << 31)]), u64::MAX);
        assert_eq!(nat.cost(POW, &[&huge, &encode_u64(1 << 23)]), u64::MAX);
        // within it, by the size of the odd part's power: against the default limit of fifty million steps, 3 ^ 32768 (at most
        // 8 KiB) is cheap and 3 ^ 500000 (at most 122 KiB) too dear
        assert!(nat.cost(POW, &[&[3], &encode_u64(1 << 15)]) < 2_000_000);
        assert!(nat.cost(POW, &[&[3], &encode_u64(500_000)]) > 50_000_000);
        // the largest admitted costs no more than u64 holds
        assert!(nat.cost(POW, &[&[3], &encode_u64(1 << 28)]) < 1 << 47);
        // a power of two is a shift: a step for each word
        assert_eq!(nat.cost(POW, &[&[2], &encode_u64(19_200)]), 2 + 300);
        assert_eq!(nat.cost(POW, &[&[0, 1], &encode_u64(2_400)]), 2 + 300);
        // the factors of two in a base are a shift too: 12 is 3 * 2 ^ 2
        assert_eq!(
            nat.cost(POW, &[&[12], &encode_u64(6_400)]),
            nat.cost(POW, &[&[3], &encode_u64(6_400)]) + 200
        );
        // up to a result of 1 MiB. Past that the whole power is charged by the square of its size: more than the default limit leaves
        assert_eq!(nat.cost(POW, &[&[2], &encode_u64(1 << 23)]), 2 + (1 << 17));
        assert!(nat.cost(POW, &[&[2], &encode_u64((1 << 23) + 1)]) > 5_000_000_000);
        assert!(nat.cost(POW, &[&[12], &encode_u64(1 << 21)]) < 2_000_000_000);
        assert!(nat.cost(POW, &[&[12], &encode_u64((1 << 21) + 1)]) > 5_000_000_000);
        // at the very bound on a result's size a power still has a price
        assert!(nat.cost(POW, &[&[3], &encode_u64(1 << 29)]) < u64::MAX);
        assert!(nat.cost(POW, &[&[10], &encode_u64(1 << 28)]) < u64::MAX);
        assert!(nat.cost(POW, &[&[2], &encode_u64((1 << 30) - 1)]) < u64::MAX);
        assert_eq!(nat.cost(POW, &[&[2], &encode_u64(1 << 30)]), u64::MAX);
        // No power is dearer than by the rule that stood before: a third of the square of the base's bits times the exponent, in words.
        for x in corpus().into_iter().filter(|n| n.bits() > 1) {
            for y in [0u64, 1, 2, 3, 31, 64, 65, 1_000, 100_000, 1 << 18] {
                let (a, b) = (encode(&x), encode_u64(y));
                let whole = x.bits() * y;
                let words = whole / 64 + 1;
                let before = match whole <= MAX_POWER_BITS {
                    true => (a.len() as u64 / 8 + 1) + (b.len() as u64 / 8 + 1) + words * words / 3,
                    false => u64::MAX,
                };
                assert!(nat.cost(POW, &[&a, &b]) <= before, "{x} ^ {y}");
            }
        }
        // a large base is charged for, even to the power 0
        assert!(nat.cost(POW, &[&huge, &[]]) >= huge.len() as u64 / 8);
    }

    #[test]
    fn a_power_past_the_bound_is_refused_before_it_is_computed() {
        let err = Nat.reduce(POW, &[&[2], &encode_u64(1 << 31)]).unwrap_err();
        assert_eq!(err.kind, ErrorKind::ResourceLimit);
        assert!(err.to_string().contains("more than 2^30 bits"), "{err}");
    }

    #[test]
    fn wrong_operation_or_arity_and_bad_payload_are_refused() {
        let one = encode_u64(1);
        let one = &one[..];
        let bad: &[u8] = &[0];
        let cases: [(usize, Vec<&[u8]>); 4] = [
            (OPS.len(), vec![one, one]),
            (ADD, vec![one]),
            (ADD, vec![one, one, one]),
            (LOG2, vec![one, one]),
        ];
        for (op, args) in cases {
            let err = Nat.reduce(op, &args).unwrap_err();
            assert_eq!(err.kind, ErrorKind::Internal, "{op} {args:?}");
        }
        let err = Nat.reduce(ADD, &[one, bad]).unwrap_err();
        assert_eq!(err.kind, ErrorKind::InvalidLiteral);
        assert_eq!(Nat.cost(ADD, &[one]), 1);
        assert_eq!(Nat.cost(OPS.len(), &[]), 1);
        assert_eq!(Nat.cost(ADD, &[one, bad]), 1);
        let err = Nat
            .reduce(SHIFT_LEFT, &[&[1], &encode_u64(1 << 30)])
            .unwrap_err();
        assert_eq!(err.kind, ErrorKind::ResourceLimit);
    }

    #[test]
    fn shifts_and_masks_agree_with_the_library_and_are_charged_by_their_operands() {
        let one = || BigUint::from(1u8);
        for k in (0..200).chain([1_000, 4_096]) {
            for y in [one() << k, (one() << k) + 1u8, (one() << k) * 3u8] {
                for bits in [0, 7, 64, 65, 199, 4_096, 5_000] {
                    for x in [
                        one() << bits,
                        (one() << bits) - 1u8,
                        (one() << bits) * 12_345u16 + 77u8,
                    ] {
                        let args = [&encode(&x)[..], &encode(&y)[..]];
                        assert_eq!(
                            Nat.reduce(DIV, &args).unwrap(),
                            Produced::Lit(encode(&(&x / &y)))
                        );
                        assert_eq!(
                            Nat.reduce(MOD, &args).unwrap(),
                            Produced::Lit(encode(&(&x % &y)))
                        );
                        let product = Produced::Lit(encode(&(&x * &y)));
                        assert_eq!(Nat.reduce(MUL, &args).unwrap(), product);
                        assert_eq!(Nat.reduce(MUL, &[args[1], args[0]]).unwrap(), product);
                    }
                }
            }
        }
        let (x, y) = (encode(&(one() << 8_000)), encode(&(one() << 4_000)));
        let beside = encode(&((one() << 4_000) + 1u8));
        for op in [DIV, MOD] {
            assert_eq!(Nat.cost(op, &[&x, &y]), 189);
            assert_eq!(Nat.cost(op, &[&x, &beside]), 7_938);
        }
        assert_eq!(Nat.cost(MUL, &[&x, &beside]), 189);
        assert_eq!(Nat.cost(MUL, &[&beside, &x]), 189);
        assert_eq!(Nat.cost(MUL, &[&beside, &beside]), 3_969);
        let wide = encode(&(one() << (1 << 22)));
        assert!(Nat.cost(MUL, &[&wide, &wide]) > 4_000_000_000);
    }

    #[test]
    fn the_known_answers_are_given() {
        assert_eq!(Nat.witness(), Vec::<u8>::new());
    }

    #[test]
    fn a_shift_is_charged_by_its_result_and_computes_no_power() {
        let (huge, k) = (encode(&two_to_the(200)), |k: u64| encode_u64(k));
        for far in [&k(100_000_000), &k(1 << 35), &k(u64::MAX), &huge] {
            assert!(Nat.cost(SHIFT_RIGHT, &[&huge, far]) < 10);
            assert_eq!(
                Nat.reduce(SHIFT_RIGHT, &[&huge, far]).unwrap(),
                Produced::Lit(vec![])
            );
            assert!(Nat.cost(SHIFT_LEFT, &[&[], far]) < 10);
            assert_eq!(
                Nat.reduce(SHIFT_LEFT, &[&[], far]).unwrap(),
                Produced::Lit(vec![])
            );
            assert!(Nat.cost(SHIFT_LEFT, &[&[1], far]) > 5_000_000_000);
        }
        assert_eq!(Nat.cost(SHIFT_LEFT, &[&[1], &k(6_399)]), 101);
        assert!(Nat.cost(SHIFT_LEFT, &[&[1], &k((1 << 23) - 1)]) < 1 << 18);
        assert!(Nat.cost(SHIFT_LEFT, &[&[1], &k(1 << 23)]) > 5_000_000_000);
        assert_eq!(Nat.cost(SHIFT_LEFT, &[&[1], &k(1 << 30)]), u64::MAX);
    }

    #[test]
    #[should_panic(
        expected = "gave a wrong answer to a calculation whose answer is known (`Prim.Native.Nat.◌/◌` on numbers"
    )]
    fn a_wrong_answer_to_a_known_calculation_panics_in_words() {
        let planted = Calculation {
            answer: &REMAINDER,
            ..KNOWN_ANSWERS[2]
        };
        assert_known_answers(&[planted]);
    }

    /// `reduce` against a plain `BigUint` reference across the corpus (thinned to keep the pairs
    /// affordable) and the seam at 64 bits — the overflow points of `checked_add`/`checked_mul`, 2³²,
    /// 2⁶³, 2⁶⁴±1 —, every output canonical, `cost` ≥ 1. That is the library against itself, so this does not test
    /// its arithmetic: `tests/nat_second_oracle` does, against an oracle that shares nothing with it.
    #[test]
    fn reduce_agrees_with_an_integer_reference_across_the_word_boundary() {
        let nat = Nat;
        let mut c: Vec<BigUint> = corpus();
        // thin it to keep pairs ~ manageable: all < 70, boundaries, some LCG
        c.retain(|n| {
            *n < 70u32.into()
                || n.bits() > 6
                    && (n.bits() % 7 == 1
                        || n.count_ones() == 1
                        || (n + 1u32).count_ones() == 1
                        || (n - 1u32).count_ones() == 1)
        });
        let extra = [
            u64::MAX,
            u64::MAX - 1,
            1u64 << 63,
            (1u64 << 32),
            (1u64 << 32) + 1,
            (1u64 << 32) - 1,
            3,
            0,
        ];
        for e in extra {
            c.push(BigUint::from(e));
        }
        c.push(two_to_the(64));
        c.push(two_to_the(64) + 1u32);
        eprintln!("{} values, {} pairs", c.len(), c.len() * c.len());
        let mut n_checked = 0u64;
        for x in &c {
            for y in &c {
                let (a, b) = (encode(x), encode(y));
                let args: [&[u8]; 2] = [&a, &b];
                // (the others have tests of their own, here and in `tests/nat_second_oracle`)
                for op in (0..SHIFT_LEFT).filter(|op| *op != POW) {
                    assert!(nat.cost(op, &args) >= 1);
                    let got = nat.reduce(op, &args).unwrap();
                    let want = match op {
                        ADD => Produced::Lit(encode(&(x + y))),
                        MUL => Produced::Lit(encode(&(x * y))),
                        MONUS => Produced::Lit(if x > y { encode(&(x - y)) } else { vec![] }),
                        DIV | MOD if b.is_empty() => {
                            Produced::Lit(if op == DIV { vec![] } else { a.clone() })
                        }
                        DIV | MOD => {
                            let (q, r) = (x / y, x % y);
                            Produced::Lit(encode(if op == DIV { &q } else { &r }))
                        }
                        COMPARE => Produced::Con(if x < y {
                            0
                        } else if x == y {
                            1
                        } else {
                            2
                        }),
                        MIN => Produced::Lit(encode(x.min(y))),
                        MAX => Produced::Lit(encode(x.max(y))),
                        AND => Produced::Lit(encode(&(x & y))),
                        OR => Produced::Lit(encode(&(x | y))),
                        XOR => Produced::Lit(encode(&(x ^ y))),
                        _ => unreachable!(),
                    };
                    assert_eq!(got, want, "op {op} on {x} {y}");
                    match &got {
                        Produced::Lit(v) => assert!(nat.is_canonical(v), "op {op} on {x} {y}"),
                        Produced::Con(i) => assert!(*i < 3),
                    }
                    n_checked += 1;
                }
            }
        }
        eprintln!("{n_checked} reduce calls checked");
    }
}
