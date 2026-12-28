#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks library/unproved/num_bigint, the natural numbers of the crate num-bigint. It builds the standard library, the
# crate and a program from their sources. The program computes with random numbers and prints each result, and Python,
# which has whole numbers of any size, computes them again. The program's allocator is library/unproved/mimalloc.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
library=$(realpath -s "$(dirname "$0")/../../library")
mkdir -p "$1"
cd "$1"

cat > app.rt <<'END'
#![dialect(Rust)]

use num_bigint::BigUint;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

/// A number with up to `most` digits of 64 bits, many of them at the ends of their range.
fn number(seed: &mut u64, most: u64) -> BigUint {
    let len = next(seed) % (most + 1);
    let kind = next(seed) % 4;
    let mut all = BigUint::ZERO;
    for _ in 0..len {
        let noise = next(seed);
        let digit = match kind {
            0 => noise,
            1 => [0, u64::MAX, 1, 1 << 63][(noise >> 9) as usize % 4],
            2 => u64::MAX,
            _ => if noise >> 60 == 0 { noise } else { 0 },
        };
        all = (all << 64) + digit;
    }
    all >> (next(seed) % 64)
}

fn both(a: &BigUint, b: &BigUint, small: u64) {
    println!("numbers {a:x} {b:x} {small}");
    println!("add {:x} {:x}", a + b, a + small);
    let (more, less) = if a < b { (b, a) } else { (a, b) };
    println!("sub {:x} {:x}", more - less, (more + small) - small);
    println!("mul {:x} {:x} {:x}", a * b, a * a, a * small);
    if *b != BigUint::ZERO {
        println!("div {:x} {:x}", a / b, a % b);
        let product = a * b;
        println!("exact {:x} {:x}", &product / b, (product + b - 1u32) / b);
    }
    if small != 0 {
        println!("small {:x} {:x} {:x}", a / small, a % small, a % (small as u32 | 1));
    }
    println!("bits {:x} {:x} {:x}", a & b, a | b, a ^ b);
    println!("shift {:x} {:x} {:x}", a << (small % 200), a >> (small % 200), a >> 64);
    println!("count {} {} {:?}", a.bits(), a.count_ones(), a.trailing_zeros());
}

fn text(a: &BigUint) {
    let ten = a.to_string();
    println!("text {a:x} {ten} {} {}", a.to_str_radix(7), a.to_str_radix(32));
    let back = [
        ten.parse::<BigUint>().unwrap(),
        BigUint::parse_bytes(ten.as_bytes(), 10).unwrap(),
        BigUint::parse_bytes(a.to_str_radix(7).as_bytes(), 7).unwrap(),
        BigUint::parse_bytes(a.to_str_radix(32).as_bytes(), 32).unwrap(),
        BigUint::from_bytes_le(&a.to_bytes_le()),
        BigUint::new(a.iter_u64_digits().flat_map(|digit| [digit as u32, (digit >> 32) as u32]).collect()),
    ];
    for number in back.iter() {
        assert!(number == a, "{a} came back as {number}");
    }
}

fn main() {
    let mut seed = 0x9e37_79b9_7f4a_7c15;
    for round in 0..600 {
        // The last ones are long enough for each way to multiply, and to write in base ten.
        let most = if round < 400 { 6 } else if round < 560 { 40 } else { 300 };
        let (a, b) = (number(&mut seed, most), number(&mut seed, most));
        let small = next(&mut seed) >> (next(&mut seed) % 64);
        both(&a, &b, small);
        text(&a);
    }
    for _ in 0..60 {
        let base = number(&mut seed, 3);
        let exponent = (next(&mut seed) % 40) as u32;
        println!("pow {base:x} {exponent} {:x}", base.pow(exponent));
    }

    for text in ["", "+", "++1", "_1", "-1", "1a", " 1"] {
        assert!(text.parse::<BigUint>().is_err(), "{text:?} was read as a number");
    }
    assert!("+1_000".parse() == Ok(BigUint::from(1000u32)));
    let max = BigUint::from(u64::MAX);
    assert!(u64::try_from(&max) == Ok(u64::MAX) && u32::try_from(&max).is_err() && u64::try_from(&(&max + 1u8)).is_err());
    assert!(u128::try_from(&(&max << 64)) == Ok(u128::from(u64::MAX) << 64));
    assert!(BigUint::from(7u8).to_u32_digits() == [7] && max.to_u32_digits() == [u32::MAX, u32::MAX]);
    assert!((&max + 1u8).to_u32_digits() == [0, 0, 1] && BigUint::ZERO.to_u32_digits().is_empty());
    assert!(BigUint::ZERO.to_bytes_le() == [0] && BigUint::ZERO.to_u64_digits().is_empty());
    println!("end");
}
END

cat > check.py <<'END'
import sys

sys.set_int_max_str_digits(0)
seen = {}


def based(number, base):
    digits = ""
    while number:
        number, digit = divmod(number, base)
        digits = "0123456789abcdefghijklmnopqrstuvwxyz"[digit] + digits
    return digits or "0"


def expected(what, a, b, small):
    by = small % 200
    return {
        "add": lambda: [a + b, a + small],
        "sub": lambda: [abs(a - b), max(a, b)],
        "mul": lambda: [a * b, a * a, a * small],
        "div": lambda: [a // b, a % b],
        "exact": lambda: [a, a],
        "small": lambda: [a // small, a % small, a % (small & 0xffffffff | 1)],
        "bits": lambda: [a & b, a | b, a ^ b],
        "shift": lambda: [a << by, a >> by, a >> 64],
    }[what]()


a = b = small = 0
for line in open(sys.argv[1]):
    what, *rest = line.split()
    seen[what] = seen.get(what, 0) + 1
    if what == "numbers":
        a, b, small = int(rest[0], 16), int(rest[1], 16), int(rest[2])
        right = True
    elif what == "count":
        zeros = f"Some({(a & -a).bit_length() - 1})" if a else "None"
        right = rest == [str(a.bit_length()), str(bin(a).count("1")), zeros]
    elif what == "text":
        right = rest[1:] == [based(int(rest[0], 16), base) for base in (10, 7, 32)]
    elif what == "pow":
        right = int(rest[2], 16) == int(rest[0], 16) ** int(rest[1])
    elif what == "end":
        right = True
    else:
        right = rest == [f"{number:x}" for number in expected(what, a, b, small)]
    if not right:
        sys.exit(f"{what} is wrong for a = {a:#x}, b = {b:#x}, {small}: {line[:2000]}")
least = {"numbers": 600, "add": 600, "sub": 600, "mul": 600, "div": 400, "exact": 400, "small": 500, "bits": 600,
         "shift": 600, "count": 600, "text": 600, "pow": 60, "end": 1}
if any(seen.get(what, 0) < number for what, number in least.items()):
    sys.exit(f"the program printed too little: {seen}")
END

"$rattle" build --unproved --baseline --library-crates core,os,access,heap,global,alloc,std \
    --crate-name app --output app \
    core="$library/core/src/lib.rt" os="$library/os/src/lib.rt,core" access="$library/access/src/lib.rt,core,os" \
    heap="$library/heap/src/lib.rt,core,access,os" global="$library/global/src/lib.rt,core" \
    alloc="$library/alloc/src/lib.rt,core,global" std="$library/std/src/lib.rt,core,access,alloc,global,heap,os" \
    mimalloc="$library/unproved/mimalloc/src/lib.rt,core,std" \
    num_bigint="$library/unproved/num_bigint/src/lib.rt,core,std" app=app.rt,core,std,mimalloc,num_bigint
./app > output
python3 check.py output
