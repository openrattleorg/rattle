# Objects

This compiles a crate, or the top of a program, to an object, for a build with no verdict. It is proved not to panic. No theorem covers the code that it emits, so it is trusted wherever such a build is run.

`../specializing` does the same work under a theorem. Both use the specializer's session, schedule and `Visitor`.

## Big ideas

- **The first thread to ask for an item or an instance compiles it** (`claims.rt`). Its code shouldn't depend on the thread, so the object shouldn't either, though [at O3 it sometimes has](../../passes/optimize/README.md).
- **A thread that passes a function still reads it,** so that it can help with the instances that it calls.
- **A try that fails is made again with less** (`tries.rt`): without exposed copies, and then without specializing. One thread finds the error, so that it doesn't depend on timing.
- **A session compiles only what an edit reaches** (`kept.rt`), and keeps the rest.

## How it differs from `specializing`

| | Here | There |
|---|---|---|
| Two instances with one id | Found while claiming | Found by the last comparison |
| What is lent | Bodies, with headers and linked functions | Units of a proved library |
| Order of functions | Over positions, on threads | Over ids, proved to be a permutation |
| Between builds | Instances and code are kept | Nothing is kept |

| File | What it has |
|---|---|
| `lib.rt` | The entries |
| `tries.rt`, `build.rt` | The tries, and what the threads of one share |
| `worker.rt`, `emitter.rt` | One thread's walk, and the definitions that it makes |
| `linking.rt`, `declaring.rt`, `shelves.rt` | The object's order, imports and roots |
| `optimize.rt` | A crate at O3 |
| `settling.rt` | What the optimizer left of a crate, with fewer tests for a panic that unwinds |
