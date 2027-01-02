# Tests for a panic that unwinds

In a build with `--panic unwind`, a panic sets a word of its thread and returns, and each caller tests that word after its calls. This pass removes the tests after calls that can't leave the word set.

## Big ideas

- **It is computed, not marked.** A function may set the word if its body does, or if it calls one that may. That is found for the whole program, from the functions that write the word outwards to their callers.
- **A read becomes a 0.** Where the word was 0 before a call and the call keeps it, what reads the word is given a 0. The optimizer then removes the branch and the way out behind it, so this runs before the optimizer.
- **What isn't known may panic.** A call through a pointer or a method whose implementation isn't known is taken to set the word.

## What to read

`src/program.rt` finds the functions that may set the word, `src/known.rt` says what a call does to it, and `src/flow.rt` walks a function in the order it runs.

## Limits

- It is best with the whole program. A function whose body isn't in the build is taken to panic, so the tests after its calls stay.
- Nothing is proved about it but that it ends and never panics: a build that unwinds isn't a proved build. `../../../../tests/unproved/unwinding_paths.sh` compares what programs do with and without it.
