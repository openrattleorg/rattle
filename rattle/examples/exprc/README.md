# A Verified Compiler in Rattle

This example is a compiler from a small expression language to x86 Linux executables, written in Rattle and proven correct against our formal model of x86 processors. It is the Rattle counterpart of the verified compiler written in Lean that we release with the x86 model ([`x86-demo`](../../../x86-model/x86-demo)): both compile the same language and prove the same property of the generated executable. The language consists of arithmetic and bitwise operations over 64-bit integers, and the generated executable computes the value of the expression and prints it. While the compiler itself is small, it demonstrates the main pieces of a full functional correctness proof in Rattle: stating a theorem as a contract, connecting Rattle code to AnTT definitions, and decomposing the proof along the structure of the program.

```sh
bazel build //examples/exprc/cli
echo '1 2 add 7 mul neg' | bazel-bin/examples/exprc/cli/cli > program
chmod +x program && ./program  # prints -21
```

## The Top-Level Theorem

Defining correctness of a compiler requires defining what a source program means. We define the semantics of the language with an interpreter, which is ordinary Rattle code in `src/expr.rt` and `src/lib.rt`.

```rattle
pub fn eval(&self) -> u64
    ensures { word result ≡ twin.eval self.now }
{
    match self {
        Expr::Const(n) => n.cast_unsigned(),
        Expr::Un(op, operand) => op.eval(operand.eval()),
        Expr::Bin(op, left, right) => op.eval(left.eval(), right.eval()),
    }
}

pub fn interpret(expr: &Expr) -> String
    ensures { result ≡ twin.interpret expr.now }
{
    let mut text = expr.eval().cast_signed().to_string();
    text.push('\n');
    text
}
```

The correctness theorem is then the contract of `compile`. It states that the generated file prints exactly what the interpreter returns. The crate is marked `#![total]`, so `compile` is additionally proven to terminate and to never panic. The only way for compilation to fail is to run out of heap or stack memory.

```rattle
pub fn compile(expr: Expr) -> Vec<u8>
    ensures { Prints result (twin.interpret expr) }
{
    link(&evaluate(expr))
}
```

## Connecting Rattle to AnTT

Contracts are written in AnTT, and cannot yet call Rattle functions directly. Instead, each function that a contract needs has a *twin* in `specs/Twins.antt`, written over types that Rattle generates from the source enums. We admit that this duplication is a little ugly.

```antt
abbrev pub eval : Expr → U64
eval (Const n) = bits n
eval (Un op e) = UnOp-eval op (eval e)
eval (Bin op left right) = BinOp-eval op (eval left) (eval right)

abbrev pub interpret : Expr → List ℕ
interpret e = line (eval e)
```

Importantly, the twins do not need to be trusted. The contract of `interpret` states that it returns `twin.interpret`, and the contract of `compile` states that the file prints `twin.interpret`. If the twin disagreed with the interpreter on any expression, the first contract would fail to prove, so the Rattle code remains the source of truth.

Rattle lifts each contract into proof obligations named after the source function. Concretely, the compiler generates the following obligation for `interpret` (abridged), with one entry per call in the body that contains the contract of the callee.

```text
args : { expr : RefValue expr-Expr-Value; }
eval : { result : ℕ; ensures : { value : ⟦word result ≡ twin.eval self.now⟧ … }; range : eval.result < (2 ^ 64); }
cast_signed : { result : ℤ; ensures : … }
to_string-text : { result : string-String-Value; ensures : … }
push : { result : ⊤; ensures : { value : ⟦self.new ≡ self.old ++ specs.utf8.encode character⟧ … } }
goal returns : ⟦result ≡ twin.interpret expr.now⟧
```

The obligation is discharged in `proofs/Compile.antt` by rewriting with each of these contracts in turn. Obligations without a hand-written proof, such as the one for `eval`, are discharged by a default tactic.

```antt
pub interpret-returns : needs.interpret-returns-goal
interpret-returns it =
    let value = back it.eval.result it.eval.range in
    rw (it.push.ensures.value, it.to_string-text.ensures.value, it.cast_signed.ensures.value,
      sym it.eval.ensures.value, value)
```

## Connecting to the x86 Model

It remains to define what it means for a file to print a string. We do not define any machine semantics in this example: `Prints` in `specs/Process.antt` is an instance of `Correct` from the user-level x86 model, which covers loading the ELF file, decoding and executing instructions, and servicing system calls. However Linux loads the file, every fair execution writes the text to standard output, performs no other visible action, and exits with status zero.

```antt
pub record Ready (host : Host) (launch : Launch) : Type 0 where
  pub settings_valid : Settings.valid host.settings ≡ true
  pub launch_valid : Launch-valid launch ≡ true
  pub may_write : Passes launch.seccomp Sysno.write
  pub may_exit : Passes launch.seccomp Sysno.exit_group
  pub output_open : 1 ∈ launch.descriptors

abbrev pub Prints : (executable text : List Nat) → Type 0
Prints executable text =
    (host : Host) (launch : Launch)
    → Ready host launch
    → Correct x86Isa host Allocator.any Scope-alone writes_succeed (file executable) launch
        λ _ trace status. Wrote text trace × (status ≡ exited 0)
```

The assumptions about the environment are explicit in this statement. `Ready` describes how the process is launched, and `writes_succeed` is an environment where writes to standard output never fail and nothing else, such as a signal, interferes with the process.

## Structure of the Proof

A caller only sees the contracts of the functions it calls, so the proof decomposes along the passes of the compiler. `evaluate` emits code that leaves the value of the expression in `rax`, and `link` turns any such code into an executable that prints the value. The theorem follows by composing the two.

```rattle
pub fn evaluate(expr: Expr) -> Vec<u8>
    ensures { Computes result (twin.eval expr) }

pub fn link(body: &[u8]) -> Vec<u8>
    ensures { (value : U64) → Computes body.now value → Prints result (line value) }
```

Below these, each function that emits code has a contract describing what that code does when executed, stated as a Hoare triple over runs of the model (`specs/Machine.antt`). At the bottom, `encode` is proven against the decoder of the model: every modeled processor decodes the emitted bytes as the intended instruction.

```rattle
fn push_char(c: u8) -> Vec<u8>
    ensures runs {
        Triple (λ _. ⊤) result 1 λ before after.
          (after.stack ≡ slot c ∷ before.stack)
          × (rax after ≡ rax before)
          × (after.trace ≡ before.trace)
    }
    ensures size { length result ≤ 11 }
{
    assemble(&[MovImm(Rdx, c as u64), Push(Rdx)])
}
```

## What is Trusted

To believe the theorem, a reader needs to read `src/lib.rt`, `src/expr.rt` and `specs/Process.antt`. The command-line driver, which parses the input and writes the output file, is proven memory-safe, but has no functional contracts. The [threat model](../../docs/THREAT_MODEL.md) lists what every Rattle proof trusts.
