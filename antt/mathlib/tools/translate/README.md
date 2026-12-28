# The translator

It reads a dump of compiled Lean declarations and writes AnTT source, one module for each Lean module, with every argument written out.
The aim is exactness: where Lean's kernel accepts a term, AnTT accepts its translation. Nothing here is trusted; a fault makes AnTT refuse. But read the statements: nothing proves that they mean what Lean's mean.

## The encoding

- **Propositions.** `Prop` is `Ω`, and the proofs of `p` are `El p`. Any two of them convert, by η for records, functions and the empty type. A proposition as a value is built from codes (`Allᵖ`, `Andᵖ`, `Eqᵖ`, …), so the translation commutes with substitution.
- **Types.** A type comes with a code, `Coded α`, an embedding into iterative sets. `Type u` as a value is the record `U` of a type and its code, which is a set. So equations of types, choice and quotients work at every level. A signature takes `α` and its code as two arguments. At the end, the codes that a declaration doesn't use are dropped.
- **Levels** stay polymorphic. A constant over `Sort u` serves at `Prop` too, with `El p` for the type, where that gives the same conversions; else it gets a copy.
- **Statements** of theorems have AnTT's own `→`, `≡`, `×`, `↔`, truncated `Σ` and `∨` where Lean's text has the connective at the outside, `p → ⊥` for `¬ p`, and a record at each predicate. A proof that a record holds or a definition takes has `→` and `×` over `El`, so that any two still convert. The translator writes the steps between these and `El`. Statements are Lean's up to conversion: instances and operations are respelled, but for an equation or equivalence whose sides would fall together, and a proposition that Lean reaches through a field may come in AnTT's own form.
- **Names.** The base stands for some of Lean's constants, and the code knows a few more by name. A project may declare something else under such a name. So `base/KNOWN.tsv` has a print of each, a hash of its type and body. A constant with another print is translated as the project's own, and the translator says so.
- **Inductive types** become `record` and `data`, with recursors over `elim`. An inductive predicate is the least predicate closed under its constructors.

## What AnTT must be told

A kernel replays each comparison that AnTT will meet, on Lean's terms, and leaves a trace.

- **Unfolding.** Definitions in AnTT are shut unless opened. All become `abbrev` but those that Lean marks irreducible and that no signature or `abbrev` needs, which are named on a declaration's `unfolding` line where its trace has them. A theorem with no such line is an `abbrev` too, since that is less for AnTT's kernel to read. Lean's `opaque` constants stay shut. So do the final theorems, which keep all their codes: those named on the command line, and `Bridge.model`. With names, only what they need is written; with none, all is.
- **Steps that AnTT lacks.** A cast along `a = a` computes in AnTT only between equal closed values, and `Acc.rec` doesn't compute. There the translator builds a path along the replay and casts the proof.
- **Large numerals.** `Nat.add` and its kin have Lean's clauses, which run in unary. Where Lean computes on large numerals, the translator makes twins of the functions on the way, over AnTT's native arithmetic, each with a proof that it equals the original, and computes there. A definition whose name ends in `_cert` gets its body over twins, so it doesn't convert with Lean's body. `changed.tsv` lists these (80 for GRH), and the bodies rewritten to need no cast.

## What AnTT's kernel reads

AnTT's kernel reads and types each declaration on its own, so the text is shaped to give it little to do twice.

- **Lets.** A term that occurs several times is bound by a `let`, which states the type at which the term is most often used. A `let` is left out where its type is more than twice as large as what it saves.
- **Statement and proof.** Where a theorem is an `abbrev`, both begin with the same binders and lets, which the kernel then types once. For that, all theorems but the final ones have explicit binders. Proofs that take long stay shut, so that nothing waits for them.
- **Closed terms** that many declarations repeat get a name, `closed-…`, after the last declaration that they mention.

## The files

| file | what it does |
|---|---|
| `lean/Dump.lean`, `env.rs` | write and read the dump |
| `own.rs` | tells the constants that the translator knows by name from a project's own under these names |
| `term.rs`, `kernel.rs`, `big.rs` | Lean's terms, inference and conversion with a trace |
| `level.rs`, `items.rs` | levels, copies at `Prop`, and the closure of what is to be translated |
| `sig.rs`, `decl.rs`, `tr.rs`, `ind.rs` | signatures, declarations, terms, inductive types |
| `paths.rs`, `twin.rs`, `decast.rs` | casts, twins, and bodies rewritten so that they need no cast |
| `spell.rs` | one spelling of instances, coercions and abbreviations, and case analyses in place |
| `lines.rs`, `cases.rs`, `wrap.rs`, `split.rs` | shorter proofs, and large proofs cut into lemmas |
| `prune.rs` | after all is translated: unused codes go, and a proof that Lean took out of a definition (`_proof_1`) goes back if it has one use |
| `stated.rs`, `closed.rs` | the types that lets state, and names for closed terms that many declarations repeat |
| `out.rs`, `print.rs`, `names.rs` | AnTT's terms, their text with shared parts under `let`, and names |
| `run.rs`, `sigs.rs` | the passes, and the check of the base against Lean's types |
| `base/` | the table of constants that the base stands for, the prints of the constants that are known by name, other proofs of a few lemmas, and the declarations that get casts |
| `tests/` | theorems that must pass and false ones that must be refused, without Mathlib: `tests/run.sh WORK` |

`base/NAMES.tsv` has a row for each part of a Lean constant that the base has by hand. The columns: Lean's name; the levels at which the row serves (`generic`, or `0` for each level that is zero and `_` for the others); the part (`main`, `coded` for its code, `form` for its record in statements, `fields` for its labels, and `K`, `iota`, `native` for the lemmas behind steps that AnTT lacks); the AnTT name, module and binders, where `+` adds a type's code; `N` if its proofs have AnTT's own types and `E` if they are `El`; and how it unfolds.

`base/KNOWN.tsv` has a row for each constant of `NAMES.tsv` but those that Lean doesn't have (`TrBase` and the twins), for each definition to which `TrOv.lean` gives another body, and for each other name that the code takes to mean something. `run.sh base` compares it with Lean and Mathlib. For a new name, add a row with no print, run that, and take the table that it writes.

The output doesn't depend on the number of threads, unless a declaration meets the limit of ten minutes.
