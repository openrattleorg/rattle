// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Zero-dependency dynamic loader and safe RAII wrapper for NVIDIA cuBLAS
//! (`cublasSgemm_v2` FP32 and `cublasGemmEx` TF32 / FP16 Tensor Core paths).
//!
//! This module loads `cublas64_13.dll` / `cublas64_12.dll` on Windows or
//! `libcublas.so.13` / `libcublas.so.12` / `libcublas.so` on Linux at runtime
//! with zero external crates and zero link-time toolkit dependency. If cuBLAS
//! is absent, [`CublasHandle::new`] returns [`CudaError::DriverUnavailable`].
//!
//! # Soundness
//!
//! cuBLAS interop is at assurance level **A1** (CUDA-compatible, not a CUDA
//! clone, per RFC #74, #22, and #297): each foreign function signature below is
//! an unverified axiom mirroring CUDA 13.3 `cublas_api.h` and `library_types.h`.
//! NVIDIA's cuBLAS/cuBLASLt libraries, driver, firmware, and GPU hardware are
//! trusted. [`CublasHandle`] is single-threaded (`Rc`, `!Send`/`!Sync`) and
//! retains both the CUDA primary context and the loaded cuBLAS library handle
//! strictly longer than the `cublasHandle_t`.

use std::ffi::{c_int, c_void, CString};
use std::ptr;
use std::rc::Rc;

use crate::cuda_driver::{
    platform, CUstream, CudaContext, CudaContextInner, CudaError, CudaStream, DeviceBuffer,
    DeviceElement,
};
use crate::launch::{validate_matmul_elem, LaunchError, MatmulDims};

/// Opaque cuBLAS library context handle (`cublasHandle_t` in `cublas_api.h`).
type CublasHandleRaw = *mut c_void;
/// cuBLAS status return code (`cublasStatus_t` in `cublas_api.h`).
type CublasStatus = c_int;

const CUBLAS_STATUS_SUCCESS: CublasStatus = 0;
/// `CUBLAS_OP_N` from CUDA 13.3 `cublas_api.h:109`.
const CUBLAS_OP_N: c_int = 0;
/// `CUDA_R_16F` from CUDA 13.3 `library_types.h:59`.
const CUDA_R_16F: c_int = 2;
/// `CUDA_R_32F` from CUDA 13.3 `library_types.h:63`.
const CUDA_R_32F: c_int = 0;
/// `CUBLAS_COMPUTE_16F` from CUDA 13.3 `cublas_api.h:206`.
const CUBLAS_COMPUTE_16F: c_int = 64;
/// `CUBLAS_COMPUTE_32F` from CUDA 13.3 `cublas_api.h:208`.
const CUBLAS_COMPUTE_32F: c_int = 68;
/// `CUBLAS_COMPUTE_32F_FAST_TF32` from CUDA 13.3 `cublas_api.h:212`.
const CUBLAS_COMPUTE_32F_FAST_TF32: c_int = 77;
/// `CUBLAS_GEMM_DEFAULT` from CUDA 13.3 `cublas_api.h:123`.
const CUBLAS_GEMM_DEFAULT: c_int = -1;
/// `CUBLAS_GEMM_DEFAULT_TENSOR_OP` from CUDA 13.3 `cublas_api.h:148`.
const CUBLAS_GEMM_DEFAULT_TENSOR_OP: c_int = 99;

/// Converts an `f32` value to raw IEEE-754 binary16 (`__half`) bits using
/// round-to-nearest-even semantics (handling zeros, subnormals, overflow to
/// infinity, and quiet NaNs without external crates).
pub fn f32_to_f16_bits(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let mant = bits & 0x007f_ffff;

    if exp == 0xff {
        return if mant == 0 {
            sign | 0x7c00
        } else {
            sign | 0x7e00 | ((mant >> 13) as u16)
        };
    }

    let half_exp = exp - 127 + 15;
    if half_exp >= 0x1f {
        return sign | 0x7c00;
    }
    if half_exp <= 0 {
        if half_exp < -10 {
            return sign;
        }
        let mant_with_hidden = mant | 0x0080_0000;
        let shift = (14 - half_exp) as u32;
        let mut sub = mant_with_hidden >> shift;
        let rem = mant_with_hidden & ((1u32 << shift) - 1);
        let half = 1u32 << (shift - 1);
        if rem > half || (rem == half && (sub & 1) != 0) {
            sub += 1;
        }
        return sign | (sub as u16);
    }

    let rem = mant & 0x1fff;
    let mut half_mant = mant >> 13;
    if rem > 0x1000 || (rem == 0x1000 && (half_mant & 1) != 0) {
        half_mant += 1;
    }
    let mut he = half_exp as u32;
    if half_mant == 0x0400 {
        half_mant = 0;
        he += 1;
    }
    if he >= 0x1f {
        sign | 0x7c00
    } else {
        sign | ((he as u16) << 10) | (half_mant as u16)
    }
}

/// Widens raw IEEE-754 binary16 (`__half`) bits to an exact `f32` value
/// (handling signed zeros, subnormals, infinities, and NaNs).
pub fn f16_bits_to_f32(h: u16) -> f32 {
    let sign = (u32::from(h) & 0x8000) << 16;
    let exp = u32::from((h >> 10) & 0x1f);
    let mant = u32::from(h & 0x03ff);

    if exp == 0 {
        if mant == 0 {
            return f32::from_bits(sign);
        }
        let mut e = -14i32;
        let mut m = mant;
        while (m & 0x0400) == 0 {
            m <<= 1;
            e -= 1;
        }
        m &= 0x03ff;
        let f32_exp = ((e + 127) as u32) << 23;
        return f32::from_bits(sign | f32_exp | (m << 13));
    }
    if exp == 0x1f {
        return f32::from_bits(sign | 0x7f80_0000 | (mant << 13));
    }
    f32::from_bits(sign | ((exp + 112) << 23) | (mant << 13))
}

// # Soundness
//
// A1 axioms mirroring CUDA 13.3 `cublas_api.h` (`CUBLASWINAPI` is `__stdcall`
// on Windows and empty on Linux, matching Rust's `extern "system"`).
// Callers must pass a live `cublasHandle_t`, a current CUDA context matching
// the handle and stream, valid host `alpha`/`beta` pointers, and valid device
// pointers sized for `(m, n, k)` with non-negative BLAS leading dimensions.
type CublasCreateV2Fn = unsafe extern "system" fn(handle: *mut CublasHandleRaw) -> CublasStatus;
type CublasDestroyV2Fn = unsafe extern "system" fn(handle: CublasHandleRaw) -> CublasStatus;
type CublasSetStreamV2Fn =
    unsafe extern "system" fn(handle: CublasHandleRaw, stream_id: CUstream) -> CublasStatus;
type CublasSgemmV2Fn = unsafe extern "system" fn(
    handle: CublasHandleRaw,
    transa: c_int,
    transb: c_int,
    m: c_int,
    n: c_int,
    k: c_int,
    alpha: *const f32,
    a: *const f32,
    lda: c_int,
    b: *const f32,
    ldb: c_int,
    beta: *const f32,
    c: *mut f32,
    ldc: c_int,
) -> CublasStatus;
type CublasGemmExFn = unsafe extern "system" fn(
    handle: CublasHandleRaw,
    transa: c_int,
    transb: c_int,
    m: c_int,
    n: c_int,
    k: c_int,
    alpha: *const c_void,
    a: *const c_void,
    a_type: c_int,
    lda: c_int,
    b: *const c_void,
    b_type: c_int,
    ldb: c_int,
    beta: *const c_void,
    c: *mut c_void,
    c_type: c_int,
    ldc: c_int,
    compute_type: c_int,
    algo: c_int,
) -> CublasStatus;

fn cublas_status_name(code: CublasStatus) -> &'static str {
    match code {
        0 => "CUBLAS_STATUS_SUCCESS",
        1 => "CUBLAS_STATUS_NOT_INITIALIZED",
        3 => "CUBLAS_STATUS_ALLOC_FAILED",
        7 => "CUBLAS_STATUS_INVALID_VALUE",
        8 => "CUBLAS_STATUS_ARCH_MISMATCH",
        11 => "CUBLAS_STATUS_MAPPING_ERROR",
        13 => "CUBLAS_STATUS_EXECUTION_FAILED",
        14 => "CUBLAS_STATUS_INTERNAL_ERROR",
        15 => "CUBLAS_STATUS_NOT_SUPPORTED",
        16 => "CUBLAS_STATUS_LICENSE_ERROR",
        _ => "CUBLAS_STATUS_UNKNOWN",
    }
}

fn check_status(op: &'static str, code: CublasStatus) -> Result<(), CudaError> {
    if code == CUBLAS_STATUS_SUCCESS {
        Ok(())
    } else {
        Err(CudaError::DriverCall {
            op,
            code,
            name: Some(cublas_status_name(code).to_owned()),
        })
    }
}

#[cfg(target_os = "windows")]
fn open_cublas_library() -> Result<*mut c_void, CudaError> {
    let mut candidates: Vec<(String, bool)> = vec![
        ("cublas64_13.dll".to_owned(), false),
        ("cublas64_12.dll".to_owned(), false),
    ];
    if let Some(cuda_path) = std::env::var_os("CUDA_PATH") {
        let base = std::path::PathBuf::from(cuda_path);
        for rel in [
            r"bin\x64\cublas64_13.dll",
            r"bin\cublas64_13.dll",
            r"bin\x64\cublas64_12.dll",
            r"bin\cublas64_12.dll",
        ] {
            if let Some(path) = base.join(rel).to_str() {
                candidates.push((path.to_owned(), true));
            }
        }
    }
    for (candidate, altered) in candidates {
        if let Ok(c_name) = CString::new(candidate) {
            let handle = platform::open_library(&c_name, altered);
            if !handle.is_null() {
                return Ok(handle);
            }
        }
    }
    Err(CudaError::DriverUnavailable(
        "could not load cublas64_13.dll or cublas64_12.dll".to_owned(),
    ))
}

#[cfg(target_os = "linux")]
fn open_cublas_library() -> Result<*mut c_void, CudaError> {
    for candidate in ["libcublas.so.13", "libcublas.so.12", "libcublas.so"] {
        if let Ok(c_name) = CString::new(candidate) {
            let handle = platform::open_library(&c_name, false);
            if !handle.is_null() {
                return Ok(handle);
            }
        }
    }
    Err(CudaError::DriverUnavailable(
        "could not load libcublas.so.13, libcublas.so.12, or libcublas.so".to_owned(),
    ))
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn open_cublas_library() -> Result<*mut c_void, CudaError> {
    Err(CudaError::DriverUnavailable(
        "dynamic cuBLAS loading is only implemented for Windows and Linux".to_owned(),
    ))
}

struct CublasApi {
    lib_handle: *mut c_void,
    cublas_create_v2: CublasCreateV2Fn,
    cublas_destroy_v2: CublasDestroyV2Fn,
    cublas_set_stream_v2: CublasSetStreamV2Fn,
    cublas_sgemm_v2: CublasSgemmV2Fn,
    cublas_gemm_ex: CublasGemmExFn,
}

impl CublasApi {
    fn load() -> Result<Self, CudaError> {
        let handle = open_cublas_library()?;
        let load_res = (|| -> Result<Self, CudaError> {
            macro_rules! resolve {
                ($sym:literal, $ty:ty) => {{
                    let raw = unsafe { platform::load_sym(handle, concat!($sym, "\0").as_bytes()) };
                    if raw.is_null() {
                        return Err(CudaError::MissingSymbol($sym));
                    }
                    // SAFETY: `raw` is a non-null symbol address matching `$ty`
                    // in CUDA 13.3 `cublas_api.h` (A1 axiom).
                    unsafe { std::mem::transmute::<*mut c_void, $ty>(raw) }
                }};
            }

            Ok(Self {
                lib_handle: handle,
                cublas_create_v2: resolve!("cublasCreate_v2", CublasCreateV2Fn),
                cublas_destroy_v2: resolve!("cublasDestroy_v2", CublasDestroyV2Fn),
                cublas_set_stream_v2: resolve!("cublasSetStream_v2", CublasSetStreamV2Fn),
                cublas_sgemm_v2: resolve!("cublasSgemm_v2", CublasSgemmV2Fn),
                cublas_gemm_ex: resolve!("cublasGemmEx", CublasGemmExFn),
            })
        })();

        if load_res.is_err() {
            // SAFETY: No resolved function pointers escape when loading fails.
            unsafe { platform::close_library(handle) };
        }
        load_res
    }
}

impl Drop for CublasApi {
    fn drop(&mut self) {
        // SAFETY: `CublasHandle::drop` destroys `cublasHandle_t` before this
        // `CublasApi` field is dropped, so no calls remain active.
        unsafe { platform::close_library(self.lib_handle) };
    }
}

/// Owned cuBLAS handle bound to a single [`CudaContext`].
///
/// Intentionally `!Send` and `!Sync` via `Rc` and raw handles. Drop order
/// destroys the cuBLAS handle first, then unloads the cuBLAS shared library,
/// then releases its reference to the CUDA primary context.
pub struct CublasHandle {
    handle: CublasHandleRaw,
    api: CublasApi,
    ctx: Rc<CudaContextInner>,
}

impl CublasHandle {
    /// Dynamically loads cuBLAS and creates a handle bound to `ctx`.
    pub fn new(ctx: &CudaContext) -> Result<Self, CudaError> {
        let api = CublasApi::load()?;
        let ctx_inner = ctx.inner_rc();
        ctx_inner.make_current()?;

        let mut handle: CublasHandleRaw = ptr::null_mut();
        // SAFETY: `handle` is valid writable storage and `ctx_inner` is current.
        let rc = unsafe { (api.cublas_create_v2)(&mut handle) };
        check_status("cublasCreate_v2", rc)?;
        if handle.is_null() {
            return Err(CudaError::DriverUnavailable(
                "cublasCreate_v2 returned null handle".to_owned(),
            ));
        }

        Ok(Self {
            handle,
            api,
            ctx: ctx_inner,
        })
    }

    fn prepare_row_major_gemm<A: DeviceElement, B: DeviceElement, C: DeviceElement>(
        &self,
        a: &DeviceBuffer<A>,
        b: &DeviceBuffer<B>,
        c: &mut DeviceBuffer<C>,
        dims: MatmulDims,
        stream: &CudaStream,
    ) -> Result<Option<(c_int, c_int, c_int)>, CudaError> {
        if !stream.matches_ctx(&self.ctx)
            || !a.matches_ctx(&self.ctx)
            || !b.matches_ctx(&self.ctx)
            || !c.matches_ctx(&self.ctx)
        {
            return Err(CudaError::ContextMismatch);
        }
        validate_matmul_elem(
            dims.m,
            dims.n,
            dims.k,
            a.len(),
            b.len(),
            c.len(),
            std::mem::size_of::<A>(),
            std::mem::size_of::<B>(),
            std::mem::size_of::<C>(),
        )?;

        let m_i32 = i32::try_from(dims.m).map_err(|_| LaunchError::MatrixSizeOverflow {
            m: dims.m,
            n: dims.n,
            k: dims.k,
        })?;
        let n_i32 = i32::try_from(dims.n).map_err(|_| LaunchError::MatrixSizeOverflow {
            m: dims.m,
            n: dims.n,
            k: dims.k,
        })?;
        let k_i32 = i32::try_from(dims.k).map_err(|_| LaunchError::MatrixSizeOverflow {
            m: dims.m,
            n: dims.n,
            k: dims.k,
        })?;

        if m_i32 == 0 || n_i32 == 0 {
            return Ok(None);
        }

        self.ctx.make_current()?;
        // SAFETY: `self.handle` and `stream.as_raw()` are live handles in the current context.
        let rc = unsafe { (self.api.cublas_set_stream_v2)(self.handle, stream.as_raw()) };
        check_status("cublasSetStream_v2", rc)?;

        Ok(Some((m_i32, n_i32, k_i32)))
    }

    /// Computes row-major `C (m x n) = A (m x k) * B (k x n)` in exact FP32 on
    /// CUDA cores via `cublasSgemm_v2`.
    ///
    /// Maps row-major `C = A * B` to column-major `C^T (n x m) = B^T (n x k) * A^T (k x m)`
    /// with zero buffer copies or transposes.
    pub fn sgemm_f32(
        &self,
        a: &DeviceBuffer<f32>,
        b: &DeviceBuffer<f32>,
        c: &mut DeviceBuffer<f32>,
        dims: MatmulDims,
        stream: &CudaStream,
    ) -> Result<(), CudaError> {
        let Some((m_i32, n_i32, k_i32)) = self.prepare_row_major_gemm(a, b, c, dims, stream)?
        else {
            return Ok(());
        };
        let alpha = 1.0_f32;
        let beta = 0.0_f32;
        let ldb = n_i32.max(1);
        let lda = k_i32.max(1);
        let ldc = n_i32.max(1);

        // SAFETY: Buffers and dimensions passed `validate_matmul` and `i32::try_from`,
        // all handles belong to the current context, and `alpha`/`beta` are valid host scalars.
        let rc = unsafe {
            (self.api.cublas_sgemm_v2)(
                self.handle,
                CUBLAS_OP_N,
                CUBLAS_OP_N,
                n_i32,
                m_i32,
                k_i32,
                &alpha,
                b.as_raw() as usize as *const f32,
                ldb,
                a.as_raw() as usize as *const f32,
                lda,
                &beta,
                c.as_raw() as usize as *mut f32,
                ldc,
            )
        };
        check_status("cublasSgemm_v2", rc)
    }

    /// Computes row-major `C (m x n) = A (m x k) * B (k x n)` using TF32 Tensor
    /// Cores (`CUDA_R_32F` storage with `CUBLAS_COMPUTE_32F_FAST_TF32`) via
    /// `cublasGemmEx`.
    ///
    /// Inputs are rounded to TF32 (10-bit mantissa) by Tensor Core hardware
    /// with FP32 accumulation.
    pub fn gemm_tf32(
        &self,
        a: &DeviceBuffer<f32>,
        b: &DeviceBuffer<f32>,
        c: &mut DeviceBuffer<f32>,
        dims: MatmulDims,
        stream: &CudaStream,
    ) -> Result<(), CudaError> {
        let Some((m_i32, n_i32, k_i32)) = self.prepare_row_major_gemm(a, b, c, dims, stream)?
        else {
            return Ok(());
        };
        let alpha = 1.0_f32;
        let beta = 0.0_f32;
        let ldb = n_i32.max(1);
        let lda = k_i32.max(1);
        let ldc = n_i32.max(1);

        // SAFETY: Buffers and dimensions passed `validate_matmul` and `i32::try_from`,
        // all handles belong to the current context, and `alpha`/`beta` are valid FP32 host scalars.
        let rc = unsafe {
            (self.api.cublas_gemm_ex)(
                self.handle,
                CUBLAS_OP_N,
                CUBLAS_OP_N,
                n_i32,
                m_i32,
                k_i32,
                (&alpha as *const f32).cast(),
                b.as_raw() as usize as *const c_void,
                CUDA_R_32F,
                ldb,
                a.as_raw() as usize as *const c_void,
                CUDA_R_32F,
                lda,
                (&beta as *const f32).cast(),
                c.as_raw() as usize as *mut c_void,
                CUDA_R_32F,
                ldc,
                CUBLAS_COMPUTE_32F_FAST_TF32,
                CUBLAS_GEMM_DEFAULT_TENSOR_OP,
            )
        };
        check_status("cublasGemmEx(TF32)", rc)
    }

    /// Computes row-major `C (m x n) = A (m x k) * B (k x n)` in FP16 on Tensor
    /// Cores (`CUDA_R_16F` storage with `CUBLAS_COMPUTE_16F` accumulation and
    /// `u16` binary16 `alpha`/`beta` scalars) via `cublasGemmEx`.
    ///
    /// Uses `CUBLAS_GEMM_DEFAULT` so CUDA 13.3 selects the peak Blackwell kernel.
    pub fn gemm_f16(
        &self,
        a: &DeviceBuffer<u16>,
        b: &DeviceBuffer<u16>,
        c: &mut DeviceBuffer<u16>,
        dims: MatmulDims,
        stream: &CudaStream,
    ) -> Result<(), CudaError> {
        let Some((m_i32, n_i32, k_i32)) = self.prepare_row_major_gemm(a, b, c, dims, stream)?
        else {
            return Ok(());
        };
        // `CUBLAS_COMPUTE_16F` requires `__half` (`u16`) scaling pointers.
        let alpha: u16 = 0x3C00; // 1.0f16
        let beta: u16 = 0x0000; // 0.0f16
        let ldb = n_i32.max(1);
        let lda = k_i32.max(1);
        let ldc = n_i32.max(1);

        // SAFETY: Buffers and dimensions passed `validate_matmul_elem` and
        // `i32::try_from`, all handles belong to the current context, and
        // `alpha`/`beta` are valid binary16 host scalars matching `CUBLAS_COMPUTE_16F`.
        let rc = unsafe {
            (self.api.cublas_gemm_ex)(
                self.handle,
                CUBLAS_OP_N,
                CUBLAS_OP_N,
                n_i32,
                m_i32,
                k_i32,
                (&alpha as *const u16).cast(),
                b.as_raw() as usize as *const c_void,
                CUDA_R_16F,
                ldb,
                a.as_raw() as usize as *const c_void,
                CUDA_R_16F,
                lda,
                (&beta as *const u16).cast(),
                c.as_raw() as usize as *mut c_void,
                CUDA_R_16F,
                ldc,
                CUBLAS_COMPUTE_16F,
                CUBLAS_GEMM_DEFAULT,
            )
        };
        check_status("cublasGemmEx(FP16)", rc)
    }

    /// Computes row-major `C (m x n) = A (m x k) * B (k x n)` with FP16 inputs
    /// (`CUDA_R_16F`) and FP32 output/accumulation (`CUDA_R_32F` /
    /// `CUBLAS_COMPUTE_32F`) via `cublasGemmEx`.
    ///
    /// Uses `CUBLAS_GEMM_DEFAULT` so CUDA 13.3 selects the peak Blackwell kernel.
    pub fn gemm_f16_f32accum(
        &self,
        a: &DeviceBuffer<u16>,
        b: &DeviceBuffer<u16>,
        c: &mut DeviceBuffer<f32>,
        dims: MatmulDims,
        stream: &CudaStream,
    ) -> Result<(), CudaError> {
        let Some((m_i32, n_i32, k_i32)) = self.prepare_row_major_gemm(a, b, c, dims, stream)?
        else {
            return Ok(());
        };
        let alpha = 1.0_f32;
        let beta = 0.0_f32;
        let ldb = n_i32.max(1);
        let lda = k_i32.max(1);
        let ldc = n_i32.max(1);

        // SAFETY: Buffers and dimensions passed `validate_matmul_elem` and
        // `i32::try_from`, all handles belong to the current context, and
        // `alpha`/`beta` are valid FP32 host scalars matching `CUBLAS_COMPUTE_32F`.
        let rc = unsafe {
            (self.api.cublas_gemm_ex)(
                self.handle,
                CUBLAS_OP_N,
                CUBLAS_OP_N,
                n_i32,
                m_i32,
                k_i32,
                (&alpha as *const f32).cast(),
                b.as_raw() as usize as *const c_void,
                CUDA_R_16F,
                ldb,
                a.as_raw() as usize as *const c_void,
                CUDA_R_16F,
                lda,
                (&beta as *const f32).cast(),
                c.as_raw() as usize as *mut c_void,
                CUDA_R_32F,
                ldc,
                CUBLAS_COMPUTE_32F,
                CUBLAS_GEMM_DEFAULT,
            )
        };
        check_status("cublasGemmEx(FP16->FP32)", rc)
    }
}

impl Drop for CublasHandle {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            let _ = self.ctx.make_current();
            // SAFETY: `self.handle` was returned by `cublasCreate_v2` in `self.ctx`
            // and is destroyed before `self.api` unloads the cuBLAS library.
            let _ = unsafe { (self.api.cublas_destroy_v2)(self.handle) };
        }
    }
}
