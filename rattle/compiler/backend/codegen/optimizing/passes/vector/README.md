# The loop vectorizer

It takes a loop of one block with a counter that steps by 1 or -1, and at most 128 instructions, or 512 to hold cells. A jump into the loop first makes tests at run time, and where they hold it goes through a wide loop, which runs several iterations as the lanes of vectors. The old loop stays, and takes what is left. The searches are checked where they end, and the code that writes the wide loop is proved.

A vector is a run of 64-bit registers of Mid. Later passes pair them (`simplify`'s `mates`, `x86/double`).

## Stages

| Module | What it finds or writes |
|---|---|
| `chain` | A loop of one block, for a path on which every test is of a counter, as in `zip` |
| `turn` | The block's instructions, and its counter |
| `roles` | What each instruction is: an induction, a value in lanes, or part of a reduction |
| `ranges` | What an iteration reads and writes, at most 12 ranges |
| `bounds`, `widths` | How large each value gets, and so the width of its lanes. Four guesses are tried |
| `body`, `rows`, `groups`, `sums`, `flags` | The instructions on lanes |
| `wide/guards`, `wide/apart` | The tests at run time: the guesses, and that ranges don't overlap |
| `wide/{laps,tail,restoring}` | The last iterations, and the registers that later code reads |

Three kinds of loop get no lanes. One that only counts is skipped (`wide/skip`), one that only copies becomes one copy (`wide/moves`), and `hold` keeps memory cells in registers.

## What it leaves

Calls, branches that aren't flattened first, prefetches, a division by a register or by 0 or -1, more than 8 reductions or 12 ranges, strides over 1,024 bytes, a value in lanes that later code reads and no turn hands on, a plain fill, which `expand` takes, and a loop that `wide/gain` expects no gain from.

It also leaves a loop that may leave early on a test of what it loaded, such as the overflow checks of the Rust dialect (#108). No proof could make that wide, because the result would be wrong, not just unproved. A wide turn loads all its lanes before it knows whether the first one leaves. The old loop would leave there, through the call that panics, without reading the other lanes. In Mid's memory each byte has its own permission (`../../run/specs/Run.antt`), so those bytes may be unmapped. ⊑ never lets the target get stuck where the source makes a call. Every wide loop here relies on the source reaching each access that it makes, which a count that is known first guarantees. The RFC on readable bytes (#1114) proposes facts, given by MIR, that some bytes are readable, which would allow it.

## Words

| Here | Usually |
|---|---|
| turn | Iteration |
| row, line | An instruction of the source, and one that is written |
| step | Induction variable, or an invariant where it steps by 0 |
| sum, tip | Any reduction or recurrence, and its latest value |
| range | The memory that the accesses through one base and index cover |
| group | One value of several iterations |
| lap, tail | A last wide iteration that overlaps earlier ones |
| cell | A location that stays the same in each iteration |
