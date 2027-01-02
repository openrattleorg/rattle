# The quick backend

It compiles a function with no open types to x86-64, and aims at good code for little build time. It reads MIR, or the specializer's instructions. The code has the same ABI as every other level's.

1. **Read.** One walk turns the function into flat operations on words, and folds them as it goes. The constants zero and one come first, and every use shares them. It knows what a variable holds along the only way to a place, also where that way jumps over other code. A small struct or enum is just some words, and those that are floats are loaded as floats.
2. **Promote.** In the specializer's code, a jump to a jump first goes straight to where that leads, and a branch over a jump turns around. An object whose address doesn't escape moves into variables. In the specializer's code, the turns of a short loop with a known count are written out first, and this second build folds them. That is tried again once objects are variables. A vector that is put together from the bytes of one or two others becomes one unpack or shuffle, where one does it.
3. **Recall.** In a function with a loop, a load or a sum that a run has already made on its only way here is used again, unless memory may have changed, and a branch that an earlier test or its operand's form decides goes. In any function, a word that is put together from loads of bytes in a row is loaded at once. **Decide.** Code that depends only on how two values compare, as an inlined `partial_cmp` does, becomes arithmetic on the flags and as few branches as will do.
4. **Thread.** Where a variable is set to something known, as the tag of an `Option` is, the run goes around the tests that this decides. Branches that only pick a variable's value become conditional moves, if what their arms compute may run either way. A function that is small for its new ways is built once more, which folds them, if each operand is still made on every way to its use. Code that sets an order is decided only after that. Then a long match, or an arm with many keys, gets a binary search, down to runs of dense keys, which step 7 writes as tables of jumps.
5. **Sweep.** A pass backward drops what nothing uses, and finds how long the rest lives. What is live at a loop's start takes more rounds. A value that is put in a variable is computed in its place, if nothing needs or names the variable before that.
6. **Allocate.** A pass forward gives out registers and places in the frame. The registers that calls keep are shared out before, by weight. Values with a call between them may share a slot. Large values of the specializer's code share places as a stack does, so one that is made while another is live lies above it, but a call's result takes the place of an argument that is done with.
7. **Emit.** A pass chooses the instructions and encodes them, and the jumps get their sizes after. The frame is set aside whole, with room for every branch, so a recursion may overflow the stack here and not with the baseline generator. A function tests the stack as it starts, or before its calls if its frame is small and no run goes on after them. A pointer that lives in a slot stays in `rax` from one access to the next. A branch on whether an unsigned sum is below one of its operands goes by the carry that the `add` left in the flags, if no other code comes between them (`src/emit/carries.rt`). A jump that only follows another jump is left out. Code that ends where no run goes on, as a failed check does, moves to the end of the function if one jump goes over it. A jump back to a loop that starts with a test makes the test again, and goes on after it.

## Vectors

A vector of up to 128 bytes is some words, like a struct of up to 64. A local or an object that only holds vectors of 16 bytes stays in a vector register, and words that were just cut from a vector give it back at no cost.

- **The quick way** (`src/lanes.rt`) is a few instructions on all the integer lanes of 16 bytes, or on each half of 32. `is_quick` in `src/lanes/tasks.rt` says which statements take it.
- **The slow way** (`src/lanes/slow.rt`, `moving.rt`) writes scalar code for each lane, of integers or floats. An index that isn't constant goes through a room. Some of its tasks on 16 bytes are done at once (`floats.rt`, `integers.rt`, `casts.rt`, `highs.rt`, `picks.rt`, `flags.rt`, `sums.rt`), work lane for lane on 32 to 128 bytes is halved first (`halving.rt`), and on 8 bytes it is half of such a task (`doubling.rt`).
- **A constant in each lane** goes in `rax`, and the vector is loaded from that instruction's own bytes. So this code reads its text, as O3's does. Zero is a register's `xor` with itself.
- **Storage aligned to 32 or 64** moves into variables if it can. The frame is aligned to 16, so what stays in memory gets 16 or 48 bytes more, and its pointer is raised at run time. A function is read again if that turns out to be needed for storage of up to 256 bytes. Storage aligned to 128 up to 4096 always stays in memory, and is raised in the same way.
- **Declined:** work on vectors of more than 128 bytes, lanes of `bool`s, pointers or 128 bits, masked and scattered accesses, `shuffle_by`, masks of `bool`s or first lanes, an intrinsic in each lane, and SHA-256's steps.

## What is proved

All seven steps are proved. `compile` ensures O3's `IsCompiled`, and asks nothing of its caller. `compile_code` ensures `IsCodeFor`, which says the same of the function that the specializer's instructions mean, if the specializer is ready (`specs/Ready`).

No statement says that a pass gains anything, or which functions are accepted. A function is declined if it has a value over 1 MiB or a frame over 2 MiB, or resumes as a coroutine does.

Neither panics. Either may decline, run out of heap or stack, or not end, and code that overflows as it starts meets both statements. Tests bound that: `tests/corpus` counts the functions compiled, `tests/runs` compares 26 compiled programs with the interpreter, `tests/vectors` does both for vectors, `tests/picks` for branches that pick a value, `tests/selects` for operators that do, `tests/settled` for comparisons that have one answer, `tests/products` for both halves of a product, `tests/carries` for tests of a sum's carry, `tests/turns` for rotations by a value, `tests/float_moves` for where floats are loaded and kept, and for quotients by powers of two, and `tests/fetches` for atomic `and`, `or` and `xor`.

`black_box` gives its operand. The call around it hides the value, since the specializer never inlines it.

An integer of 128 bits is two words. Its sums, differences and products are compiled, also those that saturate or tell of an overflow, and so are its quotients, remainders, negation, absolute value, shifts, rotations, comparisons, `min` and `max`, bitwise operators, counts of bits, swapped bytes, reversed bits, switches, casts between integers that keep the low bits, and casts to and from floats. A function with any other operation on one, such as a sum with a carry, a widening product or a saturating cast between integers, is left to the baseline generator. So is one with a value over 1 MiB, a frame over 2 MiB, or storage that is aligned to more than 16 bytes.

- **One meaning, any placement.** Reading is right wherever the objects turn out to be. The allocator hides exactly the objects that the last program doesn't mention.
- **Pointers to a hidden object are marked.** A program that lets a mark out gives up. Reading shows that such states don't matter, a pass has to keep them, and the last program has no mark.
- **A stuck program allows anything.** Reading shows that MIR has faulted by then.
- **Both readers share one instance of O3's `Reader`** (`../common/tracking`), so calls, entries and returns use the rules in `../common/rules`.

| Folder | What it has |
|---|---|
| `ir/` | The operations and their meaning |
| `stages/` | What each stage ensures, and that the stages add up. Read `Stages` first |
| `rules/` | The theory of reading, building and promoting |
| `sweeping/` | The theory of the sweep |
| `machine/`, `emission/` | What allocating and choosing ensure, and that chosen lines do what their program does |
| `src/`, `specs/`, `proofs/` | The code, its contracts and their proofs. `lemmas/Passes` has the theory of deciding and threading: a search proposes new code, and a check runs old and new |
| `tests/` | Programs that meet the stages, wrong ones that are refused, bounds on a corpus, branches that have to go, and runs |
