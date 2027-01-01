# cpu

Matrix products and convolutions on the processor with oneDNN, which is opened when it is needed and never linked.

Run packed FP32 convolution and matrix multiplication on Linux x86-64
through oneDNN. The first operation opens the system's `libdnnl.so.3`,
and the library then stays loaded for the life of the process, since its
helper threads can outlast a call. Install a trusted copy of it where
the system loader can find it. The crate returns named errors for an
unsupported platform, an unavailable library, a missing export or a
failed oneDNN call.

```rust
use gpu_core::{Conv2dShape, GemmShape};

let matrix = GemmShape::new(2, 2, 3)?;
let mut product = [0.0; 4];
cpu::sgemm(
    &matrix,
    &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
    &[1.0, 0.0, 0.0, 1.0, 1.0, 1.0],
    &mut product,
)?;
assert_eq!(product, [4.0, 5.0, 10.0, 11.0]);

let image = Conv2dShape::new([1, 1, 1, 3], [1, 1, 1, 2], [0, 1], [1, 1], [1, 1])?;
let mut output = [0.0; 4];
cpu::convolve(&image, &[1.0, 2.0, 4.0], &[3.0, 10.0], &mut output)?;
assert_eq!(output, [10.0, 23.0, 46.0, 12.0]);

println!("oneDNN effective CPU ISA is {}", cpu::effective_cpu_isa()?);
```

SGEMM overwrites a row-major result. Convolution performs single-group
cross-correlation with NCHW input and output, OIHW weights and no bias.
It uses strict FP32 math and copies the result to the caller after the
stream completes. When a stream wait fails, its resources and staging
buffers stay allocated for the life of the process because completion
is unknown. The effective ISA describes the dispatch ceiling. The
implementation selected for each operation can use a lower ISA.

`bash stack/test.sh cpu gpu-core` runs the validation and stub tests.
The numerical comparisons also run if the loader finds oneDNN. Set
`RATTLE_CPU_REQUIRE_ONEDNN=1` to require those comparisons on Linux x86-64.
Run `python3 -B stack/controls.py cpu` to check the planted faults.
