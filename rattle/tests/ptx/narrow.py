#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Compare kernels/narrow.rt with a CPU reference. Run python3 narrow.py NARROW.ptx on sm_80 or newer."""

from __future__ import annotations

import math
import random
import struct
import sys
from pathlib import Path

from run import THREADS, Gpu, f32


def single(bits: int) -> float:
    return struct.unpack("<f", struct.pack("<I", bits))[0]


def widen(bits: int, bf16: bool) -> float:
    if bf16:
        return single(bits << 16)
    return struct.unpack("<e", struct.pack("<H", bits))[0]


def narrow(value: float, bf16: bool) -> int:
    # First round the operation to f32, then convert to the destination format.
    if math.isnan(value):
        return 0x7FFF
    word = f32(value)
    if bf16:
        bits = struct.unpack("<I", word)[0]
        # At a tie, add the extra one only if the retained low bit is odd.
        return (bits + 0x7FFF + ((bits >> 16) & 1)) >> 16
    try:
        return struct.unpack("<H", struct.pack("<e", struct.unpack("<f", word)[0]))[0]
    except OverflowError:
        return 0xFC00 if value < 0 else 0x7C00


def quotient(x: float, y: float) -> float:
    if y != 0:
        return x / y
    if x == 0 or math.isnan(x):
        return math.nan
    return math.copysign(math.inf, x) * math.copysign(1, y)


def special_values(bf16: bool) -> list[int]:
    infinity = 0x7F80 if bf16 else 0x7C00
    normal = 0x80 if bf16 else 0x400
    edges = [0, 1, normal - 1, normal, infinity - 1, infinity, infinity + 1, 0x7FFF]
    edges += [x | 0x8000 for x in edges]
    return edges


def fused(x: float, y: float, z: float, bf16: bool) -> int:
    """One rounding of x*y+z. Even binary64 can lose an addend that breaks a tie."""
    # With a zero product or a nonfinite operand there are no significant bits to round.
    if x == 0 or y == 0 or not (math.isfinite(x) and math.isfinite(y) and math.isfinite(z)):
        return narrow(x * y + z, bf16)

    # Count in units of the least subnormal, then in their squares for the exact product and sum.
    fraction, shift, infinity = (7, 133, 0x7F80) if bf16 else (10, 24, 0x7C00)
    a, b, c = (int(math.ldexp(v, shift)) for v in (x, y, z))
    total = a * b + (c << shift)
    magnitude = abs(total)
    # The exponent above the subnormal range gives the extra low bits to discard.
    extra = max(0, magnitude.bit_length() - 1 - shift - fraction)
    step = 1 << (shift + extra)
    kept, remainder = divmod(magnitude, step)
    if 2 * remainder > step or (2 * remainder == step and kept & 1):
        kept += 1
    # The implicit leading bit contributes one to the biased exponent, including a carry at a boundary.
    bits = min(infinity, (extra << fraction) + kept)
    return bits | (0x8000 if total < 0 else 0)


def native_arithmetic(gpu: Gpu, bf16: bool) -> int:
    kernel = "native_bf16" if bf16 else "native_f16"
    rng = random.Random(1972)
    edges = special_values(bf16)
    triples = [(a, b, c) for a in edges for b in edges for c in edges]
    one = 0x3F80 if bf16 else 0x3C00
    # Cancellation after a rounded product, and a halfway product nudged by the least subnormal.
    one_and_half = 0x3FC0 if bf16 else 0x3E00
    for i in range(1, 128, 2):
        triples.append((one + i, one - 2 * i, one | 0x8000))
        triples.append((one + i, one_and_half, 0x8001))
    triples += [(a, rng.getrandbits(16), rng.getrandbits(16)) for a in range(1 << 16)]
    data = b"".join(struct.pack("<HHH", *row) for row in triples)
    size = 8 * len(triples)
    out = gpu.buffer(size)
    gpu.launch(kernel, [gpu.buffer(len(data), data), out], len(triples) // THREADS, THREADS)
    for row, got in zip(triples, struct.iter_unpack("<4H", gpu.read(out, size))):
        x, y, z = (widen(bits, bf16) for bits in row)
        expected = (fused(x, 1, y, bf16), fused(x, 1, -y, bf16), fused(x, y, -0.0, bf16), fused(x, y, z, bf16))
        if got != expected:
            raise ValueError(f"{kernel}, add/sub/mul/fma for {row}: CPU {expected}, GPU {got}")
    return 4 * len(triples)


def narrow_floats(gpu: Gpu, bf16: bool) -> int:
    kernel = "of_bf16" if bf16 else "of_f16"
    rng = random.Random(1445)
    # Every encoding as the left operand. Include pairs of special values and both parities of halfway cases.
    edges = special_values(bf16)
    pairs = [(a, b) for a in edges for b in edges]
    pairs += [(a, rng.getrandbits(16)) for a in range(1 << 16)]
    if bf16:
        ties = [0x3F808000, 0x3F818000, 0x00008000, 0x7F7F8000]
    else:
        ties = [0x3F801000, 0x3F803000, 0x33000000, 0x477FF000]
    words = [0, 0x7F800000, 0x7F800001, 0x7FC00000]
    words += [x + offset for x in ties for offset in (-1, 0, 1)]
    words += [x | 0x80000000 for x in words]
    words += [rng.getrandbits(32) for _ in range(len(pairs) - len(words))]
    data = b"".join(struct.pack("<HH", a, b) for a, b in pairs)
    floats = struct.pack(f"<{len(words)}I", *words)
    size = 13 * 4 * len(pairs)
    out = gpu.buffer(size)
    args = [gpu.buffer(len(data), data), gpu.buffer(len(floats), floats), out]
    gpu.launch(kernel, args, len(pairs) // THREADS, THREADS)
    results = struct.iter_unpack("<13I", gpu.read(out, size))
    for (a, b), word, got in zip(pairs, words, results):
        x, y = widen(a, bf16), widen(b, bf16)
        if bf16:
            wide = a << 16
        else:
            wide = 0x7FFFFFFF if math.isnan(x) else struct.unpack("<I", f32(x))[0]
        values = (x, single(word), x + y, x - y, x * y, quotient(x, y))
        expected = (wide, *(narrow(v, bf16) for v in values), x == y, x != y, x < y, x <= y, x > y, x >= y)
        if got != expected:
            i = next(i for i in range(13) if got[i] != expected[i])
            raise ValueError(
                f"{kernel}, result {i} for {a:#06x}, {b:#06x}, {word:#010x}: CPU {expected[i]:#x}, GPU {got[i]:#x}"
            )
    return 13 * len(pairs)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    gpu = Gpu(Path(sys.argv[1]).read_bytes() + b"\0")
    for bf16 in (False, True):
        ty = "bf16" if bf16 else "f16"
        print(f"{gpu.name}: {ty}: {narrow_floats(gpu, bf16)} results match")
        print(f"{gpu.name}: native {ty}: {native_arithmetic(gpu, bf16)} results match")
