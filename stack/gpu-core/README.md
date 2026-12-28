# gpu-core

What launching a kernel on an NVIDIA GPU needs and no GPU: the shape of a launch, a kernel's parameters as its PTX declares them, and the check of the arguments against them. It has no `unsafe` code. [`gpu`](../gpu/README.md) does the calls of the driver. Issue: [#297](https://github.com/openrattleorg/rattle/issues/297).

[parts](src/parts.rt) divides an output slice among workers. Each gets its starting index and a disjoint mutable slice. The first workers get one extra item when needed. Empty parts start no threads. The worker can use the corresponding input slices locally or send two arrays of `f32` to a peer that returns one array. See the [GPU host](../gpu/README.md) for a working example.

## Checked shapes

`Conv2dShape::new` takes an NCHW input and KCRS filter. Their channel counts must agree. Padding, stride and dilation are given in height and width order, and padding is symmetric on each axis. The output has NCHW order, with the filter's output channel count. Each spatial axis uses the dilated filter extent and rounds the number of strides down.

`GemmShape::new(m, n, k)` checks a packed row-major `m × k` input, `k × n` input and `m × n` output. Each leading dimension is its matrix's column count. Construction checks storage for FP16 inputs and an FP32 output. The convolution shape checks FP32 storage for all three tensors.

Dimensions, dilation and strides are positive. Padding can be zero. Descriptor dimensions and strides must fit a signed 32-bit integer, and element and byte counts must fit `usize`. A convolution also needs room for the effective filter on each padded axis. Each layout's `byte_len::<T>()` checks the storage size for `T`. Its `view` requires a slice of exactly the corresponding length and records the layout and element type. Callers supply values already packed in that order.

These checks and the test references run on the host. An FP32 matrix with `i32::MAX` rows and columns has a footprint of 18,446,744,056,529,682,436 bytes. That fits a 64-bit `usize` and exceeds the `isize::MAX` byte limit of a Rust host allocation. The caller that allocates memory checks the allocation limit. [Rust Vec capacity](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.with_capacity)

The cuDNN adapter must check the 2 giga-element limit for each whole tensor, including the batch dimension. For example, a packed NCHW input of `[3, 1, 32768, 32768]` has a batch stride of 1,073,741,824 elements and a total of 3,221,225,472 elements. Its stride fits the descriptor's signed integer and its total size exceeds cuDNN's limit. [cuDNN tensor descriptor](https://docs.nvidia.com/deeplearning/cudnn/backend/v9.29.0/api/cudnn-ops-library.html#cudnnsettensor4ddescriptor)

Classic `cublasGemmEx` reads column-major matrices. The adapter can keep the packed row-major buffers by computing `Cᵀ = Bᵀ Aᵀ` with both transpose flags off. Pass B then A, dimensions `(n, m, k)`, and leading dimensions `(n, k, n)`. Device allocation and dispatch belong to the backend. [cuBLAS GemmEx](https://docs.nvidia.com/cuda/archive/12.9.1/cublas/index.html#cublasgemmex)

**Nothing here is proved.**
