# gpu

Runs kernels on NVIDIA GPUs through the CUDA driver: it loads a module of PTX, allocates the device's memory, copies to and from it, and launches kernels, at once or on a stream that events time. It loads `nvcuda.dll` or `libcuda.so.1` when a program asks for a GPU, so it needs no CUDA toolkit, and a program that has it starts on a machine with no driver. Issue: [#297](https://github.com/openrattleorg/rattle/issues/297).

**Nothing here is proved.** It trusts the driver, the GPU and the declarations of `src/driver.rs`. On Linux `libcuda.so.1` is found by name, as by every CUDA program, so whoever sets `LD_LIBRARY_PATH` for the process chooses the library. A launch is `unsafe`: the number and types of a kernel's arguments are checked against its PTX, and nothing checks what the kernel does with them.

The PTX may come from [`emit_ptx`](../../rattle/docs/REFERENCE.md), which writes it from Rattle, or be written by hand. `gpu FILE.ptx` runs the kernel `vector_add` of a module and compares each sum with the host's.

## One or more GPUs

Build the host with `STACK_OUT="$PWD/out" bash stack/test.sh gpu` from the repository root. On Linux, `rattle imports` lists the calls the host needs in an object file. `cc` (or `$CC`) links it with pthreads and libdl, and `rattle link --image` uses that executable to build the host. The build needs no CUDA library.

Use trusted PTX with `vector_add(a, b, out, n)`, such as the `kernels.ptx` from [the PTX tests](../../rattle/tests/ptx/build_check.sh). The kernel must add exactly the first `n` pairs of floats and leave extra threads idle.

```sh
out/gpu kernels.ptx 100003
out/gpu kernels.ptx 100003 0 1
```

The default is device 0. Each number selects a CUDA device visible to this process. Each host thread sets up its own GPU and launches the same kernel with a local count. The second command gives device 0 the first 50,002 pairs and device 1 the remaining 50,001. Both commands check the same sums bit for bit against the host.

## Three-term FP32 matrix product

Use `gpu.matmul3()?` to load the built-in kernel once, then call
`matmul.multiply(&shape, &left, &right, &mut output)?` with a
`gpu_core::MatmulShape::new(rows, columns)?`. The three row-major FP32 buffers
must have exactly `rows × 3`, `3 × columns` and `rows × columns` elements in
the same CUDA context. The call overwrites the output and waits for completion.
A zero-row or zero-column product completes without a launch. The kernel
targets `sm_70` or newer and supports up to 1,024 output columns and
`u32::MAX` elements per buffer for a nonempty product. Each cell uses three
rounded multiplications and two rounded additions in left-to-right order.

## Matrix multiplication with cuBLAS on Linux

`gpu.blas()?` opens cuBLAS 13 or 12 on demand. Hold on to the handle for repeated products on the same GPU. Only this call needs cuBLAS, and the system loader must find a trusted copy of the library. A missing library gives `Error::NoBlas`.

For packed row-major `f32` device buffers, multiply an m by k matrix by a k by n matrix as follows. The call overwrites the result and waits for the GPU. Each buffer must have exactly the indicated number of elements.

```rust
let shape = gpu_core::GemmShape::new(m, n, k)?;
let blas = gpu.blas()?;
let mut out = gpu.buffer::<f32>(shape.c().elements())?;
blas.sgemm(&shape, &a, &b, &mut out)?;
```

Use `blas.gemm_f16(&shape, &a_bits, &b_bits, &mut out)?` with two `Buffer<u16>` inputs holding IEEE 754 binary16 bit patterns. It accumulates in FP32, overwrites the packed `Buffer<f32>` output and waits for the GPU. When the library lacks `cublasGemmEx`, this call returns `Error::BlasSymbol("cublasGemmEx")` and `sgemm` is still available.

Run `RATTLE_GPU_REQUIRE_BLAS=1 bash stack/test.sh gpu` to require both hardware matrix products. Without that setting, the other tests still run when CUDA or cuBLAS is unavailable.

## Whole-buffer reductions

Use `let reduce = gpu.reductions()?;` once, then call `reduce.sum(&input)?`, `reduce.min(&input)?` or
`reduce.max(&input)?` on a `Buffer<u32>`, `Buffer<i32>` or `Buffer<f32>` in the same CUDA context. The call
returns one host value after its launches finish. The built-in PTX targets `sm_70` or newer. Lengths over
`u32::MAX` return `Error::TooLarge`. An empty buffer gives the operation's identity without launching.
Integer sums wrap and give zero when empty. Empty integer extrema give the type's opposite bound, and
empty float extrema give +∞ for minimum and −∞ for maximum. Float extrema propagate NaN and keep the
left value at a tie in the reduction tree, including ties between +0.0 and −0.0. Float sum gives −0.0
when empty. Its fixed tree gives repeatable results for the same input on the same device. A CPU sum
in a different order can round differently. NaN payloads are unspecified.

## FP32 convolution on Linux

`gpu.dnn()?` opens cuDNN 9 on demand. Use `dnn.convolve(&shape, &input, &filter, &mut output)?` with a checked `gpu_core::Conv2dShape` and exact-sized `Buffer<f32>` values on the same CUDA context. It performs a single-group cross-correlation with packed NCHW input and output and KCRS filters, in FP32 throughout (never TF32, which cuDNN's default allows on newer GPUs), overwrites the output, and waits for completion. The handle can serve repeated calls, and each call manages its own workspace. A missing library gives `Error::NoDnn`. A missing export gives `Error::DnnSymbol` with its name.

Run `RATTLE_GPU_REQUIRE_DNN=1 bash stack/test.sh gpu` to require the hardware comparison against the host reference. The default run skips that comparison when CUDA has no device or when the cuDNN library is unavailable.

## Two machines

Start a worker on the second machine with its own copy of the host and PTX. This example uses SSH to forward a local port. Use trusted hosts and local users only. The protocol has no authentication or encryption of its own. The worker listens on loopback, accepts one request and exits.

```sh
ssh -T -o ExitOnForwardFailure=yes -L 127.0.0.1:47001:127.0.0.1:47001 worker \
    'cd example && exec timeout --kill-after=5s 120s out/gpu kernels.ptx --serve 0 47001 60000'
```

The arguments after `--serve` are the device, port and maximum number of pairs. When the worker prints its listening address, run this in another terminal on the first machine.

```sh
out/gpu kernels.ptx 100003 0 @47001
```

Here device 0 is local and `@47001` uses the forwarded port. Use one port per worker. Start at most as many workers as there are pairs, since empty parts make no connection.

A coordinator with only remote workers needs no CUDA driver. For example, forward a second worker on device 1 at port 47002 and run `out/gpu kernels.ptx 100003 @47001 @47002` on the coordinator. The workers can be on the same machine or on different machines.

The worker gives a request 60 seconds from accept through the last write. It exits with status 124 at the deadline, even if the coordinator disconnected during a GPU call. Disconnecting does not cancel a running kernel immediately. The example uses GNU `timeout` on Linux to bound the whole process too, including the wait for a connection. Before retrying on the same device, check on the worker machine that the previous process has exited.

[The host library](../gpu-core/src/parts.rt) sends the starting index and count as two little-endian `u32` values, followed by the two input slices as little-endian `f32` arrays. The worker checks the count before allocating. It returns the same header and one result slice. A wrong header, a short read or a failed worker fails the calculation. The coordinator waits for every part before checking the output. This is for independent arrays, with no remote code loading, collective operations or retries.

## Tests

`bash stack/test.sh gpu-core gpu` exercises the split, gather and loopback exchange without a GPU. The launch tests skip when there is no driver or device. The Rattle-built host ran on one and two RTX 3090s on Linux and also split the work from a separate Linux machine without a visible driver. Earlier tests covered Windows 11 with an RTX 5070 and a rustc build across two Linux hosts with an RTX 3090 and an RTX 5090.

### Two streams on one GPU

`two_streams_time_independent_launches` queues a sum on each stream before either scope returns and waits. Each launch takes its own output through `scope.arg(&mut out)`, so the host cannot read or drop that buffer until the wait finishes. A plain `Buffer::arg()` only gives an address. When using it with an unsafe launch, keep the buffer alive and prevent conflicting accesses yourself.

Use `scope.input(&input)` to share a read-only input across streams. It keeps the buffer alive through the wait. Since `Buffer::write` and `Scope::write` also accept shared references, the caller of the unsafe launch must prevent writes until all readers finish. The test `two_streams_can_read_one_input` runs two additions with separate outputs.

`bash stack/test.sh gpu` also checks the `Scope::arg` example without a GPU. The example must fail with a borrow error and compile when the early read is removed.

Each pair of CUDA events measures one stream. To check that the kernels themselves ran together, each thread also reads `%globaltimer` around its sum. The test checks both sums on the host after both waits. On a machine that can run kernels concurrently, require a nonempty intersection of the two device intervals with:

```sh
RATTLE_GPU_REQUIRE_OVERLAP=1 STACK_OUT="$PWD/out" bash stack/test.sh gpu
grep 'kernels overlapped' out/log/gpu.*.out
```

This passed on Linux with a Rattle-built host and an RTX 5090. With `CUDA_LAUNCH_BLOCKING=1` the intersection was zero and the strict check failed. By default a driver may serialize the launches, and a machine without a GPU skips the hardware test. The driver error tests use a stub on every machine to check the call and CUDA code returned by a failed launch, copy or wait.

To check driver loading on Linux without a GPU, give the host a library that lacks the CUDA entry points. With the PTX file above, this should fail with a missing `cuInit` symbol. A missing driver error here would mean the loader never opened the library.

```sh
(
    dir=$(mktemp -d) || exit 1
    trap 'rm -f "$dir/libcuda.so.1" && rmdir "$dir"' EXIT
    cc -shared -x c /dev/null -o "$dir/libcuda.so.1" &&
    LD_LIBRARY_PATH="$dir" out/gpu kernels.ptx 1
)
```
