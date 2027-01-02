# Details

`src/` is the library `mathlib`: Mathlib, with the parts of Lean's core, Batteries and Aesop that it rests on, checked by AnTT. Outside its tactics, meta code and deprecated names, it has all but 88 of Mathlib's 230,940 theorems and all but 183 of its 39,425 definitions and types. [`GUIDE.md`](GUIDE.md) says how to read and use it, and [`TRUST.md`](TRUST.md) what it rests on.

`tools/run.sh grh` translates the Lean proof of the Generalized Riemann Hypothesis for Dirichlet L-functions at <https://github.com/lsernau/grh-lean>, with all of Lean and Mathlib that it needs, and has AnTT check it.
The proof is the existing one. Nothing here is new mathematics.
The translation has 1.4 GB of proof terms, so it is made on your machine and not stored.

| path | what it holds |
|---|---|
| `src/`, `names/` | the library, and the names that Lean's names have in it |
| `coded/` | a small library that the first one mounts: truth values, coded types, and the axiom `eps` |
| `examples/`, `tools/find.py` | short files that use the library, and a look-up from a Lean name, a word of a statement or a class to import lines and statements |
| `tools/reach.py` | replaces `OUT/src` by the modules that a project imports, for a build that would otherwise check the whole library (`GUIDE.md`) |
| `tools/translate/` | a translator from compiled Lean 4 (its core, Mathlib, and what is built on them) to AnTT terms that are quick to check, over a small base of its own (`base/src`); its README has the design |
| `tools/port/` | the translator that wrote the library; here it serves the targets `client` and `held` |
| `tools/run.sh`, `tools/check.py` | translate, check, and print a verdict |
| `grh/` | both hypotheses over AnTT's reals, and the bridge to them from the Lean proof; it has no project file, since it imports the translation. `tools/run.sh grh` copies `grh/src` to `WORK/bridge` and checks it there |

AnTT's `port/collections` is a small library on no axiom, ported by hand from Mathlib, on which `port/seplogic` and Rattle's logic stand. Its types are not this library's; a project can mount both.

## Run it

[`README.md`](README.md) has what you need and the commands. The script looks for AnTT's folder next to this one or around it, or takes it from `ANTT`.
The script fetches nothing. It runs Lean on the checkout's compiled files, with your rights.

| target | what it does |
|---|---|
| `grh` | the five theorems of `Main`, the short statement in `grh/src`, and all that they need |
| `mathlib` | all of Mathlib but its tactics; what fails is left out with all that uses it, and counted |
| `small` | a few modules, as a test |
| `base` | checks the base's constants against the types that Lean gives them |
| `library` | checks the library, its examples, `mlkem`, `p256` and `x25519`; it needs no Lean, so give `-` for the checkout |
| `client` | as `grh`, but over the library: only what it lacks is translated |
| `held` | compares the library's types and bodies with Lean's; `tools/port/README.md` says how far |

The first four targets don't use the library. But for `library`, the script dumps the compiled declarations, translates them, lays them out over a base or the library, and checks that in batches with `antt` over a cache that starts empty.
Last, `antt-core` has each of AnTT's two kernels check every item again, with no elaborator.
The run ends with `PASSED` and exit status 0 only if that check passes, and `grh` prints each theorem with its axioms. `client` checks the five theorems too, and prints only the theorem `grh` and the step before it.
`WORK/statements/` (`WORK` is the last argument) has the axioms and every definition that a statement mentions, as the kernel read them.

## What was run

On 32 threads (16 cores), from an empty folder, with the AnTT of this release:

| target | result | time | largest process | disk |
|---|---|---|---|---|
| `grh` | passed: 194,674 declarations, none left out; the five theorems and `grh` rest on `lem` and `eps` | 10 minutes | 26 GiB | 9 GB |
| `mathlib` | passed: 532,624 declarations, none left out; see the differences from Lean below | 12 minutes | 25 GiB | 13 GB |
| `small`, `base` | passed | under a minute | | |
| `library` | passed: 401,565 declarations in 11,162 modules | 6 minutes | 13 GiB | 9 GB |
| `client` | passed: 57,964 declarations over the library; `grh` rests on `lem` and `eps` | 24 minutes | 25 GiB | 19 GB |
| `held` | passed: 562,741 texts, on 277,889 statements, 63,755 bodies and 3,946 types | 22 minutes | 25 GiB | 26 GB |

We ran on copies of the compiled files of Mathlib and of `grh/`. The clone, `lake exe cache get` and `lake build` weren't run from the public sites; grh-lean's README gives an hour on 12 cores and 16 GB for its build. The translator doesn't manage `grh-compact/`, where some proofs grow too large.
Each thread may take up to 8 GiB for one declaration; on a small machine lower `JOBS`.

`held` was run again on 26 December 2026 after the workers were told the library's names (`b6c20df67a` in this repository), on another machine: Linux x86-64, 128 cores of an AMD EPYC 7742, `JOBS=32`, CPython 3.14.2, whose default start method there is the fork server. AnTT was built from the author's repository, right after the same change there (`66ef3be1`), and Mathlib `56a00585` from source. It passed: 562,741 of 562,741, the same as in the table, in 21 minutes, largest process 25 GiB. On the same machine, the commit before it there (`8c7d1614`) wrote 4,830 modules that import themselves, and failed.

## What a pass rests on

Trusted:

- **AnTT's two kernels**, with native naturals on. Each checks every item, so a wrong pass needs a fault in both, or in what they share under `antt-core --kernel both` (AnTT's `docs/core-checker.md`, "What it trusts"). The proved kernel was ported from the main one, so they may share a fault where its proof is silent. That proof isn't part of this release, and it gives no model under axioms: it shows only that the theorems follow from them by its rules (`docs/kernel/proved.md`). η for the empty type is what makes two proofs of a proposition equal here.
- **Three axioms.** `lem` (excluded middle for propositions) and `ac` (choice for sets) are AnTT's. No published result gives a model of AnTT's rules with them; one is expected (AnTT's `docs/overview.md`). `eps` (`Base/Choice.antt` in the translator's base, `coded/src/Choice.antt` for the library) is one choice function for all coded types of a level. `eps_exists` (`Base/Choice.antt` in both) proves from `ac` and `lem` that such a function merely exists at each level. A proof uses finitely many levels, so `eps` should add nothing to a proposition that doesn't name it, such as `grh`; that is an argument, not a checked proof. The type of `eps` names definitions of the base (`Coded`, `V⁰`, `Prf`, `El`, `Ω`); a fault there can't make it false, since `eps_exists` is about that same type. The theorems that a run prints rest on `lem` and `eps` alone.
- **`run.sh` and `check.py`**, which call `antt-core` with these three names and no others, hold `eps` to the type of `eps_exists` and `grh` to the type below, and refuse a shown theorem that rests on `ac`. `antt-core` allows no holes.
- **Your reading of the statement.** The theorem `grh` has the type `GeneralizedRiemannHypothesis` of `grh/src/Statement.antt`, which states both hypotheses in some 50 lines over AnTT's own real numbers (`lib/reals`), and names nothing that was translated. Read it and those definitions, and trust AnTT's elaborator and its cache that the text means what it reads; or read the kernel's terms in `WORK/statements/grh.txt` (7 MB). That this form gives back the usual one is classical; `grh/Converse.lean` proves it in Lean, over Mathlib's reals.

Not trusted for the theorem `grh`: Lean, the dump, the translators, the rest of the base and of the library, `names/`, and the rest of `grh/`. A fault there can only make the check fail. (These programs run as you, so this holds of faults, not of malice.)

A pass of `library` says that both kernels checked what AnTT's elaborator made of each module; that nothing is missing from that, and the counts, are the word of the elaborator and its report. `held` is a test by a translator that nothing has checked, not a proof.

The five translated theorems, and what the `mathlib` target keeps, are stated over translated definitions, under names that the translator picks, and the counts are of what it drafted. Nothing proves that these mean what Lean's mean: read them. Under `client` they are stated over the library's definitions, and `TRUST.md` has the differences. Under the first four targets the known differences are:

- `Prop` is a type of two truth values, and a Lean type is an AnTT type with a code that makes it a set.
- The base stands for the constants in `tools/translate/base/NAMES.tsv`: logic, `Quot`, `Nat`, `Int`, `Bool`, `Prod`, the notation classes and some 80 short lemmas. `Nat.div`, `Nat.modCore` and `Quot.rec` compute by other rules than Lean's bodies; Lean's equations for the first two are proved. `Nat.add` and its kin have Lean's clauses.
- A theorem over `Sort u` is checked for u = 0 only if something uses it at `Prop`, or if it is asked for by name: then each choice of its levels that may be zero is a declaration of its own, such as `claim@u`.
- The dump reads `Lean.Syntax` as `PUnit`, and the tactic block of a default argument as its one element, in statements too.
- Statements and bodies are Lean's up to conversion: instances, coercions and abbreviations get one spelling, but for a theorem whose two sides would fall together. Some 30 of Mathlib's 268,000 theorems still read `t ≡ t`, and so do some 360 auxiliary lemmas. Binders may be renamed or made explicit, unused codes are dropped, and closed terms that repeat get names (`closed-…`).
- Nearly all definitions and theorems unfold everywhere; the theorems that are asked for by name don't. A proof that Lean took out of a definition stands in place if it has one use, so the counts are below Lean's.
- Lean's `opaque` and `partial` constants are definitions, with the stand-in values that Lean keeps for them.
- Some 80 definitions of Lean's core whose names end in `_cert` have bodies over native arithmetic (`WORK/out/changed.tsv`).
- Two types are equal if their elements have the same codes, for example any two empty types. Lean neither proves nor refutes that. It matters only to a statement with an equation of types or `HEq`.
- The translator rewrites the bodies of a few definitions, and the statements of theorems that repeat them (`WORK/out/changed.tsv` lists both): it drops a cast whose two ends convert, turns a case analysis through equations on an indexed family into a direct one, and writes `Quot.rec` where Lean has its body written out. Where two terms convert in Lean only, it puts a cast in.

## What we changed and added

- No proof of grh-lean is replaced by hand. The translator cuts large proofs into lemmas, and where Lean computes on large numerals it goes through AnTT's native arithmetic, by lemmas of the base. `tools/translate/base/REPAIR.txt` names some 30 declarations of Lean's core and Mathlib whose types and bodies may get casts.
- `tools/translate/base/TrOv.lean` gives other proofs of a few lemmas of Lean's core, and writes `UInt8.size` to `UInt64.size` as powers of 2. Its `axiom`s stand for lemmas that the base proves.
- In `grh/`, `Bridge.lean` leads from the two hypotheses in Mathlib's terms to statements on partial sums, in any complete ordered field. `Final.lean` joins it to two of the five theorems, where the existing proof ends, and `src/` applies the result to AnTT's reals. `over/` has the two files of that step that differ under `client`.

Licenses and sources: [`NOTICE.md`](NOTICE.md).

## What stops at a name

On these types an operation computes to a name and no further. Use the type's lemmas, or name on an `unfolding` line what opens it (`examples/src/Opens.antt`).

| On | What stops | What opens it |
|---|---|---|
| ℝ≥0, ℝ≥0∞, `EReal`, ℕ∞ | the operations; the orders | the type (for ℝ≥0∞ `EnnReal.of_nn_real`), but `EnnReal.inv`, `div`, `zpow` and `EReal.mul`, `neg`, `sub`, `inv`, `div`, `zpow`, `zsmul` open by their own names; `≤ᵖ`, `<ᵖ` |
| finite sets | `∪ ∩ ∖`, `insert`, `｛ a ｝ᶠ` | `Finset.union`, `inter`, `sdiff`, `ndinsert`, `single`, or the function on multisets below |
| submodules, ideals; subgroups | `⊤ ⊥ₒ ⊓ ⊔`, `s_inf`, the product of ideals; `⊤ ⊥ₒ`, `s_inf` | `SetLike.coe` |
| units, `ℤ√ d`, quaternions | `*`, `^`, `/` on units (`+`, `•` by ℕ, `-` on additive ones); sums, negatives, products on the others, and differences of quaternions | `Units.computes`, `AddUnits.computes`, `Zsqrtd.computes`, `QuaternionAlgebra.computes` |
| `→+ →* →L →ᶜ →ᵇ →C₀`, continuous multilinear maps, measures, arithmetic functions, `A ≃ₐ⟨ R ⟩ A` | the operations | `DFunLike.coe`, but for `- f` on `→ᵇ` `BoundedContinuousFunction.neg_map` |
| `WithLp`, `PiLp`, `EuclideanSpace`; monoid algebras | the operations | `WithLp.equiv`; `coeff_equiv`, but for the product `mul'` |
| `Additive α`, `Multiplicative α`, `𝓞 K`, `ClassGroup R`, `AdeleRing R K` and `InfiniteAdeleRing K` (their topologies too), `ℚ_⟨ p ⟩`, `ℤ_⟨ p ⟩`, `Sl n R`, `Circle`, `Real.Angle`, ordinals, free groups | the operations | the type, but for `^` and `/` on ordinals `Ordinal.has_pow` and `div` |
| cardinals | `+ * ^`; numerals | `Cardinal.map₂`; `Cardinal.lift` |
| ℝ | `s_sup`, `s_inf`; `𝓕 f`; `inner_volume` | `Real.supremum`, `infimum`; `VectorFourier.fourier_integral`; `Basis.add_haar` |
| `E →L⟨ 𝕜 ⟩ F` | `‖ f ‖` | `norm` and `ContinuousLinearMap.op_norm` |
| any normed, metric or inner product space | `‖ x ‖`, `‖ x ‖₊`, `‖ x ‖ₑ`, `dist`, `nndist`, `edist`, `inner` | its own name, with `norm` beside `nnnorm` and `enorm`, and `dist` beside `nndist` (`examples/src/Norms.antt`) |
