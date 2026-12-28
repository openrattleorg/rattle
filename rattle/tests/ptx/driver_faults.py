#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Says which known faults of NVIDIA's compiler this machine's driver has: driver_faults.py DRIVER.ptx

DRIVER.ptx is what `emit_ptx` makes of driver/lib.rt. The driver compiles PTX when it loads it, and each of these
kernels gives a wrong result only when the driver optimizes. So a fault here doesn't fail the test, but a wrong result
without the optimizer does.
"""

import ctypes as C
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from random_kernels import launch, load_unoptimized  # noqa: E402
from run import Gpu  # noqa: E402

NAN = 0x7FC00000
# A kernel, its argument and the right result.
CASES = [("compare_with_nan", NAN, 2), ("square_of_odd", 4, 1)]


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    ptx = Path(sys.argv[1]).read_bytes() + b"\0"
    gpu = Gpu(ptx)

    def results() -> list:
        found = []
        for kernel, argument, _ in CASES:
            out = gpu.buffer(4)
            launch(gpu, kernel, [C.c_uint32(argument), out], 1)
            found += struct.unpack("<I", gpu.read(out, 4))
        return found

    optimized = results()
    load_unoptimized(gpu, ptx)
    failed = 0
    for (kernel, _, want), with_it, without in zip(CASES, optimized, results()):
        if without != want:
            failed = 1
            print(f"{kernel}: {without} without the driver's optimizer, and not {want}")
        elif with_it != want:
            print(f"{kernel}: the driver's optimizer still makes {with_it} of {want}, a known fault")
        else:
            print(f"{kernel}: right, so this driver no longer has the fault")
    return failed


if __name__ == "__main__":
    sys.exit(main())
