# A small SPIR-V compute model

This is a first step in the GPU research work in [#22](https://github.com/openrattleorg/rattle/issues/22).
It covers the integer vector add in [#1441](https://github.com/openrattleorg/rattle/issues/1441).
The same expression supplies both the Lean interpreter and the body of a Vulkan compute shader.

## Run it

With Lean 4.33.1 and Python 3.9 or newer, run these commands from this directory.

```sh
lake build
python3 cosim/run.py --lean-only
```

`lake build` runs the race guards for a 33-word integer vector add across two
workgroups. They accept the clean dispatch and identify both writers when the
store uses the local invocation index. The checker plants that wrong index in
the embedded model. These guards take no SPIR-V file as input.

For a driver comparison, install [SPIRV-Tools](https://github.com/KhronosGroup/SPIRV-Tools)
(`spirv-as` and `spirv-val`), a Vulkan loader and a Vulkan 1.1 or newer compute driver.
The test uses host-visible, coherent storage buffer memory. On macOS the loader needs
to find the [MoltenVK](https://github.com/KhronosGroup/MoltenVK) driver.
Install the Python binding in a virtual environment.

```sh
python3 -m pip install vulkan==1.3.275.1
python3 cosim/run.py --device 0
```

For addition, subtraction and multiplication, the script compares Lean with Python
arithmetic modulo 2^32. Subtraction catches swapped inputs. The script assembles and
validates each shader for Vulkan 1.1, runs the nonempty cases on the selected
device, checks every output word against Lean, and checks padding after the output.
An empty vector has no work and is tested in Lean only. Missing tools or a driver
fail the default run. Use `--lean-only` to request just the host comparison.

To inspect the shader or try a batch of input pairs, choose `add`, `sub` or `mul`.

```sh
lake exe spirv-cosim emit add
echo '[[[4294967295, 10], [1, 45]]]' | lake exe spirv-cosim run add
# [[0,55]]
```

## Scope of the model and proofs

[Kernel.lean](SPIRVModel/Kernel.lean) embeds a typed subset of
[SPIR-V](https://registry.khronos.org/SPIR-V/specs/unified1/SPIRV.html) in Lean.
Each workgroup has 32 invocations along X. For a zero-based dispatch,
`GlobalInvocationId.x = group * 32 + localId`. Set 0 has three separate storage
buffers, each a block with one runtime array of unsigned 32-bit words.
Bindings 0 and 1 are read-only. Binding 2 receives the result.

- A fixed selection checks the X index against the output's `OpArrayLength`
  before any input load. A load models `OpAccessChain` followed by `OpLoad`.
  The interpreter checks each load against the actual input and rejects invalid
  accesses. The emitter accepts only loads indexed by `GlobalInvocationId.x`.
  It rejects indirect and computed indices before returning any assembly.
  Each input used by the shader must be at least as long as the output.
  The driver test uses equal lengths.
- `OpIAdd`, `OpISub` and `OpIMul` wrap modulo 2^32. Each active invocation
  performs one `OpStore` at its X index. All three operations are tested on Vulkan.
- `vectorAdd_at` proves that for each in-bounds output index with both inputs
  available, the dispatch includes an invocation that stores the sum there.
  `skip_padding` proves that extra invocations do nothing. `unique_writer`
  proves that two stores to the same index must come from the same invocation.

The proofs concern the per-invocation semantics. They do not verify the host
loop, [assembly emitter](SPIRVModel/Emit.lean), assembler, driver or GPU.
The model has no binary decoder, arbitrary control flow, buffer aliasing,
floating point or general memory model. It omits hardware limits on dispatch
and allocation sizes. Atomics and barriers are in a model of their own.

## Workgroup memory, barriers and atomics

[Group.lean](SPIRVModel/Group.lean) models kernels whose invocations work
together. A kernel is a list of loads, stores, atomics, barriers and branches
without loops.

- Each workgroup has shared memory of its own. It starts undefined, and a load
  before the first store is refused.
- All invocations of a workgroup must wait at the same barrier. It orders their
  accesses to shared memory and to the storage buffers, as `OpControlBarrier`
  does when its memory semantics name both. It orders nothing between two
  workgroups.
- The atomics work on unsigned 32-bit words: add, min, max, and, or, xor,
  exchange and compare-and-exchange. Each gives back the value from before.
  Their scope is the whole device, and they order no other access.
- `check` runs the workgroups one after another and the invocations in turns,
  from one barrier to the next. It refuses a data race and names both accesses.
  Two atomics on one word are no race. An atomic beside a plain load or store
  is one. A pass speaks for that dispatch, those inputs and that order only. If
  what an atomic gives back decides about a branch or an index, another order
  can have a race that this one doesn't have.

[GroupTests.lean](SPIRVModel/GroupTests.lean) runs in `lake build`. It adds up
each workgroup in shared memory (`groupSum`), compares the sums with plain
ones, and has a wrong kernel for each refusal a dispatch can give.

[GroupEmit.lean](SPIRVModel/GroupEmit.lean) writes such a kernel as SPIR-V. The
shader checks nothing, so `check` has to accept a dispatch before a driver runs
it. `cosim/run.py` does that for the kernels of
[GroupKernels.lean](SPIRVModel/GroupKernels.lean) and compares the driver's
output with the model's. None of their results depends on the order of the
invocations. They ran on Mesa's driver for the processor (llvmpipe, Mesa
25.2.8), which needs no GPU. On Ubuntu that is the package
`mesa-vulkan-drivers`. Such a driver can't show a barrier that waits but orders
no memory: a `#guard` holds that instruction. No GPU has run these kernels yet.

```sh
lake exe spirv-cosim group list
lake exe spirv-cosim group emit sum-33
```
