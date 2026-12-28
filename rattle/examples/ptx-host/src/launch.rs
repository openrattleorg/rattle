// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Pure launch geometry calculation and bounds validation.
//!
//! This module contains no `unsafe` code and does not depend on any CUDA library,
//! so all checks run on any host platform and in headless CI.

use std::error::Error;
use std::fmt;

/// Default warp-multiple thread-block size from RFC #74.
pub const DEFAULT_BLOCK_SIZE: u32 = 256;

/// Fixed thread-block size required by the `reduce_sum_f32` kernel (8 warps).
pub const REDUCE_BLOCK_SIZE: u32 = 256;

/// Square tile edge length for the `matmul_tiled_f32` kernel (`16 x 16 = 256` threads).
pub const MATMUL_TILE_SIZE: u32 = 16;

/// Output block tile height (`M`) for `matmul_regtiled_f32`.
pub const MATMUL_REGTILED_BM: u32 = 128;

/// Output block tile width (`N`) for `matmul_regtiled_f32`.
pub const MATMUL_REGTILED_BN: u32 = 128;

/// Thread-block edge length for `matmul_regtiled_f32` (`16 x 16 = 256` threads).
pub const MATMUL_REGTILED_BLOCK: u32 = 16;

/// Output block tile height (`M`) for `matmul_tf32_tc`.
pub const MATMUL_TF32_BM: u32 = 128;

/// Output block tile width (`N`) for `matmul_tf32_tc`.
pub const MATMUL_TF32_BN: u32 = 64;

/// Fixed 1D thread-block size for `matmul_tf32_tc` (4 warps = 128 threads).
pub const MATMUL_TF32_BLOCK: u32 = 128;

/// Required device-pointer alignment (in bytes) for `ld.global.v4.f32` / `st.global.v4.f32`.
pub const VEC4_ALIGN: u64 = 16;

/// CUDA hardware upper bound on threads per block across supported GPUs.
pub const MAX_THREADS_PER_BLOCK: u32 = 1024;

/// CUDA hardware upper bound on `gridDim.x` (compute capability >= 3.0).
pub const MAX_GRID_X: u32 = (1u32 << 31) - 1;

/// CUDA hardware upper bound on `gridDim.y` and `gridDim.z`.
pub const MAX_GRID_YZ: u32 = 65_535;

/// Three-dimensional CUDA grid or block extent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dim3 {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

impl Dim3 {
    /// Constructs a 3D extent `(x, y, z)`.
    pub const fn new(x: u32, y: u32, z: u32) -> Self {
        Self { x, y, z }
    }

    /// Constructs a 1D extent `(x, 1, 1)`.
    pub const fn linear(x: u32) -> Self {
        Self { x, y: 1, z: 1 }
    }

    /// Returns `x * y * z`, or `None` if the product overflows `u32`.
    pub fn checked_product(self) -> Option<u32> {
        self.x.checked_mul(self.y)?.checked_mul(self.z)
    }
}

/// Validation failure for launch geometry or device buffer lengths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchError {
    ZeroBlockDim,
    ZeroGridDim,
    BlockTooLarge {
        threads: u32,
        max: u32,
    },
    GridDimOutOfRange {
        axis: &'static str,
        value: u32,
        max: u32,
    },
    GridTooSmall {
        capacity: u64,
        count: u32,
    },
    CountOutOfBounds {
        buffer: &'static str,
        count: u32,
        len: usize,
    },
    ByteSizeOverflow {
        len: usize,
        elem_size: usize,
    },
    InvalidBlockSize {
        expected: u32,
        actual: u32,
    },
    BufferTooSmall {
        buffer: &'static str,
        required: usize,
        len: usize,
    },
    MatrixSizeOverflow {
        m: u32,
        n: u32,
        k: u32,
    },
    UnalignedPointer {
        buffer: &'static str,
        ptr: u64,
        align: u64,
    },
}

impl fmt::Display for LaunchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ZeroBlockDim => write!(f, "block dimension must be non-zero"),
            Self::ZeroGridDim => write!(f, "grid dimension must be non-zero"),
            Self::BlockTooLarge { threads, max } => {
                write!(f, "block has {threads} threads, exceeding limit {max}")
            }
            Self::GridDimOutOfRange { axis, value, max } => {
                write!(f, "grid.{axis} = {value} exceeds CUDA limit {max}")
            }
            Self::GridTooSmall { capacity, count } => {
                write!(
                    f,
                    "1D launch covers {capacity} threads, fewer than count {count}"
                )
            }
            Self::CountOutOfBounds { buffer, count, len } => {
                write!(f, "count {count} exceeds {buffer} buffer length {len}")
            }
            Self::ByteSizeOverflow { len, elem_size } => {
                write!(f, "byte size overflow for {len} * {elem_size}")
            }
            Self::InvalidBlockSize { expected, actual } => {
                write!(f, "expected block size {expected}, got {actual}")
            }
            Self::BufferTooSmall {
                buffer,
                required,
                len,
            } => {
                write!(
                    f,
                    "{buffer} buffer length {len} is smaller than required {required}"
                )
            }
            Self::MatrixSizeOverflow { m, n, k } => {
                write!(f, "matrix element count overflow for ({m}, {n}, {k})")
            }
            Self::UnalignedPointer { buffer, ptr, align } => {
                write!(f, "{buffer} pointer 0x{ptr:x} is not {align}-byte aligned")
            }
        }
    }
}

impl Error for LaunchError {}

/// Checks `len * elem_size` for `usize` overflow and returns the byte count.
pub fn checked_byte_len(len: usize, elem_size: usize) -> Result<usize, LaunchError> {
    len.checked_mul(elem_size)
        .ok_or(LaunchError::ByteSizeOverflow { len, elem_size })
}

/// Computes `ceil(count / block_size)` without overflowing `u32`.
///
/// Proof of non-overflow:
/// - If `block_size == 1`, `count % 1 == 0`, so the result is `count <= u32::MAX`.
/// - If `block_size >= 2`, `count / block_size <= u32::MAX / 2`, so adding `1`
///   cannot overflow `u32`.
/// - For `count == 0`, the result is `0`.
pub fn overflow_safe_blocks(count: u32, block_size: u32) -> Result<u32, LaunchError> {
    if block_size == 0 {
        return Err(LaunchError::ZeroBlockDim);
    }
    let full = count / block_size;
    let rem = u32::from(!count.is_multiple_of(block_size));
    Ok(full + rem)
}

/// Length-carrying metadata for device buffers passed to elementwise `f32` kernels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeviceSliceSpec {
    pub a_len: usize,
    pub b_len: Option<usize>,
    pub out_len: usize,
}

impl DeviceSliceSpec {
    /// Metadata for unary kernels (`a`, `out`) such as `vector_scale`.
    pub const fn unary(a_len: usize, out_len: usize) -> Self {
        Self {
            a_len,
            b_len: None,
            out_len,
        }
    }

    /// Metadata for binary/ternary kernels (`a`, `b`, `out`) such as
    /// `vector_add` and `vector_axpy`.
    pub const fn binary(a_len: usize, b_len: usize, out_len: usize) -> Self {
        Self {
            a_len,
            b_len: Some(b_len),
            out_len,
        }
    }

    /// Validates that every buffer length fits in `usize` bytes as `f32` and
    /// holds at least `count` elements.
    pub fn validate(self, count: u32) -> Result<(), LaunchError> {
        let elem_size = std::mem::size_of::<f32>();
        checked_byte_len(self.a_len, elem_size)?;
        if let Some(b_len) = self.b_len {
            checked_byte_len(b_len, elem_size)?;
        }
        checked_byte_len(self.out_len, elem_size)?;

        let count_usize = count as usize;
        if count_usize > self.a_len {
            return Err(LaunchError::CountOutOfBounds {
                buffer: "a",
                count,
                len: self.a_len,
            });
        }
        if let Some(b_len) = self.b_len {
            if count_usize > b_len {
                return Err(LaunchError::CountOutOfBounds {
                    buffer: "b",
                    count,
                    len: b_len,
                });
            }
        }
        if count_usize > self.out_len {
            return Err(LaunchError::CountOutOfBounds {
                buffer: "out",
                count,
                len: self.out_len,
            });
        }
        Ok(())
    }
}

/// Matrix dimensions for `C (m x n) = A (m x k) * B (k x n)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatmulDims {
    pub m: u32,
    pub n: u32,
    pub k: u32,
}

impl MatmulDims {
    /// Constructs matrix dimensions `(m, n, k)`.
    pub const fn new(m: u32, n: u32, k: u32) -> Self {
        Self { m, n, k }
    }
}

/// Number of threads required by `vector_add_v4` (`floor(count / 4) + (count % 4)`).
///
/// Overflow-safe: `count <= u32::MAX` implies `(count >> 2) + (count & 3) <= 0x4000_0002`.
pub const fn vec4_thread_count(count: u32) -> u32 {
    (count >> 2) + (count & 3)
}

/// Number of threads required when each thread processes 8 `f32` values (`2 x v4.f32`).
///
/// Handles the remaining `0..7` elements via at most one `v4` thread plus the
/// `count & 3` scalar tail. Overflow-safe for all `count <= u32::MAX`.
pub const fn vec8_thread_count(count: u32) -> u32 {
    (count >> 3) + ((count >> 2) & 1) + (count & 3)
}

/// Validated launch configuration for a kernel launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaunchConfig {
    pub grid: Dim3,
    pub block: Dim3,
    pub count: u32,
}

impl LaunchConfig {
    /// Builds a 1D launch configuration for `count` elements and `block_size`
    /// threads per block.
    ///
    /// When `count == 0`, returns `grid = Dim3::linear(0)` so callers can skip
    /// calling `cuLaunchKernel` while preserving block validation.
    pub fn for_elementwise(count: u32, block_size: u32) -> Result<Self, LaunchError> {
        if block_size == 0 {
            return Err(LaunchError::ZeroBlockDim);
        }
        if block_size > MAX_THREADS_PER_BLOCK {
            return Err(LaunchError::BlockTooLarge {
                threads: block_size,
                max: MAX_THREADS_PER_BLOCK,
            });
        }
        let blocks = overflow_safe_blocks(count, block_size)?;
        if blocks > MAX_GRID_X {
            return Err(LaunchError::GridDimOutOfRange {
                axis: "x",
                value: blocks,
                max: MAX_GRID_X,
            });
        }
        Ok(Self {
            grid: Dim3::linear(blocks),
            block: Dim3::linear(block_size),
            count,
        })
    }

    /// Builds a 1D launch configuration for the vectorized `vector_add_v4` kernel.
    ///
    /// Each thread in `0..count/4` processes four `f32` values using 128-bit
    /// loads/stores, and up to three trailing threads process the scalar tail.
    pub fn for_elementwise_vec4(count: u32, block_size: u32) -> Result<Self, LaunchError> {
        let mut cfg = Self::for_elementwise(vec4_thread_count(count), block_size)?;
        cfg.count = count;
        Ok(cfg)
    }

    /// Builds a 1D launch configuration using [`vec8_thread_count`] (`8` `f32` per thread).
    pub fn for_elementwise_vec8(count: u32, block_size: u32) -> Result<Self, LaunchError> {
        let mut cfg = Self::for_elementwise(vec8_thread_count(count), block_size)?;
        cfg.count = count;
        Ok(cfg)
    }

    /// Builds a capped 1D grid-stride launch configuration for the unrolled
    /// `vector_add_v4` kernel (`16` `f32` = `4 x v4.f32` per loop iteration).
    ///
    /// Caps `grid.x` at `max_blocks` (e.g., `384` = `8` blocks/SM on 48-SM GPUs)
    /// to eliminate launch overhead and wave tails on large bandwidth sweeps.
    pub fn for_elementwise_vec4_grid_stride(
        count: u32,
        block_size: u32,
        max_blocks: u32,
    ) -> Result<Self, LaunchError> {
        if block_size == 0 {
            return Err(LaunchError::ZeroBlockDim);
        }
        if block_size > MAX_THREADS_PER_BLOCK {
            return Err(LaunchError::BlockTooLarge {
                threads: block_size,
                max: MAX_THREADS_PER_BLOCK,
            });
        }
        if max_blocks == 0 {
            return Err(LaunchError::ZeroGridDim);
        }
        if max_blocks > MAX_GRID_X {
            return Err(LaunchError::GridDimOutOfRange {
                axis: "x",
                value: max_blocks,
                max: MAX_GRID_X,
            });
        }
        if count == 0 {
            return Ok(Self {
                grid: Dim3::linear(0),
                block: Dim3::linear(block_size),
                count: 0,
            });
        }
        let needed = overflow_safe_blocks(vec4_thread_count(count), block_size)?;
        Ok(Self {
            grid: Dim3::linear(needed.min(max_blocks)),
            block: Dim3::linear(block_size),
            count,
        })
    }

    /// Builds a 1D grid-stride launch configuration for `reduce_sum_f32`
    /// with a fixed block size of [`REDUCE_BLOCK_SIZE`] (256 threads).
    ///
    /// Caps the grid at `max_blocks` so very large inputs produce a small
    /// `partial_out` buffer. When `count == 0`, returns `grid = Dim3::linear(0)`.
    pub fn for_reduce_256(count: u32, max_blocks: u32) -> Result<Self, LaunchError> {
        if max_blocks == 0 {
            return Err(LaunchError::ZeroGridDim);
        }
        if max_blocks > MAX_GRID_X {
            return Err(LaunchError::GridDimOutOfRange {
                axis: "x",
                value: max_blocks,
                max: MAX_GRID_X,
            });
        }
        if count == 0 {
            return Ok(Self {
                grid: Dim3::linear(0),
                block: Dim3::linear(REDUCE_BLOCK_SIZE),
                count: 0,
            });
        }
        let needed = overflow_safe_blocks(count, REDUCE_BLOCK_SIZE)?;
        let blocks = needed.min(max_blocks);
        Ok(Self {
            grid: Dim3::linear(blocks),
            block: Dim3::linear(REDUCE_BLOCK_SIZE),
            count,
        })
    }

    /// Builds a 2D tiled launch configuration for `C (m x n) = A * B`.
    ///
    /// Uses `grid = (ceil(n / tile), ceil(m / tile), 1)` and `block = (tile, tile, 1)`.
    /// When `m == 0 || n == 0`, returns `grid = (0, 0, 1)` and `count = 0`.
    pub fn for_matmul_2d(m: u32, n: u32, tile: u32) -> Result<Self, LaunchError> {
        if tile == 0 {
            return Err(LaunchError::ZeroBlockDim);
        }
        let threads = tile.checked_mul(tile).ok_or(LaunchError::BlockTooLarge {
            threads: u32::MAX,
            max: MAX_THREADS_PER_BLOCK,
        })?;
        if threads > MAX_THREADS_PER_BLOCK {
            return Err(LaunchError::BlockTooLarge {
                threads,
                max: MAX_THREADS_PER_BLOCK,
            });
        }
        if m == 0 || n == 0 {
            return Ok(Self {
                grid: Dim3::new(0, 0, 1),
                block: Dim3::new(tile, tile, 1),
                count: 0,
            });
        }
        let grid_x = overflow_safe_blocks(n, tile)?;
        let grid_y = overflow_safe_blocks(m, tile)?;
        if grid_x > MAX_GRID_X {
            return Err(LaunchError::GridDimOutOfRange {
                axis: "x",
                value: grid_x,
                max: MAX_GRID_X,
            });
        }
        if grid_y > MAX_GRID_YZ {
            return Err(LaunchError::GridDimOutOfRange {
                axis: "y",
                value: grid_y,
                max: MAX_GRID_YZ,
            });
        }
        Ok(Self {
            grid: Dim3::new(grid_x, grid_y, 1),
            block: Dim3::new(tile, tile, 1),
            count: m.saturating_mul(n),
        })
    }

    /// Builds a 2D launch configuration for `matmul_regtiled_f32` covering
    /// `MATMUL_REGTILED_BM x MATMUL_REGTILED_BN` outputs per `(16, 16, 1)` block.
    ///
    /// When `m == 0 || n == 0`, returns `grid = (0, 0, 1)` and `count = 0`.
    pub fn for_matmul_regtiled(m: u32, n: u32) -> Result<Self, LaunchError> {
        let block = Dim3::new(MATMUL_REGTILED_BLOCK, MATMUL_REGTILED_BLOCK, 1);
        if m == 0 || n == 0 {
            return Ok(Self {
                grid: Dim3::new(0, 0, 1),
                block,
                count: 0,
            });
        }
        let grid_x = overflow_safe_blocks(n, MATMUL_REGTILED_BN)?;
        let grid_y = overflow_safe_blocks(m, MATMUL_REGTILED_BM)?;
        if grid_x > MAX_GRID_X {
            return Err(LaunchError::GridDimOutOfRange {
                axis: "x",
                value: grid_x,
                max: MAX_GRID_X,
            });
        }
        if grid_y > MAX_GRID_YZ {
            return Err(LaunchError::GridDimOutOfRange {
                axis: "y",
                value: grid_y,
                max: MAX_GRID_YZ,
            });
        }
        Ok(Self {
            grid: Dim3::new(grid_x, grid_y, 1),
            block,
            count: m.saturating_mul(n),
        })
    }

    /// Builds a 2D launch configuration for `matmul_tf32_tc` covering
    /// `MATMUL_TF32_BM x MATMUL_TF32_BN` outputs per `(256, 1, 1)` block.
    ///
    /// When `m == 0 || n == 0`, returns `grid = (0, 0, 1)` and `count = 0`.
    pub fn for_matmul_tf32_tc(m: u32, n: u32) -> Result<Self, LaunchError> {
        let block = Dim3::linear(MATMUL_TF32_BLOCK);
        if m == 0 || n == 0 {
            return Ok(Self {
                grid: Dim3::new(0, 0, 1),
                block,
                count: 0,
            });
        }
        let grid_x = overflow_safe_blocks(n, MATMUL_TF32_BN)?;
        let grid_y = overflow_safe_blocks(m, MATMUL_TF32_BM)?;
        if grid_x > MAX_GRID_X {
            return Err(LaunchError::GridDimOutOfRange {
                axis: "x",
                value: grid_x,
                max: MAX_GRID_X,
            });
        }
        if grid_y > MAX_GRID_YZ {
            return Err(LaunchError::GridDimOutOfRange {
                axis: "y",
                value: grid_y,
                max: MAX_GRID_YZ,
            });
        }
        Ok(Self {
            grid: Dim3::new(grid_x, grid_y, 1),
            block,
            count: m.saturating_mul(n),
        })
    }

    /// Returns `true` if there is no work to launch (`count == 0`).
    pub const fn is_noop(self) -> bool {
        self.count == 0
    }
}

fn validate_dims(grid: Dim3, block: Dim3, count: u32) -> Result<(), LaunchError> {
    if block.x == 0 || block.y == 0 || block.z == 0 {
        return Err(LaunchError::ZeroBlockDim);
    }
    if grid.x == 0 || grid.y == 0 || grid.z == 0 {
        return Err(LaunchError::ZeroGridDim);
    }
    let threads = block.checked_product().ok_or(LaunchError::BlockTooLarge {
        threads: u32::MAX,
        max: MAX_THREADS_PER_BLOCK,
    })?;
    if threads > MAX_THREADS_PER_BLOCK {
        return Err(LaunchError::BlockTooLarge {
            threads,
            max: MAX_THREADS_PER_BLOCK,
        });
    }
    if grid.x > MAX_GRID_X {
        return Err(LaunchError::GridDimOutOfRange {
            axis: "x",
            value: grid.x,
            max: MAX_GRID_X,
        });
    }
    if grid.y > MAX_GRID_YZ {
        return Err(LaunchError::GridDimOutOfRange {
            axis: "y",
            value: grid.y,
            max: MAX_GRID_YZ,
        });
    }
    if grid.z > MAX_GRID_YZ {
        return Err(LaunchError::GridDimOutOfRange {
            axis: "z",
            value: grid.z,
            max: MAX_GRID_YZ,
        });
    }
    let capacity = u64::from(grid.x) * u64::from(block.x);
    if capacity < u64::from(count) {
        return Err(LaunchError::GridTooSmall { capacity, count });
    }
    Ok(())
}

/// Validates launch dimensions and binary/ternary (`a`, `b`, `out`) buffer bounds.
pub fn validate_launch(
    grid: Dim3,
    block: Dim3,
    count: u32,
    a_len: usize,
    b_len: usize,
    out_len: usize,
) -> Result<LaunchConfig, LaunchError> {
    validate_dims(grid, block, count)?;
    DeviceSliceSpec::binary(a_len, b_len, out_len).validate(count)?;
    Ok(LaunchConfig { grid, block, count })
}

/// Validates launch dimensions and unary (`a`, `out`) buffer bounds.
pub fn validate_launch_unary(
    grid: Dim3,
    block: Dim3,
    count: u32,
    a_len: usize,
    out_len: usize,
) -> Result<LaunchConfig, LaunchError> {
    validate_dims(grid, block, count)?;
    DeviceSliceSpec::unary(a_len, out_len).validate(count)?;
    Ok(LaunchConfig { grid, block, count })
}

/// Validates launch dimensions and buffer bounds for `vector_add_v4`.
pub fn validate_launch_vec4(
    cfg: LaunchConfig,
    a_len: usize,
    b_len: usize,
    out_len: usize,
) -> Result<(), LaunchError> {
    DeviceSliceSpec::binary(a_len, b_len, out_len).validate(cfg.count)?;
    if cfg.is_noop() {
        if cfg.block.x == 0 || cfg.block.y == 0 || cfg.block.z == 0 {
            return Err(LaunchError::ZeroBlockDim);
        }
        let threads = cfg
            .block
            .checked_product()
            .ok_or(LaunchError::BlockTooLarge {
                threads: u32::MAX,
                max: MAX_THREADS_PER_BLOCK,
            })?;
        if threads > MAX_THREADS_PER_BLOCK {
            return Err(LaunchError::BlockTooLarge {
                threads,
                max: MAX_THREADS_PER_BLOCK,
            });
        }
        return Ok(());
    }
    validate_dims(cfg.grid, cfg.block, vec4_thread_count(cfg.count))
}

/// Validates launch dimensions and buffer bounds for `vector_add_v4` grid-stride launches.
pub fn validate_launch_vec4_grid_stride(
    cfg: LaunchConfig,
    a_len: usize,
    b_len: usize,
    out_len: usize,
) -> Result<(), LaunchError> {
    DeviceSliceSpec::binary(a_len, b_len, out_len).validate(cfg.count)?;
    if cfg.block.x == 0 || cfg.block.y == 0 || cfg.block.z == 0 {
        return Err(LaunchError::ZeroBlockDim);
    }
    let threads = cfg
        .block
        .checked_product()
        .ok_or(LaunchError::BlockTooLarge {
            threads: u32::MAX,
            max: MAX_THREADS_PER_BLOCK,
        })?;
    if threads > MAX_THREADS_PER_BLOCK {
        return Err(LaunchError::BlockTooLarge {
            threads,
            max: MAX_THREADS_PER_BLOCK,
        });
    }
    if cfg.is_noop() {
        return Ok(());
    }
    if cfg.grid.x == 0 || cfg.grid.y == 0 || cfg.grid.z == 0 {
        return Err(LaunchError::ZeroGridDim);
    }
    if cfg.grid.x > MAX_GRID_X {
        return Err(LaunchError::GridDimOutOfRange {
            axis: "x",
            value: cfg.grid.x,
            max: MAX_GRID_X,
        });
    }
    if cfg.grid.y > MAX_GRID_YZ {
        return Err(LaunchError::GridDimOutOfRange {
            axis: "y",
            value: cfg.grid.y,
            max: MAX_GRID_YZ,
        });
    }
    if cfg.grid.z > MAX_GRID_YZ {
        return Err(LaunchError::GridDimOutOfRange {
            axis: "z",
            value: cfg.grid.z,
            max: MAX_GRID_YZ,
        });
    }
    Ok(())
}

/// Validates that all three pointers passed to `vector_add_v4` are 16-byte aligned.
pub fn validate_vec4_alignment(a_ptr: u64, b_ptr: u64, out_ptr: u64) -> Result<(), LaunchError> {
    for (buffer, ptr) in [("a", a_ptr), ("b", b_ptr), ("out", out_ptr)] {
        if ptr % VEC4_ALIGN != 0 {
            return Err(LaunchError::UnalignedPointer {
                buffer,
                ptr,
                align: VEC4_ALIGN,
            });
        }
    }
    Ok(())
}

/// Validates launch dimensions and buffer bounds for `reduce_sum_f32` (256 threads/block).
pub fn validate_reduce_256(
    cfg: LaunchConfig,
    input_len: usize,
    partial_out_len: usize,
) -> Result<(), LaunchError> {
    let elem_size = std::mem::size_of::<f32>();
    checked_byte_len(input_len, elem_size)?;
    checked_byte_len(partial_out_len, elem_size)?;

    if cfg.block != Dim3::linear(REDUCE_BLOCK_SIZE) {
        return Err(LaunchError::InvalidBlockSize {
            expected: REDUCE_BLOCK_SIZE,
            actual: cfg.block.x,
        });
    }
    if (cfg.count as usize) > input_len {
        return Err(LaunchError::CountOutOfBounds {
            buffer: "input",
            count: cfg.count,
            len: input_len,
        });
    }
    if cfg.is_noop() {
        return Ok(());
    }
    if cfg.grid.x == 0 || cfg.grid.y == 0 || cfg.grid.z == 0 {
        return Err(LaunchError::ZeroGridDim);
    }
    if cfg.grid.x > MAX_GRID_X {
        return Err(LaunchError::GridDimOutOfRange {
            axis: "x",
            value: cfg.grid.x,
            max: MAX_GRID_X,
        });
    }
    if cfg.grid.y != 1 {
        return Err(LaunchError::GridDimOutOfRange {
            axis: "y",
            value: cfg.grid.y,
            max: 1,
        });
    }
    if cfg.grid.z != 1 {
        return Err(LaunchError::GridDimOutOfRange {
            axis: "z",
            value: cfg.grid.z,
            max: 1,
        });
    }
    let required_partials = cfg.grid.x as usize;
    if partial_out_len < required_partials {
        return Err(LaunchError::BufferTooSmall {
            buffer: "partial_out",
            required: required_partials,
            len: partial_out_len,
        });
    }
    Ok(())
}

/// Validates launch dimensions, buffer bounds, and 16-byte `input` alignment
/// for `reduce_sum_v4_f32` (256 threads/block).
pub fn validate_reduce_v4_256(
    cfg: LaunchConfig,
    input_len: usize,
    partial_out_len: usize,
    input_ptr: u64,
) -> Result<(), LaunchError> {
    if !input_ptr.is_multiple_of(VEC4_ALIGN) {
        return Err(LaunchError::UnalignedPointer {
            buffer: "input",
            ptr: input_ptr,
            align: VEC4_ALIGN,
        });
    }
    validate_reduce_256(cfg, input_len, partial_out_len)
}

/// Validates matrix dimensions, `usize` element/byte overflow, and buffer lengths
/// for `C (m x n) = A (m x k) * B (k x n)` with `f32` elements.
pub fn validate_matmul(
    m: u32,
    n: u32,
    k: u32,
    a_len: usize,
    b_len: usize,
    c_len: usize,
) -> Result<(), LaunchError> {
    let elem_size = std::mem::size_of::<f32>();
    validate_matmul_elem(
        m, n, k, a_len, b_len, c_len, elem_size, elem_size, elem_size,
    )
}

/// Validates matrix dimensions, `usize` element/byte overflow, and buffer lengths
/// for `C (m x n) = A (m x k) * B (k x n)` with caller-specified element byte sizes.
#[allow(clippy::too_many_arguments)]
pub fn validate_matmul_elem(
    m: u32,
    n: u32,
    k: u32,
    a_len: usize,
    b_len: usize,
    c_len: usize,
    a_elem_size: usize,
    b_elem_size: usize,
    c_elem_size: usize,
) -> Result<(), LaunchError> {
    checked_byte_len(a_len, a_elem_size)?;
    checked_byte_len(b_len, b_elem_size)?;
    checked_byte_len(c_len, c_elem_size)?;

    let m_u = m as usize;
    let n_u = n as usize;
    let k_u = k as usize;
    let a_req = m_u
        .checked_mul(k_u)
        .ok_or(LaunchError::MatrixSizeOverflow { m, n, k })?;
    let b_req = k_u
        .checked_mul(n_u)
        .ok_or(LaunchError::MatrixSizeOverflow { m, n, k })?;
    let c_req = m_u
        .checked_mul(n_u)
        .ok_or(LaunchError::MatrixSizeOverflow { m, n, k })?;

    checked_byte_len(a_req, a_elem_size)?;
    checked_byte_len(b_req, b_elem_size)?;
    checked_byte_len(c_req, c_elem_size)?;

    if a_len < a_req {
        return Err(LaunchError::BufferTooSmall {
            buffer: "a",
            required: a_req,
            len: a_len,
        });
    }
    if b_len < b_req {
        return Err(LaunchError::BufferTooSmall {
            buffer: "b",
            required: b_req,
            len: b_len,
        });
    }
    if c_len < c_req {
        return Err(LaunchError::BufferTooSmall {
            buffer: "c",
            required: c_req,
            len: c_len,
        });
    }
    Ok(())
}
