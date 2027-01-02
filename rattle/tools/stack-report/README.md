# Stack report

This says how much stack a finished executable can take, from its machine code alone. It works on every kind of build for x86-64 Linux: dev, `--baseline` and `-O3`, proved or not. It runs nothing, and needs no source. **Nothing proves its answers.**

```sh
bazel run //tools/stack-report/cli:stack_report -- PATH/TO/app
```

| Status | The report |
|---|---|
| 0 | Each stack has a bound, `at most .. bytes`, with the chain of calls that takes the most |
| 1 | `NO BOUND, at least .. bytes`, and a line for each reason |
| 2 | It isn't an executable that this can read |

[`stack-depth`](../stack-depth/README.md) starts from MIR and baseline objects, so it knows which functions a pointer may reach, and takes a list of bounds for recursion. This one has neither, and sees what really runs: the frames that the optimizer made, and the runtime.

## How it works

- **`decode.rt`** reads each instruction's length, and what it does to registers that may hold a stack address.
- **`walk.rt`** follows a function's code from its start, over every branch and jump table. It keeps how many bytes below its place at the start `rsp` is, as a range. At each `ret`, that has to be zero again. So does it at a jump to another function, unless that one never returns.
- **`graph.rt`** joins the functions by their calls, finds the cycles, and adds up the deepest chain. Each new stack has a chain of its own.

A call through a pointer may lead to any function whose address is in the file or made by the code. The file has it in a relocation, or as a distance in the recipes for generic code's tables.

## What has no bound

| Line | Where it comes from |
|---|---|
| `recursion of` | A cycle of calls. `(through a pointer)` stands for any call through one, so the cycle may be one that no run takes. |
| `a frame whose size only a run knows` | Shared code with a variable of a generic type. Most baseline builds have some. |
| `a stack pointer that this can't follow` | Mostly the same, after more steps |
| `a loop that takes more stack each time`, ``a return with `rsp` moved``, `an instruction that this can't read`, `a jump that this can't follow`, `code with no symbol` | Not seen in Rattle's own code. They would be a bug here or in the compiler, or foreign code. |

The number is then that of the chains that it could follow, with each function of a cycle once. So a run may take more.

## What it takes for granted

- A callee gives back `rbp`, and nothing overwrites the `rsp` that an aligned frame keeps.
- An address of a function that is made in another way than those above isn't called.
- The index of a jump table is one of its entries.
- The runtime's functions, whose names start with `_`, may go on with a stack pointer that they were given. `_spawn` does so to start a thread, and the code for tables to give up on one. A note counts them.
- It doesn't count what is below `rsp`: 128 bytes that a function may use, and what the kernel's `clock_gettime` takes. The runtime keeps a reserve for both. Nor does it count the arguments and variables above the program's first `rsp`.

## Checking it

`tests/` has small executables, written byte by byte. Most have a planted error that the report has to name.

`stack_report --code PATH/TO/app` prints a line for each instruction that it read: where its function starts, its address and length, and the range for `rsp`, all but the two addresses in decimal. Compare the lengths with `objdump`, and the ranges with a run in single steps.
