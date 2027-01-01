# Assembly

An `asm fn` is an ordinary function with machine code that is proved to give the same answer. It is for kernels that the compiler doesn't write well. It is no way out of the language: the code can only compute on its arguments.

```rattle
#[total]
asm fn add_scaled(to: &mut [u32], from: &[u32], scale: u32)
    requires { length to.old ≡ length from.now }
    ensures { specs.IsScaledSum to.old from.now scale to.new }
    for "x86-64-v3" { specs.in_avx2 }
{
    // The reference, in Rattle.
}
```

[`tests/programs/assembly`](../../tests/programs/assembly) has all of it.

## Big ideas

- **The code is a term of AnTT,** a list of instructions, so a function can unroll or generate it.
- **The code and the reference meet one contract, which allows one answer.** So they agree wherever the `requires` holds, unless one aborts, as for lack of heap or stack. Callers see only the contract.
- **A verdict covers the code,** if the build's processor can run it. Its program has the code in place of the reference, and runs it on a small machine. The backend's proof shows that x86-64 follows that machine.
- **An unproved build runs the reference,** as the interpreter does.

## Writing one

1. Write the code in the braces after `for`, as `machine_code [ add rcx r8, vpaddw ymm1 ymm2 (at rdi 32), ret ]`, and name what it uses in `ghost { from RattleAssembly.Mnemonics use … };`. A proof calls it `assembly.f-body`. Or write a `Body` in `specs/`, as an `abbrev`, where `Notation` takes sizes and numbers as arguments. The destination comes first. Its `Claims` is anything else that the crate has to prove of the code, or `Unit`.
2. Prove the reference, like any function.
3. Prove `Implements`, as `f-asm-by_hand`: name the answer, show that the contract allows it and no other, and run the code. It takes `this-call`, the parameters, their `AreValid` and the `requires`.

`begin` and `run` compute what is left to show up to the next label:

| At | Give |
|---|---|
| An access to memory | `within area index`, a proof that it lies there, and the rest |
| A conditional jump | Both ways |
| A label | `From` that label. For a loop, that is a lemma which calls itself on a smaller number |
| `ret` | That the saved registers, the result and each `&mut` are right |

Areas count from 0: each reference in order, then the frame, then the arguments on the stack. These rules need an access to cover whole elements. `Proofs/Lanes` takes vectors apart, `Proofs/Bits` and `Proofs/Masks` do so for masks, and `Proofs/Filling` serves a loop that writes an array in order. `begin` gives an `IsEntry`, whose `passes` has a fact for each word or float.

The code may compute with NaNs. To answer with one, the contract has to fix its bits, and the reference can't get those from arithmetic. A NaN's bits can still reach an integer or a branch, at any width. A proof that uses them rests on the x86 model's choice of NaN, which for AMD's processors is an assumption (its notes N28 and N30). `Proofs/Floats` relates a lane to IEEE 754's result, and `RattleSep.Proofs.Ieee` shows that this is valid. [`fma`](../../tests/programs/assembly/fma) is an example.

## Structs

A borrow is passed as its address, with no copy. A struct's fields may be scalars, arrays, `Simd`s and other such structs, but not `Mask`s. It needs at least one, and with several it needs `#[repr(C)]`, so that they lie as written. It can't be generic, or have padding, a ghost field, an `impl Owns` or a field that is private to another crate. The proof checks its layout. [`structs`](../../tests/programs/assembly/structs) is an example.

- **The code's proof sees a struct as nested pairs of its fields,** and a `Simd` as a list. The clauses see their usual values, through a view such as `assembly.app-Ray-view`.
- **A borrow is one area,** of the struct's narrowest numbers. So beside a `u16`, a `u32` is two elements. `Proofs/Fields` finds a field in the area.
- **The contract has to fix every bit of a `&mut`.** So if an `impl Model` sees all NaNs as one, rule them out in the `requires`, or borrow only the fields that change.

## AVX-512

A function for `"x86-64-v4+vbmi2+vnni+vpopcntdq"` has to use `zmm` or `k` registers, or `WideNotation`, as [`avx512`](../../tests/programs/assembly/avx512) does. Its code runs if its crate and the program both name that `processor`. The verdict then holds only on such processors, with VBMI and IFMA. The file neither checks nor records this, and elsewhere it may die by `SIGILL`, as a panic does. If neither names it, the reference runs, the verdict says so, and the `Claims` have to be `Unit`. If just one does, or the program has foreign code, there is no verdict.

## The convention

Arguments are in `rdi`, `rsi`, `rdx`, `rcx`, `r8` and `r9`, and then on the stack. A slice is its address and then its length. Floats are in vector registers, and there can be at most eight. The result goes in `rax`, or a float in vector 0. The bits above a value's own are arbitrary.

The code has to restore `rbx`, `rbp`, `rsp` and `r12` to `r15`. Its frame is the 1,024 bytes below `rsp`. After using `ymm` or `zmm` registers, end with `vzeroupper`: nothing requires it, but the caller's SSE code can be slow without it.

## Limits

- The function is free, total and not generic, though it may bound the logic's level. It takes and returns scalars of up to 64 bits, and may borrow scalars, arrays, slices, `Simd`s and [some structs](#structs).
- The reference may touch only its arguments, since the code can do no more. A program's verdict refuses one that can reach a system call, a thread, an atomic, a writable static or an indirect call. Its own crate's proof refuses one that is in a cycle of calls.
- A signal's handler would overwrite the frame. No verdict covers a program that has one.
- It can't be `limited_to` any effects. List it in `specs/Allows.antt` instead, as `no_more`, and a caller with any limit can call it. The reference has to keep to that. [`allowing/machine_code`](../../tests/programs/allowing/machine_code) is an example.
- The code is never inlined, so it doesn't pay for a few instructions.
- A few thousand instructions work. With 30,000, AnTT runs out of stack. A program may have 2,000 such functions, and with 3,000 its verdict runs out of steps.
- It calls nothing, and can't read past the end of a slice.
- There is no `push`, `pop` or integer division. Floats have no estimates such as `vrcpps`, and only `add`, `sub`, `mul`, `div` and `fmadd231` work on a single one. There is no AES, SHA or ADX.
- The machine leaves some flags unknown that x86-64 defines, and code that tests one gets the goal `⊥`. Only `cmp` sets the signed conditions, such as `jg`'s, and it doesn't set the sign for `js`. No flag is known after `shr`, `imul`, `tzcnt` and their like, or after arithmetic that writes to memory.
- In `mov`, `cmp`, `test` and scalar arithmetic, a constant that is wider than the other operand is cut, with no error. The proof sees the cut value.
- An instruction may lack some forms, mostly on 8, 16 or 32 bits, such as `cmp al (imm 10)`, `test al al`, `mov al (at rdi 0)`, `movsx eax al` and `lea eax (at rdi 1)`. The error says which instruction has none.
- AVX-512 works on 512 bits only. A mask can select lanes of a register, but not of memory.
- `../reordering` assumes that every function has MIR, so its corollary doesn't apply to a verdict with an `asm fn`.
- Nothing defines constant time yet.

## Reading order

`State`, `Machine`, `Calls` and `Body`, and then [`../routines`](../routines). `Scalar`, `Floats`, `Vector` and `Wide` have the operations, and `Bytes`, `Forms` and `Encoding` their bytes. `Mnemonics`, `Notation` and `WideNotation` only name operations, and no theorem mentions them.
