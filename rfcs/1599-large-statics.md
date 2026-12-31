- Start date: 2026-12-23
- RFC PR: #1599
- Tracking issue: #1358

# Summary

A function that reads a string or a table of more than 65,536 scalars can't be proved today. The proposal: goals see such a static as a *sealed* value, of which they know the length and that each element is valid, but not the elements. So a lookup with a bounds check can be proved. Nothing is assumed: the logic proves those two facts from the value in the MIR.

# Motivation

Programs embed word lists, Unicode tables, hyphenation patterns and test vectors with `include_str!`, `include_bytes!` or a long array. In #1358, the two pattern files of one crate have 106,414 and 273,903 bytes, so it builds only with verification off.

Such a program rarely needs its proof to know what is in the table. It needs to know that an index below the length is in bounds, and that what it reads is a `u8`, a `char` or valid UTF-8.

The workaround is to split the data into statics under the limit and to pick one at each read, which is [in the guide](../rattle/docs/GUIDE.md#large-constants-and-statics).

# Guide-level explanation

```rattle
static WORDS: &[u8; 270_000] = include_bytes!("words.txt");

#[never_panics]
fn byte(at: usize) -> Option<u8> {
    if at < 270_000 { Some(WORDS[at]) } else { None }
}
```

This is proved. A contract may say that the result is the byte at `at` of `WORDS`, but not that `WORDS[3]` is 104, since that needs the contents. The error for such a clause says that the static is sealed, and why.

| Elements in one string or array | What goals know |
|---|---|
| Up to 10,000 | The value, written out, as now |
| Up to 65,536, if they are scalars | The value, by computing it from the MIR, as now |
| More | The length, and that each element is valid |

No attribute asks for it, so data that grows past the limit loses only the proofs that need its contents. A function that doesn't depend on them keeps its proof.

# Reference-level explanation

## What happens today

- `mentions::is_too_long` in `rattle/compiler/proving/goals/src/mentions.rt` compares each array in a static with `MAX_PROVED_SCALARS` and `MAX_PROVED_ELEMENTS` of `rattle/compiler/limits/src/lib.rt`.
- `Plan::make_read_only` then puts the static in `too_large`, so no crate's theorem has it, and `enter_static` in `proof-terms/src/callees/statics.rt` refuses each function that reads it.
- For a static under the limit, a proof names a `ConstantReader`: a test `accepts : Constant → Bool` and a function `read : Constant → Model`, both following the type. The proof shows `accepts initial ≡ true` by computing it, and goals see `static_model s r`, which is `r.read s.initial` and unfolds to the elements.

So there are three costs, and each grows with the data: the MIR's own term, the test, and what the goals unfold.

## What it costs

Each row is a crate with one lookup function per table, which checks the bound and returns an `Option`. The numbers are for its whole check: writing the contracts and the theorem, and proving it. They are the median of three runs on an Apple silicon Mac.

| Data | CPU time | Wall time | Peak memory |
|---|---|---|---|
| One element | 4.6 s | 5.2 s | 0.61 GB |
| 16,384 `u8` | 4.8 s | 5.2 s | 0.63 GB |
| 65,536 `u8` | 5.5 s | 6.3 s | 0.72 GB |
| 65,536 `u32` | 5.5 s | 5.2 s | 0.68 GB |
| 4 tables of 65,536 `u8` | 8.0 s | 7.2 s | 1.04 GB |
| 8 tables of 65,536 `u8` | 11.5 s | 10.4 s | 1.41 GB |

So 64 KiB more cost about 0.9 s and 0.1 GB, and the size of an element hardly matters. By that, the larger file of #1358 would add about 4 s. This is an estimate: the limit stops one table of that size, so the last rows have several tables, and one long list may behave worse.

Two things aren't measured: a contract that depends on what is in the table, and a check of a whole program.

## Sealing what goals see

The logic library `RattleChecker` gets a reader whose `read` doesn't unfold:

```antt
-- Not an `abbrev`, so no goal computes it.
pub sealed_read : ConstantReader → Constant → Model
sealed_read r k = r.read k

abbrev pub sealed_reader : ConstantReader → ConstantReader
sealed_reader r = record { accepts = r.accepts; read = sealed_read r }

pub reads_sealed : {T : Name} {r : ConstantReader} → ReadsAs T r → ReadsAs T (sealed_reader r)

-- What a goal may use, for a table with a reader `r` of its elements.
pub sealed_table : (r : ConstantReader) (count : ℕ) (k : Constant)
    → (array_reader 0 r count).accepts k ≡ true
    → (each : List Model)
        × (sealed_read (array_reader 0 r count) k ≡ listed each)
        × (length each ≡ count)
```

These names and types are a sketch that no one has checked yet. `reads_sealed` is a proof about one equation, `sealed_read r k ≡ r.read k`, which holds by definition inside the module. That each element is valid needs no new fact: a goal gets it from the type of what it borrows, as it does for a slice in an argument.

The proof generator changes in three places:

1. `make_read_only` keeps a long static, and marks it as sealed instead of `too_large`.
2. `read_arrays` in `callees/statics.rt` wraps the reader of a sealed static in `sealed_reader`, and `shared.rt` checks its `accepts` once for the crate.
3. The contracts' word for the static stands for the sealed model, so the statement and the proof agree on it.

A static that holds a short table and a long one is sealed only at the long one.

## Making the check cheap

Sealing removes the third cost only. The other two stay linear, with a term for each element. The measurement says that a few hundred thousand bytes don't need more than that. For data of many megabytes, the MIR of the logic could get a second way to write bytes:

```antt
bytes_constant : (count : ℕ) (digits : ℕ) → Constant  -- one number in base 256
```

The compiler already keeps a list of `u8` constants as plain bytes (`Constants::from_bytes` in `rattle/compiler/mir/src/constant.rt`). In the logic it is a new case of `Constant` in `rattle/logic/semantics/language/src/Syntax.antt`, so the semantics, the type check of the MIR and the backend's proofs each get a case too. Any digits below `256 ^ count` are valid bytes, so the test is one comparison, and no walk over the data.

This is a separate step, since it changes trusted definitions and sealing doesn't.

## Strings

A `str` also has to be valid UTF-8. For a `&'static str`, the proof has the field `is_utf8`, which is `refl`: AnTT computes the test from the bytes (`invariant_of_string` in `callees/statics/values.rt`). That can't work on a value that doesn't unfold. So a sealed string needs the test computed once, next to `accepts`, and a lemma that carries the answer over to the sealed value. Until that exists, arrays and `include_bytes!` can be sealed, and `include_str!` keeps the refusal.

## Steps

1. The sealed reader and its lemmas in the logic, with tests in `rattle/logic/checker/tests`.
2. The proof generator, with the cases of `tests/unsupported/data/src/statics.rt` moved to a new example under `tests/examples/constants`.
   Both cases there (65,537 bytes and 10,001 pairs) move. A repeat such as `[0; 70_000]` stays as a control, one static holds a small and a large table (the small one's elements stay provable), and a proof of the length alone passes at 65,536 and at 65,537 elements.
3. `bytes_constant`, only if someone needs tables of many megabytes.
4. Strings, and the guide.

# Soundness and the trusted base

Sealing adds nothing to the trusted base. `sealed_read` is defined, not postulated, and each fact about it is proved in the logic from the value in the MIR. A wrong mark in the proof generator, which isn't trusted, gives a proof that AnTT rejects.

What an author can prove gets weaker for a sealed static, never stronger. The one risk is a contract that reads as if it said more than it does, since `WORDS` in a contract is then a value that nobody can compute. It is still the true value, so a clause about it is true whenever it is proved.

The size limit only decides which reader the generator names; it is not part of what the checker proves. The obligation that matters is that the sealed model agrees with the initializer, and `sealed_read r k ≡ r.read k` holds by definition. So a short table sealed by mistake is still sound: a caller only loses the computation of its elements.

`bytes_constant` would change the trusted semantics of MIR. Its meaning has to be the array of the same bytes, and a theorem should say that the two ways of writing one array denote the same values, so that a reviewer can check that instead of each use.

# Drawbacks

- Going over the limit changes what can be proved, with no change in the code that reads the data. The error has to say so.
- The MIR term of a large static still has to be checked by AnTT once for its crate, and again wherever a whole program is verified.
- One more kind of reader has to be kept working with every type that a table can hold.

# Alternatives

- **Do nothing.** Splitting the data works, and costs the author a match over the parts at each read.
- **Raise the limit.** It is one number, and the lookups measured above would bear four times as much. That may be enough for #1358, and it is less work than sealing. But a goal that does unfold the value then gets slower with the data, and nobody has measured by how much. A higher limit is only a later stop, while a sealed static has no such goal.
- **Trust the length and the type.** An axiom for each large static would be cheap to check, but a bug in the compiler's evaluator could then prove anything. This design needs no axiom.
- **An attribute, such as `#[sealed]`.** It could also help below the limit, where a table's values aren't needed and slow the proofs down. It can come later, and uses the same reader.
- **Read the file at run time.** No limit applies, but the program then needs the file, and the read can fail.

# Prior art

Rattle has two precedents of its own. Another crate's static that holds a cell is lent by a law that its own crate proves, and goals elsewhere don't know its value. A repeat such as `[0; 70_000]` stays a `replicate` in goals, and isn't written out.

Other provers let an author mark a definition so that no goal unfolds it. Packing data into one large number, so that a kernel with fast natural numbers checks it at once, is also a usual method.

# Unresolved questions

- A proof of the length that relied on the reduction to `listed` needs the equality from `sealed_table` once the table is sealed. The generator has to supply that rewrite; how is for the implementation to settle.
- Should an author be able to seal a short static too?
- Should a contract be able to get one element of a sealed table, by a proof that computes only that one? With `bytes_constant` this is a division and a remainder.
- Which limit holds for a sealed static? Something has to stop a file of a gigabyte before AnTT runs.

# Revisions

- 2026-12-23: first draft.
- 2026-12-29: separated the size limit from what is proved, and named the boundary cases, after review by @papaonlegs.
