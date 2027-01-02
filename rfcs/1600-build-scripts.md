- Start date: 2026-12-23
- RFC PR: #1600
- Tracking issue: #232

# Summary

Rust's `build.rs` is a program that runs on your machine before a crate compiles, and it can do anything. This RFC proposes a smaller thing in its place: **a generator**, a Rattle program that writes the source of a whole crate. Your own program may have one. A package from someone else may not run one on your machine; it ships what its generator wrote. The generated crate is then compiled and proved like any other, so nothing new is trusted.

This is a survey first. The decisions that it needs are under [Unresolved questions](#unresolved-questions), each with a recommendation.

# Motivation

## What people use `build.rs` for

| Use | In Rattle today | Gap |
|---|---|---|
| Write source: tables, parsers, a schema's types | A Bazel `genrule` can write a whole crate. `compiler/cli/source-hash` and `compiler/proving/logic-hashes` do | Only with Bazel, only in a language other than Rattle by habit, and not for one module of a crate |
| Pass a value, such as a version or a commit | `crate_env` in a Bazel rule, or `--env CRATE/NAME=VALUE`, read by `env!` | `cargo rattle` has no setting for it that its documents name |
| Turn on a `cfg` after probing the system | `crate_features` in a Bazel rule | No probing, on purpose: the build should not depend on the machine |
| Compile C code and link it | `cc_deps` in a Bazel rule, and [`bindgen`](https://github.com/openrattleorg/stack/blob/main/bindgen/README.md) for the declarations | None for your own program. Packages can't have foreign code ([RFC 0157](0157-packages.md)) |
| Embed files | `include_str!` and `include_bytes!` | The file has to lie in the folder of the crate's root, so a generated one can't be named |

So what is missing is the first row, outside of Bazel and written in Rattle, and a way to use it from `cargo rattle`.

## What stands in the way of copying `build.rs`

- RFC 0157 says of a package that "nothing in it runs when it is fetched", and names build scripts as something Rattle does not have. `bazel/crates.bzl` enforces this with an allow-list.
- A Rattle program can't start another program yet: `process::Command` gives `Unsupported`. So a script in Rattle couldn't call a C compiler, as many in Rust do.
- The compiler reads `env!` only from what the build gives, never from its own environment. A script that sets variables by printing lines would go around that.
- A module is found in the folder of the crate's root, and there is no `include!` of source. So there is no `OUT_DIR` to read a generated module from.

# Guide-level explanation

A generator is a program with `main`. It names its inputs with `include_str!` or `include_bytes!`, and prints source:

```rust
fn main() {
    println!("pub const NAMES: &[&str] = &[");
    for line in include_str!("colors.txt").lines() {
        println!("    {:?},", line);
    }
    println!("];");
}
```

The manifest says which crate it writes:

```json
{
  "generate": {
    "tables": {"by": "make_tables"}
  }
}
```

Here `make_tables` is a crate of your program, and `tables` is the crate that it writes. Another crate lists `tables` in its `deps`. `cargo rattle build` runs the generator when `make_tables` has changed, which includes `colors.txt`. In Bazel the same is one rule:

```python
rattle_generated_library(
    name = "tables",
    generator = ":make_tables",
)
```

To see what was written, run `cargo rattle generate tables`, which prints it. The compiler's messages name the generator and the line of its output.

**To publish a package** whose crate is generated, `cargo rattle pack` puts the generated source in the archive as an ordinary crate. Whoever uses the package never runs the generator. They read and prove what it wrote.

# Reference-level explanation

## What a generator may do

It is run by the interpreter that the compiler already has (`rattle interpret`, [`compiler/interpreter`](../rattle/compiler/interpreter/README.md)), not as machine code. That interpreter gives a program no argument and no variable of the environment, has no foreign code, and knows six system calls: `read`, `write`, `report`, `exit_group`, `clock_gettime` and `nanosleep`. So a generator can't open a file, use the network or start a program. It has limits on steps and memory already.

Tried on macOS on ARM64, with the `rattle` that `bootstrap/macos` builds:

| Tried | Result |
|---|---|
| The generator above, on 100, 1,000 and 5,000 lines | 0.9, 7 and 36 seconds. Each time the output was the same with the same seed and with another |
| Its output for 100 lines, some with quotes and a backslash, as a crate's root | Passes the compiler's `mir` step. No proof was run |
| A program that opens `/etc/hosts` | Stops: "needs a system call that the interpreter doesn't have" |
| A program that reads standard input | Gets nothing, whatever `rattle interpret` is given |
| A program that prints a `HashMap` of eight numbers | The same order with two seeds |

So three things have to change or be settled:

- **A generator that is stopped has to stop the build.** `rattle interpret` ended with 0 whatever happened to the program. A change of its own, proposed beside this RFC, makes it end with 1 and a message if a panic, a limit or a missing system call stopped the program. A program that returned any number still gives 0, so the rule has to read that number in the result file.
- **It is slow**, at about 7 ms for each line above. That is fine for a small table and not for a large one. This was one build of the compiler, and nobody has looked for what takes the time.
- **It uses a seed for each choice that the semantics leaves open**, so a generator gets a fixed one.

## Inputs and output

- Inputs are the files that the generator includes. The compiler reads them with its source, so they lie in its folder, and the build already knows them. Reading standard input instead would need a change to `rattle interpret`.
- Output is one file, the crate's `src/lib.rs` or `src/lib.rt`. Modules can be written inline. A generated file of `specs/` or `proofs/` is a later step.
- An output that isn't UTF-8, or a run that doesn't return 0, stops the build with the generator's message.

## When it runs again

When the hash of its crate with the files that it includes, of the crates below it or of the compiler changes. There is no line such as `rerun-if-changed`: a generator can only read what it includes, so it can't forget one.

## Steps

Each is one PR:

1. A rule in `bazel/` that runs a crate with `rattle interpret` and gives its output to `rattle_library`, with a test for each refusal.
2. The same in `cargo rattle`, with `generate` in the manifest.
3. `pack` writes generated crates into the archive, and `crates.bzl` keeps refusing the key `generate` in a package.
4. Move the two `quote.sh` scripts to it, as the first users.

# Soundness and the trusted base

**Nothing new is trusted by a verdict.** The generated source is the source: it is compiled, and its proof is checked, as if you had typed it. A wrong generator gives a wrong table, and a contract on the table fails.

**What a reader has to read grows.** [The threat model](../rattle/docs/THREAT_MODEL_DETAILS.md) doesn't defend against a hostile `src/`. So the contracts of a generated crate have to be read in the generated source. `review` has to print them, and to say that they were generated.

**The interpreter becomes a barrier** if a generator from someone else ever runs in it. This RFC doesn't ask that of it, since only your own generators run. It is proved safe, but not proved to agree with the semantics.

# Drawbacks

- A second way to do what a Bazel `genrule` does.
- An interpreted generator is slow, as above. A large table may need another way.
- Crates from Rust that rely on a `build.rs` still have to be changed by hand.
- An archive with generated source is larger, and its author can ship source that the generator didn't write. A reader sees that source either way.

# Alternatives

| Design | For | Against |
|---|---|---|
| Do nothing | Bazel's `genrule` works today | `cargo rattle` alone has no way |
| `build.rs` as in Rust | Familiar, and ports work | Any package's code runs on your machine, against RFC 0157 |
| A compiled generator in a sandbox | Fast | A sandbox for each system, and more to trust |
| A generator in WebAssembly | Strong barrier, fast | Needs a WebAssembly runtime in the tools |
| More constant evaluation | No new concept, stays in the language | Can't read a file but by `include_bytes!`, and can't make types |
| Procedural macros ([#1266](https://github.com/openrattleorg/rattle/pull/1266), a proposal) | Also cover derives | They rewrite tokens at a call, and can't read a file |

**The proposal for procedural macros** would run a macro in the same interpreter, with no system call at all. The two fit together: a macro works on the tokens of one call, and a generator writes a crate from files. If both are accepted, they should share the fixed seed and the way that a limit is reported. They differ in one thing on purpose. A macro of a package runs whenever someone builds with it, while this RFC lets only your own generators run, since a generator's output can be shipped and a macro's can't.

# Prior art

- **Rust** compiles `build.rs` and runs it with the user's rights. It talks to Cargo by printing lines, and writes to `OUT_DIR`.
- **Go** has `go generate`, which only the author runs. Its output is committed, and a user of the package never runs it. This RFC takes that for packages.
- **Zig** has `build.zig`, a program of each dependency that runs in your build. RFC 0157 names it as what not to take.
- **Bazel** declares each input and output of an action. Here the inputs are the files that the source includes.

# Unresolved questions

To settle before any code:

| Question | Recommendation | Why |
|---|---|---|
| May a package's generator run on a user's machine? | No, ship its output | Keeps RFC 0157's promise |
| Interpreted, or compiled and run? | Interpreted at first | No access to the machine, and it exists. But it is slow |
| A whole crate, or a module of one? | A whole crate | Works with how modules are found today |
| May it probe the system or call a C compiler? | No | The same source gives the same build |
| May it set `env!` values or features? | No | The manifest and the rule do |
| Is it called a build script? | "Generator" | `build.rs` promises more than this does |

These can wait:

- Generated `specs/` and `proofs/`.
- Whether the index checks that a package's generated source is what its generator writes.
- Foreign code in packages, which has its own RFC to come.

If the answer to the first is yes, the row `lang-build-scripts` of the checklist can become "Yes" only for that design. With the answers above it should say what differs from Rust.

# Revisions

- 2026-12-23: first draft.
