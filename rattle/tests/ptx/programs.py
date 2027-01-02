#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Runs the kernels of programs/lib.rt on an NVIDIA GPU, and compares each result with one that Python computes.

    programs.py PROGRAMS.ptx [--time]

PROGRAMS.ptx is what `emit_ptx` wrote. `--time` also prints how long larger launches take. No time fails the test.
"""

from __future__ import annotations

import array
import ctypes as C
import hashlib
import itertools
import os
import random
import struct
import sys
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from run import Gpu, LONGEST_LAUNCH, check  # noqa: E402

# Follows what a kernel may write to, and has to be there after it.
GUARD = b"\xa5" * 64
LENGTHS = [0, 1, 2, 3, 127, 128, 129, 1000, 4096, 100_003]


def launch(gpu: Gpu, kernel: str, arguments: list, blocks: tuple, threads: tuple, shared: int = 0) -> None:
    """As `Gpu.launch`, with blocks and threads along x and y. A launch of no blocks does nothing."""
    if 0 in blocks:
        return
    function = C.c_void_p()
    gpu.call("cuModuleGetFunction", C.byref(function), gpu.module, kernel.encode())
    pointers = (C.c_void_p * len(arguments))(*[C.addressof(argument) for argument in arguments])
    gpu.call("cuLaunchKernel", function, *blocks, 1, *threads, 1, shared, None, pointers, None)
    end = time.monotonic() + LONGEST_LAUNCH
    # CUDA_ERROR_NOT_READY.
    while gpu.driver.cuStreamQuery(None) == 600:
        if time.monotonic() > end:
            # The driver would wait for the kernel when this process ends, unless it ends at once.
            threading.Timer(0.2, os._exit, [1]).start()
            raise RuntimeError(f"the launch hasn't ended after {LONGEST_LAUNCH} s")
    gpu.call("cuCtxSynchronize")


def over(count: int, size: int) -> int:
    """How many blocks of a size cover so many threads."""
    return (count + size - 1) // size


def guarded(gpu: Gpu, data: bytes) -> C.c_uint64:
    return gpu.buffer(len(data) + len(GUARD), data + GUARD)


def round_constants() -> list:
    """The first 32 bits after the point of the cube roots of the first 64 primes."""
    primes = [n for n in range(2, 312) if all(n % d for d in range(2, n))]
    roots = []
    for prime in primes:
        root = round(prime ** (1 / 3) * 2**32)
        while root**3 > prime << 96:
            root -= 1
        while (root + 1) ** 3 <= prime << 96:
            root += 1
        roots.append(root % 2**32)
    return roots


def sha256(gpu: Gpu, messages: list) -> bytes:
    starts, chunks = [0], []
    for message in messages:
        padded = message + b"\x80" + bytes(-(len(message) + 9) % 64) + struct.pack(">Q", 8 * len(message))
        chunks.append(padded)
        starts.append(starts[-1] + len(padded) // 64)
    count = len(messages)
    out = guarded(gpu, bytes(32 * count))
    arguments = [guarded(gpu, b"".join(chunks)), guarded(gpu, struct.pack(f"<{count + 1}I", *starts))]
    arguments += [guarded(gpu, struct.pack("<64I", *round_constants())), out]
    launch(gpu, "sha256", [*arguments, C.c_uint32(count)], (over(count, 128), 1), (128, 1))
    result = gpu.read(out, 32 * count + len(GUARD))
    for buffer in arguments:
        gpu.free(buffer)
    return result


def check_sha256(gpu: Gpu, random_numbers: random.Random, failures: list) -> int:
    messages = [random_numbers.randbytes(length) for length in range(300)]
    messages += [b"abc", b"a" * 10_000]
    # The hash is of big-endian numbers, and a GPU's are little-endian.
    hashes = b"".join(hashlib.sha256(message).digest() for message in messages)
    expected = struct.pack(f"<{8 * len(messages)}I", *struct.unpack(f">{8 * len(messages)}I", hashes))
    check("sha256", expected + GUARD, sha256(gpu, messages), failures)
    return len(messages)


def life(gpu: Gpu, cells: bytes, width: int, height: int, generations: int) -> bytes:
    now, after = guarded(gpu, cells), guarded(gpu, bytes(len(cells)))
    size = [C.c_uint32(width), C.c_uint32(height)]
    for _ in range(generations):
        launch(gpu, "life", [now, after, *size], (over(width, 16), over(height, 8)), (16, 8))
        now, after = after, now
    result = gpu.read(now, len(cells) + len(GUARD))
    gpu.free(now)
    gpu.free(after)
    return result


def check_life(gpu: Gpu, random_numbers: random.Random, failures: list) -> int:
    compared = 0
    for width, height in [(1, 1), (3, 5), (16, 8), (61, 37), (130, 9)]:
        cells = bytes(random_numbers.randrange(2) for _ in range(width * height))
        expected = cells
        for _ in range(20):
            before = expected
            around = [
                sum(
                    before[(y + down) % height * width + (x + right) % width]
                    for down in (-1, 0, 1)
                    for right in (-1, 0, 1)
                    if down or right
                )
                for y in range(height)
                for x in range(width)
            ]
            expected = bytes(n == 3 or (n == 2 and cell == 1) for cell, n in zip(before, around))
        check(f"life of {width} by {height}", expected + GUARD, life(gpu, cells, width, height, 20), failures)
        compared += len(cells)
    return compared


def sort(gpu: Gpu, data: bytes) -> bytes:
    count = len(data) // 4
    values = guarded(gpu, data)
    half = 1
    while half < count:
        # A pair whose first number is past the end has no thread, and the last group may lack its second half.
        threads = over(count, 2 * half) * half
        step = half
        while step:
            arguments = [values, C.c_uint32(count), C.c_uint32(step), C.c_bool(step == half)]
            launch(gpu, "sort_step", arguments, (over(threads, 256), 1), (256, 1))
            step //= 2
        half *= 2
    result = gpu.read(values, len(data) + len(GUARD))
    gpu.free(values)
    return result


def check_sort(gpu: Gpu, random_numbers: random.Random, failures: list) -> int:
    for count in LENGTHS:
        values = [random_numbers.randrange(-(2**31), 2**31) for _ in range(count)]
        # Equal numbers, and the least and greatest.
        values[: count // 4] = [random_numbers.choice([-(2**31), -1, 0, 1, 2**31 - 1]) for _ in range(count // 4)]
        expected = struct.pack(f"<{count}i", *sorted(values))
        check(f"sort of {count}", expected + GUARD, sort(gpu, struct.pack(f"<{count}i", *values)), failures)
    return sum(LENGTHS)


def prefix_sums(gpu: Gpu, values: C.c_uint64, count: int) -> C.c_uint64:
    blocks = over(count, 128)
    sums, totals = guarded(gpu, bytes(8 * count)), guarded(gpu, bytes(8 * blocks))
    launch(gpu, "sum_blocks", [values, sums, totals, C.c_uint32(count)], (blocks, 1), (128, 1), 2 * 8 * 128)
    if blocks > 1:
        before = prefix_sums(gpu, totals, blocks)
        launch(gpu, "add_totals", [sums, before, C.c_uint32(count)], (blocks, 1), (128, 1))
        gpu.free(before)
    gpu.free(totals)
    return sums


def check_prefix_sums(gpu: Gpu, random_numbers: random.Random, failures: list) -> int:
    for count in LENGTHS:
        values = [random_numbers.getrandbits(64) for _ in range(count)]
        given = guarded(gpu, struct.pack(f"<{count}Q", *values))
        result = prefix_sums(gpu, given, count)
        got = gpu.read(result, 8 * count + len(GUARD))
        gpu.free(given)
        gpu.free(result)
        expected = struct.pack(f"<{count}Q", *(x % 2**64 for x in itertools.accumulate(values)))
        check(f"prefix sums of {count}", expected + GUARD, got, failures)
    return sum(LENGTHS)


def matmul(gpu: Gpu, a: bytes, b: bytes, n: int) -> bytes:
    out = guarded(gpu, bytes(4 * n * n))
    left, right = guarded(gpu, a), guarded(gpu, b)
    arguments = [left, right, out, C.c_uint32(n)]
    launch(gpu, "matmul", arguments, (n // 64, n // 64), (16, 16), 8192)
    result = gpu.read(out, 4 * n * n + len(GUARD))
    gpu.free(left)
    gpu.free(right)
    gpu.free(out)
    return result


def check_matmul(gpu: Gpu, random_numbers: random.Random, failures: list) -> int:
    n = 192
    # Integers so small that every sum is exact as an f32.
    a, b = ([[random_numbers.randrange(-99, 100) for _ in range(n)] for _ in range(n)] for _ in range(2))
    columns = list(zip(*b))
    product = [sum(map(int.__mul__, row, column)) for row in a for column in columns]
    given = [array.array("f", itertools.chain(*matrix)).tobytes() for matrix in (a, b)]
    check("matmul", array.array("f", product).tobytes() + GUARD, matmul(gpu, *given, n), failures)
    return n * n


def print_times(gpu: Gpu, random_numbers: random.Random) -> None:
    """The best of some rounds. Each has the copies to and from the GPU in it, as a program would."""
    n, count = 2048, 1 << 22
    matrix = array.array("f", (random_numbers.random() for _ in range(n * n))).tobytes()
    data = random_numbers.randbytes(8 * count)
    messages = [data[at : at + 1000] for at in range(0, 1000 * 16_384, 1000)]
    field = bytes(byte & 1 for byte in data[: n * n])

    def prefix_sums_timed() -> None:
        given = guarded(gpu, data)
        result = prefix_sums(gpu, given, count)
        gpu.read(result, 8 * count)
        gpu.free(given)
        gpu.free(result)

    runs = {
        f"sha256 of {len(messages)} messages of 1000 bytes": lambda: sha256(gpu, messages),
        f"100 generations of life, {n} by {n}": lambda: life(gpu, field, n, n, 100),
        f"sort of {count} numbers": lambda: sort(gpu, data[: 4 * count]),
        f"prefix sums of {count} numbers": prefix_sums_timed,
        f"matmul of {n} by {n}": lambda: matmul(gpu, matrix, matrix, n),
    }
    for name, run in runs.items():
        times = []
        for _ in range(5):
            start = time.perf_counter()
            run()
            times.append(time.perf_counter() - start)
        print(f"{1e3 * min(times):9.2f} ms  {name}")


def main() -> int:
    arguments = [word for word in sys.argv[1:] if word != "--time"]
    if len(arguments) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    gpu = Gpu(Path(arguments[0]).read_bytes() + b"\0")
    random_numbers = random.Random(2026)
    failures: list = []
    compared = 0
    for program in (check_sha256, check_life, check_sort, check_prefix_sums, check_matmul):
        compared += program(gpu, random_numbers, failures)
    for failure in failures:
        print(failure)
    print(f"{gpu.name}: 5 programs, {compared} results, {len(failures)} kinds of difference")
    if "--time" in sys.argv:
        print_times(gpu, random_numbers)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
