# gpu

Runs kernels on NVIDIA GPUs through the CUDA driver: it loads a module of PTX, allocates the device's memory, copies to and from it, and launches kernels, at once or on a stream that events time. It loads `nvcuda.dll` or `libcuda.so.1` when a program asks for a GPU, so it needs no CUDA toolkit, and a program that has it starts on a machine with no driver. Tracked in [#297](https://github.com/openrattleorg/rattle/issues/297).

**Nothing here is proved.** It trusts the driver, the GPU and the declarations of `src/driver.rs`. On Linux `libcuda.so.1` is found by name, as by every CUDA program, so whoever sets `LD_LIBRARY_PATH` for the process chooses the library. A launch is `unsafe`: the number and types of a kernel's arguments are checked against its PTX, and nothing checks what the kernel does with them.

The PTX may come from [`emit_ptx`](../../rattle/docs/REFERENCE.md), which writes it from Rattle, or be written by hand. `gpu FILE.ptx` runs the kernel `vector_add` of a module and compares each sum with the host's.

## One or more GPUs

Build the host with `STACK_OUT="$PWD/out" bash stack/test.sh gpu` from the repository root. Use trusted PTX with `vector_add(a, b, out, n)`, such as the `kernels.ptx` from [the PTX tests](../../rattle/tests/ptx/build_check.sh). The kernel must add exactly the first `n` pairs of floats and leave extra threads idle.

```sh
out/gpu kernels.ptx 100003
out/gpu kernels.ptx 100003 0 1
```

The default is device 0. Each number selects a CUDA device visible to this process. Each host thread sets up its own GPU and launches the same kernel with a local count. The second command gives device 0 the first 50,002 pairs and device 1 the remaining 50,001. Both commands check the same sums bit for bit against the host.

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

Here device 0 is local and `@47001` uses the forwarded port. A coordinator with only remote workers needs no CUDA driver. Use one port per worker. Start at most as many workers as there are pairs, since empty parts make no connection.

The worker gives a request 60 seconds from accept through the last write. It exits with status 124 at the deadline, even if the coordinator disconnected during a GPU call. Disconnecting does not cancel a running kernel immediately. The example uses GNU `timeout` on Linux to bound the whole process too, including the wait for a connection. Before retrying on the same device, check on the worker machine that the previous process has exited.

[The host library](../gpu-core/src/parts.rs) sends the starting index and count as two little-endian `u32` values, followed by the two input slices as little-endian `f32` arrays. The worker checks the count before allocating. It returns the same header and one result slice. A wrong header, a short read or a failed worker fails the calculation. The coordinator waits for every part before checking the output. This is for independent arrays, with no remote code loading, collective operations or retries.

## Tests

`bash stack/test.sh gpu-core gpu` exercises the split, gather and loopback exchange without a GPU. The launch tests skip when there is no driver or device. The host has been tested on Windows 11 with an RTX 5070 and on Linux with RTX 3090 and RTX 5090 GPUs. Multi-device and multi-machine runs were tested on Linux workers.
