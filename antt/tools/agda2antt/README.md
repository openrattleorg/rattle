# agda2antt — an Agda library, translated to AnTT

Translates modules of an Agda library, as checked by Agda 2.8.0, into AnTT surface modules, starting from Agda's **elaborated** internal syntax rather than its source text: after Agda's type checker, implicit and instance arguments are resolved, `variable`s generalized, module parameters λ-lifted, `with`-functions and pattern-matching lambdas lifted to named definitions, macros run.
It was built for the cubical Agda library (cubical-0.9), whose translation is `port/cubical/src/`; for that library what is left to translate is the cubical core — De Morgan interval terms, `transp`, `hcomp`, `Glue`, higher inductive types — and the clause/record structure.
Names keep Agda's spelling, unless the port's `SPELLINGS.tsv` gives another ("The port tree").
Agda's larger named modules become AnTT modules ("Named modules", under the translation rules).

Two halves:

- `agda/Agda2Antt.agda` runs **inside Agda** (no GHC, no Haskell backend: the `agda` binary is enough).
  It is built into the `agda2antt` binary, which writes it into the work directory beside the modules it generates.
  A generated `Agda2anttWork/Dump.agda` imports the target module and lists its exported names (found through `agda --interaction-json`'s `Cmd_show_module_contents_toplevel`, recursively into record and named submodules), and the macro `go` is run on them through the same protocol's `Cmd_compute_toplevel IgnoreAbstract` — under Agda's ignore-abstract mode, the only way reflection's `getDefinition` sees the bodies of `abstract` and `opaque` definitions (Homotopy.Hopf's `help`, Foundations.Structure's `a'`) instead of a postulate (AnTT has no abstract/opaque: they become ordinary transparent definitions — whatever the library proved about them without unfolding still checks; what the seal bought the library was checking cost, which AnTT pays or refuses at its step limit); the macro walks `getType`/`getDefinition` transitively through every name any definition mentions (where-helpers, lifted lambdas, with-functions, module-application copies, and the definition-level closure across imported modules) and prints one S-expression record per name with `debugPrint` (`-v agda2antt:10`).
  Names carry their internal identity (`primQNameToWord64s`) because distinct definitions print alike (every pattern lambda of a module is `M..extendedlambda0`).
- `src/` (this crate, a member of AnTT's workspace so `./devloop.sh` covers it) drives Agda
  and emits AnTT text: `syntax.rs` decodes the records, `copies.rs` turns what module
  applications copied back into the originals, `names.rs` assigns AnTT modules and
  identifiers, `emit/sig.rs` turns a type's Π-spine into an AnTT signature (level parameters
  hoisted to the prenex `{ℓ…}` group; an Agda implicit stays implicit only where AnTT's
  determinedness check will accept it, otherwise it becomes explicit), `emit/term.rs` and
  `emit/cubical.rs` translate terms (the interval-expression fillers, cofibrations, systems read
  off face clauses, the `transp`/`hcomp`/`hfill`/`comp` idioms), `emit/decl.rs`
  declarations (clauses, copattern groups as record literals, data types with path constructors
  in the explicit extension form, records), `emit/mod.rs` modules (dependency order, lines
  `from L.X use …` from the names actually referenced), `emit/modules.rs` which named modules become modules, `antt_library.rs` the name `L` of the AnTT library, `tree.rs` the `mod` lines, `residue.rs` the worklist.

## Commands

All Agda runs belong on a large machine (loading the cubical interfaces takes gigabytes).
For example:

    # a WRITABLE copy of the library's sources (the image's, /nix/store/…-cubical-0.9, is
    # read-only; regen.sh makes such a copy in its work directory):
    mkdir -p /tmp/a2a/cubical-0.9
    cp -r /nix/store/…-cubical-0.9/Cubical /nix/store/…-cubical-0.9/cubical.agda-lib /tmp/a2a/cubical-0.9/
    chmod -R u+w /tmp/a2a/cubical-0.9
    CUB=/tmp/a2a/cubical-0.9/cubical.agda-lib
    agda2antt port --library $CUB --work /tmp/a2a --out TREE/src \
        Cubical.Foundations.Prelude Cubical.Foundations.GroupoidLaws Cubical.HITs.S1.Base
    agda2antt residue --root TREE --antt target/release/antt --work /tmp/a2a
    agda2antt prune --root TREE --antt target/release/antt
    # (TREE: a folder with an antt-project.json and the hand-written modules; regen.sh makes WORK/tree)

`--library` names the .agda-lib file of the library being translated.
It is given again for every other library that a root module, or anything it imports, belongs to, such as one the first depends on: Agda is handed a libraries file that names exactly these, in place of the user's own.
`emit` run apart from `dump` wants the same `--library` options as the `dump` had.
The tool generates three Agda modules, `Agda2anttWork.Probe`, `Agda2anttWork.Dump` and `Agda2anttWork.Quote` (its copy of `agda/Agda2Antt.agda`).
A library is not expected to use that name space; one that has a module of one of those names is refused with an error that says so.
The three depend on the libraries by the names the `.agda-lib` files give, and Agda module names are resolved to source files under their `include:` directories.
`--agda-flags "FLAGS"` gives the flags those three modules are checked under, for a library that is not the cubical one.
The default is `--cubical --guardedness -WnoUnsupportedIndexedMatch`; on a library whose modules do not set `--cubical-compatible` it fails with Agda's CoInfectiveImport error naming that flag, which `--cubical` implies.
Agda checks the flags of a module against those of the modules it imports.
An infective option (`--cubical`, `--guardedness`) must be set by every module that imports one that sets it, so the flags must include each infective option the library's modules use.
A coinfective option (`--safe`, `--without-K`, `--level-universe`) must be set by every module that a module setting it imports, so the flags may include one only if all the library's modules set it.
`--safe` is never possible, because `Agda2Antt.agda` uses TERMINATING pragmas.
A library's own `flags:` line is not the right value in general: the cubical library's has `--safe`.
Four flags are REFUSED in `--agda-flags`: `--cohesion`, `--flat-split`, `--polarity` and `--guarded`.
Under them Agda takes marks on binders that its reflection does not show (`@♭`, `@++`, `@tick`), so no dump would have them, and a translation would leave them out without a word.
All four are infective, so a library that sets one anywhere in a root's closure cannot be dumped without it.
`--erased-cubical` is refused too: when a module under it imports a `--cubical` module, Agda treats every name of that module as erased, and the dump would mark its constructors erased. Use `--cubical`; such a module imports both kinds.
`emit` cannot tell under which flags a dump was made.
`emit` and `port` require `--out`, and `residue` and `prune` require `--root`.
The folder above `--out SRC`, which is `--root`'s TREE, must hold the `antt-project.json` that names SRC as its library's `src`: `emit`, `port` and `prune` take the AnTT library's name from it, because every path that they write in a header begins with that name (`from cubical.Cubical.Foundations.Prelude use …`).
They look for it first, so `port` tells of a missing file before it runs Agda.
A symbolic link anywhere under `--out` (or `--root`'s `src`) is refused before anything there is written or removed.
A hand-written override begins its `use` paths with that name too.
`--header-note "TEXT"` is what each generated module says, under its first line and after the libraries' names, of how to regenerate it (default "Do not edit by hand: regenerate."); `port/cubical/regen.sh` passes the port's own sentence about regeneration, pruning and the residue tables.
`--support MODULE` (default `Cubical.Core.Everything`) names the hand-written AnTT module that generated modules import the path types and interval fillers from; a library that uses none of them never imports it.
An argument's place, Agda's `_`, is written `◌` in a name. The converter writes those names itself (`◌≡◌`, `PathP`, `Path`, `Σ`, `rev`, `meet`, `join` and the rest), bare, with a line `from cubical.Cubical.Core.Everything use …` naming them.
AnTT reads a bare name as something nearer where there is one: a declaration of the same spelling in the module itself, a field of that spelling inside its record's declaration, or a local that could not be renamed (a hidden argument's label).
There the converter writes the support module's name qualified (`Cubical⋅Core⋅Everything.meet`, through the module's alias: see "Qualified names" below).
A name that the module declares itself is also left out of the `use` line.
AnTT's built-in `Unit` and `tt`, which the converter writes for Agda's unit type, become `Prim.Unit` and `Prim.tt` in the same places.

Every Agda run is given `--no-forcing` on its command line.
With Agda's forcing analysis on, a clause that matches a constructor whose type's indices determine some of its arguments is stored with those arguments as dot patterns and the match moved onto the index: for `tag : (a : A) → B → Tag a`, the clause `untag (tag a b) = b` is stored as `untag {a} (tag .a b) = b`.
The emitter then prints a pattern at the index, which AnTT refuses in some shapes (`docs/elaborator/matches/` §7 lists them), or prints `_` where the variable was bound and then uses the variable, which AnTT reports as not in scope.
Agda decides which arguments are forced where a data type is checked, so the flag must reach the library's own modules: hence the command line, not a pragma of the generated modules.
Agda checks a library module again when its interface file was written without the flag, and writes the new one beside the library's sources, so the library must lie where Agda can write.
Given a read-only library the tool stops with Agda's "permission denied" on an interface file or on the library's `_build` directory, and says that a writable copy is wanted.
Keep a copy of a library for agda2antt if it is also checked with plain `agda`: each kind of run checks the whole library again after the other.
`port/cubical/regen.sh` makes such a copy of the image's library in its work directory (11 MB of sources; checking the 40 roots' closure there adds about a minute to the first run).

`port` = `dump` (run Agda; `--work`/dumps/M.dump, a few seconds per root module) then
`emit` (write every module in the closure of the roots; always pass all roots in ONE
invocation — the output is the closure of what is given). `residue` runs `antt report` on
every module under the tree and writes `<work>/residue/<Module>.tsv` (declaration, status,
AnTT's first message or the translator's reason) and `<work>/residue/SUMMARY.md` (admitted /
rejected / holes / blocked per module) — into the work directory, never the
tree. `prune` then keeps only the admitted declarations (below). `port/cubical/regen.sh` runs
all three in a tree of its own, then `antt fmt` over it. `--explicit-implicits` demotes every implicit (zero-risk mode).

`--qualified-labels` (`emit` and `port`) writes every record field's label with its record's module and name before it, parts joined by `-` (`Data-Pair-Pair-fst`): in the record's declaration, in record literals, at projections and copatterns, and in `emit-names.tsv`.
It is for tools that read the emitted text without types, and so need a label alone to say which record it belongs to (and with the record, the field's position).
AnTT itself finds a label through the record's type, so it does not need the flag.
Without the flag a label is the field's own name (`fst`).
A hand-written module that names a generated record's fields must spell them as the generated modules it is checked with do: with the record's module and name if those were emitted with the flag.
Two fields can still get one spelling: the label does not mark where the file's module ends (a record `C` of a file `A/B.agda` and a record `C` of a module `B` in `A.agda` both give `A-B-C`), and a `-` inside an Agda name is written like a module's dot.
The run then names the spelling and the fields on stderr and in `emit-summary.txt`.

`emit`, and so `port`, says on stderr in one line how long reading the dumps and each pass before emission took.

Without `--own` a dump is the whole closure of its root: the root module's exported names and every definition reachable from them, in whatever module it lives.
Roots are dumped one after another, no Agda process serves two of them, and `emit` merges any number of dump files by name (a definition met in several dumps is kept once, the copy from the first file on the command line), so a closure too large for one Agda process can be dumped as several smaller roots and emitted together: the largest single root's closure is then the most that one process holds.
`dump` never clears `WORK/dumps`, so `WORK/dumps/*.dump` also takes in the dumps of earlier runs there; the order of the dump files decides the order of declarations inside an emitted module, not what anything means; all dumps of one emission must come from the same sources and the same Agda; two `dump` commands at once on one `--work` overwrite each other's generated modules.
`dump --own M…` (also `port --own`) cuts each root's dump at its own file: only definitions declared in that file are rendered and followed (a file is told by the module part of Agda's name id, its second word, which every name declared in it shares, its private, where-bound and with-functions and its pattern-matching λs included, and the names that a module application copies into it); a name of another file is neither rendered nor followed, its definition being left to that file's own dump, so EVERY file of the closure must then be dumped, the built-in modules too, and all the dump files emitted together (`--closure`, below, does that by itself; with or without it the command ends by naming the names that no dump holds). A file can be missing from what is emitted in three ways: (1) `dump --own` over fewer files than the closure has; (2) `port --own` without `--closure`, likewise; (3) a separate `emit` over the dumps that a `--closure` run left when one file failed to dump (the run ends with a failing status and `port` itself then emits nothing, but the other files' dumps stay in the work directory). Where a file is missing, a name it declares comes out as a hole ("not in the dump", "constructor … of an undumped type"): in particular a constructor or field with no entry of its own is known to the emitter only through a type of its own file, not through a module application's copy in another file that lists it, whose number of parameters once gave a wrong value in clean text (`fixtures/ownership`).
What it is for: a closure too large for one Agda process is dumped file by file. Measured on `Cubical.Homotopy.Hopf`, one of the larger of the cubical port's forty roots: the whole closure, 589 definitions, peaks at 2.1 GB; the root's own 133 definitions at 0.8 GB; 43 of the 51 files of that closure, each dumped with `--own` from all its exported names (what `--whole-files` does) in turn in one command, peak at 0.9 GB and take 2 min 45 s in place of twenty seconds (the other eight, seven of Agda's built-in and primitive files and `Cubical.Core.Primitives`, took a second each in another run); every record of the whole dump is, byte for byte, in the bounded dump of the file it belongs to. On that root, and on a chain of 84 modules (a plain load of its last module: 0.3 GB; its whole-closure walk: over 17 GB), it is the walk that costs the memory, not the loading.
A root that re-exports other files of its own name space (`Cubical.Data.Nat` re-exporting `Cubical.Data.Nat.Base`) keeps those files' definitions too, since their names print with the root's name in front; they are then also in those files' own dumps, and `emit` keeps one copy.
With `--closure` the command follows the references itself: after each file's dump it reads which names of other files the dumped definitions mention and which of the root's exported names belong to other files (re-exports; a name's file is found as `emit` finds it, so every library must be given with `--library`), and dumps those files in turn, one process after another, until nothing more is asked.
A file reached so is dumped BY NEED: its walk starts from the exported names that are asked of it (the name itself if Agda lists it, as it does a constructor `D.c` and a field `R.f`; else the longest listed name it lies under), not from everything it exports, so the dumps together hold the root's closure by definitions, file by file, and more only where one of the fallbacks below is taken: a root that needs two small lemmas of a file does not render their heavy neighbor. When a later dump asks more of a file it is dumped again from all that its dump was made from and all that is asked. Two fallbacks bring all of a file's exported names: a name is asked that no exported name leads to by its spelling (a pattern-matching λ of the file that another file's term holds: on `Cubical.Homotopy.Hopf` two files of 51 were so, and brought 115 definitions more than the whole dump's 589); or the exported name that fits a name's spelling did not bring it. If the walk from all the exported names then fails (for memory, say), the file is not counted as failed: its dump from the names that fit stands or is made, and what that does not bring is given up and named in the closing line (each later run tries the wide walk once more). `--whole-files` does so for every file (the closure by files: every exported definition of every file reached). The roots given on the command line are dumped from all their exported names; with one root, `--seed NAME` (repeatable) starts its walk from the named exports only.
Measured: `Cubical.Homotopy.Hopf` by need: 51 files, 68 runs of the walk (17 of them for a file dumped again as more was asked), 1 min 57 s, peak 0.8 GB, every record of the whole dump present; the same command again: nothing to dump, a tenth of a second. A file of 57 lines whose own dump wants more than 12 GB (for one lemma's with-function: what reflection hands back for it; whether Agda's own stored term is as large was not measured): from two of its small lemmas, by need: 11 files, 4 s, 0.1 GB.
A closure run can be TAKEN UP AGAIN: every dump says in its first line what it was made from, and a file whose dump is already in `WORK/dumps` is read, not dumped again, unless it lacks a name that is asked of it, it was made from some exported names where all are wanted (a root, `--whole-files`), it is cut short (its records must parse and their number match the walk's own count), its own source is newer, an agda2antt older than `(principal K)` made it, or it is a `--seed` root's made from other names; `--again` dumps the roots again all the same. A dump that is made again starts from what the old one says it was made from (also where the old one is not used), so it keeps what it held. So after a file has failed, say for memory, the same command with a larger heap for Agda (`GHCRTS`, or a wrapper given with `--agda`) dumps only what is missing and what only the failed files lead to. Only a file's own source is compared with its dump: nothing compares a dump with the files it imports, the Agda flags, the Agda version or this tool's version: after a change to any of those, empty `WORK/dumps` or give another `--work`.
A file that cannot be dumped does not end the run: the others are dumped and the run ends with the list and a failing status. Each such file's message says how Agda ended (under the interaction protocol Agda exits with status 0 after an error it displays), Agda's own last words, how many records had arrived and the last one's name; the records that had arrived are kept in `WORK/dumps/M.partial` (removed by the next dump of `M` that goes through). Agda was then on what the walk takes next: usually the first name in the last record that is of the same file and has no record in the `.partial`; dumping the file from one exported name at a time (`dump --own --seed NAME M`) finds the heavy one for certain. A name whose file is under no `--library` is said to be in no dump. The run's last line counts the files, the runs of the walk and the definitions of the closure and, from the dump files themselves, names every name that a dump mentions and no dump holds.
A name that two data types of a root export (a shared constructor name) is ambiguous to `quote` and is no seed; the run says which. Any other seed that Agda will not take (a generalizable variable; once, a prefix operator `-_` beside an infix `_-_`, which Agda could not parse after `quote M.`) is dropped with Agda's message, at the cost of one more Agda run each, up to 24 for a root. A dropped seed's definition is dumped all the same if another definition of its file mentions it, and is otherwise in no dump of that file.
`--only MODULE` (repeatable) is read by `emit` and `port` alone and restricts which files' modules are WRITTEN: every dump is still read and merged, a written module still imports the ones that were not, and `emit-summary.txt`, `emit-names.tsv` and `emit-units.tsv` then hold the written modules' lines alone. The other commands refuse it.

## The name table and the value sampler

Two things serve a check that a converted library COMPUTES what Agda computes, by comparing Agda's value of a closed term with AnTT's value of its translation; neither changes what is emitted.
`values.py` runs that check over every first-order function of a converted library in one command.
A clean run says little beyond the functions sampled: on the cubical port they are 31 of about 2,500, and no value check reads a type.

### emit-names.tsv

`emit` and `port` write `emit-names.tsv` into the work directory, beside `emit-summary.txt`: one line for each Agda name of each emitted module, seven tab-separated columns and no header, in the same order on every run.
The columns: the Agda qualified name as the dump prints it; the AnTT module in which other files find it; the AnTT identifier; the kind; the state; the tags; and for a field how AnTT projects it (`.fun`, or `.Module-Record-fun` with `--qualified-labels`; else `-`).
The AnTT module and identifier together are the key of every row but a record constructor's, whose identifier is `-`.
The Agda name is not: where-bound names of different parents print alike in Agda (`M._.go`) and get different identifiers (`go`, `go₁`).
Names of the support module (`Cubical.Core.Everything`, hand-written) have no row, and neither have the copies that a module application makes, which the copies pass replaces by their originals before names are given.

The kind is `function`, `data`, `constructor`, `record`, `field`, `postulate`, `primitive`, or `record-constructor`: AnTT's records have no constructor, so that row's identifier is `-`.

The state says what became of the declaration that holds the name; a constructor's is its data type's, a field's its record's.
- `whole`: emitted in full.
- `hole`: emitted with a hole somewhere in it.
- `override`: a hand-written override stands in its place.
- `inline`: written where it is used, so nothing was left out: one of Agda's pattern-matching λs (`….extendedlambdaN`; it may also be folded into a helper), a face function, an interval-valued helper or a Level-valued function (AnTT has no definitions of those kinds).
- `skipped`: anything else for which no declaration was made: an override's `-- drops:` line names it, or it is one of Agda's own generalization records, their constructors and fields.
- `pruned`: written by `prune --work WORK` afterward (the quick start's `prune` has no `--work` and marks nothing), for the names whose declaration block is no longer in the tree (`emit-units.tsv` beside the table names, line for line, the module that declares each name and the block that holds it).

The tags name the rewritings that the declaration went through, joined by commas, or `-` (`Emitter::fired` in `src/emit`; a tag fired in a rendering that was abandoned does not count):
- `case-tree`: the clauses written are the leaves of Agda's case tree and not Agda's own first-match list (`cover.rs`): a catch-all clause is specialized to each constructor, and a copattern definition gets one prefix per case, which can change what a projection of it computes to at a neutral argument; sometimes the clauses are only regrouped by constructor and compute as before.
- `short-clause`: the clauses were evened out upward: a trailing constructor pattern, or an absurd clause's absurd pattern, kept the longer clauses from moving their extra arguments to the right-hand side, so a clause with a body kept its trailing variable patterns, or, where it bound fewer arguments than the others, got a fresh variable for each argument it did not bind and its right-hand side is applied to those (`f p̄ = e` written `f p̄ x = e x`).
- `written-out`: a call of the function itself that passed the matched argument but not every argument the function's clauses bind (as far as its declared type's binders go) was given the rest, `λ x. f ā x` for the stored `f ā`. Done only where AnTT may make the function's match by index equations (the converter is not sure that it does not), since there AnTT refuses a recursive call with arguments left off.
- `record-pattern`: a clause matched on a (nominal) record's constructor, and the pattern is written as one variable whose fields the body projects.
- `split`: a function of a pair-typed argument defined through a helper that takes the components.
- `pointwise`: a path-valued function defined through a helper with the interval variable moved in front.
- `copattern-where`: a definition by copatterns written as a record of values named in a `where` block.
- `folded-λ`: a pattern-matching λ written as a named helper (`f-λ₀`).
- `uncurried`, `with-reordered`, `calls-passed-in`: a with-function (or, for `uncurried` and `calls-passed-in`, a where-helper) whose record arguments were taken apart, whose arguments were re-ordered, or whose calls of the function it belongs to are passed to it as extra arguments. Its argument list differs from Agda's.
- `filler`: a De Morgan interval term (`~ i`, `i ∧ j`, `i ∨ j`) written through the support module's `rev`, meets, joins and squares.
- `glue`: a `Glue`, `unglue` or `glue` written as `V`, `vproj` or `vin`.
- `truncation`: a truncation's data declaration written with a hub and a spoke, or a function that matches on such a type, or on a type with an infinitary constructor, written as one `elim`.
- `override`, `hole`: as the state.
What the passes before emission do otherwise (the copies pass, the arguments `params.rs` writes back) leaves no trace in the table; `emit-summary.txt` has their lines.

If an Agda name has a space, a tab or a line break in it, the modules are written and the two tables are not, with an error that names it; none should exist.

### agda2antt sample

`agda2antt sample --library L.agda-lib --work WORK --terms TERMS.json --out VALUES.json [--seconds N]` asks Agda for the normal form of each closed term of a list.
TERMS.json is a list of objects of which it reads `id`, `agda_imports` (modules to import, nothing opened) and `agda` (the term, every name fully qualified).
VALUES.json is an object keyed by `id`: `{"status": "ok", "value": TREE, "term": the text as given}`, or status `error` (Agda refused the term, or its normal form is not a tree of constructors: the reason says what it holds) or `not evaluated` (no answer within N seconds, 60 unless given, or Agda ended) with the reason under `error`; and `_meta` (Agda's version; the first `--library`'s name, how many source files it has and a hash of them; a hash of the list; the mode; the seconds allowed).
TREE is prefix application with parentheses, a constructor by its module and name as Agda's source spells it (`Cubical.Data.Int.Base.negsuc 1`), a natural number as a decimal numeral.
Only VISIBLE arguments are written: two values that differ in a hidden or an instance argument read alike.
The values come from reflection's `normalise`, through the macro `value` of `agda/Agda2Antt.agda` and `Cmd_compute_toplevel IgnoreAbstract` (the interaction command that `dump` uses, under which abstract definitions unfold), one term at a time; none of the converter's passes has a part in them, though the reader of Agda's records is the one that reads the dumps.
All the terms' imports go into one module: a term that Agda refuses is an error of that term alone, but where one import cannot be found or checked that module does not load, and every term not yet evaluated (all of them, when it is the first load) is an error saying so.
Agda runs on a COPY of the library's directory under the work directory, so the library that was given is never written to; the work directory must lie outside it.

With `--first-order DUMP…` in place of `--terms` the list is made first: every function in the dumps whose type goes from plain data (ℕ, Bool, the library's ℤ) to plain data, all arguments visible, and that Agda's source can name (not one of an anonymous module or a where block, not a with-function, not one whose name holds `-rewrite`, which is how Agda names the functions a rewrite makes), applied to every tuple of small values (ℕ 0 1 2 5; ℤ 0 1 3 -1 -3; both Booleans; at most the first 125 tuples of one function), written as TERMS.json beside VALUES.json with the Agda text and, from the table that `--names WORK/emit-names.tsv` gives, the AnTT text (`antt`, `antt_type`, and in `antt_imports` the modules whose names it writes, each under its path with `⋅` for the dots) and the function's tags (`paths`).

## The port tree

`port/cubical/` is its own library (`antt-project.json`, one library `cubical`): a second
tree cannot import `lib/` today, so `src/Cubical/Core/Everything.antt` — hand-written, like any
module under `src/` whose first line is not the generated header `-- <Module>: generated by
tools/agda2antt …`; `prune` rewrites only files with that header — restates the path
vocabulary under Agda's names (`PathP`, `Path`,
`◌≡◌`, `Σ`) and defines the strict-boundary interval fillers the translator writes where
Agda applies a line to a De Morgan expression: `rev L i` for `L (~ i)`, `meet L i j` for
`L (i ∧ j)`, `join L i j` for `L (i ∨ j)` (each an `hcom` whose faces are exactly the
expression's faces at the endpoints of its variables), for an expression in two variables with
a negation inside — `L (~ i ∧ j)`, `L (~ i ∧ ~ j)`, `L (~ i ∨ j)`, `L (~ i ∨ ~ j)` —
`meet_n`/`meet_nn`/`join_n`/`join_nn L i j`, one `hcom` along a fresh direction whose four tubes
contract each face's own one-variable rendering to `L 0`, so that all four faces are strict too
(any other expression gets that construction spelled out inline by the translator,
emit/cubical.rs `square`: in two variables with the same one-variable contractions; in three or
more with each face's rendering one variable down contracted along the fresh direction — for a
two-variable face by the module's stage versions of those fillers, `meet_ns`/`meet_nns`/
`join_ns`/`join_nns`, the same `hcom` stopped at the stage, and `kmeet`/`kjoin` for
`meet`/`join`, which need one layer more because `meet` stopped part-way has `conn L a j`
where `meet L j a` is wanted, whose own faces are again the one-variable contractions; for a
larger face by its own inline `hcom` stopped at the stage — so that adjacent tubes agree on
their shared edge; composing the one-variable fillers instead, `rev (λ l. meet L l j) i`, would leave the
inner variables' faces as compositions of constant lines — `L (~ i ∧ j)` at `j = 0` would be
`rev (λ _. L 0) i`, not `L 0`), and `rev_p`/`meet_p`/`join_p` (`meet_np` …) over a line of types for dependent lines (a `com`
along the universe-level filler's own filler). What the fillers cannot recover is De Morgan's
*equational theory between different expressions* — `rev (λ _. x) i` is not `x`, `rev` is
not an involution, `f (meet L i j)` is not `meet (f ∘ L) i j` — and that, not the
boundaries, is where the library's proofs fail to check after translation (GroupoidLaws most
of all). Those declarations are the **residue**, repaired by hand through overrides.

Everything else under `src/` was generated. `regen.sh` writes a new tree into its work directory and leaves `src/` alone.
`port/cubical/SPELLINGS.tsv` has a row for each name, and each part of a module's name, that the port spells otherwise than
the converter would: the converter's spelling (behind its module's name as the port spells it, if the row is for that module alone), a tab, the port's. `emit` reads the file that lies beside `overrides/`. Hand repairs go in
`port/cubical/overrides/<Dotted.Module>/<name>.antt`, both as the port spells them: the complete replacement text of one
declaration (signature and body, plus private helpers), spliced as written (its `use` lines
lifted out, the blank line after them dropped) in place of the
generated declaration. The folder and the `use` lines name modules as other files write them, `F.S` and `F`, never `F.Defs`.
So `x` of a named module is `F.S/x.antt`, or `F/S-x.antt` if the module keeps its dashes; in the other place it is reported as stale.
An override in `F.S` has a `use` line for what it takes from `F`, and one in `F` has `use L.F.S` if it writes `S.x`.

**What is committed, and what is not**: the committed tree holds only what AnTT admits. `regen.sh` generates every module in
full, writes the residue tables (`agda2antt residue`: per module, each declaration AnTT did
not admit with AnTT's reason and the generated signature, plus `SUMMARY.md`) into its work
directory, and then `agda2antt prune` drops every
declaration block AnTT did not admit (each block opens with a `-- @generated <name>` marker
line), rewrites each module's `use` lines to what its surviving blocks still mention (a name stays in
a list `from L.M use …` only if some kept block spells it, a line `use L.M as A` only if one refers to `A.`
qualified — an override spliced for a declaration AnTT then drops leaves no lines behind),
leaves out of the tree any module with no declaration left (together with every `use` of it in the other
generated modules; a hand-written module that uses it makes prune stop with an error),
and writes the `mod` lines anew (`tree.rs`), so every
module under `port/cubical/src/` is admitted in full and declares something, or holds `mod`, `pub use` and `pub from` lines alone — which is what the
port gate (`crates/antt/tests/port_gate.rs`) asserts, the same shape as `lib/`'s library gate.
A module left out has its dropped declarations in the residue like any other, with their causes.
The residue is the repair worklist; it is never in the repository.

## Translation rules (as built)

- Levels: every `Level`-typed Π binder of a signature, wherever it stands there, becomes a level parameter; `Set ℓ`
  is `Type ℓ`; `lzero/lsuc/⊔` are `0`/`+ 1`/`⊔`; a Level-valued DEFINITION (the library's
  `ℓ' : Level ; ℓ' = _` naming an inferred level in a where block, or `ℓ* = ℓ-maxList (…)`) is
  unfolded and read as a level expression where used, and not emitted. `Setω` and
  `Prop`: holes. `SSet`, and every other sort that reflection does not show, is `_`, which AnTT
  refuses where it was tried (`CannotInfer`, `ExpectedType`).
- WHAT HAS NO PLACE IN ANTT'S TEXT IS A HOLE: it is not left out
  (`fixtures/left-out`, `fixtures/left-out-cubical`). The hole stands in the declaration, in place of
  a type, and the reason stands above the declaration and in `residue`'s table. AnTT admits no
  declaration with a hole in a type, with or without `--allow-holes`
  (`docs/elaborator/s5-metavariables.md` §5.7; `fixtures/surface/reject/holes/HoleAs*`), and nothing
  that depends on one. (In a definition's BODY it is an ordinary hole: under `--allow-holes`,
  `T = ?` for `T = .ℕ → ℕ` is admitted by its signature, and does not compute.) The names that the
  declaration declares stay declared, so a module that imports them keeps its other declarations. A
  hand-written override can supply what stands for the hole ("The port tree").
  - A universe level as a data type's index, `data OnlyZero : Level → Set`; as a constructor's
    argument, `e2 : (ℓ : Level) → E2`; as a record's field.
  - A data type that stands, inside its own declaration, at other levels than its own level
    parameters in their order, `d : D lzero → D ℓ`: AnTT's data types take no level argument there.
    The same level written otherwise, `ℓ ⊔ ℓ`, counts as another.
  - A binder or a field that the dump shows as irrelevant (`.`) or erased (`@0`): in a signature,
    inside a type, in a definition's body. An erased constructor. An erased record, `record @0 R`.
    The one exception is a binder whose type is `IsOne φ`, whatever its mark: such a proof is
    irrelevant in Agda and never written in AnTT.
    Under `--erasure` Agda itself marks a data type's parameters erased in its constructors' types.
    Those are no marks of the source's, and they do not count.
    Under `--erase-record-parameters` it marks a record's parameters erased in every definition of
    the record's module. Those do count: such a definition is a hole with no mark in its source.
    THE STANDARD LIBRARY's `Data.Irrelevant.Irrelevant` has an irrelevant field, and its `⊥` is
    defined from that record. So `⊥`, `¬_`, `Dec` and what stands on them are not checked until an
    override stands for it. Two lines in
    `overrides/Data.Empty/⊥.antt`, `⊥ : Type 0` and `⊥ = Empty`, bring `⊥` and what falls with it
    back. Both types are empty; a proof that needs two elements of `⊥` to be equal by definition no
    longer checks. A function with a dotted argument, such as `⊥-elim-irr`, wants an override of
    its own, which keeps the binder.
  - A constructor, of a data type or of a record, for which the dumps have no entry. (No dump of
    Agda's lacks one.)

  NOT SEEN, because reflection does not show it:
  - SHAPE IRRELEVANCE, `..(x : A) → B`, `@shirr`, `@shape-irrelevant`, on a binder or a field.
    Agda 2.8.0 needs no flag for it, and reflection shows the binder as an ordinary one. It IS left
    out without a word, and AnTT admits the rest: with `hyp : (..ℕ → ℕ) → ℕ` Agda refuses
    `hyp (λ x → x)`, and AnTT admits it over the converter's text. A KNOWN GAP.
  - Cohesion, polarity and ticks: their flags are refused ("Commands").
  - That a DEFINITION is itself irrelevant or erased, `.x : ℕ`, `@0 er : ℕ`. It is printed as an
    ordinary one. (`data @0 D` has erased constructors, which the dump shows; one with no
    constructor is printed as an ordinary empty type.)

  KNOWN TO BREAK:
  - `emit` overflows its stack on `Set (HasLev.lev r)`, a level that is a field of a record value.
    Nothing was changed for it, and it has not been run again.

  What else Agda knows of a declaration and no dump shows, AnTT decides for itself.
  It makes these checks itself, and refuses what fails them, where Agda's were switched off:
  termination (`TERMINATING`), coverage (`NON_COVERING`), positivity (`NO_POSITIVITY_CHECK`),
  universes (`NO_UNIVERSE_CHECK`, `--type-in-type`, `--cumulativity`), a match that needs K.
  An equation that holds by a `REWRITE` rule is refused. An unsolved metavariable is a postulate, so a hole.
  A record that mentions itself, `coinductive` or `inductive`, is refused: AnTT's records are not recursive.
  `no-eta-equality`, `abstract` and `opaque` are not carried: AnTT has more equations there, none fewer.
- A call that stands SEVERAL TIMES in one clause's right-hand side is printed once, bound by AnTT's
  `let` at the top of that right-hand side, and each copy becomes the bound name with what
  followed the call there (a projection, further arguments) (`src/emit/share.rs`):
  `both x y = let r = spread … in plus (plus r.fst r.snd) (plus r.snd r.fst)`.
  (The converter brackets every projection's head, `(r).fst`. The examples on these pages leave such brackets out.)
  Agda's own term has the copies: where the source takes a call's result apart by a
  destructuring `let`, Agda puts the whole call in place of every use, and AnTT then elaborates
  the call once for each copy. What is bound: an application whose head is a name and no
  constructor's (AnTT cannot give a constructor's application a type without its data type's
  parameters; nor a name that the dumps do not know, printed between `‹ ›`), with an explicit
  argument, taken up to its first projection, that prints at 60 characters or more, stands at
  least twice, holds no placeholder `_` and no hole `?` (two of those spelled alike may be two
  different terms), and has in its text no word that is the name of a binder (a λ's, a Π's or a
  Σ's; a pattern such as `(a , p)` binds every name in it) on the way to any of its copies: so
  every name in it means at each copy what it means where the `let` stands, and the copies are
  one term. The words are cut as AnTT's lexer cuts names, so a field's, a module's and an
  argument label's name are words too (`{y = e}` under a `λ y.` keeps the call where it is: that
  loses sharing and nothing else). The one that saves most text is bound first, at most eight
  for one right-hand side; the `let`'s name (`r`, `r'`, …) is no word of the right-hand side's
  text, bound there or used, and no name part of an operator that the module declares or
  mentions (`_r_`: AnTT lets no variable be spelled so; an operator that only a hand override's
  import brings is not seen, and AnTT then refuses the binder loudly). Every other term binder
  the converter writes, its one binder `r` for a record pattern and a variable Agda itself
  called `r` among them, keeps off such parts the same way (not a hidden argument's label,
  which cannot be renamed, nor the `f`, `s` and `i` that the two generated constructors of a
  rewritten truncation bind; level parameters are named apart). AnTT's `let` is
  transparent to conversion, and a recursive call under it is still a structural call. Where it
  is done: in every clause the function printer writes, those of a where-helper and of a
  with-function included. Where it is not (the copies then stay as they are, which costs AnTT
  time and nothing else): a clause whose trailing patterns the converter moves to a λ on the
  right-hand side; a call that mentions what a λ, Π or Σ of the right-hand side binds, as in
  `f = λ x y → …` (the `let`s stand at the top of the right-hand side only, never under a
  binder); the fields of a copattern definition; a call whose head is a field of a variable
  (`g .fst a b`); and, inside a right-hand side, the cubical forms and text the emitter has
  already packed (an `elim`, a written-out `let`).
- The homogeneous path type has one spelling, `◌≡◌ {ℓ} {A = T} x y`, for Agda's `x ≡ y` and the
  library's `Path T x y` alike: the support module's `Path` and `◌≡◌` are separate definitions
  with one body (and `PathP` a third, the same type at a constant family), so two spellings of
  one type are different heads to AnTT's
  conversion, and where they meet beneath a shared head its same-head comparison fails and both
  sides are normalized in full — `rec→Gpd`'s `Q→≡` compared `isSet (… → Path H x y)` (how the
  library states `isGroupoid`) with `isSet (… → x ≡ y)` past the 10 M step limit, 19.5 k
  steps spelled alike. An override's signature line follows the same spelling (it must repeat the
  generated one), and the hand overrides' texts use it throughout; a `PathP` whose family is
  syntactically constant — how Agda stores an elaborated `≡`, e.g. the hidden type argument of
  an outer `≡` — prints the same way, a dependent one as `PathP`.
- Implicits are given by name at every use (`f {ℓ} {A = X} a`); `IsOne` arguments are dropped
  (`(o : IsOne φ) →` is `[ φ ] →`), and a partial element Agda writes as a λ or pattern λ over
  the proof (`λ { _ → u }`) is a system on the cofibration's faces, or the bare `u` when the
  cofibration is true (`extend i1 λ { _ → u }` → `extend' 1 u`), also when the function applied
  is a variable whose type is known; a system standing as an argument is parenthesized; `I` is
  `𝕀`, `i0/i1` are `0/1`, and an interval expression Agda stored unreduced at constants
  (`~ i0` under a substituted corner of a `Cube` type) is the endpoint it simplifies to.
- `primHComp u a` → `hcom 0 1 a [ faces ]` with the faces read off the lifted system's face
  clauses (`i0`/`i1` patterns at interval positions, conjunction over several); `primComp` →
  `com`; Core's `hfill`/`fill` by name → `hcom 0 i`/`com 0 i`; `primTransp (λ j → T) φ a` by
  the Cartesian idiom table (φ = i0 → `coe 0 1`; `T[i ∨ j]`, φ = i → `coe i 1`; `T[i ∧ j]`,
  φ = ~i → `coe 0 i`; `T[i ∧ ~j]`, φ = ~i → `coe i 0`; `T[i ∨ ~j]`, φ = i → `coe 1 i`; constant
  line → `coe x 1`/`coe 0 x`; φ = i1 → the argument itself, whatever the family; anything else
  a hole).
- `Σ A (λ x → B)` → `(x : A) × B` (nested binary, never flattened), `_,_` → tuples, `fst/snd` →
  `.0/.1`; records → nominal records, constructor applications → literals (an application short of its fields — `lift` passed
  as a function — is η-expanded over them: `λ lower. record { lower = lower }`), copattern clause
  groups → a record literal over a `where` block of per-field definitions (below); a
  record-constructor pattern binds one variable read through
  projections; a projection applied to a constructor term is its field (`fst (a , b)` is `a` —
  Agda keeps such redexes in stored types, AnTT cannot project a bare tuple literal). An
  argument of Σ type that Agda matches by constructor patterns INSIDE the pair
  (`c2t (base , base)`, `c2t (loop i , base)`) moves onto a helper taking the two components as
  separate arguments — `abbrev f-split : Γ → (a : A) → (b : B a) → Δ[(a , b)] → R[(a , b)]`, not `pub`,
  with the clauses, and `f γ x δ = f-split γ x.0 x.1 δ` — since AnTT binds a tuple
  pattern's components as variables and splits only whole arguments (Σ's η makes the two the
  same function; the Σ type is read off the signature, through definitions that unfold to it by
  one clause of variable or record patterns, such as `_×_` or `_→∙_`; nested pairs split again; tuple patterns whose leaves
  are all variables stay as they are; a function RECURSIVE through such a pattern is not yet
  handled — the helper's clauses would name `f`, declared after it; `antt report` counts the
  helper as a declaration of its own).
- Data types keep their parameters/indices, but a HIDDEN index is written as an explicit one, in the
  declaration and at every use (`data Same : ∀ {n} → Shape n → Shape n → Set` is
  `data Same : (n : ℕ) → …`, used `Same n s t`): this tool
  does not yet use AnTT's implicit indices; a `PathP`/`≡`-typed constructor is unfolded to
  `(i j : 𝕀) → D p̄ [ faces ]`, a face written through a path combinator whose clauses bind only
  variables (`cong η p j`) δ-unfolded to the closed boundary grammar's term (`η (p j)`; a face
  that unfolds to a reversed line or to an `hcomp` with definitions in its tubes is still outside
  the grammar); clauses on path constructors are ordinary clauses.
- A data type's PARAMETER that is not the same wherever the type occurs in its constructors' types
  (`all : (σ : S) → Fm (σ ∷ Γ) → Fm Γ` has `Fm` at `σ ∷ Γ`) is written as an INDEX,
  and so are the parameters after it, so that the type takes its arguments in Agda's order
  (`Emitter::uniform_pars`; `fixtures/slips`, `VariedParameter`).
  Agda allows that in a constructor's arguments; AnTT refuses it (`NotASignature`).
  `data Fm (Δ Γ : Ctx) : Set` is `data Fm (Δ : Ctx) : (Γ : Ctx) → Type 0`, and each constructor binds
  `{Γ : Ctx}` first.
  A use of a constructor has nothing written at these places, in a term or in a pattern: in the dump
  a term has only the placeholder `unknown` at each parameter's place and a pattern has nothing.
  AnTT is left to infer them.
  A hidden one is written at every use of the TYPE, like any hidden index (above).
  A LEVEL that varies makes no index: AnTT writes levels in front of the binders, and no level
  argument is printed inside the declaration (`fixtures/cubical-slips`, `VariedLevel`).
  The occurrence at the other level is a hole (above).
  A type is written so only if no level stands at or after the parameter that varies and it has none
  of the holes above. Otherwise all of Agda's parameters stay parameters ("A level makes no index",
  below).
  A function over such a type that calls itself through a function-valued field is printed by
  clauses, as over any indexed type.
  What AnTT still refuses of such a type:
  - AnTT has no large indices: the type of a parameter that becomes an index has to fit the data
    type's universe (`InvalidSignature`).
    A type parameter that stands after the one that varies goes with it,
    `data PS (n : ℕ) (A : Set) : Set`, and so that declaration is refused; so are perfect trees,
    `data T (A : Set) : Set` with `T (A × A) → T A`.
  - A level makes no index. So with a level after the parameter that varies,
    `data PF (n : ℕ) {ℓ} (A : Set ℓ) : Set (lsuc ℓ)`, all of Agda's parameters stay parameters, and
    AnTT refuses the type (`NotASignature`).
    They also stay for a type that has one of the holes above: a level that varies too,
    `d : Dn lzero (suc n) → Dn ℓ n`; a level as an index or in a constructor's arguments; a marked
    binder, also inside a parameter's or a field's type, `(f : .ℕ → ℕ)`; an erased constructor.
    Under `--erasure` Agda itself marks a constructor's parameters erased; the binder that each
    constructor has for the new index is an ordinary one all the same.
    A mark on an ARGUMENT is not looked at, and the argument is printed unless it is a proof of
    `IsOne`: with `Ir : .ℕ → Set`, `e : Ir n → G n` is no bar to `G`.
    `Ir` has a hole, so AnTT does not check `G`.
  - A match on `refl` between two constructors of the type, for injectivity or for an absurd
    `v0 ≡ v1 n x` (`IndexEquationNotSolved`, `MissingCases`): AnTT derives no NoConfusion for an
    indexed family. `cong` and `subst` over the type are admitted.
  - A constructor one of whose arguments is a pattern-matching λ over a type that has the parameter,
    `w0 (λ { (tg k) → k })` (`CannotInfer`): AnTT takes a parameter from the expected type before it
    reads a constructor's arguments, but solves a hidden field only after them.
  - A pattern-matching λ over the type one of whose cases gives a field to a function whose hidden
    argument is written, `(vs x) → cnt x` (`TypeMismatch`): the argument is written with the outer
    variable, which AnTT's `elim` has refined.
  - Where a constructor's binder for the index does not come out hidden, every use of the constructor
    has an argument too few (`ConstructorArity` in a pattern): under `--explicit-implicits`, where
    one of the constructor's own fields has the parameter's name, and where the parameter has no name,
    `data A (_ : ℕ)`.
  - A higher inductive type one of whose faces names an earlier constructor (`ImplicitRequired`).
  - A set- or groupoid-truncated type: `hub` and `spoke` end in the type without its index
    (`NotASignature`).
  - An equation that Agda has by `refl` because transport goes through a constructor of a type with
    parameters, `subst F p (fs x) ≡ fs (subst (F ∘ suc) p x)` (`BoundaryMismatch`). On closed terms
    transport computes.
  The passes that foresee how AnTT will make a match (`src/emit/unlift.rs`, `src/uncurry.rs`) still
  count such a parameter as a parameter. No shape is known in which that costs anything. Tried: closed,
  compound, stuck and repeated indices; `where` and `with` helpers; calls short of arguments; records
  taken apart.
- `inS`/`outS` are dropped (AnTT inserts them); `Sub A φ u` → `A [ φ ↦ u ]`; `Partial φ A` →
  `[ φ ] → A`.
- A variable of line type where a path is expected (or conversely) is η-expanded; a function
  into a path type takes its dimensions on the right of `=`.
- `Glue A {φ} [(r = 0) ↦ (T , e) [, (r = 1) ↦ (A , idEquiv A)]]` — the univalence shape, and
  only it — → `V r T A (toEquiv e)` with `toEquiv` reshaping Agda's equivalence (an `isEquiv`
  record whose contraction runs center-to-point) into the kernel's `Equiv` Σ (point-to-center,
  by `rev`) inline; `unglue`/`prim^unglue` there → `vproj`, `prim^glue` → `vin`. The `r = 1`
  face, when present, must be literally the base type with `idEquiv` (anything else would be a
  well-typed V meaning something else, so it is a hole): the face's Agda term must be an
  application of the library's `Cubical.Foundations.Equiv.Base.idEquiv` (as it stands, or as
  the second component of a literal pair), so that a definition with another qualified name
  that is merely called `idEquiv` does not pass, and the type must print like the base;
  with no `r = 1` face the translation
  realizes `Glue A i0 [] = A` on the nose, which Agda has only up to `unglue`. Every other
  cofibration: a hole.
- Overrides are keyed by the generated local name and must repeat the generated signature line
  (up to binder names and the space before a comma; where the generated signature has a translator hole `?`, the override
  supplies that part and must match the rest); an override whose signature line no longer
  matches the generated one is reported as stale and not applied (and `emit` fails), so a repair
  can never silently land on a different declaration after the roots change. A `data`
  declaration can be overridden whole the same way, keyed by its `data D … where` head line
  (its constructors are not part of the key: when the generated constructors change, retire the
  override by hand). A repair proves the generated STATEMENT; where Agda's term cannot be
  transcribed (a De Morgan cube Cartesian AnTT has no image of) it may be a different construction
  of the same type — for a proposition immaterial, for a definition with computational content
  (HITs.Join.Base's S³→joinS¹S¹ follows redtt's, agreeing with Agda's on base only) a fact its
  comment states and downstream repairs must live with — the rule: our types may have
  different judgmental behavior than the Agda types, but must have the same path
  space (propositionally). So, in order of preference: Agda's own term
  wherever AnTT admits it — an earlier different-argument override that keeps Agda's own
  downstream proofs from checking is retired for it (Foundations.GroupoidLaws' lUnit, rCancel,
  rCancel', assoc, cong-∙); Agda's term respelled (fillers, typed lets, η, a
  structural helper carrying some of Agda's own case-tree rows — Data.Int.Properties' min/max);
  a LABELED different filling of a cube of terms whose boundary the statement fixes; and, also
  LABELED, a term of Agda's exact statement that computes differently from Agda's — stuck where
  Agda's reduces, or reducing to a different normal form — provided it is propositionally equal
  to Agda's, the label saying what differs on which arguments and the one-line reason for the
  propositional equality (PropositionalTruncation's elim→Gpd group; Data.Unit's
  diagonal-unit was one until Prim's `Unit` became the record with η, which retired
  the port's Unit-η overrides — isPropUnit, ΠUnitIso, fiberUnitIso, A0□≅Unit and the rest — for
  Agda's own terms, leaving two that now compute as Agda's: diagonal-unit, an override only for
  the shape of its pattern λ, and RP0≃Unit, only for the absurd cases AnTT's `elim` wants
  written); for a TYPE-valued definition the label must say why its path space is Agda's up to
  equivalence. What stays out: an override whose STATEMENT is not the generated one. One sub-case: a genuinely different inhabitant of a non-propositional type at Agda's exact
  statement (another equivalence, another splitting — Homotopy.Loopspace's presplit /
  Split-splitting / Split-twisted∙), which is not "the same up to a path". Such
  overrides land, each opening with a line "LABEL: different equivalence, same statement" that
  says which component differs from Agda's and why Agda's own term does not type here (the computes-differently overrides keep their prose labels). The different-argument proof overrides already in the tree (their Agda terms
  still rejected here, each for a recorded reason) stand until those terms check. An override may also replace a
  declaration AnTT already admits, to choose among faithful translations the one downstream
  clause-defined maps compute on (Pushout.Base's Pushout→). Two things an override's text does
  beyond its declaration: a `-- drops: a b` line omits the generated declarations `a`, `b` of
  the module (helpers a replacement no longer uses, or what it declares itself in a `mutual` block — each is kept anyway while another generated
  declaration still uses it); and every other declaration of the module
  whose name the override spells — a whole token outside lines beginning with `--` and `use` lines, a mixfix
  name also by its longest part of two characters or more (so `◌∙◌` counts only
  spelled whole), a token followed by `=` never (labels, definition sites) — is emitted before
  it, so a repair may cite a support lemma Agda's own definition did not, unless that order would
  close a cycle with Agda's dependencies or an earlier override's, in which case Agda's order
  stands, the emitter says so, and the citation fails in scope. Constructor and field names and
  qualified `M.x` make no edge.
- Truncation-style HITs (`emit/trunc.rs`): a constructor of the shape
  `(x y : D p̄) (p q : x ≡ y) → p ≡ q` (AnTT's schema has no recursive path arguments) is
  generated as `hub : (f : Sp → D p̄) → D p̄` and `spoke : (s : Sp) (f : Sp → D p̄) (i : 𝕀) → D p̄
  [i = 0 ↦ hub f | i = 1 ↦ f s]` over the hand-written `Cubical/Core/HubSpoke.antt`'s circle, the
  original name becomes a definition (`squash₂ = hub_spoke→IsSet (D p̄) hub spoke`), and a function
  whose clauses matched it is emitted as one `elim` with infinitary hypotheses whose hub/spoke
  cases come from HubSpoke's discharge lemmas applied to the "family of sets" evidence read off
  the Agda clause (`Bset` or the `h` of `isOfHLevel→isOfHLevelDep 2 h`). One h-level up, a
  constructor of the shape `(x y : D p̄) (p q : x ≡ y) (r s : p ≡ q) → r ≡ s` gets the same two
  constructors over HubSpoke's 2-sphere `Sp²`, named `hub₃`/`spoke₃` (so that a module can hold
  both levels: SetTruncation.Properties imports `∥_∥₂`'s `hub`/`spoke` and declares `rec→Gpd`'s
  groupoid-truncated `H`), the definition `squash₃ = hub_spoke→IsGroupoid (D p̄) hub₃ spoke₃`
  (taking the type's parameters implicitly at either level, as Agda's constructor did: a use of the
  original name as a term carries none), and the `elim`'s cases from `gpd_hub`/`gpd_spoke` with the "family of groupoids" evidence read off the
  clause the same way (`Bgpd`, `isOfHLevel→isOfHLevelDep 3 h`). The shape is read THROUGH the
  h-level definitions — `isSet (D p̄)`, `isGroupoid (D p̄)` as the library writes module-local HITs,
  unfolded by `unfold_once` with `isProp` and `Path` (one-clause definitions over variables; a
  head that does not unfold so ends the reading) — for the data type's own parameters only and an
  unindexed type only; `isProp (D p̄)` (the propositional truncation, a recursive path constructor
  the schema has) and four or more pairs (2-groupoids) are left as written. The same one-`elim`
  form serves a recursive function over a type the LIBRARY defines with an infinitary
  constructor field (`∥ A ∥ n`'s `hub : (S₊ n → ∥ A ∥ n) → ∥ A ∥ n`): the `elim` expression
  names the field's induction hypothesis — `hub (f → fᴰ) ↦ …` — and a recursive call `rec₊ …
  (f x)` whose other arguments are the clause's own variables is written `fᴰ x` (any other
  self-call is left as written, for AnTT to refuse). AnTT's clause form resolves such a call
  itself, so the form is no longer needed; it is kept because dropping it would change the
  cubical port's committed modules.
  At an indexed family the ordinary clauses are printed instead, because that one-binder
  motive does not bind the indices, with the call as Agda has it:
  `size (lam h) = suc (size (h zero))`.
- One more self-call in that one-`elim` form is not left as written: a call through the field that gives an argument AFTER the matched one something other than the clause's own variable (an accumulator).
  The motive then takes the later arguments too, each case binds them, and the call is the field's hypothesis applied to them.
  AnTT checks an `elim` against a type and never infers it, so the whole `elim` stands under a `let` that states its type: `depth x acc = let r : ℕ → ℕ = elim x as (λ t. ℕ → ℕ) [ leaf ↦ λ acc. acc | node (f → fᴰ) ↦ λ acc. fᴰ zero (suc acc) ] in r acc` (`LaterArg` in `fixtures/slips`).
  AnTT refuses such a call when it is left as written (NotStructural).
- Copattern definitions become a record literal over a `where` block, one `self-f` per field, so
  that Agda's projections of the definition itself inside later fields resolve: `R.f (g x̄)` — an
  earlier field at the left-hand side's own arguments, compared as printed, level arguments
  apart — is the name `self-f`. Any other projection of `g` that one of its own clauses defines
  outright is that clause's right-hand side, as Agda reduces it inside the types it infers
  (`g x̄ .h y` by `g x̄ .h y = t` for the clause's own or a later field `h`; `g x' .inv` at other
  arguments `x'`), because a where-bound field cannot refer to itself, to a field not yet bound,
  or to the whole definition without it being recursion (`Emitter::reduce_own_redexes`, which
  never reduces where Agda would not). Then each field is rendered through the ordinary function
  path — `self-f : T` with T the record's field type at this instance, then the field's own clauses with the common prefix and the projection left
  unprinted — so a field may split on constructors (`Iso.inv e (inl x) = …`), be absurd
  (`Iso.inv e ()` ↦ `self-inv x = elim x [ ]`), or bind its own arguments, exactly as a top-level
  definition may (one clause binding only variables or pairs stays a λ); interval-valued
  helpers are inlined (AnTT has no 𝕀-valued functions); Agda's absurd clauses become
  `… e … = elim e [ ]` — or, when the absurd pattern's type is a record around an empty type
  (`⊥* = Lift ⊥`, also through definitions by constructor clauses such as `Bool→Type* false`,
  and through a later field over an earlier one such as `Fin zero = Σ ℕ (λ m → m <ᵗ zero)`,
  whose second field's type is ⊥ whatever the first is), `elim e.lower [ ]`: Agda's
  emptiness check η-expands records, AnTT's wants the scrutinee itself at a constructor-less
  data type. (An absurd clause may also be Agda's own: its coverage checker records '()' cases
  the source never writes, e.g. `snd (injectSuc {zero} ())`.) Absurd clauses are padded with
  variables, or cut (trailing variable and dot patterns only), to the number of arguments that
  the clauses with bodies print; where a function has ONLY absurd clauses, the shorter ones
  are padded to the longest and none is cut (`T-not true () ; T-not false _ ()` over a result
  type `¬ T a` that is a function type print three patterns each: AnTT wants every clause of
  a function to take the same arguments). A copattern case ALL of whose
  clauses are absurd after the projection
  (`fst isContr⊥→A ()`, `equiv (inl a) (inr b) .equiv-proof ()`) is one record whose every
  field is such an elimination, and a prefix case Agda's coverage left to an absurd clause of
  one field (`snd (injectSuc {zero} ())`, the other fields' live clauses binding `(x , p)`
  there) gives that field the elimination of what the live left-hand side binds at the empty
  component (`elim p [ ]`). AnTT checks such a field's boundary like any clause's, so under a
  path abstraction (`snd isContr⊥→A f i ()`, the dimension a clause pattern beside the `()`)
  an empty elimination at `A` would be asked for the path's endpoints on the faces of `i` — an
  η-law of maps out of ⊥ that neither system has as a rule and Agda never needs (an absurd
  clause has no body to check) — so such a field takes the elimination at the PATH type under
  its later binders instead and applies it to the dimension,
  `self-1 f i x = let p : ◌≡◌ {A = A} (self-0 x) (f x) = elim x [ ] in p i`, whose endpoint
  rule meets the boundary (decl.rs `absurd_field_at_path`: one dimension among the field's
  patterns, the others variables; the path type is the field's type opened at them; an
  elimination with no cases checks against any type, so AnTT still asks only that `x`'s type be
  empty); Agda's unit pattern `tt` is written `_` — Prim's `Unit` is,
  like Agda's `⊤`, a record with no fields and η, so the pattern binds and splits nothing and counts as
  irrefutable wherever the emitter asks (a one-clause pattern λ over it is a plain λ); a syntactically constant line and `refl … r` reduce to the point before
  reaching a filler, and a constant line at a plain dimension is its point (no `(λ i'. x) i`);
  Prelude's double composite and its filler at a syntactically constant FIRST line —
  `_∙∙_∙∙_ refl q r`, `doubleCompPath-filler refl q r`, which is what `q ∙ r` and
  `compPath-filler q r` ARE by Prelude's definitions, and which Agda uses as such because its
  `refl (~ k)` tube reduces to the point — are printed folded, as `◌∙◌ q r` / `compPath-filler q r`
  (the generated `◌∙∙◌∙∙◌` renders that tube for a variable line, `rev (λ k'. p k') k`, a stuck
  composite at a constant line: no regularity), and inside `_∙_` / `compPath-filler` themselves
  the double form is δ-unfolded instead, so their generated bodies are Agda's normal forms at refl
  (term.rs `fold_refl_composite`; it makes e.g. GroupoidLaws' `doubleCompPath-elim`'s Agda term
  well-typed here, but a generic `∙∙`-lemma instantiated at refl INSIDE AnTT is not folded, so a
  hand override generic in such a loop states its refl instance separately — Pushout.Properties'
  `lem₁-T₀` — and a declaration whose statement Agda spelled with a literal `refl ∙∙ …` while its
  body reaches the double form through such a generic definition can go from admitted to rejected
  under this rule: none in the 90 modules, residue diffed by name; a new residue row of
  that shape is where to look);
  the fillers `rev`/`meet`/`join` get their type argument `{A = T}` when the line's type is known
  and does not depend on the dimension — a variable of known type or a definition applied at
  or past its last binder (unless `T` would print a placeholder or a hole; a partial or subtype
  codomain is read through to its underlying type), or a data constructor (its type taken from the emitter's "expected
  type" — the enclosing `hcomp`'s or `hfill`'s type argument when the constructor line is one
  of its tubes or its cap, `inS`'s type argument for its element, a clause's result type under
  its patterns at its right-hand side, and, inside a constructor standing at a known type, each
  field's declared type under that type's parameters, so that `merid (inl a) (~ i)` at a clause's
  right-hand side and the `inl a` inside it both have their types —
  and otherwise, for an unindexed type, its parameters printed as `_` for AnTT to solve; a
  constructor with several dimensions applied at an interval expression short of its LAST —
  `rec→Gpd`'s `sym (δ a b p)`, Agda's `λ i → δ a b p (~ i)` on a two-dimensional `δ` — is a
  line whose points are themselves lines, so its filler is typed by the constructor's own
  declared type past that dimension, the path type of the later dimensions with the
  constructor's faces there as endpoints, `rev {A = PathP (λ i'. H _ _ _) (η a) (η b)} (λ k. δ a b p k) i`,
  read off the declaration's literal `PathP`/`≡` nesting exactly as the data declaration's
  extension type is — never the data type, at which a composition would not hold those
  endpoints and against which AnTT does not check the η-short `δ a b p k`; when that path type
  mentions the abstracted dimension the line is dependent and takes `rev_p` over the family, as a
  variable's line does; and a DEFINITION applied at an interval expression on which its result type
  depends (no later binder's own type may) — `ua-gluePt e (~ j) y` with
  `ua-gluePt : … (i : I) → A → ua e i` — takes the later arguments inside the line so that the
  dependent filler acts at the whole application's type, `rev_p (λ k. ua e k) (λ k. ua-gluePt e k y) j`,
  binders Agda η-contracted away being bound afresh around it). Left implicit, AnTT solves `A`, but the solved
  metavariable and its inlined solution meet in the clause compiler's confirmation as differently
  spelled spines and send conversion into full normalization (S1.Base's `intLoop-hom`: 5.8 M
  elaboration steps without, 53 k with); inline pattern lambdas become λs with tuple binders or a one-position `elim` (`λ x̄. elim [ … ]`, AnTT's λ form, where the position is the last; a clause with
  extra trailing variable patterns — a HIT's path case binding the dimension its type opens,
  `(push a i) j → …` — moves them into λs on its right-hand side; a copattern λ, `λ where .fst → … ; .snd x
  → …`, becomes the record or pair it builds), and one
  applied to arguments that are not plain names binds those by an untyped `let` first when they
  are applications of variables or definitions (AnTT does not infer a λ in head position;
  constructor and λ arguments keep the applied-λ shape, which AnTT refuses); such a λ of the
  several-clause (eliminator) kind whose type the emitter knows, inside a function
  declaration, becomes a private definition printed ahead of the declaration (`abbrev f-λ₀
  {ℓ} : (p : T) → … → E`, with no `pub`, over the levels and variables it mentions — the shape Agda itself
  gives it), shared by textually identical λs and kept when used twice, a use inside another
  such definition's signature counting, because AnTT would otherwise elaborate and kernel-check
  the whole lowered eliminator at every copy (`elimFin`: 2.3 M elaboration steps with its
  `funExt` endpoints inline, 0.8 M folded); a λ used once, of unknown type, with only absurd
  clauses, in a data or record declaration, or under a face stays inline (`emit/fold.rs`, which
  says how occurrences are matched); two imports spelled alike are referred to qualified (a qualified data type's constructors
  are still imported by name — a constructor is qualified only for its own clash), and so is an
  imported definition spelled like a name part of an operator that the module declares or
  mentions (`PartName.then` beside `if_then_else_`: AnTT reads a bare `then` there as the part; a
  data constructor so spelled is qualified too, in patterns as in terms); a projection
  of a pair or record literal the emitter builds itself is its component.
- Qualified names. A name of another module that is written qualified goes through that module's
  alias: `use lib.Dir.Inner as Dir⋅Inner`, a line of its own above the module's first group, and then
  `Dir⋅Inner.pick`. AnTT's `use lib.Dir.Inner` would bring the last part alone, `Inner`, and a module has
  one thing under one name: two modules `….Base` would clash, and so would `Inner` and
  anything else of that spelling. The alias is the module's path under the library's name
  with `⋅` (U+22C5) for each dot, which is not AnTT's dot (a module of one
  part has the mark at its end, `Shelf⋅`): it is unique, and it does not depend on what else the file brings
  in. `prune` reads such lines. AnTT allows one name for a module in a file, so a qualified name inside a
  hand-written override's text must be written through the same alias by its author, with that `use` line.
- Who can name what. Every declaration that stands for one of Agda's is `pub`, and so is every field of a
  record; a helper that the converter makes up (`f-split`, `f-λ₀`, `f-pointwise`) is not. Every module but `Defs` (below) is
  `pub mod` in its parent. Agda's own `private` is not in the dumps.
- What unfolds. In AnTT a definition is abstract unless it says otherwise; in Agda every definition is transparent. So every
  definition that the converter writes, its own helpers too, is marked `abbrev` (`abbrev pub f : T`), which unfolds
  everywhere. It writes no `unfolding` line and no `unfoldable`. A hand-written override is spliced with the marks that it has.
  The checked-in `port/cubical` is marked otherwise: it was rewritten as a library is (`unfolding` lines, `unfoldable` marks and
  fixities), and since then its files are the source. So a regeneration writes a tree of its own beside it.
- The tree of modules (`tree.rs`). AnTT takes a file for a module because its parent's header says `mod B`, up to
  the library's root, `src/Lib.antt`. `emit`, `port` and each round of `prune` write those lines anew from the files that stand under
  the output folder, the hand-written ones too: after the last `use` line of a module that has children,
  and in a file of their own where Agda has a folder and no module (`Cubical.antt`). Such a file goes with its last child.
- Named modules (`src/emit/modules.rs`; `fixtures/modules`). A named module `S` at the top of a file `F`, a record's too, is an AnTT
  module if it has three declarations or more in the dumps, or a folder under `overrides/`. Its names are short inside it and `S.x` elsewhere; constructors stay bare.
  If nothing else in the file needs it, and it is no record's, it is `F.S` and uses `F`. Otherwise it is `F.Defs.S`, what it needs of the file moves to the
  private module `F.Defs`, and `F` passes both on: of a module and its child only one can use the other.
  It keeps the names `S-x` in `F` if it is smaller, if its name is reserved or cannot be a file's, or for a reason that
  `emit-summary.txt` gives. A module that is called like its file is the file, and its names have no prefix.
  Where `S`, or one of a module's own names, is hidden by something nearer, the whole path is written, `package.L.F.S.x`.
- The hyphen is the converter's own separator: it writes one for every other `.` of a name
  (`M-x` for `x` of a small or nested named module `M`), and the names it invents for the helper
  definitions that it makes have one (`f-λ₀`, `f-split`, `f-pointwise`, `self-f`).
  A term or dimension binder made from an Agda variable's name never holds one inside: there it is
  written `_` (`f_λ₀` for a variable `f-λ₀`), so no such binder can be spelled
  like a helper (a level variable keeps its hyphens; AnTT has levels in a namespace of their
  own).
  All these names, and the names `self-f` that the where block of a copattern definition gives
  its fields' values, are chosen by `Emitter::invent` and `invent_family` (`src/emit/mod.rs`), which ask one
  question (`Emitter::taken`). They take the first candidate that nothing else is spelled like: not
  one of the module's own names, not a helper made for a declaration emitted so far, not a
  definition in the dumps
  given to the run, whatever module declares it (an import of that spelling is written
  unqualified and would be read as the invented name), and not a name invented so far for
  the declaration at hand. So the helper is `h-λ₁` where a submodule `h` of another module
  declares `λ₀`, and `g-split'` or `f-pointwise'` likewise; and the where block's word is
  `self'` beside a definition spelled `self-f`. Where the definition is itself called `self`
  and has a field `λ₀`, whichever of the block and the helper is made second steps aside: the
  block's word is primed, or the helper takes the next number. When the
  helpers of folded λs are renumbered, the new names are asked for in the same way, and a
  name that the declaration's text already uses for something else is skipped too.
  So a helper's subscript or prime can depend on which roots are converted together.
- Agda lifts a clause's `where` helpers, and the function it makes for a `with`, to top-level functions over the clause's variables.
  They are emitted so: top-level definitions before the function they belong to (their PARENT), under their own local names, joined by hyphens through any named where-module.
  AnTT has no recursion through a helper: a function's recursive calls stand in its own clauses, and inside a `where` block the function is not in scope.
  `src/passed.rs`, a pass over the dump's terms before emission, takes a helper's calls of its parent out of it, in one of three ways.
  *A plain `with` is matched in the clause.*
  Where the with-clauses only match the one value, by constructors over variables, at a type that does not mention it, and the with-function is called once, from the parent's clause or from a case of such a match, the call becomes the match: `countZ acc (x ∷ xs) = (let e = isZero x in (elim e [ true ↦ countZ (suc acc) xs | false ↦ countZ acc xs ]))`.
  The with-function is gone, and the calls stand in the clause itself, each in its case.
  *A helper that only names a call* (`ih = f n`) is gone too: the call is written wherever the name stood.
  *Any other helper's calls are made in the parent's clause and passed to it*:
  `weigh (link c e) a = with-238 c a (λ x. weigh c x) … (even? a)` beside `with-238 c a rec e k refl true = plus (dbl k) (rec (suc a))`.
  The call's text stays as Agda has it.
  The variables in it that the helper binds itself are abstracted, each with the type that the helper's clause declares for it; the helper gets one more argument, `rec` (`rec1`, `rec2`, … where there are several), with the call's type written out, and says `rec v̄` where the call stood.
  The new arguments stand after the arguments that every clause of the helper binds by plain variables and every mention of it supplies; the supplied call has the mention's own arguments in their places.
  Every mention of the helper is completed, also one in the type of another function (a lemma's with-function).
  A call supplied inside ANOTHER helper is passed on in the same way, whole, so the helpers are done callee first and every call ends in a clause of the parent.
  A call in a helper's TYPE is taken out likewise, so that the type is stated of the argument (`typed : mid ≡ mid` with `mid = go f n` becomes `typed : … → (rec : ℕ) → rec ≡ rec`).
  A FIELD of the parent that the parent's own clause gives, `f ā .fst` with `f x̄ .fst = e`, is first replaced by what it is defined to be: a definition by copatterns names its earlier fields so in a later field's helper, whose type may hold only because the field computes.
  Of any other field of a call the field is what is passed, not the whole record.
  Equal calls share one argument.
  *Evaluation.* A call passed as it stands can be made whichever clause of the helper is taken.
  Measured on hand-written AnTT text (`antt report`'s steps for the equation): with `countZ acc (x ∷ xs) = with-68 acc x xs (countZ (suc acc) xs) (countZ acc xs) (isZero x)`, checking that `countZ zero xs` is its value took 1,452, 20,716 and 327,980 steps for lists of 8, 12 and 16; with one function `λ a. countZ a xs` passed, 213, 295 and 377; matched in the clause, 201, 279 and 357.
  That is with the list written out in constructors. Where the data comes through top-level names, whose unfolding AnTT puts off (`cz zero (zs n4)` with `n4 = suc n3`, …), a function of the first form took 310, 466 and 569, and 1,522, 20,798 and 328,074 with the same numerals written out.
  So where a helper's calls differ at an argument place, the passed call is made GENERAL there and the helper supplies the argument, if AnTT can take the place for general: no clause of the parent matches on it, and no later argument's type mentions it.
  Calls that differ only at a place that the parent matches on are still passed as they stand.
  *The pass checks itself*: with each call put back for its argument, the helper's type and every clause's body must read as they did, or the group is holes.
  That covers what is passed; the arguments filled in where a helper is mentioned, and a match written in the clause, are covered by the fixtures' equations alone (`fixtures/passed` is written so that exchanging two variables of one type changes a value; its README has the controls).
  As designed the rewrite is β-expansion, which changes no value; whether a supplied call is structural is AnTT's to say.
  *Where it cannot*, the whole group is left as it was, the emitter prints it as holes ("part of a mutually recursive group: …") and `emit-summary.txt` has the reason:
  a call mentions a variable that a λ around it binds, for which the dump has no type, and neither is the variable simply one of the call's arguments nor does the λ stand where its type can be read off (at the head of a clause's body, or as an argument of a definition or a variable whose type, as written, shows that argument; for an argument of a field or of a function that Agda treats like one, `lemma a .snd (λ x → …)`, whose record type's parameters Agda leaves out, they are read off the type of what the field is taken of, unless that is itself a call of the function);
  a variable to abstract is a universe level, an interval variable or a cubical primitive's proof, or the dump lacks its type;
  the call stands inside a pattern-matching λ, or passes more arguments than the parent's type shows once one-clause names in it are unfolded;
  the call has one of the helper's own variables, as it stands, at a place that the parent matches on (a with-clause that matches on the recursive field and calls the parent on a part of it: at the place that the recursion goes down on, AnTT refuses a λ's variable). A place that the parent matches on only by absurd patterns does not count: such a pattern is printed as a variable, and AnTT takes the call (`fixtures/passed`, `AbsurdPlace`) unless the recursion goes down on that very place, so that the helper makes the match: there the call is written out and AnTT refuses it (`NotStructural`), as it does where the parent has only variables at the place. Under `--allow-holes`, what depends on such a function was checked against the hole's signature and then is not. `r1 false () ; r1 true v = go v where go (vs v') = … r1 true v'` has the shape; we know of no library that does. At other matched places AnTT may take one too (`docs/elaborator/matches/` §11); the converter still declines there, since it does not know which place the recursion goes down on;
  one of a helper's first arguments, those before the new ones, has the parent in its type;
  a helper that would get an argument calls itself, or helpers call each other in a circle.
  The helpers are told by their names (`M._.g`, `with-N`; `src/lifted.rs`) and by who mentions them: a where-helper is private to its clause, so a function of such a name that anything outside the group mentions is a public definition of an anonymous module, and is left alone.
  A group of which a member has a hand-written override is left as it is, since the override was written against the signatures as they are.
  Functions that call each other and are no helpers stay holes, or, where only one of them is mentioned from outside, are taken for a function and its helper, which AnTT may refuse: the converter emits no `mutual` function block.
  A with-function (`f x̄ with e`) is lifted over the clause's variables in an order of Agda's own: those the matched values need, then the matched values, then the rest.
  One that calls its parent back is first given the clause's order, the matched values last, and its clauses the parent clause's names for its variables (`src/withs.rs`), so that the clause's variables are among the arguments that the pass above leaves alone.
  A with-clause may match on a variable of the parent's clause (`f zero y | w = …`), or its match on the matched value may determine one (`… | same refl`, where `refl : i ≡ n`).
  Such a with-function has that variable, and every variable of the clause whose type mentions it, after the others and before the matched values (`src/withs.rs`, `stays_own`).
  Where one of those is a recursive FIELD of the clause's constructor, because a with-clause matches on, or its match determines, a variable that the field's type mentions, its call of the parent on that copy is moved by an older pass, which makes whole argument places general (`src/lift.rs`, run between the two): `with-96 … (rec1 : ℕ → ℕ) … (yes n refl) = plus n (rec1 (suc k))` beside `size … (via {e = e} H1 H2) k = with-96 … (λ x. size … H1 x) …`.
  There an argument place that the type of the copy, or of another argument passed on, fixes (an index of the field's type) is read off that DECLARED type, not off what the with-clause writes there, which the match has refined: where `refl : e ≡ a` has made `e` and `a` one, Agda writes either.
  `emit-summary.txt` says why that pass left a call alone; `src/passed.rs` then meets it.
  A `with` nested in a with-clause makes a second function, lifted over the OUTER with-function's clause and called from that clause alone; `src/withs.rs` handles the outer function first (`callers_first`) and then arranges the inner one against the outer one's clause.
  `emit-summary.txt` names the with-functions that were re-ordered, those that were only renamed, those that have some of their clause's variables as arguments of their own (with the variables), those whose calls on a copy of a recursive field were moved into the clause (`src/lift.rs`), those that `src/withs.rs` itself could only half convert (they stay holes), and each one that was left as Agda has it, with the reason.
  One that matches a data constructor inside a declared record's pattern (`… | u , p , refl`) is then given that record's fields as separate arguments, and its calls the projections, so that its clause is an ordinary one (`src/uncurry.rs`).
  So is a lifted where-helper with such a clause (`entry ._ ._ (x , y , refl , refl) = …`) that nothing outside its own clause's where block uses: its type begins with the clause's variables, every clause of it binds them by plain variables, and every mention of it in the dumps at hand is a call on those variables from that clause, from itself or from another helper of that clause (a helper in a NAMED where module, which other files can name, a helper of a clause that binds no variable, where only the name would be left to go by, and any other function keep their argument lists, as the next sentence says).
  Any other function with such a clause keeps its argument list, since other files may call it, and a COPY of it is taken apart instead: the copy (`g-split`, a declaration before `g`) gets the function's clauses and the record's fields as separate arguments, and the function is left one clause that calls the copy with the projections: `pick m x2 x3 = pick-split m x2.fst x2.snd x3` beside `pick-split m _ refl k = plus m k`.
  That is done only where every clause has the record's pattern at that argument, so that the copy is the whole function and the new clause matches nothing, and not where the function calls itself, directly or through a function it mentions (AnTT cannot define it and its copy through each other); otherwise the clause stays a hole with the reason.
  In a copy a dot pattern inside the record's pattern is allowed: once taken apart the component is the copy's own argument, where the dot is an ordinary blank that the match which determines it fills, and the pass goes on only where it can tell that AnTT will take that match (the reasons below). A with-function or a private helper with such a dot is still left alone, though the same would hold for it.
  Where the record's pattern stands directly UNDER a data constructor's pattern that is the function's own argument (`both m (inl (n , refl))`), the function keeps its argument list and is left one clause for each constructor of that data type, `both m (inl w1) = both-inl m w1.fst w1.snd`, and each constructor gets a new function with the function's clauses for it and the constructor's arguments in place of the argument (`both-inl m _ refl = m`); those that then have a record's pattern as an argument of their own are taken apart as a copy is, and one that has the pattern under a constructor's pattern again (a sum in a sum) is treated the same way in its turn.
  The function's case distinction now STARTS at that argument, which need not be where Agda's starts (Agda splits on the arguments from left to right as the clauses' patterns ask): its values on closed arguments are the same, but a lemma that Agda proves by `refl` about it at an argument that is a variable may need a case split on that variable in AnTT, and AnTT then refuses the lemma with an error of its own (the other way round, AnTT may compute where Agda is stuck).
  That is done only where the argument's type is a data type without indices (itself or under a one-clause name) whose constructors all build it, every clause has one of its constructors there (a clause with a variable there is not spread over the constructors, so such a function is left as it is), every constructor has a clause, all clauses bind the same number of arguments, no more than the type has binders, the type has no pattern-matching λ after the argument, and not where the function calls itself, directly or through a function it mentions. All or nothing over the function and its new functions: a refusal for one of them restores everything and the line in `emit-summary.txt` names the new function it came from.
  A function whose record pattern stands two or more constructors deep in every clause that has it (`f (inl (inl (n , refl)))` with nothing directly under the outer `inl` or `inr`) is not reached at all: it stays a hole with the emitter's own text and no line of this pass.
  A where-helper whose clause has a dot pattern at one of its clause's variables (the `refl` inside the pair causes such a dot) is not recognized as a helper and is treated the same way: the AnTT text it gets is right, but `emit-summary.txt` describes it as a function that other files may call.
  A copy can still end as a hole for a reason of the emitter's (a declared record of variables inside the pair, say): `emit-summary.txt` then lists the copy as a hole, and the function, which only calls it, is left unchecked by AnTT.
  A function taken apart keeps its new argument list also where it ends as a hole for another reason (`emit-summary.txt` names it), so an override file written for its old signature goes stale, which `emit` reports.
  A definition of an anonymous `module _ (…) where` section looks the same in a dump; where the dumps at hand hold no use of it from elsewhere it is taken for a helper, and a file converted in another run that calls it gets a type error from AnTT, not another meaning.
  The record may stand in the type under a one-clause name for it (`A × B = Σ A (λ _ → B)`), which is read through.
  AnTT checks the rewritten calls against its own copy of that name: where the copy is a hole, or an override that computes otherwise, a caller's projection is a type error ("ExpectedRecord").
  `emit-summary.txt` names each function taken apart, and each candidate left alone (its clause stays a hole), with the reason.
  The commonest reasons are that a call hands the function over without the record, that another match determines a component of the record (a dot pattern inside its pattern), and that agda2antt cannot tell that AnTT will accept the match made there (by solving the matched constructor's index equations).
  For an equality it can tell where one side is a variable bound before the record that occurs once and not in the equality's other parameters; on the equality's parameter side that variable must also be one of the function's own arguments, not a variable of the clause it is a helper of, and the other side must not mention it.
  For a family with several constructors (`y' ∈ (y ∷ ys)` matched by `here` and `there`) it asks two things. Each constructor that a clause matches must have declared indices that meet the actual ones as the same constructors down to such variables. Each constructor that no clause matches must be impossible for AnTT, which takes the index equations in order: its declared indices must come to a clash with the actual ones (another constructor, at the top or under the same constructors) before any equation that the pass does not follow (a variable, a term that computes, a field for the second time; but a variable that may be instantiated and occurs once over all the indices takes the declared term, as in AnTT). AnTT solves some of those; where it cannot, it asks for a clause and never finds a later clash. Beside an absurd pattern every constructor must be so refuted (`()` at `y ∈ []`).
  Where the component's type is a name that computes (a one-clause name, or a function by clauses at arguments written as constructors) it looks through it, at each clause's own patterns (below): `()` at `T b` in the clause that has `false` at `b` is `()` at `T false`, which computes to an empty type (the absurd clause is printed `… = elim x [ ]` and AnTT checks it at the clause's leaf, where all of the clause's patterns have been distinguished), and `tt` at `T b` in the clause that has `true` there is `tt` at `⊤`.
  All of this is asked CASE BY CASE, not of the type as the function's type writes it. AnTT takes clauses only as an exact case tree (of the clauses that reach one case, every one has a constructor at the argument split there, or none has), and the emitter writes Agda's first-match clauses out as Agda's coverage checker splits them: at the leftmost argument where the first clause still in play has a constructor, each clause in play with a variable there is written out for every constructor of that argument's type. So AnTT meets the match inside the pair with the earlier arguments at the forms that case gave them, beside exactly the clauses in play there, and the pass walks the same tree (`matches_solvable`).
  Where the walk comes to the component, it reads the component's type with the case's forms in place of the earlier arguments (a variable of such a form may be instantiated once, like a variable of the type; a dot inside it, which AnTT sees as a blank, too, unless the clause matches at another indexed or computed type, which may have solved it; a record's own pattern there refines nothing), unfolds it, and asks what is said above about the patterns of the clauses in play. Once the walk has split an argument of an indexed or computed type, what that type's indices mention may have been solved by that match: the forms at those arguments are read as fixed from then on, and a variable of the type there may not be instantiated (for such an argument after the component, every earlier argument counts). A clause that comes first in a case with an absurd pattern at the component is asked there alone; if the function, taken apart, has no constructor's pattern at all, AnTT gets one clause with an `elim` expression, in which the function's own variables cannot be instantiated, and none is.
  So `fin zero (() , k)` at `Fin n` is asked at `Fin zero`, where both constructors clash; `gapA (suc m) false (k , ())` at `R1 a b` with `q1 : R1 (dbl n) true` is asked at `R1 (suc m) false`, where `dbl n` against `suc m` is not followed, and stays a hole (taken apart, AnTT refuses it for a missing case); `tf true (n , tt) k` at `T b` is asked at `T true`, a data type; and two clauses that a LATER argument tells apart are not in play together (`laterA`).
  The emitter writes clauses out only at an argument whose type is a data type without indices (or a record, whose one constructor it puts in) and where no clause in play has a dot or a literal (`emit/cover.rs` has the exact rule: it looks through one-clause names where the walk looks through any name that computes, so at an argument whose type is plain only after such a computation the walk may count on a writing-out that does not happen, and AnTT then refuses the clauses as no exact split; no probe shows it), and it is all or nothing: where it cannot, every clause reaches AnTT as it is, and the walk goes on in AnTT's own order (the leftmost argument where EVERY clause in play has a constructor). Where the first clause in play then has constructors left and no argument can be split, AnTT would refuse the clauses as no exact split, and the function is left alone (`mixed true (n , tt)` beside `mixed b (n , x)` at `T b`, and `around`, in `fixtures/uncurry-left-alone`). More than 64 cases, or an argument whose constructors cannot be listed, is a refusal too.
  An inline pattern λ applied to constructor-headed arguments on which one of its
  clauses matches syntactically is ι-reduced (Agda's own reduction; AnTT does not infer a λ in
  head position), one applied at a RECORD pattern (`λ { (q , α) → t } x`) is reduced through
  the argument's projections (`t[q := x.0, α := x.1]`), which is Agda's own record-pattern
  translation for records with η — nearly all of the library's, ⊤ included; for the few no-η
  records Agda would not take the step, but AnTT's records all have η, so the reduct still
  means what the applied λ means there — and one with only absurd clauses becomes
  `λ x. elim x [ ]`.
- A function into a path between functions whose clauses bind the path's dimension and then
  split an argument (`suspFunComp f g i north = …`, Agda's pointwise funExt by pattern
  matching) becomes a private pointwise helper, `f-pointwise : Γ → (y : D) → PathP (λ i. E y)
  (u y) (v y)`, whose clauses are f's with the dimension moved last (so it lands on the right of
  each case, where AnTT checks the case's boundary), and `f x̄ = λ i y. f-pointwise x̄ y i`;
  the helper's universe level is read off E's syntax (decl.rs level_of), and f's own calls
  past the dimension are redirected to the helper.
- Agda reads clauses first-match; AnTT wants an exact case tree (every clause at a split
  column has a constructor there) and one left-hand-side shape before a copattern definition's
  projection. `emit/cover.rs` rewrites the one into the other as the leaves of Agda's own
  case tree: where the first clause (for copatterns, any clause) has a constructor and another
  a variable, the variable clause is specialized to each constructor of the column's data type
  (plain data types and records only — no indices, no path constructors), clauses that can no
  longer match are dropped, and a copattern definition whose prefix cases then differ becomes
  one record (or one ordinary clause, when the source gives that case whole) per case
  (`truncIdempotentIso zero hA = … ; Iso.fun (truncIdempotentIso (suc n) hA) = …`). The
  split order follows Agda's coverage checker (the first clause's leftmost constructor column),
  so an ordinary function should compute as it does in Agda; a copattern one computes a field
  only once the prefix is a constructor, where Agda, splitting on the projection first, computes
  it at a neutral prefix too.
- Arguments Agda leaves out of calls (`src/params.rs`).
  Agda may treat a function as projection-like and then drops the arguments before its record, data or postulated-type argument from every call; reflection shows `unknown`, which prints as `_`.
  A pass over the decoded dump writes them back from the type of the argument that follows, where the dump has it: a bare variable's binder type or a closed definition's declared type.
  It runs before the copies pass and again after it.
  It cannot give back what is in no term of the dump: a function called on ANOTHER module's copy of its record keeps `_`, and AnTT reports "was not determined" where nothing else in the call fixes it.
  `emit-summary.txt` counts the calls it filled and those it left (record fields, which are printed as projections, are not counted).
- What Agda's internal terms no longer say: a record value rebuilt at other parameters.
  Agda η-contracts a record with η where a value is rebuilt from all its projections: for `down : ∀ {l l'} → Lift (l ⊔ l') Bool → Lift l Bool`, `down b = lift (lower b)`, the clause that reflection shows has the bare variable `b` as its body, because Agda's constructors carry no parameters and internally that is the same term at another level.
  The converter prints what it is given (`down b = b`), and AnTT, whose `Lift` carries its level, refuses it with a `TypeMismatch` between `Lift {0, l} Bool` and `Lift {0, l ⊔ l'} Bool`.
  Seeing the change of parameter needs the type of the contracted subterm, which the converter does not compute, so it can neither translate such a term faithfully in general nor recognize it to leave a hole: it stays a refusal of AnTT's, seen so far for `Lift` and its level only.
  The cure is in the Agda source, at the place where the parameter changes: a record of its own declared `no-eta-equality`, which Agda does not contract (the converter then prints `record { lower' = b.lower' }`, and AnTT admits it), or anything else that keeps the constructor's argument from being the projection itself, such as a private identity function (`lift (lift (idf (lower b)))`; not tested by us); moving the re-lift into a function of its own does not help, since that function's clause is contracted too.
- Module applications (`src/copies.rs`, whose module comment is the account of record).
  `open import M a`, `module X = M a` and `let open M a in …` make Agda copy every data type, record, constructor and field that `M` declares into the applying module, and reflection shows the copies (a copied data type as one whose constructors build the ORIGINAL, which AnTT refuses as a declaration).
  Before names are assigned, a pass over the decoded dump makes every use of a copy a use of the original at the arguments the module was applied to, checks that reading against Agda's own types of the copied names, and drops the copies.
  A module application whose `using` list names some constructors of a data type and not the type (`open M a using (c)`) makes a copy that lists the other constructors under the ORIGINAL's own names: such a name, at the place where the original lists it, is no copy, and the copy is resolved from the copied constructors alone (`fixtures/ownership`).
  The same holds for a record copied for its CONSTRUCTOR (`open M a using (mkR)`): the copy lists the fields under the original's own names, and is resolved from the copied constructor; a record copy that lists the original's constructor is left as Agda shows it.
  A copy the pass recognizes and cannot resolve stays as Agda shows it and is reported with its reason on stderr and in `emit-summary.txt`; the tool's exit status is not changed by a refusal, as it is not by a hole.
  A copy of a data type with NO constructors shows nothing of what it copies and is emitted as a new empty type; where several such types of one last name are in the closure the report lists them, and a lone one gets no line.
  Nor does a copy of a higher inductive type that has none but path constructors, which is emitted as Agda shows it.
  A copied FUNCTION (or postulate, or type family) stays a definition of its own: Agda defines it by one clause over the applying module's parameters, as the original applied to the module's arguments and to nothing more (`twice N okS M = Defs.twice N`), so what the copy's type still takes is left out on both sides.
  The converter decides for each signature by itself which hidden arguments it must write explicit (`src/emit/sig.rs`: one that neither a later explicit argument's type nor the result type determines, or one that shares its name with another argument of that signature, as a hidden `okS` of the applied module beside the applying module's own `okS`), and AnTT refuses the clause when the FIRST argument it leaves out is hidden in one signature and explicit in the other (a `TypeMismatch` at the copy).
  Where the two signatures write ANY left-out argument differently, a last pass over the dump (`src/eta.rs`) writes the clause out, each left-out argument bound and passed to the original as the ORIGINAL takes it: `Sem-twice N okS M okS' M' x = Defs.Sem-twice N {okS = okS'} M' x` (`FunCopy` in `fixtures/copies`); `emit-summary.txt` names the functions.
  The same pass writes out a function that is a chain of field projections short of the last field's own hidden binder (`Str-pick {A = A} r {n = n} x = r.ops.pick n x`, `ProjChain` in `fixtures/slips`): a record's declaration writes every binder of a field's type explicit, so the first left-out binder differs where the function's signature keeps it hidden, and there AnTT introduces it itself and then finds the field still asking for it.
  A clause whose first left-out binder is explicit stays as Agda has it.
  The same pass has a second case, which is about no copy: a definition WITHOUT a type signature, given as a λ with hidden binders (`rule = λ {h} {k} (x : Box h) (y : Box k) → …`), which Agda stores as written, the λ on the right of a clause that binds only the enclosing module's parameters.
  AnTT brings in a signature's hidden binders by itself, so printed `λ h k x y. …` the names `h` and `k` would bind the arguments after them (an `ExpectedFunctionType` further on). The pass binds the λs on the left, down to the last one that the signature does not write explicit: `rule p q {h = h} {k = k} = λ x y. …` (`HiddenLambda` in `fixtures/slips`); `emit-summary.txt` names the functions.
  It does so only where the λs are, one for one and alike in hiding, the binders that follow the clause's patterns in the type, and where the dump says that Agda takes the function for no projection.
  A FIELD (or a function Agda treats like one) copied out of an inner module that is itself still to be applied has a stored clause that leaves out the parameters between the applying module's own and the record argument: `Re.Inner.get n = λ b → Box.get b` under a type that has `Inner`'s `a` before `b`.
  Printed as stored, the λ would bind whichever of them the signature writes explicit.
  A pass before the second run of `src/params.rs` (`src/dropped.rs`) binds them: `Inner-get n a b = b.get` (`UseInnerOpen` in `fixtures/copies`).
  Where the record argument stands is Agda's own answer, not worked out from names or types, which cannot tell two parameters of one record type apart (`Neighbor` in `fixtures/copies`).
  The dump macro elaborates each function's bare name and reads the place off the result, and the function's entry in the dump ends in `(principal K)` (`agda/Agda2Antt.agda`, `rprincipal`).
  A dump made by an older agda2antt says nothing, so make such dumps again (`dump --own --closure` does that by itself for the dumps in its work directory).
  In an older dump only two signs show that a clause may leave parameters out: a λ of another visibility than the binder it would bind, and a call with every argument left out.
  Such a clause becomes a hole that says to dump the file again; a clause that leaves parameters out and shows neither sign is printed as stored, which can be accepted with the wrong value (`HiddenRecord` in `fixtures/copies`).
  `emit-summary.txt` names the functions written out and the holes.
  A copy whose signature agrees with its original's stays as Agda has it, and so does one whose two sides leave out different NUMBERS of arguments (the module's argument is itself a function type: AnTT's refusal remains there) and one whose body is no bare application of a name.
  The fixture development `fixtures/copies` (its README says how its dumps are made) must emit exactly the library fixture `fixtures/surface/libraries/agda2antt-copies` at AnTT's top level, which AnTT's fixture gate requires to be admitted in full.
- Shapes the emitter once printed wrongly are pinned the same way by the fixture development `fixtures/slips` and the library fixture `fixtures/surface/libraries/agda2antt-slips`; a new slip gets a module there.
  Shapes that need the cubical library are pinned by `fixtures/cubical-slips` and `fixtures/surface/libraries/agda2antt-cubical-slips`; its README says how the test emits it on a machine that has neither Agda nor the cubical library.
  `fixtures/uncurry-with-k` (its README says how its dump is made) holds two clauses that Agda accepts only with K and that the uncurrying pass must leave as holes; a unit test of `src/uncurry.rs` reads its dump.
  `fixtures/with-named-type` holds a with-function that goes back under its clause however its leading arguments' types are written (its README says how the unit test edits its dump), one that goes back keeping a variable that its match determines as an argument of its own, and three that must stay holes, each with a text that says why: a with-clause of one matches on the recursive field of the parent's clause, and two have a `with` nested in a with-clause where the outer or the inner with-function keeps a variable as its own; a unit test of `src/main.rs` reads its dump both ways.
  The slips module `WithNormalized` has, from source, a with-function in whose type Agda wrote a clause variable's type unfolded; `WithDetermines` has four recursive functions (`reach`, `span`, `weigh`, `tilt`) whose with-clauses determine or match on a variable of the parent's clause, each closed by equations at Agda's values; `WithOwnField` has three whose with-function has a recursive field of the clause as its own argument, its calls on it made in the clause; `WithNested` has six functions with a `with` nested in a with-clause (two and three levels, a variable bound by the outer with-clause, the function called back by the inner function only or by the innermost of three only, the inner matched value the recursive call).
  `fixtures/uncurry-left-alone` holds functions that match `refl` inside a pair pattern: two private helpers that the pass must leave as holes, each with its reason (a helper handed over as a function; a dot pattern inside the pair), and five whose argument lists it must leave as they are (four sections' definitions that are used from elsewhere, for four of the five reasons `private_helper` gives for a function that is not private to one clause, and a helper in a named where module), of which a copy is taken apart; a unit test of `src/uncurry.rs` reads its dump.
  The slips module `RecordReflWhere` has the helpers it takes apart, and `PairArg` ordinary functions that keep their argument lists through a copy.
  `fixtures/own-ctor-field` holds a record whose field is spelled like an own constructor of a named submodule, which the converter writes by its whole path; a unit test of `src/main.rs` emits its dump.
  `fixtures/glue-impostor` holds a `Glue` whose `i1` face is another module's definition called `idEquiv`, which must be a hole and not `V`; a unit test of `src/main.rs` emits its dumps.
  `fixtures/ownership` holds a module application whose using-list names a constructor and not its data type, so that Agda makes a copy that lists the original's constructors; a unit test of `src/main.rs` emits its dumps in both orders and reads the value Agda has.
  `fixtures/cycle-order` holds a reference cycle kept as holes in which one member's type names another, with dumps made by need, whose order is the walk's and not the source's; a unit test of `src/main.rs` emits them and reads the named member first.
  `fixtures/passed` holds helpers that call the function they belong to, with Agda's values in equations; it is emitted into the fixture library `agda2antt-passed`.
  `fixtures/cannot-tell` holds five functions with a where-helper that only names a call of them; they were holes while the converter had to tell which arguments AnTT's induction hypothesis fixes, and come out whole now that the call is written where the name stood; a unit test of `src/main.rs` emits its dump and reads the text.
- Not yet: 2-groupoid truncations (`∥_∥₄`: hub and spoke over a 3-sphere), two rewritten
  truncations of the SAME level meeting in one module (both would declare `hub`/`spoke`, and the
  later declaration shadows the earlier's or the import's from its point on — the names are per
  level, not per type), a dependent line — variable or partially applied constructor — reversed
  or connected and then applied further (`rev_p`'s formal composite type cannot be applied:
  `PushoutPasteDown.help`), a definition applied at an interval expression its type depends
  on when a later binder is implicit, or has a domain that itself depends on that dimension, or
  the application continues past the signature, literals above 64, genuine mutual recursion over one data type (an override writes the `mutual` block, or a tuple by hand where one function's type mentions another),
  multi-argument lexicographic descent, `transp`/`hcomp` at compound interval expressions beyond
  the idiom table.
