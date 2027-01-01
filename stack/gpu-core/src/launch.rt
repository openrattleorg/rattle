//! The shape of a launch: a grid of blocks, each of threads.

/// The most threads in a block, on every GPU since `sm_20`.
pub const MAX_BLOCK_THREADS: u32 = 1024;

/// Sizes along the three axes. An axis that isn't used has 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dim3 {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

impl Dim3 {
    pub fn line(x: u32) -> Dim3 {
        Dim3 { x, y: 1, z: 1 }
    }

    pub fn plane(x: u32, y: u32) -> Dim3 {
        Dim3 { x, y, z: 1 }
    }

    /// How many there are in all, unless that is more than a `u64` holds.
    pub fn count(self) -> Option<u64> {
        (self.x as u64 * self.y as u64).checked_mul(self.z as u64)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Launch {
    /// How many blocks.
    pub grid: Dim3,
    /// The threads of each.
    pub block: Dim3,
    /// The bytes of memory that the threads of a block share, which a kernel reaches by
    /// `rattle_gpu_shared_memory`.
    pub shared_bytes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchError {
    /// A grid or a block has no threads along some axis.
    Empty,
    /// A block has more than `MAX_BLOCK_THREADS` threads, or more than 64 along `z`.
    BlockTooLarge,
}

impl std::fmt::Display for LaunchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            LaunchError::Empty => "a launch with no thread along some axis",
            LaunchError::BlockTooLarge => "a block with more threads than a GPU gives one",
        })
    }
}

impl std::error::Error for LaunchError {}

impl Launch {
    /// One thread for each of `count` items, in blocks of `threads`. The last block has threads past the end, which
    /// the kernel has to leave idle. `None` when there is nothing to do, `threads` is 0 or too many for a block, or
    /// the whole blocks have more than 2^32 threads: a kernel that numbers them in 32 bits would do some items twice.
    pub fn over(count: u32, threads: u32) -> Option<Launch> {
        if count == 0 || threads == 0 || threads > MAX_BLOCK_THREADS {
            return None;
        }
        let blocks = count.div_ceil(threads);
        if u64::from(blocks) * u64::from(threads) > 1 << 32 {
            return None;
        }
        Some(Launch { grid: Dim3::line(blocks), block: Dim3::line(threads), shared_bytes: 0 })
    }

    /// Refuses the shapes that every driver refuses. A GPU may refuse more, such as too much shared memory.
    pub fn check(&self) -> Result<(), LaunchError> {
        let (grid, block) = (self.grid, self.block);
        if [grid.x, grid.y, grid.z, block.x, block.y, block.z].contains(&0) {
            return Err(LaunchError::Empty);
        }
        match block.count() {
            Some(threads) if threads <= MAX_BLOCK_THREADS as u64 && block.z <= 64 => Ok(()),
            _ => Err(LaunchError::BlockTooLarge),
        }
    }
}
