# gpu-core

What launching a kernel on an NVIDIA GPU needs and no GPU: the shape of a launch, a kernel's parameters as its PTX declares them, and the check of the arguments against them. It has no `unsafe` code. [`gpu`](../gpu/README.md) does the calls of the driver. Tracked in [#297](https://github.com/openrattleorg/rattle/issues/297).

[parts](src/parts.rs) divides an output slice among workers. Each gets its starting index and a disjoint mutable slice. The first workers get one extra item when needed. Empty parts start no threads. The worker can use the corresponding input slices locally or send two arrays of `f32` to a peer that returns one array. See the [GPU host](../gpu/README.md) for a working example.

**Nothing here is proved.**
