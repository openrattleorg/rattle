// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Pure, zero-dependency PTX emitter for elementwise, vectorized, reduction,
//! and tiled matrix-multiply `f32` kernels.
//!
//! All emitted kernels follow the CUDA Driver API `.param` ABI (64-bit device
//! pointers first to avoid internal padding), use explicit `cvta.to.global.u64`
//! state-space conversions, compute overflow-safe 64-bit byte offsets with
//! `mul.wide.u32` or `shl.b64`, and use explicit IEEE-754 round-to-nearest-even
//! (`rn`) ops.
//!
//! This module contains no `unsafe` code.

use std::ffi::{CString, NulError};
use std::fmt::{self, Write as _};

/// PTX ISA version directive (`.version major.minor`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PtxVersion {
    pub major: u32,
    pub minor: u32,
}

impl fmt::Display for PtxVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// PTX 8.0, broadly supported across Volta through Blackwell via driver JIT.
pub const PTX_8_0: PtxVersion = PtxVersion { major: 8, minor: 0 };

/// PTX 9.0, supporting native Blackwell (`sm_120`) code generation.
pub const PTX_9_0: PtxVersion = PtxVersion { major: 9, minor: 0 };

/// PTX emission target combining PTX ISA version and virtual SM architecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PtxTarget {
    pub version: PtxVersion,
    pub arch: &'static str,
}

/// Portable default target: PTX 8.0 / `sm_70` (Volta → Blackwell via driver JIT).
pub const TARGET_SM_70: PtxTarget = PtxTarget {
    version: PTX_8_0,
    arch: "sm_70",
};

/// Ampere+ Tensor Core target: PTX 8.0 / `sm_80` (minimum target for TF32 `mma.sync` and `cp.async`).
pub const TARGET_SM_80: PtxTarget = PtxTarget {
    version: PTX_8_0,
    arch: "sm_80",
};

/// Native Blackwell target: PTX 9.0 / `sm_120`.
pub const TARGET_SM_120: PtxTarget = PtxTarget {
    version: PTX_9_0,
    arch: "sm_120",
};

impl Default for PtxTarget {
    fn default() -> Self {
        TARGET_SM_70
    }
}

impl PtxTarget {
    /// Looks up a supported PTX target by architecture name.
    pub fn from_arch(arch: &str) -> Option<Self> {
        match arch {
            "sm_70" => Some(TARGET_SM_70),
            "sm_80" => Some(TARGET_SM_80),
            "sm_120" => Some(TARGET_SM_120),
            _ => None,
        }
    }
}

/// PTX `f32` kernels supported by this example.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelKind {
    VectorAdd,
    VectorAddV4,
    VectorScale,
    VectorAxpy,
    ReduceSumF32,
    ReduceSumV4F32,
    MatmulTiledF32,
    MatmulRegtiledF32,
    MatmulTf32Tc,
}

impl KernelKind {
    /// Canonical `.entry` symbol name used in PTX and `cuModuleGetFunction`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::VectorAdd => "vector_add",
            Self::VectorAddV4 => "vector_add_v4",
            Self::VectorScale => "vector_scale",
            Self::VectorAxpy => "vector_axpy",
            Self::ReduceSumF32 => "reduce_sum_f32",
            Self::ReduceSumV4F32 => "reduce_sum_v4_f32",
            Self::MatmulTiledF32 => "matmul_tiled_f32",
            Self::MatmulRegtiledF32 => "matmul_regtiled_f32",
            Self::MatmulTf32Tc => "matmul_tf32_tc",
        }
    }

    /// Parses a kernel name from CLI text.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "vector_add" => Some(Self::VectorAdd),
            "vector_add_v4" => Some(Self::VectorAddV4),
            "vector_scale" => Some(Self::VectorScale),
            "vector_axpy" => Some(Self::VectorAxpy),
            "reduce_sum_f32" => Some(Self::ReduceSumF32),
            "reduce_sum_v4_f32" => Some(Self::ReduceSumV4F32),
            "matmul_tiled_f32" => Some(Self::MatmulTiledF32),
            "matmul_regtiled_f32" => Some(Self::MatmulRegtiledF32),
            "matmul_tf32_tc" => Some(Self::MatmulTf32Tc),
            _ => None,
        }
    }

    /// Emits PTX source text for this kernel targeting `target`.
    pub fn emit(self, target: PtxTarget) -> String {
        match self {
            Self::VectorAdd => emit_vector_add(target),
            Self::VectorAddV4 => emit_vector_add_v4(target),
            Self::VectorScale => emit_vector_scale(target),
            Self::VectorAxpy => emit_vector_axpy(target),
            Self::ReduceSumF32 => emit_reduce_sum_f32(target),
            Self::ReduceSumV4F32 => emit_reduce_sum_v4_f32(target),
            Self::MatmulTiledF32 => emit_matmul_tiled_f32(target),
            Self::MatmulRegtiledF32 => emit_matmul_regtiled_f32(target),
            Self::MatmulTf32Tc => emit_matmul_tf32_tc(target),
        }
    }
}

fn write_header(buf: &mut String, target: PtxTarget) {
    let _ = writeln!(buf, ".version {}", target.version);
    let _ = writeln!(buf, ".target {}", target.arch);
    let _ = writeln!(buf, ".address_size 64");
    buf.push('\n');
}

fn write_index_and_guard(buf: &mut String) {
    buf.push_str(
        "\tmov.u32 %r0, %ctaid.x;\n\
         \tmov.u32 %r1, %ntid.x;\n\
         \tmov.u32 %r2, %tid.x;\n\
         \tmad.lo.u32 %r3, %r0, %r1, %r2;\n\
         \tld.param.u32 %r4, [param_count];\n\
         \tsetp.ge.u32 %p0, %r3, %r4;\n\
         \t@%p0 bra done;\n\n\
         \tmul.wide.u32 %rd0, %r3, 4;\n\n",
    );
}

/// Emits PTX for `out[i] = a[i] + b[i]` (`f32`, IEEE-754 round-to-nearest-even).
///
/// Parameter ABI order: `(a: *const f32, b: *const f32, out: *mut f32, count: u32)`.
pub fn emit_vector_add(target: PtxTarget) -> String {
    let mut buf = String::with_capacity(896);
    write_header(&mut buf, target);
    buf.push_str(
        ".visible .entry vector_add(\n\
         \t.param .u64 param_a,\n\
         \t.param .u64 param_b,\n\
         \t.param .u64 param_out,\n\
         \t.param .u32 param_count\n\
         )\n\
         {\n\
         \t.reg .pred %p<1>;\n\
         \t.reg .u32 %r<5>;\n\
         \t.reg .f32 %f<3>;\n\
         \t.reg .u64 %rd<10>;\n\n",
    );
    write_index_and_guard(&mut buf);
    buf.push_str(
        "\tld.param.u64 %rd1, [param_a];\n\
         \tcvta.to.global.u64 %rd2, %rd1;\n\
         \tadd.u64 %rd3, %rd2, %rd0;\n\
         \tld.global.f32 %f0, [%rd3];\n\n\
         \tld.param.u64 %rd4, [param_b];\n\
         \tcvta.to.global.u64 %rd5, %rd4;\n\
         \tadd.u64 %rd6, %rd5, %rd0;\n\
         \tld.global.f32 %f1, [%rd6];\n\n\
         \tadd.rn.f32 %f2, %f0, %f1;\n\n\
         \tld.param.u64 %rd7, [param_out];\n\
         \tcvta.to.global.u64 %rd8, %rd7;\n\
         \tadd.u64 %rd9, %rd8, %rd0;\n\
         \tst.global.f32 [%rd9], %f2;\n\n\
         done:\n\
         \tret;\n\
         }\n",
    );
    buf
}

/// Emits PTX for `out[i] = alpha * a[i]` (`f32`, IEEE-754 round-to-nearest-even).
///
/// Parameter ABI order: `(a: *const f32, out: *mut f32, alpha: f32, count: u32)`.
pub fn emit_vector_scale(target: PtxTarget) -> String {
    let mut buf = String::with_capacity(832);
    write_header(&mut buf, target);
    buf.push_str(
        ".visible .entry vector_scale(\n\
         \t.param .u64 param_a,\n\
         \t.param .u64 param_out,\n\
         \t.param .f32 param_alpha,\n\
         \t.param .u32 param_count\n\
         )\n\
         {\n\
         \t.reg .pred %p<1>;\n\
         \t.reg .u32 %r<5>;\n\
         \t.reg .f32 %f<3>;\n\
         \t.reg .u64 %rd<7>;\n\n",
    );
    write_index_and_guard(&mut buf);
    buf.push_str(
        "\tld.param.u64 %rd1, [param_a];\n\
         \tcvta.to.global.u64 %rd2, %rd1;\n\
         \tadd.u64 %rd3, %rd2, %rd0;\n\
         \tld.global.f32 %f0, [%rd3];\n\n\
         \tld.param.f32 %f1, [param_alpha];\n\
         \tmul.rn.f32 %f2, %f1, %f0;\n\n\
         \tld.param.u64 %rd4, [param_out];\n\
         \tcvta.to.global.u64 %rd5, %rd4;\n\
         \tadd.u64 %rd6, %rd5, %rd0;\n\
         \tst.global.f32 [%rd6], %f2;\n\n\
         done:\n\
         \tret;\n\
         }\n",
    );
    buf
}

/// Emits PTX for `out[i] = fma(alpha, a[i], b[i])` (`f32`, single-rounding IEEE-754).
///
/// Uses `fma.rn.f32`, matching Rust's `f32::mul_add(alpha, a[i], b[i])` bit-for-bit
/// for normal, signed-zero, and subnormal inputs (no `ftz`).
///
/// Parameter ABI order:
/// `(a: *const f32, b: *const f32, out: *mut f32, alpha: f32, count: u32)`.
pub fn emit_vector_axpy(target: PtxTarget) -> String {
    let mut buf = String::with_capacity(960);
    write_header(&mut buf, target);
    buf.push_str(
        ".visible .entry vector_axpy(\n\
         \t.param .u64 param_a,\n\
         \t.param .u64 param_b,\n\
         \t.param .u64 param_out,\n\
         \t.param .f32 param_alpha,\n\
         \t.param .u32 param_count\n\
         )\n\
         {\n\
         \t.reg .pred %p<1>;\n\
         \t.reg .u32 %r<5>;\n\
         \t.reg .f32 %f<4>;\n\
         \t.reg .u64 %rd<10>;\n\n",
    );
    write_index_and_guard(&mut buf);
    buf.push_str(
        "\tld.param.u64 %rd1, [param_a];\n\
         \tcvta.to.global.u64 %rd2, %rd1;\n\
         \tadd.u64 %rd3, %rd2, %rd0;\n\
         \tld.global.f32 %f0, [%rd3];\n\n\
         \tld.param.u64 %rd4, [param_b];\n\
         \tcvta.to.global.u64 %rd5, %rd4;\n\
         \tadd.u64 %rd6, %rd5, %rd0;\n\
         \tld.global.f32 %f1, [%rd6];\n\n\
         \tld.param.f32 %f2, [param_alpha];\n\
         \tfma.rn.f32 %f3, %f2, %f0, %f1;\n\n\
         \tld.param.u64 %rd7, [param_out];\n\
         \tcvta.to.global.u64 %rd8, %rd7;\n\
         \tadd.u64 %rd9, %rd8, %rd0;\n\
         \tst.global.f32 [%rd9], %f3;\n\n\
         done:\n\
         \tret;\n\
         }\n",
    );
    buf
}

/// Emits vectorized 128-bit PTX for `out[i] = a[i] + b[i]` (`f32`, IEEE-754 `rn`).
///
/// Uses a `u64` grid-stride loop unrolled 4x (`16` `f32` = `4 x v4.f32` per
/// thread per iteration) with coalesced `ld.global.v4.f32` and `st.global.v4.f32`,
/// a single-`v4` remainder loop, and a block-0 thread-0 scalar tail loop for
/// `count & 3`. Any valid launch with `grid.x >= 1` is exact; capped grids such
/// as `384` blocks (`8` blocks/SM on RTX 5070) maximize sustained GDDR7 bandwidth.
/// Requires 16-byte aligned base pointers.
///
/// Parameter ABI order: `(a: *const f32, b: *const f32, out: *mut f32, count: u32)`.
pub fn emit_vector_add_v4(target: PtxTarget) -> String {
    let mut buf = String::with_capacity(4096);
    write_header(&mut buf, target);
    buf.push_str(
        ".visible .entry vector_add_v4(\n\
         \t.param .u64 param_a,\n\
         \t.param .u64 param_b,\n\
         \t.param .u64 param_out,\n\
         \t.param .u32 param_count\n\
         )\n\
         {\n\
         \t.reg .pred %p<5>;\n\
         \t.reg .u32 %r<10>;\n\
         \t.reg .f32 %f<48>;\n\
         \t.reg .u64 %rd<22>;\n\n\
         \tmov.u32 %r0, %tid.x;\n\
         \tmov.u32 %r1, %ctaid.x;\n\
         \tmov.u32 %r2, %ntid.x;\n\
         \tmov.u32 %r3, %nctaid.x;\n\
         \tld.param.u32 %r4, [param_count];\n\
         \tshr.u32 %r5, %r4, 2;\n\
         \tand.b32 %r6, %r4, 3;\n\
         \tcvt.u64.u32 %rd4, %r5;\n\
         \tcvt.u64.u32 %rd5, %r0;\n\
         \tmad.wide.u32 %rd0, %r1, %r2, %rd5;\n\
         \tmul.wide.u32 %rd1, %r3, %r2;\n\
         \tshl.b64 %rd2, %rd1, 2;\n\n\
         \tld.param.u64 %rd6, [param_a];\n\
         \tcvta.to.global.u64 %rd7, %rd6;\n\
         \tld.param.u64 %rd6, [param_b];\n\
         \tcvta.to.global.u64 %rd8, %rd6;\n\
         \tld.param.u64 %rd6, [param_out];\n\
         \tcvta.to.global.u64 %rd9, %rd6;\n\n\
         loop4:\n\
         \tmad.lo.u64 %rd3, %rd1, 3, %rd0;\n\
         \tsetp.ge.u64 %p0, %rd3, %rd4;\n\
         \t@%p0 bra rem_v4;\n\n",
    );
    for u in 0..4u32 {
        let off = 10 + u * 3;
        if u == 0 {
            let _ = writeln!(buf, "\tshl.b64 %rd{off}, %rd0, 4;");
        } else {
            let _ = writeln!(
                buf,
                "\tmad.lo.u64 %rd{off}, %rd1, {u}, %rd0;\n\
                 \tshl.b64 %rd{off}, %rd{off}, 4;"
            );
        }
    }
    buf.push('\n');
    for u in 0..4u32 {
        let off = 10 + u * 3;
        let f0 = u * 12;
        let _ = write!(
            buf,
            "\tadd.u64 %rd{}, %rd7, %rd{off};\n\
             \tld.global.v4.f32 {{%f{f0}, %f{}, %f{}, %f{}}}, [%rd{}];\n\
             \tadd.u64 %rd{}, %rd8, %rd{off};\n\
             \tld.global.v4.f32 {{%f{}, %f{}, %f{}, %f{}}}, [%rd{}];\n",
            off + 1,
            f0 + 1,
            f0 + 2,
            f0 + 3,
            off + 1,
            off + 2,
            f0 + 4,
            f0 + 5,
            f0 + 6,
            f0 + 7,
            off + 2,
        );
    }
    buf.push('\n');
    for u in 0..4u32 {
        let f0 = u * 12;
        for c in 0..4u32 {
            let _ = writeln!(
                buf,
                "\tadd.rn.f32 %f{}, %f{}, %f{};",
                f0 + 8 + c,
                f0 + c,
                f0 + 4 + c
            );
        }
    }
    buf.push('\n');
    for u in 0..4u32 {
        let off = 10 + u * 3;
        let f0 = u * 12;
        let _ = write!(
            buf,
            "\tadd.u64 %rd{}, %rd9, %rd{off};\n\
             \tst.global.v4.f32 [%rd{}], {{%f{}, %f{}, %f{}, %f{}}};\n",
            off + 1,
            off + 1,
            f0 + 8,
            f0 + 9,
            f0 + 10,
            f0 + 11,
        );
    }
    buf.push_str(
        "\n\tadd.u64 %rd0, %rd0, %rd2;\n\
         \tbra loop4;\n\n\
         rem_v4:\n\
         \tsetp.ge.u64 %p1, %rd0, %rd4;\n\
         \t@%p1 bra tail;\n\
         \tshl.b64 %rd10, %rd0, 4;\n\
         \tadd.u64 %rd11, %rd7, %rd10;\n\
         \tadd.u64 %rd12, %rd8, %rd10;\n\
         \tld.global.v4.f32 {%f0, %f1, %f2, %f3}, [%rd11];\n\
         \tld.global.v4.f32 {%f4, %f5, %f6, %f7}, [%rd12];\n\
         \tadd.rn.f32 %f8, %f0, %f4;\n\
         \tadd.rn.f32 %f9, %f1, %f5;\n\
         \tadd.rn.f32 %f10, %f2, %f6;\n\
         \tadd.rn.f32 %f11, %f3, %f7;\n\
         \tadd.u64 %rd11, %rd9, %rd10;\n\
         \tst.global.v4.f32 [%rd11], {%f8, %f9, %f10, %f11};\n\
         \tadd.u64 %rd0, %rd0, %rd1;\n\
         \tbra rem_v4;\n\n\
         tail:\n\
         \tsetp.ne.u32 %p2, %r1, 0;\n\
         \tsetp.ne.or.u32 %p2, %r0, 0, %p2;\n\
         \tsetp.eq.or.u32 %p2, %r6, 0, %p2;\n\
         \t@%p2 bra done;\n\
         \tshl.b32 %r7, %r5, 2;\n\
         \tmov.u32 %r8, 0;\n\
         tail_loop:\n\
         \tadd.u32 %r9, %r7, %r8;\n\
         \tmul.wide.u32 %rd10, %r9, 4;\n\
         \tadd.u64 %rd11, %rd7, %rd10;\n\
         \tadd.u64 %rd12, %rd8, %rd10;\n\
         \tadd.u64 %rd13, %rd9, %rd10;\n\
         \tld.global.f32 %f0, [%rd11];\n\
         \tld.global.f32 %f1, [%rd12];\n\
         \tadd.rn.f32 %f2, %f0, %f1;\n\
         \tst.global.f32 [%rd13], %f2;\n\
         \tadd.u32 %r8, %r8, 1;\n\
         \tsetp.lt.u32 %p3, %r8, %r6;\n\
         \t@%p3 bra tail_loop;\n\n\
         done:\n\
         \tret;\n\
         }\n",
    );
    buf
}

/// Emits PTX for a grid-stride block reduction writing one partial sum per block.
///
/// Requires a fixed block size of 256 threads (8 warps). All 32 lanes of every
/// warp reach every `shfl.sync.bfly.b32` with membermask `0xffffffff`, and all
/// 256 threads reach `bar.sync 0`. Out-of-bounds lanes contribute `0.0f32`.
///
/// Parameter ABI order:
/// `(input: *const f32, partial_out: *mut f32, count: u32)`.
pub fn emit_reduce_sum_f32(target: PtxTarget) -> String {
    let mut buf = String::with_capacity(2560);
    write_header(&mut buf, target);
    buf.push_str(
        ".visible .entry reduce_sum_f32(\n\
         \t.param .u64 param_input,\n\
         \t.param .u64 param_partial_out,\n\
         \t.param .u32 param_count\n\
         )\n\
         {\n\
         \t.shared .align 4 .b8 smem[32];\n\
         \t.reg .pred %p<5>;\n\
         \t.reg .u32 %r<12>;\n\
         \t.reg .f32 %f<2>;\n\
         \t.reg .u64 %rd<10>;\n\n\
         \tmov.u32 %r0, %tid.x;\n\
         \tmov.u32 %r1, %ctaid.x;\n\
         \tmov.u32 %r2, %ntid.x;\n\
         \tmov.u32 %r3, %nctaid.x;\n\
         \tld.param.u32 %r4, [param_count];\n\
         \tcvt.u64.u32 %rd4, %r4;\n\
         \tcvt.u64.u32 %rd5, %r0;\n\
         \tmad.wide.u32 %rd0, %r1, %r2, %rd5;\n\
         \tmul.wide.u32 %rd1, %r3, %r2;\n\n\
         \tld.param.u64 %rd7, [param_input];\n\
         \tcvta.to.global.u64 %rd2, %rd7;\n\
         \tmov.f32 %f0, 0f00000000;\n\n\
         loop:\n\
         \tsetp.ge.u64 %p0, %rd0, %rd4;\n\
         \t@%p0 bra reduce_warp;\n\
         \tshl.b64 %rd3, %rd0, 2;\n\
         \tadd.u64 %rd6, %rd2, %rd3;\n\
         \tld.global.f32 %f1, [%rd6];\n\
         \tadd.rn.f32 %f0, %f0, %f1;\n\
         \tadd.u64 %rd0, %rd0, %rd1;\n\
         \tbra loop;\n\n\
         reduce_warp:\n",
    );
    for offset in [16u32, 8, 4, 2, 1] {
        let _ = write!(
            buf,
            "\tmov.b32 %r6, %f0;\n\
             \tshfl.sync.bfly.b32 %r7, %r6, {offset}, 0x1f, 0xffffffff;\n\
             \tmov.b32 %f1, %r7;\n\
             \tadd.rn.f32 %f0, %f0, %f1;\n"
        );
    }
    buf.push_str(
        "\n\tand.b32 %r8, %r0, 31;\n\
         \tshr.u32 %r9, %r0, 5;\n\
         \tsetp.ne.u32 %p1, %r8, 0;\n\
         \t@%p1 bra after_smem_store;\n\
         \tshl.b32 %r10, %r9, 2;\n\
         \tmov.u32 %r11, smem;\n\
         \tadd.u32 %r11, %r11, %r10;\n\
         \tst.shared.f32 [%r11], %f0;\n\
         after_smem_store:\n\
         \tbar.sync 0;\n\n\
         \tsetp.ge.u32 %p2, %r9, 1;\n\
         \t@%p2 bra done;\n\n\
         \tmov.f32 %f0, 0f00000000;\n\
         \tsetp.ge.u32 %p3, %r8, 8;\n\
         \t@%p3 bra reduce_final;\n\
         \tshl.b32 %r10, %r8, 2;\n\
         \tmov.u32 %r11, smem;\n\
         \tadd.u32 %r11, %r11, %r10;\n\
         \tld.shared.f32 %f0, [%r11];\n\n\
         reduce_final:\n",
    );
    for offset in [4u32, 2, 1] {
        let _ = write!(
            buf,
            "\tmov.b32 %r6, %f0;\n\
             \tshfl.sync.bfly.b32 %r7, %r6, {offset}, 0x1f, 0xffffffff;\n\
             \tmov.b32 %f1, %r7;\n\
             \tadd.rn.f32 %f0, %f0, %f1;\n"
        );
    }
    buf.push_str(
        "\n\tsetp.ne.u32 %p4, %r8, 0;\n\
         \t@%p4 bra done;\n\
         \tld.param.u64 %rd8, [param_partial_out];\n\
         \tcvta.to.global.u64 %rd9, %rd8;\n\
         \tmul.wide.u32 %rd3, %r1, 4;\n\
         \tadd.u64 %rd9, %rd9, %rd3;\n\
         \tst.global.f32 [%rd9], %f0;\n\n\
         done:\n\
         \tret;\n\
         }\n",
    );
    buf
}

/// Emits vectorized 128-bit PTX for a grid-stride block reduction writing one
/// partial sum per block.
///
/// Uses `ld.global.v4.f32` accumulating into 4 independent `f32` registers for
/// instruction-level parallelism, folds them before handling the `count & 3`
/// scalar tail on block 0 threads `0..3`, then performs warp-shuffle and
/// shared-memory reduction across 256 threads (8 warps). Requires 16-byte
/// aligned `input` base pointer and a fixed block size of 256 threads.
///
/// Parameter ABI order:
/// `(input: *const f32, partial_out: *mut f32, count: u32)`.
pub fn emit_reduce_sum_v4_f32(target: PtxTarget) -> String {
    let mut buf = String::with_capacity(3072);
    write_header(&mut buf, target);
    buf.push_str(
        ".visible .entry reduce_sum_v4_f32(\n\
         \t.param .u64 param_input,\n\
         \t.param .u64 param_partial_out,\n\
         \t.param .u32 param_count\n\
         )\n\
         .maxntid 256, 1, 1\n\
         {\n\
         \t.shared .align 4 .b8 smem[32];\n\
         \t.reg .pred %p<6>;\n\
         \t.reg .u32 %r<14>;\n\
         \t.reg .f32 %f<8>;\n\
         \t.reg .u64 %rd<10>;\n\n\
         \tmov.u32 %r0, %tid.x;\n\
         \tmov.u32 %r1, %ctaid.x;\n\
         \tmov.u32 %r2, %ntid.x;\n\
         \tmov.u32 %r3, %nctaid.x;\n\
         \tld.param.u32 %r4, [param_count];\n\
         \tshr.u32 %r12, %r4, 2;\n\
         \tand.b32 %r5, %r4, 3;\n\
         \tcvt.u64.u32 %rd4, %r12;\n\
         \tcvt.u64.u32 %rd5, %r0;\n\
         \tmad.wide.u32 %rd0, %r1, %r2, %rd5;\n\
         \tmul.wide.u32 %rd1, %r3, %r2;\n\n\
         \tld.param.u64 %rd7, [param_input];\n\
         \tcvta.to.global.u64 %rd2, %rd7;\n\
         \tmov.f32 %f0, 0f00000000;\n\
         \tmov.f32 %f1, 0f00000000;\n\
         \tmov.f32 %f2, 0f00000000;\n\
         \tmov.f32 %f3, 0f00000000;\n\n\
         loop:\n\
         \tsetp.ge.u64 %p0, %rd0, %rd4;\n\
         \t@%p0 bra fold_accum;\n\
         \tshl.b64 %rd3, %rd0, 4;\n\
         \tadd.u64 %rd6, %rd2, %rd3;\n\
         \tld.global.v4.f32 {%f4, %f5, %f6, %f7}, [%rd6];\n\
         \tadd.rn.f32 %f0, %f0, %f4;\n\
         \tadd.rn.f32 %f1, %f1, %f5;\n\
         \tadd.rn.f32 %f2, %f2, %f6;\n\
         \tadd.rn.f32 %f3, %f3, %f7;\n\
         \tadd.u64 %rd0, %rd0, %rd1;\n\
         \tbra loop;\n\n\
         fold_accum:\n\
         \tadd.rn.f32 %f0, %f0, %f1;\n\
         \tadd.rn.f32 %f2, %f2, %f3;\n\
         \tadd.rn.f32 %f0, %f0, %f2;\n\n\
         \tsetp.ne.u32 %p5, %r1, 0;\n\
         \tsetp.ge.or.u32 %p5, %r0, %r5, %p5;\n\
         \t@%p5 bra reduce_warp;\n\
         \tshl.b32 %r13, %r12, 2;\n\
         \tadd.u32 %r13, %r13, %r0;\n\
         \tmul.wide.u32 %rd3, %r13, 4;\n\
         \tadd.u64 %rd6, %rd2, %rd3;\n\
         \tld.global.f32 %f4, [%rd6];\n\
         \tadd.rn.f32 %f0, %f0, %f4;\n\n\
         reduce_warp:\n",
    );
    write_reduce_256_epilogue(&mut buf);
    buf
}

fn write_reduce_256_epilogue(buf: &mut String) {
    for offset in [16u32, 8, 4, 2, 1] {
        let _ = write!(
            buf,
            "\tmov.b32 %r6, %f0;\n\
             \tshfl.sync.bfly.b32 %r7, %r6, {offset}, 0x1f, 0xffffffff;\n\
             \tmov.b32 %f1, %r7;\n\
             \tadd.rn.f32 %f0, %f0, %f1;\n"
        );
    }
    buf.push_str(
        "\n\tand.b32 %r8, %r0, 31;\n\
         \tshr.u32 %r9, %r0, 5;\n\
         \tsetp.ne.u32 %p1, %r8, 0;\n\
         \t@%p1 bra after_smem_store;\n\
         \tshl.b32 %r10, %r9, 2;\n\
         \tmov.u32 %r11, smem;\n\
         \tadd.u32 %r11, %r11, %r10;\n\
         \tst.shared.f32 [%r11], %f0;\n\
         after_smem_store:\n\
         \tbar.sync 0;\n\n\
         \tsetp.ge.u32 %p2, %r9, 1;\n\
         \t@%p2 bra done;\n\n\
         \tmov.f32 %f0, 0f00000000;\n\
         \tsetp.ge.u32 %p3, %r8, 8;\n\
         \t@%p3 bra reduce_final;\n\
         \tshl.b32 %r10, %r8, 2;\n\
         \tmov.u32 %r11, smem;\n\
         \tadd.u32 %r11, %r11, %r10;\n\
         \tld.shared.f32 %f0, [%r11];\n\n\
         reduce_final:\n",
    );
    for offset in [4u32, 2, 1] {
        let _ = write!(
            buf,
            "\tmov.b32 %r6, %f0;\n\
             \tshfl.sync.bfly.b32 %r7, %r6, {offset}, 0x1f, 0xffffffff;\n\
             \tmov.b32 %f1, %r7;\n\
             \tadd.rn.f32 %f0, %f0, %f1;\n"
        );
    }
    buf.push_str(
        "\n\tsetp.ne.u32 %p4, %r8, 0;\n\
         \t@%p4 bra done;\n\
         \tld.param.u64 %rd8, [param_partial_out];\n\
         \tcvta.to.global.u64 %rd9, %rd8;\n\
         \tmul.wide.u32 %rd3, %r1, 4;\n\
         \tadd.u64 %rd9, %rd9, %rd3;\n\
         \tst.global.f32 [%rd9], %f0;\n\n\
         done:\n\
         \tret;\n\
         }\n",
    );
}

/// Emits PTX for a 16x16 shared-memory tiled `f32` matrix multiply
/// `C (m x n) = A (m x k) * B (k x n)`.
///
/// Requires block size `(16, 16, 1)` (256 threads). Out-of-bounds tile loads
/// zero-fill shared memory so every thread executes both `bar.sync 0` barriers
/// uniformly for arbitrary matrix dimensions `(m, n, k)`.
///
/// Parameter ABI order:
/// `(a: *const f32, b: *const f32, c: *mut f32, m: u32, n: u32, k: u32)`.
pub fn emit_matmul_tiled_f32(target: PtxTarget) -> String {
    let mut buf = String::with_capacity(4096);
    write_header(&mut buf, target);
    buf.push_str(
        ".visible .entry matmul_tiled_f32(\n\
         \t.param .u64 param_a,\n\
         \t.param .u64 param_b,\n\
         \t.param .u64 param_c,\n\
         \t.param .u32 param_m,\n\
         \t.param .u32 param_n,\n\
         \t.param .u32 param_k\n\
         )\n\
         {\n\
         \t.shared .align 4 .b8 smem_a[1024];\n\
         \t.shared .align 4 .b8 smem_b[1024];\n\
         \t.reg .pred %p<4>;\n\
         \t.reg .u32 %r<19>;\n\
         \t.reg .f32 %f<3>;\n\
         \t.reg .u64 %rd<10>;\n\n\
         \tmov.u32 %r0, %tid.x;\n\
         \tmov.u32 %r1, %tid.y;\n\
         \tmov.u32 %r2, %ctaid.x;\n\
         \tmov.u32 %r3, %ctaid.y;\n\
         \tshl.b32 %r4, %r3, 4;\n\
         \tadd.u32 %r4, %r4, %r1;\n\
         \tshl.b32 %r5, %r2, 4;\n\
         \tadd.u32 %r5, %r5, %r0;\n\
         \tld.param.u32 %r6, [param_m];\n\
         \tld.param.u32 %r7, [param_n];\n\
         \tld.param.u32 %r8, [param_k];\n\n\
         \tshr.u32 %r9, %r8, 4;\n\
         \tand.b32 %r10, %r8, 15;\n\
         \tsetp.ne.u32 %p0, %r10, 0;\n\
         \tselp.u32 %r10, 1, 0, %p0;\n\
         \tadd.u32 %r9, %r9, %r10;\n\n\
         \tshl.b32 %r11, %r1, 4;\n\
         \tadd.u32 %r11, %r11, %r0;\n\
         \tshl.b32 %r11, %r11, 2;\n\
         \tshl.b32 %r12, %r1, 6;\n\
         \tmov.u32 %r13, smem_a;\n\
         \tadd.u32 %r12, %r13, %r12;\n\
         \tshl.b32 %r13, %r0, 2;\n\
         \tmov.u32 %r14, smem_b;\n\
         \tadd.u32 %r13, %r14, %r13;\n\n\
         \tld.param.u64 %rd0, [param_a];\n\
         \tcvta.to.global.u64 %rd1, %rd0;\n\
         \tld.param.u64 %rd0, [param_b];\n\
         \tcvta.to.global.u64 %rd2, %rd0;\n\
         \tld.param.u64 %rd0, [param_c];\n\
         \tcvta.to.global.u64 %rd3, %rd0;\n\n\
         \tmov.f32 %f0, 0f00000000;\n\
         \tmov.u32 %r14, 0;\n\n\
         tile_loop:\n\
         \tsetp.ge.u32 %p0, %r14, %r9;\n\
         \t@%p0 bra store;\n\n\
         \tshl.b32 %r15, %r14, 4;\n\n\
         \tadd.u32 %r16, %r15, %r0;\n\
         \tsetp.lt.u32 %p1, %r4, %r6;\n\
         \tsetp.lt.and.u32 %p1, %r16, %r8, %p1;\n\
         \tmov.f32 %f1, 0f00000000;\n\
         \t@!%p1 bra store_a;\n\
         \tmul.wide.u32 %rd4, %r4, %r8;\n\
         \tcvt.u64.u32 %rd5, %r16;\n\
         \tadd.u64 %rd4, %rd4, %rd5;\n\
         \tshl.b64 %rd4, %rd4, 2;\n\
         \tadd.u64 %rd6, %rd1, %rd4;\n\
         \tld.global.f32 %f1, [%rd6];\n\
         store_a:\n\
         \tmov.u32 %r18, smem_a;\n\
         \tadd.u32 %r18, %r18, %r11;\n\
         \tst.shared.f32 [%r18], %f1;\n\n\
         \tadd.u32 %r17, %r15, %r1;\n\
         \tsetp.lt.u32 %p2, %r17, %r8;\n\
         \tsetp.lt.and.u32 %p2, %r5, %r7, %p2;\n\
         \tmov.f32 %f2, 0f00000000;\n\
         \t@!%p2 bra store_b;\n\
         \tmul.wide.u32 %rd4, %r17, %r7;\n\
         \tcvt.u64.u32 %rd5, %r5;\n\
         \tadd.u64 %rd4, %rd4, %rd5;\n\
         \tshl.b64 %rd4, %rd4, 2;\n\
         \tadd.u64 %rd6, %rd2, %rd4;\n\
         \tld.global.f32 %f2, [%rd6];\n\
         store_b:\n\
         \tmov.u32 %r18, smem_b;\n\
         \tadd.u32 %r18, %r18, %r11;\n\
         \tst.shared.f32 [%r18], %f2;\n\n\
         \tbar.sync 0;\n\n",
    );
    for j in 0..16u32 {
        let a_off = j * 4;
        let b_off = j * 64;
        if j == 0 {
            buf.push_str(
                "\tld.shared.f32 %f1, [%r12];\n\
                 \tld.shared.f32 %f2, [%r13];\n\
                 \tfma.rn.f32 %f0, %f1, %f2, %f0;\n",
            );
        } else {
            let _ = write!(
                buf,
                "\tld.shared.f32 %f1, [%r12+{a_off}];\n\
                 \tld.shared.f32 %f2, [%r13+{b_off}];\n\
                 \tfma.rn.f32 %f0, %f1, %f2, %f0;\n"
            );
        }
    }
    buf.push_str(
        "\n\tbar.sync 0;\n\
         \tadd.u32 %r14, %r14, 1;\n\
         \tbra tile_loop;\n\n\
         store:\n\
         \tsetp.lt.u32 %p3, %r4, %r6;\n\
         \tsetp.lt.and.u32 %p3, %r5, %r7, %p3;\n\
         \t@!%p3 bra done;\n\
         \tmul.wide.u32 %rd4, %r4, %r7;\n\
         \tcvt.u64.u32 %rd5, %r5;\n\
         \tadd.u64 %rd4, %rd4, %rd5;\n\
         \tshl.b64 %rd4, %rd4, 2;\n\
         \tadd.u64 %rd6, %rd3, %rd4;\n\
         \tst.global.f32 [%rd6], %f0;\n\n\
         done:\n\
         \tret;\n\
         }\n",
    );
    buf
}

/// Emits PTX for a 2D double-buffered register-tiled `f32` matrix multiply
/// `C (m x n) = A (m x k) * B (k x n)`.
///
/// Uses `BM = 128, BN = 128, BK = 8` with block `(16, 16, 1)` (256 threads),
/// where each thread computes an `8 x 8` output sub-tile (64 `fma.rn.f32`
/// accumulators in registers), with:
/// - CTA L2 cache swizzling (`GROUP_M = 8`) so concurrent waves share `A`/`B` slices;
/// - Double-buffered padded shared tiles (`smem_a[2][8][132]`, `smem_b[2][8][132]`,
///   `16,896` bytes total `.align 16`) for bank-conflict-free `ld.shared.v4.f32`;
/// - Double-buffered register fragments (`a_frag[2][8]`, `b_frag[2][8]`) overlapping
///   `LDS.128` loads with the 64 FMAs of the preceding `k` step;
/// - Aligned 128-bit `ld.global.v4.f32` `A`/`B` load fast path when `n % 4 == 0`,
///   `k % 4 == 0`, and `A`/`B` base pointers are 16-byte aligned (predicated for
///   arbitrary partial edge tiles), with a scalar fallback otherwise;
/// - Aligned 128-bit `st.global.v4.f32` epilogue stores when `n % 4 == 0` and `C`
///   is 16-byte aligned, with predicated scalar stores otherwise.
///
/// Parameter ABI order:
/// `(a: *const f32, b: *const f32, c: *mut f32, m: u32, n: u32, k: u32)`.
pub fn emit_matmul_regtiled_f32(target: PtxTarget) -> String {
    let mut buf = String::with_capacity(90_112);
    write_header(&mut buf, target);
    buf.push_str(
        ".visible .entry matmul_regtiled_f32(\n\
         \t.param .u64 param_a,\n\
         \t.param .u64 param_b,\n\
         \t.param .u64 param_c,\n\
         \t.param .u32 param_m,\n\
         \t.param .u32 param_n,\n\
         \t.param .u32 param_k\n\
         )\n\
         .maxntid 256, 1, 1\n\
         {\n\
         \t.shared .align 16 .b8 smem_a[8448];\n\
         \t.shared .align 16 .b8 smem_b[8448];\n\
         \t.reg .pred %p<11>;\n\
         \t.reg .u32 %r<36>;\n\
         \t.reg .f32 %f<104>;\n\
         \t.reg .u64 %rd<12>;\n\n\
         \tmov.u32 %r0, %tid.x;\n\
         \tmov.u32 %r1, %tid.y;\n\
         \tshl.b32 %r2, %r1, 4;\n\
         \tadd.u32 %r2, %r2, %r0;\n\n\
         \t// L2 cache CTA swizzling with GROUP_M = 8.\n\
         \tmov.u32 %r27, %ctaid.x;\n\
         \tmov.u32 %r28, %ctaid.y;\n\
         \tmov.u32 %r29, %nctaid.x;\n\
         \tmov.u32 %r30, %nctaid.y;\n\
         \tmad.lo.u32 %r31, %r28, %r29, %r27;\n\
         \tshl.b32 %r32, %r29, 3;\n\
         \tdiv.u32 %r33, %r31, %r32;\n\
         \tshl.b32 %r34, %r33, 3;\n\
         \tsub.u32 %r35, %r30, %r34;\n\
         \tmin.u32 %r35, %r35, 8;\n\
         \tmul.lo.u32 %r32, %r33, %r32;\n\
         \tsub.u32 %r31, %r31, %r32;\n\
         \trem.u32 %r28, %r31, %r35;\n\
         \tadd.u32 %r28, %r34, %r28;\n\
         \tdiv.u32 %r27, %r31, %r35;\n\
         \tshl.b32 %r3, %r28, 7;\n\
         \tshl.b32 %r4, %r27, 7;\n\n\
         \tld.param.u32 %r5, [param_m];\n\
         \tld.param.u32 %r6, [param_n];\n\
         \tld.param.u32 %r7, [param_k];\n\n\
         \tshr.u32 %r8, %r7, 3;\n\
         \tand.b32 %r9, %r7, 7;\n\
         \tsetp.ne.u32 %p0, %r9, 0;\n\
         \tselp.u32 %r9, 1, 0, %p0;\n\
         \tadd.u32 %r8, %r8, %r9;\n\n\
         \tshl.b32 %r19, %r1, 4;\n\
         \tmov.u32 %r17, smem_a;\n\
         \tadd.u32 %r17, %r17, %r19;\n\
         \tshl.b32 %r19, %r0, 4;\n\
         \tmov.u32 %r18, smem_b;\n\
         \tadd.u32 %r18, %r18, %r19;\n\n\
         \tld.param.u64 %rd5, [param_a];\n\
         \tcvta.to.global.u64 %rd0, %rd5;\n\
         \tld.param.u64 %rd5, [param_b];\n\
         \tcvta.to.global.u64 %rd1, %rd5;\n\
         \tld.param.u64 %rd5, [param_c];\n\
         \tcvta.to.global.u64 %rd2, %rd5;\n\n",
    );

    for acc in 0..64u32 {
        let _ = writeln!(buf, "\tmov.f32 %f{acc}, 0f00000000;");
    }

    // If k == 0, skip straight to store epilogue (writes zeros).
    buf.push_str(
        "\n\tsetp.eq.u32 %p0, %r8, 0;\n\
         \t@%p0 bra store;\n\n\
         \t// Fast aligned v4 load path when n % 4 == 0, k % 4 == 0, and A/B are 16B-aligned.\n\
         \tor.b32 %r19, %r6, %r7;\n\
         \tand.b32 %r19, %r19, 3;\n\
         \tsetp.ne.u32 %p10, %r19, 0;\n\
         \tor.b64 %rd9, %rd0, %rd1;\n\
         \tand.b64 %rd9, %rd9, 15;\n\
         \tsetp.ne.or.u64 %p10, %rd9, 0, %p10;\n\
         \t@%p10 bra scalar_path;\n\n\
         \t// ---- Aligned v4 A/B path (handles partial BM/BN/BK edge tiles) ----\n\
         \tshr.u32 %r11, %r2, 1;\n\
         \tand.b32 %r12, %r2, 1;\n\
         \tshl.b32 %r12, %r12, 2;\n\
         \tshr.u32 %r13, %r2, 5;\n\
         \tand.b32 %r14, %r2, 31;\n\
         \tshl.b32 %r14, %r14, 2;\n\n\
         \tmad.lo.u32 %r19, %r12, 132, %r11;\n\
         \tshl.b32 %r19, %r19, 2;\n\
         \tmov.u32 %r15, smem_a;\n\
         \tadd.u32 %r15, %r15, %r19;\n\
         \tmad.lo.u32 %r19, %r13, 132, %r14;\n\
         \tshl.b32 %r19, %r19, 2;\n\
         \tmov.u32 %r16, smem_b;\n\
         \tadd.u32 %r16, %r16, %r19;\n\n\
         \tadd.u32 %r19, %r3, %r11;\n\
         \tsetp.lt.u32 %p1, %r19, %r5;\n\
         \tadd.u32 %r20, %r4, %r14;\n\
         \tsetp.lt.u32 %p5, %r20, %r6;\n\n\
         \tmul.wide.u32 %rd5, %r19, %r7;\n\
         \tcvt.u64.u32 %rd6, %r12;\n\
         \tadd.u64 %rd5, %rd5, %rd6;\n\
         \tshl.b64 %rd5, %rd5, 2;\n\
         \tadd.u64 %rd0, %rd0, %rd5;\n\n\
         \tmul.wide.u32 %rd5, %r13, %r6;\n\
         \tcvt.u64.u32 %rd6, %r20;\n\
         \tadd.u64 %rd5, %rd5, %rd6;\n\
         \tshl.b64 %rd5, %rd5, 2;\n\
         \tadd.u64 %rd1, %rd1, %rd5;\n\
         \tcvt.u64.u32 %rd4, %r6;\n\
         \tshl.b64 %rd4, %rd4, 5;\n\n\
         \t// Branchless unpredicated fast path for full interior 128x128 tiles with k % 8 == 0.\n\
         \tsetp.ge.u32 %p2, %r5, 128;\n\
         \tsub.u32 %r21, %r5, 128;\n\
         \tsetp.le.and.u32 %p2, %r3, %r21, %p2;\n\
         \tsetp.ge.u32 %p3, %r6, 128;\n\
         \tsub.u32 %r21, %r6, 128;\n\
         \tsetp.le.and.u32 %p3, %r4, %r21, %p3;\n\
         \tand.pred %p2, %p2, %p3;\n\
         \tand.b32 %r21, %r7, 7;\n\
         \tsetp.eq.and.u32 %p2, %r21, 0, %p2;\n\
         \t@!%p2 bra v4_edge_pro;\n\n\
         \tld.global.v4.f32 {%f96, %f97, %f98, %f99}, [%rd0];\n\
         \tld.global.v4.f32 {%f100, %f101, %f102, %f103}, [%rd1];\n\
         \tst.shared.f32 [%r15], %f96;\n\
         \tst.shared.f32 [%r15+528], %f97;\n\
         \tst.shared.f32 [%r15+1056], %f98;\n\
         \tst.shared.f32 [%r15+1584], %f99;\n\
         \tst.shared.v4.f32 [%r16], {%f100, %f101, %f102, %f103};\n\
         \tbar.sync 0;\n\
         \tadd.u64 %rd0, %rd0, 32;\n\
         \tadd.u64 %rd1, %rd1, %rd4;\n\
         \tmov.u32 %r9, 0;\n\n\
         v4_fast_loop:\n\
         \tadd.u32 %r22, %r9, 1;\n\
         \tsetp.lt.u32 %p0, %r22, %r8;\n\
         \tand.b32 %r23, %r9, 1;\n\
         \tsetp.ne.u32 %p9, %r23, 0;\n\
         \tselp.u32 %r24, 4224, 0, %p9;\n\
         \tselp.u32 %r25, 0, 4224, %p9;\n\
         \tadd.u32 %r19, %r17, %r24;\n\
         \tadd.u32 %r20, %r18, %r24;\n\
         \t@!%p0 bra v4_fast_compute;\n\
         \tld.global.v4.f32 {%f96, %f97, %f98, %f99}, [%rd0];\n\
         \tld.global.v4.f32 {%f100, %f101, %f102, %f103}, [%rd1];\n\
         v4_fast_compute:\n",
    );

    let emit_v4_loads = |buf: &mut String, pfx: &str| {
        let _ = write!(
            buf,
            "\tadd.u32 %r21, %r10, %r12;\n\
             \tsetp.lt.and.u32 %p9, %r21, %r7, %p1;\n\
             \tmov.f32 %f96, 0f00000000;\n\
             \tmov.f32 %f97, 0f00000000;\n\
             \tmov.f32 %f98, 0f00000000;\n\
             \tmov.f32 %f99, 0f00000000;\n\
             \t@%p9 ld.global.v4.f32 {{%f96, %f97, %f98, %f99}}, [%rd0];\n\
             \tadd.u32 %r21, %r10, %r13;\n\
             \tsetp.lt.and.u32 %p9, %r21, %r7, %p5;\n\
             \tmov.f32 %f100, 0f00000000;\n\
             \tmov.f32 %f101, 0f00000000;\n\
             \tmov.f32 %f102, 0f00000000;\n\
             \tmov.f32 %f103, 0f00000000;\n\
             \t@%p9 ld.global.v4.f32 {{%f100, %f101, %f102, %f103}}, [%rd1];\n\
             {pfx}_done:\n"
        );
    };

    let emit_db_compute = |buf: &mut String| {
        let load_k = |buf: &mut String, kk: u32, slot: u32| {
            let base_off = kk * 528;
            let hi_off = base_off + 256;
            let fb = 64 + slot * 16;
            if base_off == 0 {
                let _ = write!(
                    buf,
                    "\tld.shared.v4.f32 {{%f{fb}, %f{}, %f{}, %f{}}}, [%r19];\n\
                     \tld.shared.v4.f32 {{%f{}, %f{}, %f{}, %f{}}}, [%r19+256];\n\
                     \tld.shared.v4.f32 {{%f{}, %f{}, %f{}, %f{}}}, [%r20];\n\
                     \tld.shared.v4.f32 {{%f{}, %f{}, %f{}, %f{}}}, [%r20+256];\n",
                    fb + 1,
                    fb + 2,
                    fb + 3,
                    fb + 4,
                    fb + 5,
                    fb + 6,
                    fb + 7,
                    fb + 8,
                    fb + 9,
                    fb + 10,
                    fb + 11,
                    fb + 12,
                    fb + 13,
                    fb + 14,
                    fb + 15,
                );
            } else {
                let _ = write!(
                    buf,
                    "\tld.shared.v4.f32 {{%f{fb}, %f{}, %f{}, %f{}}}, [%r19+{base_off}];\n\
                     \tld.shared.v4.f32 {{%f{}, %f{}, %f{}, %f{}}}, [%r19+{hi_off}];\n\
                     \tld.shared.v4.f32 {{%f{}, %f{}, %f{}, %f{}}}, [%r20+{base_off}];\n\
                     \tld.shared.v4.f32 {{%f{}, %f{}, %f{}, %f{}}}, [%r20+{hi_off}];\n",
                    fb + 1,
                    fb + 2,
                    fb + 3,
                    fb + 4,
                    fb + 5,
                    fb + 6,
                    fb + 7,
                    fb + 8,
                    fb + 9,
                    fb + 10,
                    fb + 11,
                    fb + 12,
                    fb + 13,
                    fb + 14,
                    fb + 15,
                );
            }
        };
        load_k(buf, 0, 0);
        for kk in 0..8u32 {
            let cur = kk & 1;
            let nxt = cur ^ 1;
            if kk + 1 < 8 {
                load_k(buf, kk + 1, nxt);
            }
            let fb = 64 + cur * 16;
            for i in 0..8u32 {
                let a_reg = fb + i;
                for j in 0..8u32 {
                    let b_reg = fb + 8 + j;
                    let acc = i * 8 + j;
                    let _ = writeln!(buf, "\tfma.rn.f32 %f{acc}, %f{a_reg}, %f{b_reg}, %f{acc};");
                }
            }
        }
    };

    emit_db_compute(&mut buf);
    buf.push_str(
        "\n\t@!%p0 bra store;\n\
         \tadd.u32 %r21, %r15, %r25;\n\
         \tadd.u32 %r26, %r16, %r25;\n\
         \tst.shared.f32 [%r21], %f96;\n\
         \tst.shared.f32 [%r21+528], %f97;\n\
         \tst.shared.f32 [%r21+1056], %f98;\n\
         \tst.shared.f32 [%r21+1584], %f99;\n\
         \tst.shared.v4.f32 [%r26], {%f100, %f101, %f102, %f103};\n\
         \tbar.sync 0;\n\
         \tadd.u64 %rd0, %rd0, 32;\n\
         \tadd.u64 %rd1, %rd1, %rd4;\n\
         \tmov.u32 %r9, %r22;\n\
         \tbra v4_fast_loop;\n\n\
         v4_edge_pro:\n\
         \tmov.u32 %r10, 0;\n",
    );
    emit_v4_loads(&mut buf, "v4_pro");
    buf.push_str(
        "\tst.shared.f32 [%r15], %f96;\n\
         \tst.shared.f32 [%r15+528], %f97;\n\
         \tst.shared.f32 [%r15+1056], %f98;\n\
         \tst.shared.f32 [%r15+1584], %f99;\n\
         \tst.shared.v4.f32 [%r16], {%f100, %f101, %f102, %f103};\n\
         \tbar.sync 0;\n\
         \tadd.u64 %rd0, %rd0, 32;\n\
         \tadd.u64 %rd1, %rd1, %rd4;\n\
         \tmov.u32 %r9, 0;\n\n\
         v4_tile_loop:\n\
         \tadd.u32 %r22, %r9, 1;\n\
         \tsetp.lt.u32 %p0, %r22, %r8;\n\
         \tand.b32 %r23, %r9, 1;\n\
         \tsetp.ne.u32 %p9, %r23, 0;\n\
         \tselp.u32 %r24, 4224, 0, %p9;\n\
         \tselp.u32 %r25, 0, 4224, %p9;\n\
         \tadd.u32 %r19, %r17, %r24;\n\
         \tadd.u32 %r20, %r18, %r24;\n\
         \t@!%p0 bra v4_do_compute;\n\
         \tshl.b32 %r10, %r22, 3;\n",
    );
    emit_v4_loads(&mut buf, "v4_lp");
    buf.push_str("\nv4_do_compute:\n");
    emit_db_compute(&mut buf);
    buf.push_str(
        "\n\t@!%p0 bra store;\n\
         \tadd.u32 %r21, %r15, %r25;\n\
         \tadd.u32 %r26, %r16, %r25;\n\
         \tst.shared.f32 [%r21], %f96;\n\
         \tst.shared.f32 [%r21+528], %f97;\n\
         \tst.shared.f32 [%r21+1056], %f98;\n\
         \tst.shared.f32 [%r21+1584], %f99;\n\
         \tst.shared.v4.f32 [%r26], {%f100, %f101, %f102, %f103};\n\
         \tbar.sync 0;\n\
         \tadd.u64 %rd0, %rd0, 32;\n\
         \tadd.u64 %rd1, %rd1, %rd4;\n\
         \tmov.u32 %r9, %r22;\n\
         \tbra v4_tile_loop;\n\n\
         scalar_path:\n\
         \tshr.u32 %r11, %r2, 3;\n\
         \tand.b32 %r12, %r2, 7;\n\
         \tshr.u32 %r13, %r2, 5;\n\
         \tand.b32 %r14, %r2, 31;\n\n\
         \tmad.lo.u32 %r19, %r12, 132, %r11;\n\
         \tshl.b32 %r19, %r19, 2;\n\
         \tmov.u32 %r15, smem_a;\n\
         \tadd.u32 %r15, %r15, %r19;\n\
         \tmad.lo.u32 %r19, %r13, 132, %r14;\n\
         \tshl.b32 %r19, %r19, 2;\n\
         \tmov.u32 %r16, smem_b;\n\
         \tadd.u32 %r16, %r16, %r19;\n\n\
         \tadd.u32 %r19, %r3, %r11;\n\
         \tsetp.lt.u32 %p1, %r19, %r5;\n\
         \tadd.u32 %r20, %r19, 32;\n\
         \tsetp.lt.u32 %p2, %r20, %r5;\n\
         \tadd.u32 %r20, %r19, 64;\n\
         \tsetp.lt.u32 %p3, %r20, %r5;\n\
         \tadd.u32 %r20, %r19, 96;\n\
         \tsetp.lt.u32 %p4, %r20, %r5;\n\n\
         \tadd.u32 %r20, %r4, %r14;\n\
         \tsetp.lt.u32 %p5, %r20, %r6;\n\
         \tadd.u32 %r21, %r20, 32;\n\
         \tsetp.lt.u32 %p6, %r21, %r6;\n\
         \tadd.u32 %r21, %r20, 64;\n\
         \tsetp.lt.u32 %p7, %r21, %r6;\n\
         \tadd.u32 %r21, %r20, 96;\n\
         \tsetp.lt.u32 %p8, %r21, %r6;\n\n\
         \tmul.wide.u32 %rd5, %r19, %r7;\n\
         \tcvt.u64.u32 %rd6, %r12;\n\
         \tadd.u64 %rd5, %rd5, %rd6;\n\
         \tshl.b64 %rd5, %rd5, 2;\n\
         \tadd.u64 %rd0, %rd0, %rd5;\n\
         \tcvt.u64.u32 %rd3, %r7;\n\
         \tshl.b64 %rd3, %rd3, 7;\n\n\
         \tmul.wide.u32 %rd5, %r13, %r6;\n\
         \tcvt.u64.u32 %rd6, %r20;\n\
         \tadd.u64 %rd5, %rd5, %rd6;\n\
         \tshl.b64 %rd5, %rd5, 2;\n\
         \tadd.u64 %rd1, %rd1, %rd5;\n\
         \tcvt.u64.u32 %rd4, %r6;\n\
         \tshl.b64 %rd4, %rd4, 5;\n\n",
    );

    let emit_scalar_loads = |buf: &mut String, prefix: &str| {
        let _ = write!(
            buf,
            "\tadd.u32 %r21, %r10, %r12;\n\
             \tsetp.lt.u32 %p9, %r21, %r7;\n\
             \tmov.f32 %f96, 0f00000000;\n\
             \tmov.f32 %f97, 0f00000000;\n\
             \tmov.f32 %f98, 0f00000000;\n\
             \tmov.f32 %f99, 0f00000000;\n\
             \t@!%p9 bra {prefix}_skip_a;\n\
             \t@%p1 ld.global.f32 %f96, [%rd0];\n\
             \tadd.u64 %rd5, %rd0, %rd3;\n\
             \t@%p2 ld.global.f32 %f97, [%rd5];\n\
             \tadd.u64 %rd5, %rd5, %rd3;\n\
             \t@%p3 ld.global.f32 %f98, [%rd5];\n\
             \tadd.u64 %rd5, %rd5, %rd3;\n\
             \t@%p4 ld.global.f32 %f99, [%rd5];\n\
             {prefix}_skip_a:\n\
             \tadd.u32 %r21, %r10, %r13;\n\
             \tsetp.lt.u32 %p9, %r21, %r7;\n\
             \tmov.f32 %f100, 0f00000000;\n\
             \tmov.f32 %f101, 0f00000000;\n\
             \tmov.f32 %f102, 0f00000000;\n\
             \tmov.f32 %f103, 0f00000000;\n\
             \t@!%p9 bra {prefix}_skip_b;\n\
             \t@%p5 ld.global.f32 %f100, [%rd1];\n\
             \t@%p6 ld.global.f32 %f101, [%rd1+128];\n\
             \t@%p7 ld.global.f32 %f102, [%rd1+256];\n\
             \t@%p8 ld.global.f32 %f103, [%rd1+384];\n\
             {prefix}_skip_b:\n"
        );
    };

    buf.push_str("\tmov.u32 %r10, 0;\n");
    emit_scalar_loads(&mut buf, "pro");
    buf.push_str(
        "\tst.shared.f32 [%r15], %f96;\n\
         \tst.shared.f32 [%r15+128], %f97;\n\
         \tst.shared.f32 [%r15+256], %f98;\n\
         \tst.shared.f32 [%r15+384], %f99;\n\
         \tst.shared.f32 [%r16], %f100;\n\
         \tst.shared.f32 [%r16+128], %f101;\n\
         \tst.shared.f32 [%r16+256], %f102;\n\
         \tst.shared.f32 [%r16+384], %f103;\n\
         \tbar.sync 0;\n\
         \tadd.u64 %rd0, %rd0, 32;\n\
         \tadd.u64 %rd1, %rd1, %rd4;\n\
         \tmov.u32 %r9, 0;\n\n\
         tile_loop:\n\
         \tadd.u32 %r22, %r9, 1;\n\
         \tsetp.lt.u32 %p0, %r22, %r8;\n\
         \tand.b32 %r23, %r9, 1;\n\
         \tsetp.ne.u32 %p9, %r23, 0;\n\
         \tselp.u32 %r24, 4224, 0, %p9;\n\
         \tselp.u32 %r25, 0, 4224, %p9;\n\
         \tadd.u32 %r19, %r17, %r24;\n\
         \tadd.u32 %r20, %r18, %r24;\n\
         \t@!%p0 bra do_compute;\n\
         \tshl.b32 %r10, %r22, 3;\n",
    );
    emit_scalar_loads(&mut buf, "lp");
    buf.push_str("\ndo_compute:\n");
    emit_db_compute(&mut buf);
    buf.push_str(
        "\n\t@!%p0 bra store;\n\
         \tadd.u32 %r21, %r15, %r25;\n\
         \tadd.u32 %r26, %r16, %r25;\n\
         \tst.shared.f32 [%r21], %f96;\n\
         \tst.shared.f32 [%r21+128], %f97;\n\
         \tst.shared.f32 [%r21+256], %f98;\n\
         \tst.shared.f32 [%r21+384], %f99;\n\
         \tst.shared.f32 [%r26], %f100;\n\
         \tst.shared.f32 [%r26+128], %f101;\n\
         \tst.shared.f32 [%r26+256], %f102;\n\
         \tst.shared.f32 [%r26+384], %f103;\n\
         \tbar.sync 0;\n\
         \tadd.u64 %rd0, %rd0, 32;\n\
         \tadd.u64 %rd1, %rd1, %rd4;\n\
         \tmov.u32 %r9, %r22;\n\
         \tbra tile_loop;\n\n\
         store:\n\
         \tshl.b32 %r19, %r1, 2;\n\
         \tadd.u32 %r19, %r3, %r19;\n\
         \tshl.b32 %r20, %r0, 2;\n\
         \tadd.u32 %r20, %r4, %r20;\n\
         \tand.b32 %r23, %r6, 3;\n\
         \tsetp.ne.u32 %p10, %r23, 0;\n\
         \tand.b64 %rd9, %rd2, 15;\n\
         \tsetp.ne.or.u64 %p10, %rd9, 0, %p10;\n\
         \t@%p10 bra store_scalar;\n\n",
    );

    // Vectorized 128-bit epilogue stores (`st.global.v4.f32`).
    for i in 0..8u32 {
        let row_off = if i < 4 { i } else { 60 + i };
        if row_off == 0 {
            buf.push_str("\tmov.u32 %r21, %r19;\n");
        } else {
            let _ = writeln!(buf, "\tadd.u32 %r21, %r19, {row_off};");
        }
        let f0 = i * 8;
        let _ = write!(
            buf,
            "\tsetp.lt.u32 %p3, %r21, %r5;\n\
             \tmul.wide.u32 %rd6, %r21, %r6;\n\
             \tcvt.u64.u32 %rd7, %r20;\n\
             \tadd.u64 %rd5, %rd6, %rd7;\n\
             \tshl.b64 %rd5, %rd5, 2;\n\
             \tadd.u64 %rd8, %rd2, %rd5;\n\
             \tsetp.lt.and.u32 %p4, %r20, %r6, %p3;\n\
             \t@%p4 st.global.v4.f32 [%rd8], {{%f{f0}, %f{}, %f{}, %f{}}};\n\
             \tadd.u32 %r22, %r20, 64;\n\
             \tsetp.lt.and.u32 %p4, %r22, %r6, %p3;\n\
             \t@%p4 st.global.v4.f32 [%rd8+256], {{%f{}, %f{}, %f{}, %f{}}};\n",
            f0 + 1,
            f0 + 2,
            f0 + 3,
            f0 + 4,
            f0 + 5,
            f0 + 6,
            f0 + 7,
        );
    }

    buf.push_str("\tbra done;\n\nstore_scalar:\n");
    for i in 0..8u32 {
        let row_off = if i < 4 { i } else { 60 + i };
        if row_off == 0 {
            buf.push_str("\tmov.u32 %r21, %r19;\n");
        } else {
            let _ = writeln!(buf, "\tadd.u32 %r21, %r19, {row_off};");
        }
        buf.push_str(
            "\tsetp.lt.u32 %p3, %r21, %r5;\n\
             \tmul.wide.u32 %rd6, %r21, %r6;\n",
        );
        for j in 0..8u32 {
            let col_off = if j < 4 { j } else { 60 + j };
            let acc = i * 8 + j;
            if col_off == 0 {
                buf.push_str("\tmov.u32 %r22, %r20;\n");
            } else {
                let _ = writeln!(buf, "\tadd.u32 %r22, %r20, {col_off};");
            }
            let _ = write!(
                buf,
                "\tsetp.lt.and.u32 %p4, %r22, %r6, %p3;\n\
                 \tcvt.u64.u32 %rd7, %r22;\n\
                 \tadd.u64 %rd5, %rd6, %rd7;\n\
                 \tshl.b64 %rd5, %rd5, 2;\n\
                 \tadd.u64 %rd8, %rd2, %rd5;\n\
                 \t@%p4 st.global.f32 [%rd8], %f{acc};\n"
            );
        }
    }

    buf.push_str(
        "\ndone:\n\
         \tret;\n\
         }\n",
    );
    buf
}

/// Emits PTX for a TF32 Tensor Core matrix multiply `C (m x n) = A (m x k) * B (k x n)`
/// using `mma.sync.aligned.m16n8k8.row.col.f32.tf32.tf32.f32` (requires `sm_80`+).
///
/// Uses `BM = 128, BN = 64, BK = 16` with a `(128, 1, 1)` thread block (4 warps
/// arranged `2 x 2`, each computing `64 x 32` = `4 x 4` MMA tiles = `64` FP32
/// accumulators), CTA L2 cache swizzling (`GROUP_M = 4`), padded bank-conflict-free
/// double-buffered shared memory (`smem_a[2][128][20]` + `smem_b[2][16][72]` =
/// `29,696` bytes total `.align 16`), double-buffered `A`/`B` MMA fragments,
/// `cp.async.cg.shared.global` 16-byte async copies on aligned inputs (with
/// branchless full-tile fast path and `src-size` zero-fill edge path), a scalar
/// fallback for unaligned dimensions/pointers, and `st.global.v2.f32` epilogue
/// stores when `n % 2 == 0` and `C` is 8-byte aligned.
///
/// Parameter ABI order:
/// `(a: *const f32, b: *const f32, c: *mut f32, m: u32, n: u32, k: u32)`.
pub fn emit_matmul_tf32_tc(target: PtxTarget) -> String {
    const A_STRIDE: u32 = 20; // BK (16) + 4 pad (80 B, 0-way bank conflicts)
    const B_STRIDE: u32 = 72; // BN (64) + 8 pad (288 B, 0-way bank conflicts)
    const A_STAGE_BYTES: u32 = 128 * A_STRIDE * 4; // 10,240 B
    const B_STAGE_BYTES: u32 = 16 * B_STRIDE * 4; // 4,608 B
    const A_TOTAL_BYTES: u32 = A_STAGE_BYTES * 2; // 20,480 B
    const B_TOTAL_BYTES: u32 = B_STAGE_BYTES * 2; // 9,216 B
    const A_RPS: u32 = 32; // 4 async v4 loads per thread -> rows +0, +32, +64, +96
    const B_RPS: u32 = 8; // 2 async v4 loads per thread -> rows +0, +8

    let mut buf = String::with_capacity(57_344);
    write_header(&mut buf, target);
    let _ = write!(
        buf,
        ".visible .entry matmul_tf32_tc(\n\
         \t.param .u64 param_a,\n\
         \t.param .u64 param_b,\n\
         \t.param .u64 param_c,\n\
         \t.param .u32 param_m,\n\
         \t.param .u32 param_n,\n\
         \t.param .u32 param_k\n\
         )\n\
         .maxntid 128, 1, 1\n\
         {{\n\
         \t.shared .align 16 .b8 smem_a[{A_TOTAL_BYTES}];\n\
         \t.shared .align 16 .b8 smem_b[{B_TOTAL_BYTES}];\n\
         \t.reg .pred %p<12>;\n\
         \t.reg .u32 %r<48>;\n\
         \t.reg .b32 %ra<32>;\n\
         \t.reg .b32 %rb<4>;\n\
         \t.reg .f32 %ft<16>;\n\
         \t.reg .f32 %d<64>;\n\
         \t.reg .u64 %rd<14>;\n\n\
         \tmov.u32 %r0, %tid.x;\n\
         \tshr.u32 %r1, %r0, 5;\n\
         \tand.b32 %r2, %r0, 31;\n\
         \tshr.u32 %r3, %r2, 2;\n\
         \tand.b32 %r4, %r2, 3;\n\
         \tshr.u32 %r5, %r1, 1;\n\
         \tshl.b32 %r5, %r5, 6;\n\
         \tand.b32 %r6, %r1, 1;\n\
         \tshl.b32 %r6, %r6, 5;\n\n\
         \t// L2 cache CTA swizzling with GROUP_M = 4.\n\
         \tmov.u32 %r27, %ctaid.x;\n\
         \tmov.u32 %r28, %ctaid.y;\n\
         \tmov.u32 %r29, %nctaid.x;\n\
         \tmov.u32 %r30, %nctaid.y;\n\
         \tmad.lo.u32 %r31, %r28, %r29, %r27;\n\
         \tshl.b32 %r32, %r29, 2;\n\
         \tdiv.u32 %r33, %r31, %r32;\n\
         \tshl.b32 %r34, %r33, 2;\n\
         \tsub.u32 %r35, %r30, %r34;\n\
         \tmin.u32 %r35, %r35, 4;\n\
         \tmul.lo.u32 %r32, %r33, %r32;\n\
         \tsub.u32 %r31, %r31, %r32;\n\
         \trem.u32 %r28, %r31, %r35;\n\
         \tadd.u32 %r28, %r34, %r28;\n\
         \tdiv.u32 %r27, %r31, %r35;\n\
         \tshl.b32 %r7, %r28, 7;\n\
         \tshl.b32 %r8, %r27, 6;\n\n\
         \tld.param.u32 %r9, [param_m];\n\
         \tld.param.u32 %r10, [param_n];\n\
         \tld.param.u32 %r11, [param_k];\n\
         \tshr.u32 %r12, %r11, 4;\n\
         \tand.b32 %r40, %r11, 15;\n\
         \tsetp.ne.u32 %p0, %r40, 0;\n\
         \tselp.u32 %r40, 1, 0, %p0;\n\
         \tadd.u32 %r12, %r12, %r40;\n\n\
         \tld.param.u64 %rd0, [param_a];\n\
         \tcvta.to.global.u64 %rd0, %rd0;\n\
         \tld.param.u64 %rd1, [param_b];\n\
         \tcvta.to.global.u64 %rd1, %rd1;\n\
         \tld.param.u64 %rd2, [param_c];\n\
         \tcvta.to.global.u64 %rd2, %rd2;\n\n"
    );

    for acc in 0..64u32 {
        let _ = writeln!(buf, "\tmov.f32 %d{acc}, 0f00000000;");
    }

    let _ = write!(
        buf,
        "\n\tsetp.eq.u32 %p0, %r12, 0;\n\
         \t@%p0 bra tc_store;\n\n\
         \tshr.u32 %r13, %r0, 2;\n\
         \tand.b32 %r14, %r0, 3;\n\
         \tshl.b32 %r14, %r14, 2;\n\
         \tshr.u32 %r15, %r0, 4;\n\
         \tand.b32 %r16, %r0, 15;\n\
         \tshl.b32 %r16, %r16, 2;\n\n\
         \tmad.lo.u32 %r17, %r13, {A_STRIDE}, %r14;\n\
         \tshl.b32 %r17, %r17, 2;\n\
         \tmov.u32 %r21, smem_a;\n\
         \tadd.u32 %r17, %r17, %r21;\n\
         \tmad.lo.u32 %r18, %r15, {B_STRIDE}, %r16;\n\
         \tshl.b32 %r18, %r18, 2;\n\
         \tmov.u32 %r21, smem_b;\n\
         \tadd.u32 %r18, %r18, %r21;\n\n\
         \tadd.u32 %r19, %r5, %r3;\n\
         \tmad.lo.u32 %r19, %r19, {A_STRIDE}, %r4;\n\
         \tshl.b32 %r19, %r19, 2;\n\
         \tmov.u32 %r21, smem_a;\n\
         \tadd.u32 %r19, %r19, %r21;\n\
         \tadd.u32 %r20, %r6, %r3;\n\
         \tmad.lo.u32 %r20, %r4, {B_STRIDE}, %r20;\n\
         \tshl.b32 %r20, %r20, 2;\n\
         \tmov.u32 %r21, smem_b;\n\
         \tadd.u32 %r20, %r20, %r21;\n\n\
         \t// Branch to scalar fallback when n or k is not a multiple of 4 or A/B unaligned.\n\
         \tor.b32 %r40, %r10, %r11;\n\
         \tand.b32 %r40, %r40, 3;\n\
         \tsetp.ne.u32 %p10, %r40, 0;\n\
         \tor.b64 %rd11, %rd0, %rd1;\n\
         \tand.b64 %rd11, %rd11, 15;\n\
         \tsetp.ne.or.u64 %p10, %rd11, 0, %p10;\n\
         \t@%p10 bra tc_scalar_path;\n\n\
         \t// ---- Aligned cp.async.cg 16B double-buffered fast path ----\n\
         \tadd.u32 %r21, %r7, %r13;\n\
         \tmul.wide.u32 %rd5, %r21, %r11;\n\
         \tcvt.u64.u32 %rd6, %r14;\n\
         \tadd.u64 %rd5, %rd5, %rd6;\n\
         \tshl.b64 %rd5, %rd5, 2;\n\
         \tadd.u64 %rd0, %rd0, %rd5;\n\
         \tcvt.u64.u32 %rd3, %r11;\n\
         \tmul.lo.u64 %rd3, %rd3, {};\n\n\
         \tadd.u32 %r21, %r8, %r16;\n\
         \tmul.wide.u32 %rd5, %r15, %r10;\n\
         \tcvt.u64.u32 %rd6, %r21;\n\
         \tadd.u64 %rd5, %rd5, %rd6;\n\
         \tshl.b64 %rd5, %rd5, 2;\n\
         \tadd.u64 %rd1, %rd1, %rd5;\n\
         \tcvt.u64.u32 %rd4, %r10;\n\
         \tmul.lo.u64 %rd4, %rd4, {};\n\
         \tcvt.u64.u32 %rd7, %r10;\n\
         \tmul.lo.u64 %rd7, %rd7, 64;\n\n\
         \t// Loop-invariant full-tile predicates for M >= 128 and N >= 64 without overflow.\n\
         \tsetp.ge.u32 %p8, %r9, 128;\n\
         \tsub.u32 %r40, %r9, 128;\n\
         \tsetp.le.and.u32 %p8, %r7, %r40, %p8;\n\
         \tsetp.ge.u32 %p9, %r10, 64;\n\
         \tsub.u32 %r40, %r10, 64;\n\
         \tsetp.le.and.u32 %p9, %r8, %r40, %p9;\n\
         \tand.pred %p8, %p8, %p9;\n\
         \tsetp.lt.u32 %p9, %r21, %r10;\n\n",
        A_RPS * 4,
        B_RPS * 4,
    );

    let emit_cp_async_tile = |buf: &mut String, tag: &str, k_base_reg: &str| {
        let _ = write!(
            buf,
            "\tsetp.ge.u32 %p5, %r11, 16;\n\
             \tsub.u32 %r40, %r11, 16;\n\
             \tsetp.le.and.u32 %p5, {k_base_reg}, %r40, %p5;\n\
             \tand.pred %p5, %p5, %p8;\n\
             \t@!%p5 bra {tag}_edge;\n\
             \tcp.async.cg.shared.global [%r23], [%rd0], 16;\n\
             \tmad.lo.u64 %rd8, %rd3, 1, %rd0;\n\
             \tcp.async.cg.shared.global [%r23+{}], [%rd8], 16;\n\
             \tmad.lo.u64 %rd8, %rd3, 2, %rd0;\n\
             \tcp.async.cg.shared.global [%r23+{}], [%rd8], 16;\n\
             \tmad.lo.u64 %rd8, %rd3, 3, %rd0;\n\
             \tcp.async.cg.shared.global [%r23+{}], [%rd8], 16;\n\
             \tcp.async.cg.shared.global [%r24], [%rd1], 16;\n\
             \tmad.lo.u64 %rd8, %rd4, 1, %rd1;\n\
             \tcp.async.cg.shared.global [%r24+{}], [%rd8], 16;\n\
             \tbra {tag}_commit;\n\
             {tag}_edge:\n\
             \tadd.u32 %r41, {k_base_reg}, %r14;\n\
             \tsetp.lt.u32 %p6, %r41, %r11;\n",
            A_RPS * A_STRIDE * 4,
            2 * A_RPS * A_STRIDE * 4,
            3 * A_RPS * A_STRIDE * 4,
            B_RPS * B_STRIDE * 4,
        );
        for al in 0..4u32 {
            let sa = al * A_RPS * A_STRIDE * 4;
            let row_add = al * A_RPS;
            let _ = write!(
                buf,
                "\tadd.u32 %r40, %r7, %r13;\n\
                 \tadd.u32 %r40, %r40, {row_add};\n\
                 \tsetp.lt.and.u32 %p7, %r40, %r9, %p6;\n\
                 \tselp.u32 %r40, 16, 0, %p7;\n"
            );
            if al == 0 {
                let _ = writeln!(buf, "\tcp.async.cg.shared.global [%r23], [%rd0], 16, %r40;");
            } else {
                let _ = write!(
                    buf,
                    "\tmad.lo.u64 %rd8, %rd3, {al}, %rd0;\n\
                     \tcp.async.cg.shared.global [%r23+{sa}], [%rd8], 16, %r40;\n"
                );
            }
        }
        for bl in 0..2u32 {
            let sb = bl * B_RPS * B_STRIDE * 4;
            let row_add = bl * B_RPS;
            let _ = write!(
                buf,
                "\tadd.u32 %r40, {k_base_reg}, %r15;\n\
                 \tadd.u32 %r40, %r40, {row_add};\n\
                 \tsetp.lt.and.u32 %p7, %r40, %r11, %p9;\n\
                 \tselp.u32 %r40, 16, 0, %p7;\n"
            );
            if bl == 0 {
                let _ = writeln!(buf, "\tcp.async.cg.shared.global [%r24], [%rd1], 16, %r40;");
            } else {
                let _ = write!(
                    buf,
                    "\tmad.lo.u64 %rd8, %rd4, {bl}, %rd1;\n\
                     \tcp.async.cg.shared.global [%r24+{sb}], [%rd8], 16, %r40;\n"
                );
            }
        }
        let _ = write!(
            buf,
            "{tag}_commit:\n\
             \tcp.async.commit_group;\n\
             \tadd.u64 %rd0, %rd0, 64;\n\
             \tadd.u64 %rd1, %rd1, %rd7;\n"
        );
    };

    let emit_tc_compute = |buf: &mut String, rd_a: &str, rd_b: &str| {
        let load_a = |buf: &mut String, ks: u32, slot: u32| {
            let k_a_off = ks * 8 * 4;
            let base = slot * 16;
            for mi in 0..4u32 {
                let r0 = mi * 16 * A_STRIDE * 4 + k_a_off;
                let r1 = (mi * 16 + 8) * A_STRIDE * 4 + k_a_off;
                for (idx, off) in [r0, r1, r0 + 16, r1 + 16].into_iter().enumerate() {
                    if off == 0 {
                        let _ =
                            writeln!(buf, "\tld.shared.f32 %ft{}, [{rd_a}];", mi * 4 + idx as u32);
                    } else {
                        let _ = writeln!(
                            buf,
                            "\tld.shared.f32 %ft{}, [{rd_a}+{off}];",
                            mi * 4 + idx as u32
                        );
                    }
                }
            }
            for idx in 0..16u32 {
                let _ = writeln!(buf, "\tcvt.rna.tf32.f32 %ra{}, %ft{idx};", base + idx);
            }
        };
        let load_b = |buf: &mut String, ks: u32, ni: u32, slot: u32| {
            let o0 = ks * 8 * B_STRIDE * 4 + ni * 8 * 4;
            let o1 = o0 + 4 * B_STRIDE * 4;
            if o0 == 0 {
                let _ = writeln!(buf, "\tld.shared.f32 %ft0, [{rd_b}];");
            } else {
                let _ = writeln!(buf, "\tld.shared.f32 %ft0, [{rd_b}+{o0}];");
            }
            let _ = write!(
                buf,
                "\tld.shared.f32 %ft1, [{rd_b}+{o1}];\n\
                 \tcvt.rna.tf32.f32 %rb{}, %ft0;\n\
                 \tcvt.rna.tf32.f32 %rb{}, %ft1;\n",
                slot * 2,
                slot * 2 + 1
            );
        };

        load_a(buf, 0, 0);
        for ks in 0..2u32 {
            let ra_slot = ks & 1;
            load_b(buf, ks, 0, 0);
            for ni in 0..4u32 {
                let cur = ni & 1;
                if ni + 1 < 4 {
                    load_b(buf, ks, ni + 1, cur ^ 1);
                } else if ks + 1 < 2 {
                    load_a(buf, ks + 1, ra_slot ^ 1);
                }
                for mi in 0..4u32 {
                    let d0 = (mi * 4 + ni) * 4;
                    let ra0 = ra_slot * 16 + mi * 4;
                    let _ = writeln!(
                        buf,
                        "\tmma.sync.aligned.m16n8k8.row.col.f32.tf32.tf32.f32 \
                         {{%d{d0}, %d{}, %d{}, %d{}}}, \
                         {{%ra{ra0}, %ra{}, %ra{}, %ra{}}}, \
                         {{%rb{}, %rb{}}}, \
                         {{%d{d0}, %d{}, %d{}, %d{}}};",
                        d0 + 1,
                        d0 + 2,
                        d0 + 3,
                        ra0 + 1,
                        ra0 + 2,
                        ra0 + 3,
                        cur * 2,
                        cur * 2 + 1,
                        d0 + 1,
                        d0 + 2,
                        d0 + 3,
                    );
                }
            }
        }
    };

    // Prologue: issue tile 0 into stage 0.
    buf.push_str(
        "\tmov.u32 %r23, %r17;\n\
         \tmov.u32 %r24, %r18;\n\
         \tmov.u32 %r42, 0;\n",
    );
    emit_cp_async_tile(&mut buf, "tc_pro", "%r42");
    buf.push_str(
        "\tmov.u32 %r25, 0;\n\
         \tmov.u32 %r26, 1;\n\
         \tmov.u32 %r36, 0;\n\n\
         tc_loop:\n\
         \tsetp.ge.u32 %p0, %r36, %r12;\n\
         \t@%p0 bra tc_epilogue;\n\
         \tcp.async.wait_group 0;\n\
         \tbar.sync 0;\n\
         \tadd.u32 %r37, %r36, 1;\n\
         \tsetp.lt.u32 %p1, %r37, %r12;\n\
         \t@!%p1 bra tc_skip_load;\n\
         \tshl.b32 %r42, %r37, 4;\n",
    );
    let _ = write!(
        buf,
        "\tmad.lo.u32 %r23, %r26, {A_STAGE_BYTES}, %r17;\n\
         \tmad.lo.u32 %r24, %r26, {B_STAGE_BYTES}, %r18;\n"
    );
    emit_cp_async_tile(&mut buf, "tc_lp", "%r42");
    let _ = write!(
        buf,
        "tc_skip_load:\n\
         \tmad.lo.u32 %r38, %r25, {A_STAGE_BYTES}, %r19;\n\
         \tmad.lo.u32 %r39, %r25, {B_STAGE_BYTES}, %r20;\n"
    );
    emit_tc_compute(&mut buf, "%r38", "%r39");
    buf.push_str(
        "\txor.b32 %r25, %r25, 1;\n\
         \txor.b32 %r26, %r26, 1;\n\
         \tadd.u32 %r36, %r36, 1;\n\
         \tbra tc_loop;\n\n\
         tc_epilogue:\n\
         \tcp.async.wait_group 0;\n\
         \tbra tc_store;\n\n\
         // ---- Scalar fallback for unaligned dimensions or pointers ----\n\
         tc_scalar_path:\n\
         \tmov.u32 %r36, 0;\n\
         tc_sc_loop:\n\
         \tsetp.ge.u32 %p0, %r36, %r12;\n\
         \t@%p0 bra tc_store;\n\
         \tshl.b32 %r42, %r36, 4;\n",
    );
    // Load 4 rows x 4 cols of A into smem_a stage 0.
    for al in 0..4u32 {
        let row_add = al * A_RPS;
        let _ = write!(
            buf,
            "\tadd.u32 %r43, %r7, %r13;\n\
             \tadd.u32 %r43, %r43, {row_add};\n\
             \tsetp.lt.u32 %p1, %r43, %r9;\n\
             \tmul.wide.u32 %rd5, %r43, %r11;\n"
        );
        for c in 0..4u32 {
            let smem_off = al * A_RPS * A_STRIDE * 4 + c * 4;
            let _ = write!(
                buf,
                "\tadd.u32 %r44, %r42, %r14;\n\
                 \tadd.u32 %r44, %r44, {c};\n\
                 \tsetp.lt.and.u32 %p2, %r44, %r11, %p1;\n\
                 \tmov.f32 %ft0, 0f00000000;\n\
                 \t@!%p2 bra tc_sa_{al}_{c};\n\
                 \tcvt.u64.u32 %rd6, %r44;\n\
                 \tadd.u64 %rd6, %rd5, %rd6;\n\
                 \tshl.b64 %rd6, %rd6, 2;\n\
                 \tadd.u64 %rd6, %rd0, %rd6;\n\
                 \tld.global.f32 %ft0, [%rd6];\n\
                 tc_sa_{al}_{c}:\n\
                 \tst.shared.f32 [%r17{offs}], %ft0;\n",
                offs = if smem_off == 0 {
                    String::new()
                } else {
                    format!("+{smem_off}")
                },
            );
        }
    }
    // Load 2 rows x 4 cols of B into smem_b stage 0.
    for bl in 0..2u32 {
        let row_add = bl * B_RPS;
        let _ = write!(
            buf,
            "\tadd.u32 %r43, %r42, %r15;\n\
             \tadd.u32 %r43, %r43, {row_add};\n\
             \tsetp.lt.u32 %p1, %r43, %r11;\n\
             \tmul.wide.u32 %rd5, %r43, %r10;\n"
        );
        for c in 0..4u32 {
            let smem_off = bl * B_RPS * B_STRIDE * 4 + c * 4;
            let _ = write!(
                buf,
                "\tadd.u32 %r44, %r8, %r16;\n\
                 \tadd.u32 %r44, %r44, {c};\n\
                 \tsetp.lt.and.u32 %p2, %r44, %r10, %p1;\n\
                 \tmov.f32 %ft0, 0f00000000;\n\
                 \t@!%p2 bra tc_sb_{bl}_{c};\n\
                 \tcvt.u64.u32 %rd6, %r44;\n\
                 \tadd.u64 %rd6, %rd5, %rd6;\n\
                 \tshl.b64 %rd6, %rd6, 2;\n\
                 \tadd.u64 %rd6, %rd1, %rd6;\n\
                 \tld.global.f32 %ft0, [%rd6];\n\
                 tc_sb_{bl}_{c}:\n\
                 \tst.shared.f32 [%r18{offs}], %ft0;\n",
                offs = if smem_off == 0 {
                    String::new()
                } else {
                    format!("+{smem_off}")
                },
            );
        }
    }
    buf.push_str("\tbar.sync 0;\n");
    emit_tc_compute(&mut buf, "%r19", "%r20");
    buf.push_str(
        "\tbar.sync 0;\n\
         \tadd.u32 %r36, %r36, 1;\n\
         \tbra tc_sc_loop;\n\n\
         tc_store:\n\
         \tadd.u32 %r42, %r7, %r5;\n\
         \tadd.u32 %r42, %r42, %r3;\n\
         \tadd.u32 %r43, %r8, %r6;\n\
         \tshl.b32 %r44, %r4, 1;\n\
         \tadd.u32 %r43, %r43, %r44;\n\
         \tand.b32 %r45, %r10, 1;\n\
         \tsetp.ne.u32 %p10, %r45, 0;\n\
         \tand.b64 %rd11, %rd2, 7;\n\
         \tsetp.ne.or.u64 %p10, %rd11, 0, %p10;\n\
         \t@%p10 bra tc_store_scalar;\n\n",
    );

    // Vectorized 64-bit epilogue stores (`st.global.v2.f32`).
    for mi in 0..4u32 {
        for rh in 0..2u32 {
            let ro = mi * 16 + rh * 8;
            if ro == 0 {
                buf.push_str("\tmov.u32 %r45, %r42;\n");
            } else {
                let _ = writeln!(buf, "\tadd.u32 %r45, %r42, {ro};");
            }
            buf.push_str(
                "\tsetp.lt.u32 %p3, %r45, %r9;\n\
                 \tmul.wide.u32 %rd9, %r45, %r10;\n",
            );
            for ni in 0..4u32 {
                let co = ni * 8;
                let d0 = (mi * 4 + ni) * 4 + rh * 2;
                if co == 0 {
                    buf.push_str("\tmov.u32 %r46, %r43;\n");
                } else {
                    let _ = writeln!(buf, "\tadd.u32 %r46, %r43, {co};");
                }
                let _ = write!(
                    buf,
                    "\tsetp.lt.and.u32 %p4, %r46, %r10, %p3;\n\
                     \tcvt.u64.u32 %rd10, %r46;\n\
                     \tadd.u64 %rd10, %rd9, %rd10;\n\
                     \tshl.b64 %rd10, %rd10, 2;\n\
                     \tadd.u64 %rd10, %rd2, %rd10;\n\
                     \t@%p4 st.global.v2.f32 [%rd10], {{%d{d0}, %d{}}};\n",
                    d0 + 1
                );
            }
        }
    }

    buf.push_str("\tbra done;\n\ntc_store_scalar:\n");
    for mi in 0..4u32 {
        for rh in 0..2u32 {
            let ro = mi * 16 + rh * 8;
            if ro == 0 {
                buf.push_str("\tmov.u32 %r45, %r42;\n");
            } else {
                let _ = writeln!(buf, "\tadd.u32 %r45, %r42, {ro};");
            }
            buf.push_str(
                "\tsetp.lt.u32 %p3, %r45, %r9;\n\
                 \tmul.wide.u32 %rd9, %r45, %r10;\n",
            );
            for ni in 0..4u32 {
                for ch in 0..2u32 {
                    let co = ni * 8 + ch;
                    let d_reg = (mi * 4 + ni) * 4 + rh * 2 + ch;
                    if co == 0 {
                        buf.push_str("\tmov.u32 %r46, %r43;\n");
                    } else {
                        let _ = writeln!(buf, "\tadd.u32 %r46, %r43, {co};");
                    }
                    let _ = write!(
                        buf,
                        "\tsetp.lt.and.u32 %p4, %r46, %r10, %p3;\n\
                         \tcvt.u64.u32 %rd10, %r46;\n\
                         \tadd.u64 %rd10, %rd9, %rd10;\n\
                         \tshl.b64 %rd10, %rd10, 2;\n\
                         \tadd.u64 %rd10, %rd2, %rd10;\n\
                         \t@%p4 st.global.f32 [%rd10], %d{d_reg};\n"
                    );
                }
            }
        }
    }

    buf.push_str(
        "\ndone:\n\
         \tret;\n\
         }\n",
    );
    buf
}

/// Converts PTX source text into a null-terminated `CString` for `cuModuleLoadData`.
pub fn to_c_string(ptx: &str) -> Result<CString, NulError> {
    CString::new(ptx)
}
