# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Bit-exact co-simulation harness between the Lean `ptx-cosim` model and CUDA GPUs.

Standard library only (loads `nvcuda.dll` on Windows or `libcuda.so.1` on Linux via ctypes).
Supports `--lean-only` (for CPU-only CI) and `--require-gpu` (fails instead of skipping when
no CUDA driver or device is present).
"""

from __future__ import annotations

import argparse
import ctypes
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Optional

CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MAJOR = 75
CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MINOR = 76
CU_JIT_INFO_LOG_BUFFER = 3
CU_JIT_INFO_LOG_BUFFER_SIZE_BYTES = 4
CU_JIT_ERROR_LOG_BUFFER = 5
CU_JIT_ERROR_LOG_BUFFER_SIZE_BYTES = 6

SENTINEL_BITS = 0xC479D000  # -999.25f32 (exact, non-NaN sentinel)


@dataclass(frozen=True)
class TestCase:
    name: str
    grid_x: int
    block_x: int
    count: int
    a_bits: list[int]
    b_bits: list[int]
    out_init_bits: list[int]
    expected_bits: Optional[list[int]] = None


@dataclass(frozen=True)
class ReduceCase:
    name: str
    block_x: int
    in_bits: list[int]
    expected_phases: int
    expected_bits: Optional[int] = None


def f32_to_bits(value: float) -> int:
    return struct.unpack("<I", struct.pack("<f", value))[0]


def bits_to_hex(bits: int) -> str:
    return f"{bits & 0xFFFFFFFF:08x}"


def emit_reduce_ptx(version: str, target: str) -> str:
    return f""".version {version}
.target {target}
.address_size 64

.visible .entry reduce_sum(
    .param .u64 param_in,
    .param .u64 param_out
)
{{
    .shared .align 4 .f32 sdata[1024];
    .reg .pred  %p<2>;
    .reg .u32   %r<8>;
    .reg .u64   %rd<6>;
    .reg .f32   %f<4>;

    mov.u32             %r0, %tid.x;
    mov.u32             %r1, %ntid.x;
    ld.param.u64        %rd0, [param_in];
    ld.param.u64        %rd1, [param_out];
    cvta.to.global.u64  %rd2, %rd0;
    cvta.to.global.u64  %rd3, %rd1;

    mul.wide.u32        %rd4, %r0, 4;
    add.u64             %rd5, %rd2, %rd4;
    ld.global.f32       %f0, [%rd5];

    mov.u32             %r2, sdata;
    shl.b32             %r3, %r0, 2;
    add.u32             %r4, %r2, %r3;
    st.shared.f32       [%r4], %f0;

    bar.sync            0;

    shr.u32             %r5, %r1, 1;
    setp.lt.u32         %p0, %r5, 1;
    @%p0 bra            write_out;

loop:
    setp.ge.u32         %p0, %r0, %r5;
    @%p0 bra            sync_step;
    add.u32             %r6, %r0, %r5;
    shl.b32             %r6, %r6, 2;
    add.u32             %r7, %r2, %r6;
    ld.shared.f32       %f0, [%r4];
    ld.shared.f32       %f1, [%r7];
    add.rn.f32          %f2, %f0, %f1;
    st.shared.f32       [%r4], %f2;

sync_step:
    bar.sync            0;
    shr.u32             %r5, %r5, 1;
    setp.ge.u32         %p0, %r5, 1;
    @%p0 bra            loop;

write_out:
    setp.ge.u32         %p0, %r0, 1;
    @%p0 bra            done;
    ld.shared.f32       %f0, [%r2];
    st.global.f32       [%rd3], %f0;

done:
    ret;
}}
"""


def emit_vector_add_ptx(version: str, target: str) -> str:
    return f""".version {version}
.target {target}
.address_size 64

.visible .entry vector_add(
    .param .u64 param_a,
    .param .u64 param_b,
    .param .u64 param_out,
    .param .u32 param_n
)
{{
    .reg .pred  %p<2>;
    .reg .u32   %r<6>;
    .reg .u64   %rd<10>;
    .reg .f32   %f<4>;

    mov.u32             %r0, %ctaid.x;
    mov.u32             %r1, %ntid.x;
    mov.u32             %r2, %tid.x;
    mad.lo.u32          %r3, %r0, %r1, %r2;

    ld.param.u32        %r4, [param_n];
    setp.ge.u32         %p0, %r3, %r4;
    @%p0 bra            done;

    ld.param.u64        %rd0, [param_a];
    ld.param.u64        %rd1, [param_b];
    ld.param.u64        %rd2, [param_out];
    cvta.to.global.u64  %rd3, %rd0;
    cvta.to.global.u64  %rd4, %rd1;
    cvta.to.global.u64  %rd5, %rd2;

    mul.wide.u32        %rd6, %r3, 4;
    add.u64             %rd7, %rd3, %rd6;
    add.u64             %rd8, %rd4, %rd6;
    add.u64             %rd9, %rd5, %rd6;

    ld.global.f32       %f0, [%rd7];
    ld.global.f32       %f1, [%rd8];
    add.rn.f32          %f2, %f0, %f1;
    st.global.f32       [%rd9], %f2;

done:
    ret;
}}
"""


def build_test_matrix() -> list[TestCase]:
    cases: list[TestCase] = []

    # 1. Empty launch (count=0, sentinel-only output buffer untouched).
    cases.append(
        TestCase(
            name="empty_count0_grid1_block4",
            grid_x=1,
            block_x=4,
            count=0,
            a_bits=[],
            b_bits=[],
            out_init_bits=[0xBF800000, 0xC0200000, SENTINEL_BITS, SENTINEL_BITS],
            expected_bits=[0xBF800000, 0xC0200000, SENTINEL_BITS, SENTINEL_BITS],
        )
    )

    # 2. Single element inside a full 32-thread warp (31 OOB threads).
    cases.append(
        TestCase(
            name="single_elem_warp32",
            grid_x=1,
            block_x=32,
            count=1,
            a_bits=[f32_to_bits(1.5)],
            b_bits=[f32_to_bits(2.75)],
            out_init_bits=[0, SENTINEL_BITS, SENTINEL_BITS],
            expected_bits=[f32_to_bits(4.25), SENTINEL_BITS, SENTINEL_BITS],
        )
    )

    # 3. Matches PR #888 Tests.lean: [1,2,3] + [4,5,6] = [5,7,9].
    cases.append(
        TestCase(
            name="pr888_count3_grid1_block4",
            grid_x=1,
            block_x=4,
            count=3,
            a_bits=[f32_to_bits(x) for x in [1.0, 2.0, 3.0]],
            b_bits=[f32_to_bits(x) for x in [4.0, 5.0, 6.0]],
            out_init_bits=[0, 0, 0],
            expected_bits=[f32_to_bits(x) for x in [5.0, 7.0, 9.0]],
        )
    )

    # 4. Matches RaceCheck.lean: multi-block count=5 with sentinel padding out len 8.
    cases.append(
        TestCase(
            name="multiblock_count5_sentinels",
            grid_x=2,
            block_x=4,
            count=5,
            a_bits=[f32_to_bits(x) for x in [1.0, 2.0, 3.0, 4.0, 5.0]],
            b_bits=[f32_to_bits(x) for x in [10.0, 20.0, 30.0, 40.0, 50.0]],
            out_init_bits=[0, 0, 0, 0, 0, SENTINEL_BITS, SENTINEL_BITS, SENTINEL_BITS],
            expected_bits=[
                f32_to_bits(11.0),
                f32_to_bits(22.0),
                f32_to_bits(33.0),
                f32_to_bits(44.0),
                f32_to_bits(55.0),
                SENTINEL_BITS,
                SENTINEL_BITS,
                SENTINEL_BITS,
            ],
        )
    )

    # 5. Multi-block edge: count=7, grid=2, block=4, 1 sentinel.
    a7 = [float(i) * 0.5 for i in range(7)]
    b7 = [float(7 - i) * -0.25 for i in range(7)]
    cases.append(
        TestCase(
            name="multiblock_count7_grid2_block4",
            grid_x=2,
            block_x=4,
            count=7,
            a_bits=[f32_to_bits(x) for x in a7],
            b_bits=[f32_to_bits(x) for x in b7],
            out_init_bits=[0] * 7 + [SENTINEL_BITS],
        )
    )

    # 6. Multi-warp, multi-block: count=33, grid=2, block=32, 3 sentinels.
    a33 = [float(i - 16) * 1.25 for i in range(33)]
    b33 = [float((i * 7) % 19 - 9) * 0.125 for i in range(33)]
    cases.append(
        TestCase(
            name="multiwarp_count33_grid2_block32",
            grid_x=2,
            block_x=32,
            count=33,
            a_bits=[f32_to_bits(x) for x in a33],
            b_bits=[f32_to_bits(x) for x in b33],
            out_init_bits=[0] * 33 + [SENTINEL_BITS] * 3,
        )
    )

    # 7. Large multi-block (matches PR #883): count=300, grid=2, block=256, 4 sentinels.
    a300 = [float((i * 37) % 251 - 125) * 0.5 for i in range(300)]
    b300 = [float((i * 53) % 199 - 99) * 0.25 for i in range(300)]
    cases.append(
        TestCase(
            name="large_count300_grid2_block256",
            grid_x=2,
            block_x=256,
            count=300,
            a_bits=[f32_to_bits(x) for x in a300],
            b_bits=[f32_to_bits(x) for x in b300],
            out_init_bits=[0] * 300 + [SENTINEL_BITS] * 4,
        )
    )

    # 8. IEEE-754 binary32 precision, sign, subnormal, and rounding edge cases.
    edge_pairs: list[tuple[int, int, int]] = [
        # 2^24 + 1.0 == 2^24 (rounding drop)
        (f32_to_bits(16777216.0), f32_to_bits(1.0), f32_to_bits(16777216.0)),
        # Ties-to-even around 2^24 (ULP = 2.0): +2 -> exact, +3 -> rounds to even (+4)
        (f32_to_bits(16777216.0), f32_to_bits(2.0), f32_to_bits(16777218.0)),
        (f32_to_bits(16777216.0), f32_to_bits(3.0), f32_to_bits(16777220.0)),
        # Negative values
        (f32_to_bits(-1.5), f32_to_bits(-2.25), f32_to_bits(-3.75)),
        (f32_to_bits(-10.0), f32_to_bits(3.5), f32_to_bits(-6.5)),
        # Cancellation: x + (-x) == +0.0 (round-to-nearest-even)
        (f32_to_bits(42.5), f32_to_bits(-42.5), 0x00000000),
        # Signed zeros
        (0x80000000, 0x80000000, 0x80000000),  # -0.0 + (-0.0) == -0.0
        (0x80000000, 0x00000000, 0x00000000),  # -0.0 + (+0.0) == +0.0
        # Fractional binary32 values: 0.1f + 0.2f == 0x3e99999a (0.30000001192092896)
        (0x3DCCCCCD, 0x3E4CCCCD, 0x3E99999A),
        # Subnormal preservation (verifies add.f32 does not flush-to-zero)
        (0x00000001, 0x00000001, 0x00000002),  # min subnormal + min subnormal
        (0x00000001, 0x80000001, 0x00000000),  # subnormal cancellation -> +0.0
        (0x007FFFFF, 0x00000001, 0x00800000),  # max subnormal + min subnormal -> min normal
        (0x00400000, 0x00400000, 0x00800000),  # subnormal sum -> min normal
        # Infinities
        (0x7F800000, f32_to_bits(1.0), 0x7F800000),  # +inf + 1 == +inf
        (0xFF800000, f32_to_bits(1.0), 0xFF800000),  # -inf + 1 == -inf
    ]
    edge_n = len(edge_pairs)
    cases.append(
        TestCase(
            name="ieee754_binary32_edge_cases",
            grid_x=1,
            block_x=32,
            count=edge_n,
            a_bits=[p[0] for p in edge_pairs],
            b_bits=[p[1] for p in edge_pairs],
            out_init_bits=[0] * edge_n + [SENTINEL_BITS, SENTINEL_BITS],
            expected_bits=[p[2] for p in edge_pairs] + [SENTINEL_BITS, SENTINEL_BITS],
        )
    )

    return cases


def build_reduce_matrix() -> list[ReduceCase]:
    neg_zero = 0x80000000
    f01 = 0x3DCCCCCD  # 0.1f32
    f02 = 0x3E4CCCCD  # 0.2f32
    f03 = 0x3E99999A  # 0.1f32 + 0.2f32
    two24 = f32_to_bits(16777216.0)
    one = f32_to_bits(1.0)
    zero = 0x00000000

    # 32-element edge mix combining integers, negatives, -0.0, 0.1f/0.2f, 2^24 + 1.0, and subnormals.
    raw32: list[int] = [
        two24, one, f01, neg_zero,
        f32_to_bits(-1.5), f32_to_bits(2.25), f32_to_bits(-3.0), f32_to_bits(4.5),
        zero, one, f02, neg_zero,
        f32_to_bits(5.0), f32_to_bits(-6.0), f32_to_bits(7.0), f32_to_bits(-8.0),
        zero, zero, 0x00000001, neg_zero,
        f32_to_bits(9.5), f32_to_bits(-9.5), f32_to_bits(10.0), f32_to_bits(-10.0),
        zero, zero, 0x00000001, neg_zero,
        f32_to_bits(11.25), f32_to_bits(-11.25), f32_to_bits(12.0), f32_to_bits(-12.0),
    ]

    return [
        ReduceCase(
            name="reduce_block4_ints",
            block_x=4,
            in_bits=[f32_to_bits(x) for x in [1.0, 2.0, 3.0, 4.0]],
            expected_phases=4,
            expected_bits=f32_to_bits(10.0),
        ),
        ReduceCase(
            name="reduce_block4_negatives",
            block_x=4,
            in_bits=[f32_to_bits(x) for x in [-1.5, 2.25, -4.0, 0.5]],
            expected_phases=4,
            expected_bits=f32_to_bits(-2.75),
        ),
        ReduceCase(
            name="reduce_block4_all_negzero",
            block_x=4,
            in_bits=[neg_zero, neg_zero, neg_zero, neg_zero],
            expected_phases=4,
            expected_bits=neg_zero,
        ),
        ReduceCase(
            name="reduce_block4_frac_01_02",
            block_x=4,
            in_bits=[f01, f02, zero, zero],
            expected_phases=4,
            expected_bits=f03,
        ),
        ReduceCase(
            name="reduce_block4_tree_order_2pow24",
            block_x=4,
            # stride=2: (2^24 + 0) = 2^24, (1 + 1) = 2; stride=1: 2^24 + 2 = 0x4b800001
            in_bits=[two24, one, zero, one],
            expected_phases=4,
            expected_bits=0x4B800001,
        ),
        ReduceCase(
            name="reduce_block8_mixed_rounding",
            block_x=8,
            in_bits=[two24, one, f32_to_bits(-2.5), f01, zero, one, f32_to_bits(2.5), f02],
            expected_phases=5,
        ),
        ReduceCase(
            name="reduce_block8_negzero_subnormal",
            block_x=8,
            in_bits=[0x00000001, 0x00000001, neg_zero, neg_zero, 0x00000001, 0x00000001, neg_zero, zero],
            expected_phases=5,
            expected_bits=0x00000004,
        ),
        ReduceCase(
            name="reduce_block32_ints",
            block_x=32,
            in_bits=[f32_to_bits(float(i + 1)) for i in range(32)],
            expected_phases=7,
            expected_bits=f32_to_bits(528.0),
        ),
        ReduceCase(
            name="reduce_block32_edge_mix",
            block_x=32,
            in_bits=raw32,
            expected_phases=7,
        ),
    ]


def find_lean_command(ptx_model_dir: Path) -> list[str]:
    exe_name = "ptx-cosim.exe" if os.name == "nt" else "ptx-cosim"
    direct_bin = ptx_model_dir / ".lake" / "build" / "bin" / exe_name
    if direct_bin.is_file():
        return [str(direct_bin)]
    return ["lake", "exe", "ptx-cosim"]


def run_lean_cosim(ptx_model_dir: Path, cases: list[TestCase]) -> dict[str, list[int]]:
    cmd = find_lean_command(ptx_model_dir) + ["--stdin"]
    lines: list[str] = []
    for tc in cases:
        a_csv = ",".join(bits_to_hex(x) for x in tc.a_bits) or "-"
        b_csv = ",".join(bits_to_hex(x) for x in tc.b_bits) or "-"
        out_csv = ",".join(bits_to_hex(x) for x in tc.out_init_bits) or "-"
        lines.append(f"{tc.grid_x} {tc.block_x} {tc.count} {a_csv} {b_csv} {out_csv}")
    payload = "\n".join(lines) + "\n"

    proc = subprocess.run(
        cmd,
        cwd=str(ptx_model_dir),
        input=payload,
        text=True,
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError(
            f"Lean ptx-cosim failed (exit {proc.returncode}):\n"
            f"stdout:\n{proc.stdout}\nstderr:\n{proc.stderr}"
        )

    out_lines = [ln.strip() for ln in proc.stdout.splitlines() if ln.strip()]
    if len(out_lines) != len(cases):
        raise RuntimeError(
            f"Expected {len(cases)} JSON lines from ptx-cosim, got {len(out_lines)}:\n{proc.stdout}"
        )

    results: dict[str, list[int]] = {}
    for tc, raw in zip(cases, out_lines):
        data = json.loads(raw)
        if not data.get("ok", False):
            raise RuntimeError(f"Lean case {tc.name} failed: {data}")
        if data.get("race_free") is not True:
            raise RuntimeError(f"Lean reported data race in {tc.name}: {data}")
        if data.get("oob_writes") != 0:
            raise RuntimeError(f"Lean reported OOB writes in {tc.name}: {data}")

        out_words = [int(h, 16) for h in data["out"]]
        if len(out_words) != len(tc.out_init_bits):
            raise RuntimeError(
                f"Lean output length mismatch in {tc.name}: "
                f"got {len(out_words)}, expected {len(tc.out_init_bits)}"
            )
        # Verify sentinel tail cells beyond count stayed untouched.
        if out_words[tc.count :] != tc.out_init_bits[tc.count :]:
            raise RuntimeError(
                f"Lean modified sentinel cells in {tc.name}: "
                f"got {[bits_to_hex(x) for x in out_words[tc.count:]]}, "
                f"expected {[bits_to_hex(x) for x in tc.out_init_bits[tc.count:]]}"
            )
        # Verify curated exact bit expectations when provided.
        if tc.expected_bits is not None and out_words != tc.expected_bits:
            raise RuntimeError(
                f"Lean expected-bit mismatch in {tc.name}: "
                f"got {[bits_to_hex(x) for x in out_words]}, "
                f"expected {[bits_to_hex(x) for x in tc.expected_bits]}"
            )
        results[tc.name] = out_words
    return results


def run_lean_reduce_cosim(ptx_model_dir: Path, cases: list[ReduceCase]) -> dict[str, tuple[int, int]]:
    cmd = find_lean_command(ptx_model_dir) + ["--stdin"]
    lines = [
        f"reduce {tc.block_x} {','.join(bits_to_hex(x) for x in tc.in_bits)}"
        for tc in cases
    ]
    payload = "\n".join(lines) + "\n"

    proc = subprocess.run(
        cmd,
        cwd=str(ptx_model_dir),
        input=payload,
        text=True,
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError(
            f"Lean ptx-cosim reduce failed (exit {proc.returncode}):\n"
            f"stdout:\n{proc.stdout}\nstderr:\n{proc.stderr}"
        )

    out_lines = [ln.strip() for ln in proc.stdout.splitlines() if ln.strip()]
    if len(out_lines) != len(cases):
        raise RuntimeError(
            f"Expected {len(cases)} JSON lines from ptx-cosim reduce, got {len(out_lines)}:\n{proc.stdout}"
        )

    results: dict[str, tuple[int, int]] = {}
    for tc, raw in zip(cases, out_lines):
        data = json.loads(raw)
        if not data.get("ok", False):
            raise RuntimeError(f"Lean reduce case {tc.name} failed: {data}")
        if data.get("uniform") is not True:
            raise RuntimeError(f"Lean reported non-uniform barriers in {tc.name}: {data}")
        if data.get("race_free") is not True:
            raise RuntimeError(f"Lean reported phase race in {tc.name}: {data}")
        phases = data.get("phases")
        if phases != tc.expected_phases:
            raise RuntimeError(
                f"Lean phase count mismatch in {tc.name}: got {phases}, expected {tc.expected_phases}"
            )
        out_word = int(data["out"], 16)
        if tc.expected_bits is not None and out_word != tc.expected_bits:
            raise RuntimeError(
                f"Lean reduce expected-bit mismatch in {tc.name}: "
                f"got {bits_to_hex(out_word)}, expected {bits_to_hex(tc.expected_bits)}"
            )
        results[tc.name] = (out_word, phases)
    return results


def validate_with_ptxas(targets: list[tuple[str, str]], device_arch: str) -> bool:
    ptxas = shutil.which("ptxas")
    if ptxas is None:
        print("[ptxas] not found on PATH; skipping offline PTX assembly check")
        return False

    kernels = [
        ("vector_add", emit_vector_add_ptx),
        ("reduce_sum", emit_reduce_ptx),
    ]
    with tempfile.TemporaryDirectory(prefix="ptx_cosim_") as tmp:
        for kernel_name, emitter in kernels:
            for version, target in targets:
                ptx_path = Path(tmp) / f"{kernel_name}_{target}.ptx"
                cubin_path = Path(tmp) / f"{kernel_name}_{target}.cubin"
                ptx_path.write_text(emitter(version, target), encoding="utf-8")
                arch = target
                proc = subprocess.run(
                    [ptxas, "-arch", arch, str(ptx_path), "-o", str(cubin_path)],
                    text=True,
                    capture_output=True,
                    check=False,
                )
                if proc.returncode != 0 and "is not defined for option 'gpu-name'" in (proc.stdout + proc.stderr):
                    # CUDA 13+ removed offline -arch sm_70 while still accepting .target sm_70 PTX
                    # when compiling for a newer GPU architecture (e.g., sm_75 / sm_120).
                    fallback_arch = device_arch if device_arch != target else "sm_75"
                    print(
                        f"[ptxas] note ({kernel_name}): ptxas does not accept -arch {target}; "
                        f"retrying offline validation of PTX {version} / .target {target} with -arch {fallback_arch}"
                    )
                    arch = fallback_arch
                    proc = subprocess.run(
                        [ptxas, "-arch", arch, str(ptx_path), "-o", str(cubin_path)],
                        text=True,
                        capture_output=True,
                        check=False,
                    )
                if proc.returncode != 0:
                    raise RuntimeError(
                        f"ptxas failed for {kernel_name} PTX {version} / {target} (-arch {arch}, exit {proc.returncode}):\n"
                        f"{proc.stdout}{proc.stderr}"
                    )
                print(
                    f"[ptxas] OK ({kernel_name}): PTX {version} / .target {target} (-arch {arch}, "
                    f"{cubin_path.stat().st_size} bytes)"
                )
                if proc.stderr.strip():
                    print(f"[ptxas] note ({kernel_name}, {target}): {proc.stderr.strip()}")
    return True


class CudaDriver:
    def __init__(self) -> None:
        if os.name == "nt":
            self.lib = ctypes.WinDLL("nvcuda.dll")
        else:
            self.lib = ctypes.CDLL("libcuda.so.1")
        self._bind()

    def _resolve(self, primary: str, fallback: str):
        try:
            return getattr(self.lib, primary)
        except AttributeError:
            return getattr(self.lib, fallback)

    def _bind(self) -> None:
        c_int = ctypes.c_int
        c_uint = ctypes.c_uint
        c_size_t = ctypes.c_size_t
        c_uint64 = ctypes.c_uint64
        c_char_p = ctypes.c_char_p
        c_void_p = ctypes.c_void_p
        P = ctypes.POINTER

        self.cuInit = self.lib.cuInit
        self.cuInit.argtypes = [c_uint]
        self.cuInit.restype = c_int

        self.cuGetErrorName = self.lib.cuGetErrorName
        self.cuGetErrorName.argtypes = [c_int, P(c_char_p)]
        self.cuGetErrorName.restype = c_int

        self.cuGetErrorString = self.lib.cuGetErrorString
        self.cuGetErrorString.argtypes = [c_int, P(c_char_p)]
        self.cuGetErrorString.restype = c_int

        self.cuDriverGetVersion = self.lib.cuDriverGetVersion
        self.cuDriverGetVersion.argtypes = [P(c_int)]
        self.cuDriverGetVersion.restype = c_int

        self.cuDeviceGet = self.lib.cuDeviceGet
        self.cuDeviceGet.argtypes = [P(c_int), c_int]
        self.cuDeviceGet.restype = c_int

        self.cuDeviceGetName = self.lib.cuDeviceGetName
        self.cuDeviceGetName.argtypes = [c_char_p, c_int, c_int]
        self.cuDeviceGetName.restype = c_int

        self.cuDeviceGetAttribute = self.lib.cuDeviceGetAttribute
        self.cuDeviceGetAttribute.argtypes = [P(c_int), c_int, c_int]
        self.cuDeviceGetAttribute.restype = c_int

        self.cuCtxCreate = self._resolve("cuCtxCreate_v2", "cuCtxCreate")
        self.cuCtxCreate.argtypes = [P(c_void_p), c_uint, c_int]
        self.cuCtxCreate.restype = c_int

        self.cuCtxDestroy = self._resolve("cuCtxDestroy_v2", "cuCtxDestroy")
        self.cuCtxDestroy.argtypes = [c_void_p]
        self.cuCtxDestroy.restype = c_int

        self.cuModuleLoadDataEx = self.lib.cuModuleLoadDataEx
        self.cuModuleLoadDataEx.argtypes = [P(c_void_p), c_void_p, c_uint, P(c_int), P(c_void_p)]
        self.cuModuleLoadDataEx.restype = c_int

        self.cuModuleUnload = self.lib.cuModuleUnload
        self.cuModuleUnload.argtypes = [c_void_p]
        self.cuModuleUnload.restype = c_int

        self.cuModuleGetFunction = self.lib.cuModuleGetFunction
        self.cuModuleGetFunction.argtypes = [P(c_void_p), c_void_p, c_char_p]
        self.cuModuleGetFunction.restype = c_int

        self.cuMemAlloc = self._resolve("cuMemAlloc_v2", "cuMemAlloc")
        self.cuMemAlloc.argtypes = [P(c_uint64), c_size_t]
        self.cuMemAlloc.restype = c_int

        self.cuMemFree = self._resolve("cuMemFree_v2", "cuMemFree")
        self.cuMemFree.argtypes = [c_uint64]
        self.cuMemFree.restype = c_int

        self.cuMemcpyHtoD = self._resolve("cuMemcpyHtoD_v2", "cuMemcpyHtoD")
        self.cuMemcpyHtoD.argtypes = [c_uint64, c_void_p, c_size_t]
        self.cuMemcpyHtoD.restype = c_int

        self.cuMemcpyDtoH = self._resolve("cuMemcpyDtoH_v2", "cuMemcpyDtoH")
        self.cuMemcpyDtoH.argtypes = [c_void_p, c_uint64, c_size_t]
        self.cuMemcpyDtoH.restype = c_int

        self.cuLaunchKernel = self.lib.cuLaunchKernel
        self.cuLaunchKernel.argtypes = [
            c_void_p,
            c_uint,
            c_uint,
            c_uint,
            c_uint,
            c_uint,
            c_uint,
            c_uint,
            c_void_p,
            P(c_void_p),
            c_void_p,
        ]
        self.cuLaunchKernel.restype = c_int

        self.cuCtxSynchronize = self.lib.cuCtxSynchronize
        self.cuCtxSynchronize.argtypes = []
        self.cuCtxSynchronize.restype = c_int

    def check(self, code: int, what: str) -> None:
        if code == 0:
            return
        name_p = ctypes.c_char_p()
        msg_p = ctypes.c_char_p()
        self.cuGetErrorName(code, ctypes.byref(name_p))
        self.cuGetErrorString(code, ctypes.byref(msg_p))
        name = name_p.value.decode("utf-8", "replace") if name_p.value else f"code {code}"
        msg = msg_p.value.decode("utf-8", "replace") if msg_p.value else ""
        raise RuntimeError(f"CUDA error in {what}: {name} ({code}): {msg}")


def run_gpu_target(
    cuda: CudaDriver,
    version: str,
    target: str,
    cases: list[TestCase],
    lean_results: dict[str, list[int]],
) -> None:
    ptx_bytes = emit_vector_add_ptx(version, target).encode("utf-8") + b"\x00"
    err_buf = ctypes.create_string_buffer(8192)
    info_buf = ctypes.create_string_buffer(8192)
    opt_names = (ctypes.c_int * 4)(
        CU_JIT_INFO_LOG_BUFFER_SIZE_BYTES,
        CU_JIT_INFO_LOG_BUFFER,
        CU_JIT_ERROR_LOG_BUFFER_SIZE_BYTES,
        CU_JIT_ERROR_LOG_BUFFER,
    )
    opt_vals = (ctypes.c_void_p * 4)(
        ctypes.c_void_p(len(info_buf)),
        ctypes.cast(info_buf, ctypes.c_void_p),
        ctypes.c_void_p(len(err_buf)),
        ctypes.cast(err_buf, ctypes.c_void_p),
    )

    module = ctypes.c_void_p()
    rc = cuda.cuModuleLoadDataEx(
        ctypes.byref(module),
        ctypes.c_char_p(ptx_bytes),
        4,
        opt_names,
        opt_vals,
    )
    if rc != 0:
        jit_err = err_buf.value.decode("utf-8", "replace").strip()
        raise RuntimeError(
            f"cuModuleLoadDataEx failed for PTX {version} / {target} (code {rc}): {jit_err}"
        )

    try:
        func = ctypes.c_void_p()
        cuda.check(cuda.cuModuleGetFunction(ctypes.byref(func), module, b"vector_add"), "cuModuleGetFunction")

        for tc in cases:
            a_buf = (ctypes.c_uint32 * max(1, len(tc.a_bits)))(*(tc.a_bits or [0]))
            b_buf = (ctypes.c_uint32 * max(1, len(tc.b_bits)))(*(tc.b_bits or [0]))
            out_buf = (ctypes.c_uint32 * max(1, len(tc.out_init_bits)))(*(tc.out_init_bits or [0]))

            a_nbytes = ctypes.sizeof(a_buf)
            b_nbytes = ctypes.sizeof(b_buf)
            out_nbytes = ctypes.sizeof(out_buf)

            d_a = ctypes.c_uint64(0)
            d_b = ctypes.c_uint64(0)
            d_out = ctypes.c_uint64(0)
            try:
                cuda.check(cuda.cuMemAlloc(ctypes.byref(d_a), a_nbytes), f"cuMemAlloc a ({tc.name})")
                cuda.check(cuda.cuMemAlloc(ctypes.byref(d_b), b_nbytes), f"cuMemAlloc b ({tc.name})")
                cuda.check(cuda.cuMemAlloc(ctypes.byref(d_out), out_nbytes), f"cuMemAlloc out ({tc.name})")
                cuda.check(cuda.cuMemcpyHtoD(d_a, a_buf, a_nbytes), f"cuMemcpyHtoD a ({tc.name})")
                cuda.check(cuda.cuMemcpyHtoD(d_b, b_buf, b_nbytes), f"cuMemcpyHtoD b ({tc.name})")
                cuda.check(cuda.cuMemcpyHtoD(d_out, out_buf, out_nbytes), f"cuMemcpyHtoD out ({tc.name})")

                n_arg = ctypes.c_uint32(tc.count)
                params = (ctypes.c_void_p * 4)(
                    ctypes.addressof(d_a),
                    ctypes.addressof(d_b),
                    ctypes.addressof(d_out),
                    ctypes.addressof(n_arg),
                )
                cuda.check(
                    cuda.cuLaunchKernel(
                        func,
                        tc.grid_x,
                        1,
                        1,
                        tc.block_x,
                        1,
                        1,
                        0,
                        None,
                        params,
                        None,
                    ),
                    f"cuLaunchKernel ({target}, {tc.name})",
                )
                cuda.check(cuda.cuCtxSynchronize(), f"cuCtxSynchronize ({target}, {tc.name})")

                gpu_out = (ctypes.c_uint32 * max(1, len(tc.out_init_bits)))()
                cuda.check(cuda.cuMemcpyDtoH(gpu_out, d_out, out_nbytes), f"cuMemcpyDtoH ({tc.name})")
                gpu_words = [int(gpu_out[i]) for i in range(len(tc.out_init_bits))]
            finally:
                if d_out.value:
                    cuda.cuMemFree(d_out)
                if d_b.value:
                    cuda.cuMemFree(d_b)
                if d_a.value:
                    cuda.cuMemFree(d_a)

            lean_words = lean_results[tc.name]
            if gpu_words != lean_words:
                mismatches = [
                    (i, bits_to_hex(lw), bits_to_hex(gw))
                    for i, (lw, gw) in enumerate(zip(lean_words, gpu_words))
                    if lw != gw
                ]
                raise RuntimeError(
                    f"BIT MISMATCH ({target}, {tc.name}): first mismatches = {mismatches[:8]}"
                )
            print(
                f"[gpu:{target}] BIT-EXACT OK: {tc.name} "
                f"(grid={tc.grid_x}, block={tc.block_x}, count={tc.count}, out_words={len(gpu_words)})"
            )
    finally:
        cuda.cuModuleUnload(module)


def run_gpu_reduce_target(
    cuda: CudaDriver,
    version: str,
    target: str,
    cases: list[ReduceCase],
    lean_results: dict[str, tuple[int, int]],
) -> None:
    ptx_bytes = emit_reduce_ptx(version, target).encode("utf-8") + b"\x00"
    err_buf = ctypes.create_string_buffer(8192)
    info_buf = ctypes.create_string_buffer(8192)
    opt_names = (ctypes.c_int * 4)(
        CU_JIT_INFO_LOG_BUFFER_SIZE_BYTES,
        CU_JIT_INFO_LOG_BUFFER,
        CU_JIT_ERROR_LOG_BUFFER_SIZE_BYTES,
        CU_JIT_ERROR_LOG_BUFFER,
    )
    opt_vals = (ctypes.c_void_p * 4)(
        ctypes.c_void_p(len(info_buf)),
        ctypes.cast(info_buf, ctypes.c_void_p),
        ctypes.c_void_p(len(err_buf)),
        ctypes.cast(err_buf, ctypes.c_void_p),
    )

    module = ctypes.c_void_p()
    rc = cuda.cuModuleLoadDataEx(
        ctypes.byref(module),
        ctypes.c_char_p(ptx_bytes),
        4,
        opt_names,
        opt_vals,
    )
    if rc != 0:
        jit_err = err_buf.value.decode("utf-8", "replace").strip()
        raise RuntimeError(
            f"cuModuleLoadDataEx failed for reduce_sum PTX {version} / {target} (code {rc}): {jit_err}"
        )

    try:
        func = ctypes.c_void_p()
        cuda.check(cuda.cuModuleGetFunction(ctypes.byref(func), module, b"reduce_sum"), "cuModuleGetFunction(reduce_sum)")

        for tc in cases:
            in_buf = (ctypes.c_uint32 * len(tc.in_bits))(*tc.in_bits)
            out_buf = (ctypes.c_uint32 * 1)(SENTINEL_BITS)
            in_nbytes = ctypes.sizeof(in_buf)
            out_nbytes = ctypes.sizeof(out_buf)

            d_in = ctypes.c_uint64(0)
            d_out = ctypes.c_uint64(0)
            try:
                cuda.check(cuda.cuMemAlloc(ctypes.byref(d_in), in_nbytes), f"cuMemAlloc in ({tc.name})")
                cuda.check(cuda.cuMemAlloc(ctypes.byref(d_out), out_nbytes), f"cuMemAlloc out ({tc.name})")
                cuda.check(cuda.cuMemcpyHtoD(d_in, in_buf, in_nbytes), f"cuMemcpyHtoD in ({tc.name})")
                cuda.check(cuda.cuMemcpyHtoD(d_out, out_buf, out_nbytes), f"cuMemcpyHtoD out ({tc.name})")

                params = (ctypes.c_void_p * 2)(
                    ctypes.addressof(d_in),
                    ctypes.addressof(d_out),
                )
                cuda.check(
                    cuda.cuLaunchKernel(
                        func,
                        1,
                        1,
                        1,
                        tc.block_x,
                        1,
                        1,
                        0,
                        None,
                        params,
                        None,
                    ),
                    f"cuLaunchKernel reduce_sum ({target}, {tc.name})",
                )
                cuda.check(cuda.cuCtxSynchronize(), f"cuCtxSynchronize reduce_sum ({target}, {tc.name})")

                gpu_out = (ctypes.c_uint32 * 1)()
                cuda.check(cuda.cuMemcpyDtoH(gpu_out, d_out, out_nbytes), f"cuMemcpyDtoH reduce_sum ({tc.name})")
                gpu_word = int(gpu_out[0])
            finally:
                if d_out.value:
                    cuda.cuMemFree(d_out)
                if d_in.value:
                    cuda.cuMemFree(d_in)

            lean_word, phases = lean_results[tc.name]
            if gpu_word != lean_word:
                raise RuntimeError(
                    f"BIT MISMATCH ({target}, {tc.name}): lean={bits_to_hex(lean_word)}, gpu={bits_to_hex(gpu_word)}"
                )
            print(
                f"[gpu:{target}] BIT-EXACT OK: {tc.name} "
                f"(block={tc.block_x}, phases={phases}, out=0x{bits_to_hex(gpu_word)})"
            )
    finally:
        cuda.cuModuleUnload(module)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Co-simulate Lean ptx-cosim against a real CUDA GPU via the Driver API."
    )
    parser.add_argument(
        "--require-gpu",
        action="store_true",
        help="Exit non-zero instead of skipping when no CUDA driver or device is available.",
    )
    parser.add_argument(
        "--lean-only",
        action="store_true",
        help="Run only the Lean ptx-cosim checks (for GPU-less CI).",
    )
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    ptx_model_dir = Path(__file__).resolve().parent.parent
    cases = build_test_matrix()
    reduce_cases = build_reduce_matrix()

    print(f"[lean] running {len(cases)} vector_add test cases via ptx-cosim...")
    lean_results = run_lean_cosim(ptx_model_dir, cases)
    for tc in cases:
        print(
            f"[lean] OK: {tc.name} "
            f"(grid={tc.grid_x}, block={tc.block_x}, count={tc.count}, "
            f"out_words={len(lean_results[tc.name])}, race_free=true, oob_writes=0)"
        )

    print(f"[lean] running {len(reduce_cases)} CTA reduce test cases via ptx-cosim...")
    lean_reduce_results = run_lean_reduce_cosim(ptx_model_dir, reduce_cases)
    for tc in reduce_cases:
        out_word, phases = lean_reduce_results[tc.name]
        print(
            f"[lean] OK: {tc.name} "
            f"(block={tc.block_x}, uniform=true, race_free=true, phases={phases}, out=0x{bits_to_hex(out_word)})"
        )

    total_cases = len(cases) + len(reduce_cases)
    if args.lean_only:
        print(
            f"[summary] lean-only PASSED ({total_cases}/{total_cases} cases: "
            f"{len(cases)} vector_add + {len(reduce_cases)} reduce)"
        )
        return 0

    try:
        cuda = CudaDriver()
        cuda.check(cuda.cuInit(0), "cuInit")
        dev = ctypes.c_int(0)
        cuda.check(cuda.cuDeviceGet(ctypes.byref(dev), 0), "cuDeviceGet")
    except (OSError, RuntimeError) as exc:
        if args.require_gpu:
            print(f"[gpu] ERROR (--require-gpu set): {exc}", file=sys.stderr)
            return 1
        print(f"[gpu] SKIPPED (no CUDA driver/GPU available): {exc}")
        print(f"[summary] lean PASSED ({total_cases}/{total_cases}), gpu SKIPPED")
        return 0

    drv_ver = ctypes.c_int(0)
    cuda.check(cuda.cuDriverGetVersion(ctypes.byref(drv_ver)), "cuDriverGetVersion")
    name_buf = ctypes.create_string_buffer(256)
    cuda.check(cuda.cuDeviceGetName(name_buf, len(name_buf), dev), "cuDeviceGetName")
    major = ctypes.c_int(0)
    minor = ctypes.c_int(0)
    cuda.check(
        cuda.cuDeviceGetAttribute(ctypes.byref(major), CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MAJOR, dev),
        "cuDeviceGetAttribute(major)",
    )
    cuda.check(
        cuda.cuDeviceGetAttribute(ctypes.byref(minor), CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MINOR, dev),
        "cuDeviceGetAttribute(minor)",
    )
    dev_name = name_buf.value.decode("utf-8", "replace")
    print(
        f"[gpu] device: {dev_name} (sm_{major.value}{minor.value}, "
        f"driver API version {drv_ver.value})"
    )

    targets: list[tuple[str, str]] = [("8.0", "sm_70")]
    if (major.value, minor.value) >= (12, 0):
        targets.append(("9.0", "sm_120"))

    device_arch = f"sm_{major.value}{minor.value}"
    validate_with_ptxas(targets, device_arch)

    ctx = ctypes.c_void_p()
    cuda.check(cuda.cuCtxCreate(ctypes.byref(ctx), 0, dev), "cuCtxCreate")
    try:
        for version, target in targets:
            print(f"[gpu] testing vector_add PTX {version} / {target}...")
            run_gpu_target(cuda, version, target, cases, lean_results)
            print(f"[gpu] testing reduce_sum PTX {version} / {target}...")
            run_gpu_reduce_target(cuda, version, target, reduce_cases, lean_reduce_results)
    finally:
        cuda.cuCtxDestroy(ctx)

    total_checks = total_cases * len(targets)
    print(
        f"[summary] PASSED: {total_cases} cases ({len(cases)} vector_add + {len(reduce_cases)} reduce) "
        f"x {len(targets)} PTX target(s) = {total_checks}/{total_checks} bit-exact matches (Lean <-> {dev_name})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
