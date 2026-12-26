- Start date: 2026-12-21
- RFC PR: #1114
- Tracking issue: #108

# Summary

Let MIR say that some bytes can be read, and carry that fact down to the optimizer. A new MIR intrinsic, `dereferenceable`, faults unless `count` values of type `T` from a pointer lie in a live block. Apart from that, it does what a load of those bytes would do, and drops what it reads. `core::slice::from_raw_parts_mut` calls it, and `from_raw_parts` calls it where the items are `Copy`. So the slices that the library makes of numbers and other plain data, a `Vec`'s included, come with the fact. Its proof comes from the preconditions that those functions already have. Lowering turns the call into a Mid line that is stuck unless the bytes are readable, as it already passes on facts about numbers with `AssumeIs`. With that fact the vectorizer can run a loop that may leave early, such as the Rust dialect's loops with overflow checks (#108), several turns at a time. It can then panic exactly where the scalar loop would.

# Motivation

## The loop of #108

In the Rust dialect every `+` and `*` panics on overflow. This loop multiplies two matrices:

```rust
for j in 0..n {
    c[i * n + j] += x * b[k * n + j];
}
```

With checked arithmetic it stays scalar, and it is about ten times slower than with wrapping arithmetic. On current `main`, versioning has already moved the index checks out of the inner loop. What is left is the two overflow tests:

```
mov   r9d, [r11+r8*4]     ; b[k*n+j]
imul  r9d, edx            ; x * b
jo    panic_multiply
add   r9d, [r10+r8*4]     ; + c[i*n+j]
jo    panic_add
mov   [r10+r8*4], r9d
inc   r8
cmp   r8, rbx
jb    loop
```

The wrapping version runs 8 turns at a time, in AVX2, unrolled four times. `rattle/tests/performance/matmul` has the benchmark. On a Ryzen 9 7950X3D shared with other work (a load of 17 to 20 on 32 threads), the medians in milliseconds were:

| n | Rattle checked | Rattle wrapping | rustc, default release | rustc, `overflow-checks=on` |
|--:|--:|--:|--:|--:|
| 256 | 7.88 | 0.82 | 2.44 | 13.13 |
| 512 | 63.6 | 5.62 | 17.7 | 106.5 |
| 1024 | 518 | 48.9 | 145 | 915 |

rustc's columns are for its default target, generic x86-64, whose vectors are half as wide as those of AVX2. The benchmark's README has its x86-64-v3 columns too.

rustc with overflow checks gives the same scalar loop, with an index check still inside it. Rattle's checked loop is already 1.7 times faster than that. So this is not a gap with Rust, but a wall that both compilers hit. A user who wants the wrapping speed has to give up the dialect's checks, or move the loop to plain Rattle and prove that it never overflows.

## Why the vectorizer can't read ahead today

A wide turn computes lanes j to j+7 at once. It has to load `b[j..j+8]` and `c[j..j+8]` before it can know whether lane j overflows. If lane j overflows, the scalar loop calls the panic handler and never reads lanes j+1 to j+7. So a wide turn reads bytes that the program may never read. No proof can allow this today, because the result would be wrong, not just unproved:

- **Mid's memory has a permission for each byte.** `rattle/compiler/backend/codegen/optimizing/run/specs/Run.antt` defines `load m n a` as `only_if (allowed can_read (perm_of m) n a) ..`, and `allowed` tests each byte apart (`rattle/compiler/lemmas/src/Memory.antt`). Nothing ties the permission of `b[j+1]` to that of `b[j]`, so lane j+1 may be unmapped.
- **The target may never get stuck where the source calls.** The optimizer's passes are proved under `⊑` (`Run.antt`), and `MayDoLikewise stuck _ = ⊥`. A stuck target is excused only when the source's own stretch, up to its next call, may get stuck. Here the source's stretch ends in the call that panics, and it is not stuck.
- **The vectorizer's theorem waits for the source.** `Expanded` (`theory/middle/expand/specs/Expanded.antt`) lets the target's code at a jump run ahead of the source (`Leaps`, `Ahead`). Every proof of a wide loop then shows that the source reaches each access that the target makes, or gets stuck first (for example `stops` in `theory/middle/vector/lemmas/Held.antt`). A count that is known before the loop guarantees this. An exit on loaded data breaks it.

Versioning the loop on a check before it fails the same way. The overflow depends on `b` and `c`, so that check would have to read the whole row before the loop's first turn. If the first turn panics, the check has already read bytes that the scalar loop never reads.

MIR gives the backend nothing better: "There is no aliasing model, so references are just pointers that aren't null" (`rattle/logic/semantics/README.md`). A `&[i32]` of length `n` says nothing at run time about the bytes behind it. What the library's contracts know about them stays in the proofs, and never reaches the backend.

## What it would unlock

- **Wide loops with an early exit.** These are the dialect's overflow checks, and loops that stop on a test of their data, such as `position`, `find`, `any` and searches written by hand. A wide turn loads its lanes and tests each exit in lanes. If any lane would leave, it goes back to the scalar loop at its own first turn, having stored nothing. The scalar loop then leaves at the same turn, with the same message.
- **Loads that run where a branch would have skipped them.** Today `motion/hoist.rt` (`is_total`) and if-conversion (`diamonds.rt`) never move a load, since a load may get stuck. A load from bytes known to be readable can't get stuck. So a load that only some turns run could be hoisted out of a loop with exits, and a short branch that loads could become a `select`.

A hand-written C version of the wide turn estimates the gain on #108's loop (`rattle/tests/performance/matmul/c/checked.c`, gcc 15.2, `-O2 -march=x86-64-v3`, the same machine at a load of 15 to 21):

| n | Scalar | Scalar, unrolled | Wide, checks in lanes of 64 bits | Wide, checks in lanes of 32 bits |
|--:|--:|--:|--:|--:|
| 256 | 7.79 | 6.76 | 3.26 | 1.65 |
| 512 | 67.1 | 50.3 | 27.0 | 14.2 |
| 1024 | 494 | 399 | 207 | 101 |

The column with lanes of 64 bits checks each lane as Mid computes the check today, on whole products. The one with lanes of 32 bits computes bounds on `b` for each `x`, and tests the sum's signs. That needs a rewrite of the test, but no new fact. Both stop at the first overflow, with the scalar loop's message. They are 2.4 and 4.7 times faster than the scalar loop, and still read up to 7 items that the scalar loop may never reach.

# Guide-level explanation

Nothing changes in the language, and no contract changes.

```rattle
#[inline]
pub const unsafe fn from_raw_parts<'a, T>(start: *const T, len: usize) -> &'a [T]
    ghost models: { List specs.Model }
    requires { length models ≡ len }
    requires* { specs.fact (specs.slice.AreParts T-name start (length models)) }
    requires* { specs.slice.shared_values_at T-name lifetime-a start models }
    ensures* { specs.fact (result-model ≡ specs.slice.ref_model models) }
{
    // New: a fault unless `len` values from `start` lie in a live block.
    if intrinsics::is_copy::<T>() {
        unsafe { intrinsics::dereferenceable(start, len) };
    }
    RefSlice {
        start: unsafe { intrinsics::retype(start) },
        len,
    }
}
```

The compiler knows the answer of `is_copy` in each instance, so no test is left at run time. Where it is `true`, the goal that the next line doesn't fault is proved from `shared_values_at`, as a read of those values through the `&` would be. Callers see the same contract. A slice of atomics, cells or locks gets no such line, since other threads may write its items while it is shared. A loop that indexes a `Vec` calls `deref` in every turn, through `Index`. Once that is inlined, each turn begins with the fact for the whole buffer. The O3 build of #108's benchmark could then move from the scalar column of the table above towards the wide ones, and still panic at the same item, with the same message.

A program that builds a slice by hand from a wrong length is already undefined behavior, and still is. In a proved build such a program can't exist. An unproved build (`--unproved`) promises nothing already. There, a wrong length may now make O3 read past the end, and crash where the scalar loop would have panicked first.

# Reference-level explanation

## In MIR

- `Intrinsic.dereferenceable : Ty → Intrinsic`, in `rattle/logic/semantics/language/src/Syntax.antt`. It takes a pointer and a count, as `[ ptr p, int usize count ]`, and gives `unit`.
- Its meaning, in `rattle/logic/semantics/denotation/src/Intrinsics.antt`, is a load of `count * size_of T` bytes at `p`, with an alignment of 1, whose bytes are dropped. So it faults exactly where `load_bytes` in `rattle/logic/semantics/memory/src/Memory.antt` fails: the provenance names no live block, the range doesn't fit in that block, or it meets one of its holes. What the bytes hold doesn't matter. Uninitialized bytes, such as padding, and bytes with provenance don't fault, since nothing decodes them. A count of 0 does nothing.
- As a load, it is a plain read of all those bytes for the race rules (`rattle/logic/semantics/machine/src/History.antt`). The backend needs that. Emitted code may read only the bytes that MIR has touched since its last call (`is_readable` in `rattle/compiler/backend/refinement/function/src/Operations.antt`), and Mid takes their values to be fixed for that long. So no other thread may write them meanwhile, nor free or unmap them, which count as writes (`World.antt`).
- It follows that the intrinsic races with another thread's write to any of the bytes, even an atomic one, unless one happens before the other. Code may call it only where it could read every one of the bytes with a plain load. The library's calls below keep to that.
- Its typing rule goes in `rattle/logic/guarantees/typecheck/src/Rvalues.antt`. `T` has to have a layout.
- The program logic gets a rule for it beside the rule for a load (`rattle/logic/sep/src/Operations`, proved sound in `Adequate`). The rule asks for the same ownership of the values as a load, and gives it back.

## In the front end and the library

- `rattle/library/core/src/intrinsics.rt` declares `#[intrinsic = "dereferenceable"] pub unsafe fn dereferenceable<T>(start: *const T, count: usize);`, and `rattle/compiler/resolve/src/headers/intrinsic.rt` knows its name.
- `rattle/library/core/src/slice.rt` calls it in two functions, and their proofs in `rattle/library/core/proofs` show that it doesn't fault:
  - `from_raw_parts_mut` calls it for any `T`. Its borrow is exclusive, so it may read each value's bytes, a cell's too, and no other thread touches them while it lasts.
  - `from_raw_parts` calls it only where `T` is `Copy`. A `&` doesn't let its holder read the bytes of every type. Sharing an `UnsafeCell` "gives no access" (`core/src/cell.rt`), and `shared_values_at` says of one only that a cell could lie there (`core/specs/Unsafe/Cell.antt`). Other threads may write an `AtomicU32`, or what a `Mutex` holds, through the same slice, and the intrinsic would race with them. A `Copy` type has no such part. The logic has the law that the proof needs: `CopyLaws.read` (`rattle/logic/specs/src/Markers.antt`) turns a `&` to a `Copy` value, while its lifetime lasts, into a read of the value's bytes.
- `from_raw_parts` is generic, so it has to ask. A second new intrinsic, `is_copy<T>() -> bool`, is a constant that the front end fills in for each instance. MIR can't work it out, since an instance is made from its types' MIR forms, and a `&T` has the same form as a `&mut T`, which isn't `Copy`. So the answer comes in from outside, as the methods of a bound do. `T::drops_nothing()`, behind `mem::needs_drop`, is a method that the front end already derives for each type. The contract of `is_copy` says that `T` is `Copy` if the answer is `true`, which each program proves from the `Copy` impls that its crates list. So a wrong `true` has no proof, and a wrong `false` only loses the fact.
- Everything that reads MIR has to accept it: `rattle/compiler/mir` (`src/operator.rt`, `specs/Meaning.antt`, `specs/Internal/Grammar.antt`), `rattle/compiler/lower`, `rattle/compiler/proving/quote`, the interpreter (`rattle/compiler/interpreter/src/denotation/intrinsics.rt`), and the passes over MIR in `rattle/compiler/backend/passes` (`prune`, `atomics`, and the shared theory in `common`). Each treats it as it treats a load whose value nothing reads.

## In the backends

- **The baseline and dev generators** (`codegen/baseline/src/intrinsic.rt`, `codegen/quick/src/scalars/intrinsics.rt`, and their refinement proofs) write no code for it. That is sound because the target owes nothing where the source faults, and does what the source does everywhere else.
- **The bootstrap backend** in AnTT (`rattle/bootstrap/backend/src/Simple.antt`, `rattle/bootstrap/proof/src/Simple.antt`, `rattle/bootstrap/recheck/types/mir-types.antt`) does the same. The library calls the intrinsic, so the bootstrap's first compiler has to accept it.
- **O3 lowering** (`codegen/optimizing/lowering/src/intrinsic.rt`, with its specs and lemmas) writes a new Mid line, `AssumeReadable { base, len }`. Its meaning, in `codegen/optimizing/ir/mid/specs/Meaning.antt`, is `only_if (base + len < 2^64 && allowed can_read (perm_of m) len base) nothing`. Lowering computes `len` from the count and the layout. Where that product would wrap, MIR faults, so the line may be stuck there too. Lowering's proof needs one lemma: where MIR's `access` succeeds, those bytes are readable in Mid's memory. Every load that lowering writes already needs that lemma, through the relation in `codegen/common/interface/specs/Held.antt` and `Lowered.antt`.
- **The passes treat it like `AssumeIs`.** It is not total, so it is never hoisted or speculated (`motion/hoist.rt`, `diamonds.rt`). It is copied with its block, and dropped by instruction selection, since dropping a line that may get stuck is a refinement. Low and the emitted bytes don't change.

## Using the fact

A fact holds from its line to the next call. "Mid fixes them for a whole stretch between two calls" (`codegen/common/interface/specs/Held.antt`). The vector pass would take a loop of a few blocks whose exits, other than its count, are tests of loaded values, if:

- every load of a turn is a range through a base and a count that stay the same in all turns (as `ranges` finds today), and
- each range lies inside the bytes of an `AssumeReadable` whose base and length stay the same in all turns. That line runs in the turn before the first exit, or in a first turn that is peeled off, or earlier with no call in between.

The tests before the wide loop check that the lanes' ranges lie inside those bytes, as `wide/apart` checks today that ranges don't overlap. A wide turn loads its lanes, computes every exit's test in lanes, and joins them into one word. Where that word is not 0, it goes to the old loop's head at its own first turn, with the registers of that turn, having stored nothing. Otherwise it stores, as today.

The proof follows `Ahead`. If no lane leaves, the source runs all the turns, as in today's proofs. If some lane leaves, the target lands at the head with the source's state of that turn, and the source takes no step. The target's loads don't get stuck, because of the fact. Its stores come only after the test, and so only where the source makes them all.

## Steps

Each step lands as its own PR, with its proofs.

1. MIR: the intrinsic's syntax, meaning and typing, the logic's rule, the interpreter, `quote`, the passes over MIR, and the baseline, dev and bootstrap backends, which write nothing for it. O3 lowering drops it for now. Nothing calls it yet. The interpreter's tests check that it faults on a dangling pointer, a count past the block's end, and a hole, and that it doesn't on uninitialized bytes.
2. Library: `is_copy`, and the calls in `from_raw_parts_mut` and, for `Copy` types, in `from_raw_parts`. A test shares a `Vec<AtomicU32>` between threads that load and store its items, and proves as before. Check that `examples/zlib/benchmark` keeps its speed and code size.
3. Mid: `AssumeReadable`, written by O3 lowering and kept by every pass. No pass uses it yet.
4. The vector pass: wide turns with a way out, and lane forms of the overflow tests. #108's benchmark shows the gain.
5. Later, each on its own: hoisting and if-converting loads from readable bytes.

# Soundness and the trusted base

- **What becomes trusted:** one clause of MIR's meaning (`Intrinsics.antt`), one typing rule, and the program logic's definition of its rule. The rule itself is proved sound against the semantics, as the rule for a load is. The contract of `from_raw_parts` in `core` stays as it is, and the answer of `is_copy` is proved, not trusted. `rattle/docs/THREAT_MODEL.md` changes in step 1, to list the intrinsic under the semantics of MIR.
- **Why a wrong meaning can't make a false proof pass:** the intrinsic only adds a way to fault. A proof has to rule out every fault, so a verified program has one more goal at each call, and no goal goes away.
  - Defined too strictly, it would fault where the program is fine, and that goal would fail to prove. No verified program could then run past such a call.
  - Defined too loosely, as not faulting where the bytes are unreadable, lowering's proof would fail. It has to show that Mid's line isn't stuck wherever MIR doesn't fault, and Mid's line asks for exactly readable bytes.
  - Neither mistake gives a backend a fact that is false at run time.
- **Mid is not trusted.** The new Mid line's meaning sits between proved halves. Lowering proves MIR `⊑` Mid, the passes prove Mid `⊑` Mid, and selection proves Mid `⊑` Low. So a mistake in that meaning breaks a proof, and not the program.
- **Threads and calls:** Mid's held bytes change only at calls, and the backend sees no threads between calls. The intrinsic is a plain read, as a load is. So before the next call, another thread can't free, unmap or write those bytes without racing, which is itself a fault. That is why it may not cover bytes that others may write, such as those of a shared atomic: there the intrinsic itself would be the race. `from_raw_parts` leaves such types out, and for a `Copy` type the proof goes through `CopyLaws.read`, which holds only where nobody can write the value while the `&` lives. A pass that kept a fact across a call would fail its proof, since `world` changes at a call.
- **No new axiom,** and nothing changes in AnTT, the x86 model, or the backend's theorem.
- **Unproved builds** promise nothing, as today. What changes is how a wrong length in unsafe code may show up there: as a read past the end in a wide turn.

# Drawbacks

- **It is wide.** It touches MIR's semantics, the logic, `core`, every consumer of MIR, three code generators and the bootstrap: about forty files, most of them in the trusted base or proved. Nothing gets faster before step 4.
- **The fact only comes where a slice is made.** A function that takes a `&[T]` gets no fact for it unless the call that made it is inlined. #108's loop indexes `&Vec<i32>`, whose `deref` runs in each turn, so it does get the fact. A loop over a slice parameter, after no inlining, doesn't.
- **Only slices of `Copy` items get it when they are shared.** A `&[AtomicU32]` can't, as explained above. A `&[String]` could, but no law says so today for a type that isn't `Copy`. Loops over either stay as they are.
- **It is one more fault to reason about,** for anyone who writes `unsafe` code that calls `from_raw_parts`. Its precondition already covers it, though.
- **The wide loop with exits is a new kind of proof** in a pass that is already 90,000 lines. Step 4 is the largest step.

# Alternatives

- **Do nothing.** A loop that has to be fast can be written in plain Rattle with a proof that it doesn't overflow, and then vectorizes today (#108's comments show one), or with `wrapping_*`. Rattle's checked loop is already faster than rustc's.
- **Make every reference valid for its whole length, in MIR's meaning.** That is Rust's rule, and what lets rustc mark arguments `dereferenceable`. MIR has no aliasing or validity model, so this would change what every use, or every call, of a reference means, and the proofs of every program. The intrinsic is local, its use is chosen by the library, and it can grow towards that later.
- **A weaker access, that only a free or an unmap races with.** Then `from_raw_parts` could call the intrinsic for atomics and cells too. It costs much more, for slices that #108 doesn't need:
  - `Access` would need a third kind beside reads and writes, and a free would have to differ from a write, which `World.antt` records alike today.
  - The backend couldn't use it as it is. `is_readable` lets emitted code read whatever MIR has touched, and Mid takes the values to be fixed until the next call. Bytes that another thread may be writing would need a permission of their own in `Held.antt`, and loads that may give any value, from Mid down to the theorem about threads.
  - It would still have no proof for a generic `T`. A `&UnsafeCell<T>` doesn't even say that its bytes are live, so every type would need a new law.
- **Write the intrinsic where safe code reads an item, and not in `from_raw_parts`.** Reading `s[i]` by value already asks for `T: Copy`, so the front end could put the call there, and needs no `is_copy`. That would also serve a slice that comes as a parameter. It doesn't serve a `Vec`, whose `Index` is generic and hands out a `&T`, and #108's loop indexes a `Vec`. It could come later, beside this.
- **LLVM's `dereferenceable(n)` on parameters.** It needs a size known when compiling, so rustc can't use it for a slice's length. As a fact on Mid's parameters, it would need every reference to be valid, as above, with the same cost.
- **Speculate, and catch the fault.** Mid has no handlers, and no theorem could describe the signal. On x86 a masked load doesn't fault in masked lanes, but its mask is the result of the test, which needs the load.
- **Version the loop on a check made first.** The check reads the data, so it reads ahead too (see Motivation).
- **Unroll loops with several exits.** This is sound today, with no new fact, and gives 1.15 to 1.35 times on #108's loop (`Scalar, unrolled` in the table, from gcc's `-funroll-loops`). It doesn't vectorize, and needs a proved change to `simplify/unroll`. It is worth doing on its own, whatever happens to this RFC.

# Prior art

- **LLVM** has `dereferenceable(n)` and `dereferenceable_or_null(n)` on parameters and loads, and `llvm.assume` with a `"dereferenceable"(ptr, n)` operand bundle, where `n` may be known only at run time. Its loop vectorizer has begun to vectorize loops with an early exit, and only where it knows every load in the loop to be dereferenceable for all the turns. That is the same condition as here.
- **Rust** makes a reference that points to unreadable memory undefined behavior, so rustc marks a `&T` argument `dereferenceable(size_of::<T>())`. A slice's length is known only at run time, and the attribute can't say it.
- **CompCert and CakeML** do no optimization that reads memory the source doesn't read, as far as we know. They don't vectorize such loops either.

# Unresolved questions

- **The name.** `dereferenceable` is Rust's word and LLVM's for this. Rust has no intrinsic like it, so the word could also be `assume_readable`, after Mid's line. Writable bytes would be a second intrinsic, if a pass ever needs them. #108 doesn't, since a wide turn stores only where every lane passes.
- **Facts for slice parameters.** Should a function that takes a `&[T]` also get the fact on entry? For any `T`, that needs MIR to say that a reference argument is valid, which is the larger change above. For `Copy` items, the front end could write the intrinsic at each read instead (see Alternatives).
- **How `is_copy` is filled in:** by a method that the front end supplies, as it does `drops_nothing`, or by a constant that it passes to each instance. Rust has no such function. Its closest word is the unstable marker `Freeze`, for a type with no cell outside a pointer, which would cover more types, but the logic has no law for it.
- **Alignment.** The proposal checks none. A load in lanes on x86 needs none either.
- **Where the vector pass looks for the fact:** in each turn before its first exit, or anywhere earlier in the stretch. The first is simpler to prove, and the passes that run before `vector` may move the line.
- **The cost of the extra line** at `-O3`, in compile time and in loops that it keeps from changing shape, measured on `examples/zlib/benchmark` in step 2.

# Revisions

- 2026-12-21: first draft.
- 2026-12-21: `from_raw_parts` calls the intrinsic only for `Copy` items, after a review by DavidNiessen: as a plain read, it would race with atomic writes to a shared slice's other items. Added why the backend needs a plain read, the weaker access as an alternative, what uninitialized bytes do, and rustc's target.
