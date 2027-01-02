# docs/ — index

`README.md` (one level up) is the entry, and `overview.md` its long form; to write AnTT, start at `primer.md`.
Everything longer is here, one topic per file.

| File | What it specifies |
|---|---|
| `primer.md` | for an agent that has never seen AnTT and is to write proofs in it. It is short and made to be searched: a first screen with the five commands and where each topic is, then what AnTT lacks, the work loop, how to find a declaration, the language, paths and propositions, pitfalls. Its snippets stand in the files of `primer/`, and `crates/antt/tests/primer.rs` fails when AnTT no longer does what the text says |
| `first-proof.md` | a first walk-through for a person new to AnTT: a project, a definition, two proofs, and the three messages a beginner meets first, with the real output; the project is in `first-proof/` |
| [`editor-setup.md`](editor-setup.md) | run `antt lsp` in VS Code and Zed on macOS, with hover and go-to-definition on the first proof |
| `primer-goals.md`, `primer-language.md`, `primer-tactics.md`, `primer-pitfalls.md` | the primer's fine print, under its section numbers: §2 and §3 (holes, probes, how terms are printed, errors); §4 (the language); §4.9 and §4.10 (the tactics); §6 (pitfalls, with measurements). The same test checks them |
| `primer-cubes.md` | the cubical notation, which the primer leaves out: squares, dependent paths, higher inductive types; the same test checks it |
| `slow-checks.md` | for whoever writes AnTT proofs, when a check is slow or stops at a limit: when to stop, four looks that find the costly declaration and show where its steps go, and the questions that lead to ONE of the files under `slow-checks/`, one a cause (symptom, why, a test of one run, cures with code and their price), with `slow-checks/toys/` for the small files whose figures the pages quote |
| `kernel/theory.md` | AnTT's theory after Sterling's thesis: judgment forms, constants and equations, each with the thesis's number and page; every departure from it that we know of; how the kernel's raw terms are READ as annotated terms of that theory, and what that reading rests on. Sections 0 to 13; start here |
| `kernel/theory-data.md` | the theory, sections 14 and 17 to 23: telescopes; the annotated form of a data declaration and when it is admitted; the constants it adds; eliminators, also in saturated form; the Kan operations at data and records; what is NOT an equation; the programs that hold each row |
| `kernel/theory-universe.md` | the theory, sections 15 and 16: the equivalence structure; `coe` and `hcom` at V types and at composites, each display with the form of every letter; what `∀x` is |
| `kernel/theory-index.md` | names for the rules that stand inside a row of the theory (J0.1, L2.3, H5.2, …); the fixtures that hold each row |
| `kernel/core.md` | judgments, raw syntax, Π/records, paths, universes and levels (incl. data-type levels), what is definitional |
| `kernel/raw-terms.md` | the grammar of raw terms that every door walks a term against before it types it: four classes of variable, six of place, a row for each former, arities; the rule for text under a face that cannot hold, and what it rests on |
| `kernel/cubical.md` | interval, the cofibration logic and its theory, partial elements and subtypes, `coe`/`hcom`/`com`, the per-former rule table |
| `kernel/extension-types.md` | the n-ary extension type: formation, introduction, elimination, equations |
| `kernel/sealed.md` | abstract definitions in the kernel, after "Controlling unfolding in type theory": proposition symbols `Υ c`, sealed constants, why nothing is assumed by them, where AnTT departs from the paper |
| `kernel/universe.md` | V types and formal composite types, the kernel's equivalence structure, their `coe`/`hcom` |
| `kernel/signatures.md` | the signature language (R1–R6), positivity by grammar, the laxer-grammar counterexample |
| `kernel/eliminators.md` | what is derived from a signature: formation, eliminator, computation rules, worked instances |
| `kernel/kan-data.md` | values and Kan operations of data types (CH Figs. 3–8), `fcoe`/`tcoe`/`fcom`, the unadopted deviations, why `fcoe` cannot reduce |
| `kernel/indexed-families.md` | the indexed-families decision and its argument |
| `kernel/hits.md` | higher inductive types per CH; set quotients and truncation by W-quotient and hub-and-spokes |
| `kernel/lowering-contract.md` | what the kernel does not have; what the elaborator gets and must derive |
| `kernel/interface.md` | of the old kernel: its crate's API, the error kinds, the shape of the textual core format |
| `kernel/judge.md` | `antt-judge`, a kernel for finished terms: what it trusts, what each of its devices for cost promises, and which of them the plain build turns off |
| `kernel/proved.md` | `antt-proved`, a kernel with a proof in Lean: what is proved, what is not, what it trusts, and how its Rust must be written |
| `kernel/judge-rules.md` | from each id of the theory to the file and function of `antt-judge` that states it |
| `kernel/wire.md` | the calls of `antt-judge`, and the bytes of a frame and of an answer |
| `layout.md` | the folders, the gate and each command |
| `what-accepted-says.md` | what a verdict says, and what the cache adds to the trusted base |
| `soundness-record.md` | every wrong yes found, by layer, with dates; the nets that look for them; what is argued and not proved; the public record of Lean, Agda and Verus |
| [`soundness-tests.md`](soundness-tests.md) | for each row that the soundness record closes with nothing left: the test in the tree that a search matched to it, or that the search found none |
| `soundness-ledger.md` | of the old kernel: invariants I1–I18, the areas in which checkers of this kind go wrong, what is outside published theorems |
| `debug-only-checks.md` | every `debug_assert!` and `debug_assertions` in the crates, by file and item, and why it may stay; the rule; the gate compares the table with the code |
| `elaborator/` | the elaborator's specification, one file per chapter (`README.md` indexes them): pipeline, lexing/layout/mixfix, scope checking, the bidirectional rules, metavariables, the compiler of matches (`matches/`, with its own numbering) and the derived definitions, the report and the formatter; these files are kept one sentence per line |
| `elaborator/crates.md` | the crates of the elaborator: what each is and what it links |
| `building-on-macos.md` | building and checking AnTT on an Apple silicon Mac, and what was measured |
| `macos-build-id.md` | why the cache key on macOS (source hash plus the linker's `LC_UUID`) tells builds apart |
| `windows-build-id.md` | the same for Windows, where the linker's hash of the file tells builds apart, and why the PDB's GUID does not |
| `packaging.md` | libraries, imports and the build: the grammar of record of a file's header (`from a.b use c, d as e`, `mod B`, `pub`; built), who may name what, the tree of modules under `src/Lib.antt`, libraries under `<root>/src/`, the always-required project file, the per-file interface artifact the Bazel rules will need — what is built (one sentence per line, see `elaborator/`'s row) |
| `listing.md` | the grammar of what `antt print X.oantt` writes: a checked module's items, the heads of the s-expression notation and the order of their parts, what has no listing; and how a name is spelled, in a listing and in core text alike ("Names") |
| `core-checker.md` | `antt-core`, a checker with no elaborator: what it reads, what its exit status says and does not say, what it trusts |
| `export-format.md` | what `crates/antt-export` writes for checkers outside AnTT: a session's stored items as bytes, with their digests |
| `parallelism.md` | the parallelism and incrementality design (per-definition tasks; content-addressed traces) — direction, with what is built described as it is: the session arena, the steps toward elaborating out of file order, modules side by side on threads (`-j`) |
| `tooling.md` | the editor tooling — what exists (`antt lsp` and `antt info` over the surface and core front ends: diagnostics, semantic tokens, go-to-definition, hover with types, formatting) and the requirements; reports as JSON; `antt interface`; and the formatter (one canonical output, ragged; built as `antt fmt`, specified in `elaborator/s7-report-and-formatter.md` §7.5) |
| `native-extensions.md` | for whoever reads or writes a native extension (`nat`, `char`, `string`, or a new one): the contract as eleven numbered duties, what a breach of each costs, what AnTT checks, warns of and trusts; then a whole toy extension, the steps to write and register one, how ours are held to the contract, what is not shown; a test that is not published holds the toy to the page |
| `printing-what-was-built.md` | the print of a module that a host built (`session::print_modules`, `antt_elab::print`): the call and what it leaves alone, what is promised of the bytes and what is not, where it reads back and where not yet, places, names, an author's bytes, what the tests hold |
| `surface-syntax.md` | the surface language: examples, the rules that need words, and what is absent on purpose; its lexer, layout rule, parser, formatter, scope checker and editor front end are `crates/antt-elab` |
| `../tools/sketch-sweep/README.md` | for whoever changes the elaborator, the compiler of matches or the unifier: a tool that makes each clause of the accept fixtures a hole in turn and compares the build before the change with the build with it, on verdicts, statuses, goals, obligations, internal errors and steps; a reminder, not a gate |
| `../tools/long-mismatches/README.md` | for whoever changes how a refusal is worded, printed or cut: a tool that plants one small slip at a time in admitted texts, gets the refusal's two sides written out whole from a build whose caps are raised, and says whether the refusal shows the place where they differ; `again` and `compare` hold two builds to the same slips; what a first run gave; a measure, not a gate |
| `../tools/limit-ladder/README.md` | for whoever changes what AnTT does at a limit, or what it tells of a declaration that rests on one that was not admitted: a tool that runs right texts under ladders of small limits and fails if one is called refused; its three controls; a standing check, not a gate |
| `sources.md` | abbreviations, sources read and held |
