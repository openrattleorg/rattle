# `antt-core`: a checker with no elaborator

`antt-core` has the proved kernel (`kernels/proved`, `kernel/proved.md`) check finished items again, from an empty kernel, and prints what a theorem states and rests on.
So it is a second check, though not an independent one, of `antt check`, whose verdicts are the main kernel's (`kernels/judge`).
With `--kernel new` the main kernel checks them in its place, and with `--kernel both` each does. "The kernel" below is the one that was chosen.
It links no part of the elaborator, its cache or its loader; the gate holds it to that. `antt check` does not call it.
A program that links the elaborator gets the second check while it runs if it is built by `tools/cfg/recheck.toml`; the theorem doesn't cover that.

```
cargo build --release -p antt -p antt-core
ANTT_CACHE_DIR=/tmp/empty target/release/antt check lib
target/release/antt-core --show std.Nat.add_comm /tmp/empty
```

## Inputs

| input | what is read |
|---|---|
| a folder | each `.oantt` file in it and in its folder `long/`: a cache folder, or the output of a step of a build |
| a file `X.a` | each member of a GNU `ar` archive except its leading symbol index (`/` or `/SYM64/`), the optional name table (`//`) at the start or just after the index, and what Rattle's driver keeps there (`rests/`, `sum/all`, `/passes`) |
| a file `X.core.antt` | core text, such as `antt print FILE.antt` writes; it must follow inputs that have the modules below, and not the module itself. A print with `--standalone` is refused if it copies items of `Prim` |

An input must follow those that it uses. Within a folder or an archive the program finds the order itself. A second file of a module must hold the same items as the first.
Checked files must be of this build's format. Record packs are not read, nor are the items of a part (a file with a module's statements alone, `packaging.md`).
So a build in steps wants every step's whole files; libraries that are shipped as parts are refused.

| option | |
|---|---|
| `--kernel proved\|new\|both` | which kernel checks; the proved one by default where it runs (Linux, macOS and Windows), and the main one elsewhere. `both` reads the inputs twice, for the main kernel and then for the proved one, whose run is printed; it passes only if both pass, and the inputs must not change meanwhile. If the option is given, a line `kernel: …` begins each run |
| `--show NAME` | (the kernel's name, as `antt print` shows it) prints the definition's statement, after all that the statement mentions, directly or not; then what the body rests on. It does not print the body. The kernel's definitions that an input can name (`Prim.Fiber`, `Prim.IsContr` and `Prim.Equiv`) are named, not printed |
| `--allow-axioms NAME,…` | the items with no proof that you accept; each one in use is printed with all that it mentions |
| `--hashes` | in place of each item that `--show` or an axiom would print, a line `-- content hash of NAME: …` (`export-format.md`): for a definition the hashes of its interface and its body, for a shown statement that of its term. A hash covers the item's own terms and other items by name, so compare all lines |
| `--allow-native-ext EXT,…`, `--step-limit N`, `--memory-limit SIZE`, `--arena-nodes N`, `--process-memory SIZE` | as for `antt check`. A stop at `--process-memory` names the items that were being checked, and the bodies that had met a limit |
| `--stack-size SIZE` | the stack of each thread that checks, from 64MiB to 1024GiB; 1GiB by default. The proved kernel recurses on it |
| `-j N` | threads; one by default. Each item is checked once those that it names are in, and a sealed body that nothing opens after its type. If such a body meets the limit of steps, memory or stack, or fills a table of its task, it is named, the rest is checked, and the status is 3. If a check asks for such a body, all is read and checked again with no body held back; if the system refuses memory, on one thread. If anything else is refused or meets a limit (but that of the process, or of the main kernel's 2²⁶ items and 8 GiB of terms, near which fewer threads may pass), a session checks the inputs in order, up to the first fault, to find the words; that run can't pass. So the inputs must not change meanwhile |

No project file is read: extensions and axioms come by these options alone, and only AnTT's own extensions can be enabled.

## What exit status 0 says

- The kernel checked every item of the texts and whole files that were read, and there was at least one.
- No item lacks a proof, but for those that `--allow-axioms` names. A hole is such an item.
- No file that was read says that something is missing: holes, refused or skipped declarations, a module that it imports (the child of a `mod` line is not looked for) and that has no whole file.
- Each name after `--show` is defined, and all that was printed is whole (under `--hashes`, as hashes), but for a sealed body of over 5,000,000 nodes, with its type, that no other check used and no axiom's statement reaches: a line says that it is left out, and the theorem holds whatever that body is. Under `--show` the kernel gets such a body last. If a later input names it or its symbol, it counts as used; if a check asks for one sooner, all is checked again and all count as used. Where a used body, a statement or a declaration is left out, the line that `--hashes` prints stands in its place, the status is 3, and the last line begins `antt-core: all was accepted` if nothing else is wrong.
- Unless under `new`: by the proved kernel's own tables it holds every item, took nothing on trust, and lacks no body but for the allowed axioms; and below a shown definition it lacks none but those after `axioms:`.

The last line is then `passed`. Status 1 is a refusal, whose kind is that of the kernel that refused (the two name a few otherwise), or inputs that can't be taken as they are written, 2 a wrong call or a file that could not be read, 3 a limit; any other is a fault of the program.
A refusal names the item and the kind of fault. It says more only where scope or the shape of a declaration shows it; `antt check` of the same core text says where and why.

## What it does not say

- **That a project is accepted.** A module that AnTT refused may have left no file, or an old one. So ask for the theorem by name, and read its statement.
- **That a file is of today's source,** or that a term is what its source means; nor that names keep to privacy.
- **That a refused folder is wrong.** A cache folder can keep stale files that `antt check` passes over. Fill an empty folder by `antt check DIR` (a check of one FILE leaves no checked file of that FILE), then check that.
- **That an allowed axiom states what you mean.** `--allow-axioms` goes by name, and outside `Prim` the input chooses the statement. Read it where it is printed.
- **That an item over an allowed axiom has a model.** The proved kernel's theorem gives none there.
- **That two names differ** which look alike.

## What it trusts

For `passed` and the names of the axioms: the kernel, with what its page lists (`kernel/proved.md`, `kernel/judge.md`); the enabled extensions, with `num-bigint`; this crate; antt-bytes' `straight.rs`, which rewrites each item from a file's bytes for the kernel, with `wire.rs` and the tags of `items.rs`; the names and number of the built-in definitions in antt-terms' `prelude.rs`, and the two functions of antt-text's `door.rs` that number items; rustc, std and the allocator. A text is first written as a file's items. The main kernel may check the type and the body of a seal that something opens apart, and then gets the body again, on trust, to keep. Under the main kernel the built-in texts must also be read rightly (below), which rests on the next list.
For what is printed, also: the session's arena and tables, and what it derives from a data declaration; `door/write.rs`; the printer of core text with its spelling of names; and for content hashes `digest.rs` with antt-bytes' `hash.rs`. An item that is to be printed is rewritten once more, the session reads that, and what `door/write.rs` makes of the reading must be the same bytes. The two writings differ in the names of variables, the order of nodes, and nodes that nothing reaches.
Under `both` a wrong yes needs a fault in each kernel, or in the rest of those lists, which the two runs share. The proved kernel was ported from the main one, so they may share a fault where its proof is silent.
An input that names one of the session's own four definitions for `coe` and `hcom` at `V` and composite types is refused.
The parser of texts is not trusted for soundness: what it misreads, the kernel checks as read, and that is what is printed.

`Prim` and the enabled extensions' modules are built in, as core text (`crates/antt-core/built-in/`, and what antt-native ships as core text), and no input may declare a name under `Prim`: native code answers in place of some of these definitions, so a forged one could prove false.
These items are the elaborator's work. The kernel checks them at each start; only the proved one checks that native code keeps their laws (`native-extensions.md`): each file has first what native code is bound to. A listing marks built-in items `-- built in`.
Each start holds what the kernel got of them to what the session keeps, and `tests/core`, which uses no elaborator, holds the texts to the print of a session's items. `tests/with_elab` holds the texts to what the elaborator makes of their sources, and the format's number and lines (`src/built_in.rs`) to its own. If the texts differ, write them anew:

```
ANTT_WRITE_BUILT_IN=1 cargo test -p antt-core built_in
```

Reading a numeral in core text, or printing one, is bounded in memory and not in time: a megabyte of digits takes seconds, and the time grows as the square.
