# vulkan

Zero-dependency SPIR-V 1.0 compute shader emitter and dynamic Vulkan 1.0
compute launcher.

## Modules

| Module | What |
|---|---|
| `spirv` | Pure-Rust SPIR-V 1.0 binary emitter producing compute shaders with bounds checks (`gid < n`) for `vector_add`, `saxpy`, and `squared_relu`. |
| `runtime` | Dynamic Vulkan 1.0 loader (`vulkan-1.dll` on Windows, `libvulkan.so.1` on Linux) that allocates `HOST_VISIBLE \| HOST_COHERENT` storage buffers, builds compute pipelines from emitted SPIR-V words, dispatches on a compute queue, and reads back results. |

## From a Rattle kernel

`ptx::translate` turns the PTX that `emit_ptx` writes into a SPIR-V 1.5 compute shader for Vulkan 1.2
(`PhysicalStorageBuffer` addresses, parameters in push constants, workgroups of 64). It reads only that subset:
registers, loads and stores, integer and simple float arithmetic, comparisons and jumps. A kernel with anything
else (shared memory, atomics, 8 and 16-bit values, a thread's own arrays) is refused with the reason. The tests
give the output to `spirv-val` where it is installed. No check of this repository installs it, and Rattle's
`std` starts no program yet, so there only the words themselves are tested.

`VulkanDevice::open_for_kernels` and `run_kernel` launch such a module: a buffer argument is passed as its address.
It is `unsafe`, as nothing checks the addresses a kernel computes. A `trap` ends its thread and the launch is not
told; `emit_ptx` writes it only where control cannot get to.

A float kernel asks for subnormal numbers, infinities, NaN and the sign of zero to be kept
(`DenormPreserve`, `SignedZeroInfNanPreserve`). `run_kernel` says `Unavailable` on a device that cannot promise
it, unless `allow_unpromised_floats` was called. The RTX 5070 is such a device for subnormal numbers, and there it
matters: two of them added give 0, not their sum. Its author ran it on an NVIDIA GeForce RTX 5070 under Windows: the
`vector_add` and `saxpy` of `src/testdata/device.ptx` gave the same bits as the CPU for numbers that are not
subnormal, after `allow_unpromised_floats`. No other device and no other
kernel has been run.

## Scope and limitations

- Emits SPIR-V 1.0 directly for three compute kernels; it is not yet a
  general Rattle compiler backend.
- Running the launcher requires a Vulkan 1.0 driver.
- The launcher has run on one machine only (NVIDIA GeForce RTX 5070,
  Windows); the Linux `libvulkan.so.1` runtime path is untested.
- Its author verified it with Khronos `spirv-val --target-env vulkan1.0` and live execution
  on an NVIDIA GeForce RTX 5070 (Windows). On headless CI without a Vulkan
  driver or `spirv-val`, the runtime tests return early after checking SPIR-V
  headers and instructions.
- Nothing here is proved (level A1 at best: the vendor shader compiler and
  Vulkan driver are trusted).

## Tests

```sh
stack/test.sh vulkan
```

On Windows:

```powershell
powershell -ExecutionPolicy Bypass -File stack\test.ps1 vulkan
```
