# Native extensions: the contract, and how to write one

*For whoever reads or writes a native extension for AnTT. After a claim, "(run)" says that a run showed it, "(read)" that it was read in the code, "(argued)" that it rests on an argument alone. A run that a test repeats names the test.*

**Where this stands.** An extension which breaks its duty costs transitivity and subject reduction. Enabled extensions are trusted. With an honest extension both laws follow from its duty, by argument; the duty is sampled and not proved. So the kernel gets no rule against an extension that breaks the contract; the contract stands here, in one place; AnTT warns of the breaches that it can see.

**Which kernel.** The main kernel (`kernels/judge`) and the proved one have their own code for `nat`, `char` and `string`. The main one owes the duties below and is trusted to keep them; the proved one checks the laws of each operation where it is bound. They and the elaborator know no other literals, so a session with another extension that has literals is refused. "The kernel" on this page is the old one, which is not published: the checks at each payload and call that duties 3 and 9 name are its alone, and the toy of section 6 runs under it alone.

## 1. What an extension is

A native extension gives ONE data type, with no parameters or indices, a fast representation. It has two halves, which ship together.

- **The module**, a text in AnTT's surface language named `Prim.Native.<Name>`. It declares the data type by its constructors and defines each operation by clauses. It may have child modules, for lemmas (section 7, step 2). The kernel checks it like a user's file. It says what everything MEANS.
- **The Rust**, a value that implements the two traits of `crates/antt-terms/src/native.rs`. It says how a closed value of the type is held as bytes. And it computes some of the module's definitions, the *operations*, on such values.

Where an operation is applied to such values, the kernel calls the Rust and takes its answer. **It never compares that answer with the module's definition.** That is the trust.

**The contract in one sentence: for each operation, the module's definition, with that definition unfolded and nothing else, computes at every literal to the answer that the Rust gives.**

The words that the duties use:
- *Literal, payload.* A closed constructor term of the type is held as a *literal*: a byte string, its *payload*, in an encoding that the extension chooses. The kernel opens a literal again wherever a rule needs a constructor.
- *Abstract* is what a definition is unless it is marked. Its clauses are shut to everything else, the rest of its own file too. A declaration that needs them says `unfolding f` under its signature, and only `f`'s own module and the modules below it may say so. *`abbrev`:* a definition so marked unfolds everywhere. *`unfoldable`:* any module that can name a definition so marked may say `unfolding` (`primer-language.md`, §4.11).
- *Session:* one run of AnTT, from its built-in modules to the last check. *Bound:* when a session with the extension on starts, it checks the module and its children, and THEN ties the data type and each operation's name to the Rust. Only from then on does the kernel take the Rust's answers.
- `f` is an operation, and `u` its definition as the kernel holds it.

## 2. The contract

Each duty is a sentence that can be kept or broken. After it: what AnTT does about it, and what a breach costs.

1. **Every method is a pure function of its arguments: the same answer on every thread and in every run.** Trusted. A verdict, a step count or a cached file could otherwise differ between runs (argued).
2. **Each value has exactly one canonical payload, and to peel any payload all the way ends in a finite constructor term.** Trusted: the kernel compares literals by their bytes. Two payloads for one value cost transitivity. An endless one is a new element of the type, and costs consistency (argued).
3. **`peel` and `construct` undo each other, stay within `shape` and give canonical payloads, at every constructor and all canonical fields.** Checked on each payload that the kernel meets, in every build, by a panic (read). So a machine word will not do for a type with no largest value.
4. **`parse` gives canonical payloads only, and `parse(print(b))` is `Some(b)`.** The first half is checked: a written literal that `is_canonical` refuses is refused (`InvalidLiteral`, read). The second is trusted: if it is broken, printed text does not read back.
5. **At every canonical payload each proof field's type computes, in every file, to a record type with no fields.** So `is_canonical` and the module's predicate are one set. The old kernel checks it where a literal is opened, by a panic; until then the literal is believed, and a verdict can rest on it. The main kernel asserts it of each character that a checked term writes or folds, once a task, and of U+0000 when `char` is bound; literals of items on trust are believed (read).
6. **The value: where `f` alone is unfolded, `u` at any literals computes to what `reduce` returns as `Ok`.** Trusted. It cannot be checked in general: to check that the native sum is the clauses' sum is to run the clauses. Another value costs consistency (run: section 3).
7. **Never stuck: `u` computes through no axiom or hole, and through no abstract definition that `f` does not unfold. Another bound operation is allowed: at literals it answers.** It is a part of duty 6, since a stuck term is no value. Warned of (section 4). The cost: section 3.
8. **Shut outside its module and the module's children: `f` is abstract, not `abbrev`, and neither `f` nor a definition that unfolds `f` is `unfoldable`.** Warned of. A breach of this alone costs nothing (run for `nat`'s sum; argued beyond). With a breach of duty 7 it brings that breach's cost into users' files (run: section 3).
9. **`reduce` answers at all canonical payloads within its resource bounds with `Ok` of the result type, and counts an enumeration's constructors in the module's order.** An implementation returns `Err` — `ErrorKind::Internal` for an operation index or arity it does not handle, `ErrorKind::InvalidLiteral` for a payload that is not canonical, and `ErrorKind::ResourceLimit` for a canonical payload past a bound that `cost` charges past every step limit (so the kernel refuses it before calling `reduce`) — rather than panicking; the default `reduce` returns an `ErrorKind::Internal` error for an operation listed in `ops` without a definition. That an `Ok` answer is of the type is checked at each call, by a panic (read). The order is trusted: it is a case of duty 6.
10. **`cost` depends on the arguments alone, and is in proportion to the work that `reduce` will do.** Trusted. It is charged before `reduce` runs, and nothing else bounds the time that a call takes (read).
11. *Of whoever binds:* **the Rust is bound to the module that it was written for.** AnTT's own sessions bind by name, and a registry refuses an extension that names something outside the module that ships with it. A session also refuses an extension with literals that does not come with AnTT (`comes_with_antt`), under AnTT's names too. A Rust host that calls the kernel's two binding functions itself answers for it: the kernel tests names, types and shapes, and bound to another body an honest extension gives a closed element of an empty type (read: the head of `ScalarLiterals`).

## 3. What a breach of duties 6 to 8 costs

There are two equations for `f`. `f ≡ u` holds where `f` is unfolded. `f 2 3 ≡ 5`, the Rust's answer, holds everywhere once `f` is bound. Inside the module and its children only the first holds, because they are checked before `f` is bound. Outside only the second does, because no surface text there may unfold `f`. Where both hold, `f 2 3` has two ways to compute, and only duty 6 says that they agree.

| | what is lost | where it shows |
|---|---|---|
| a WRONG value (duty 6) | consistency: a closed proof of `⊥` is admitted (run) | in any file, with nothing unfolded |
| a STUCK definition (duty 7) | congruence, transitivity, subject reduction, and the rule that a term of type `A` has every type equal to `A` (run); not consistency, if `u` is right with everything unfolded (argued) | only where both equations hold |
| open outside the module (duty 8) | nothing (run for `nat`'s sum; argued beyond) | |
| stuck AND open outside | the same as for stuck (run) | in users' files |

So a stuck definition costs all three of the laws that AnTT holds equality to (`kernel/sealed.md`, "The three laws"): an equivalence relation, subject reduction, stability under conversion. In surface text either breach alone costs nothing (run for `nat`'s sum; argued beyond), and the two together cost these. Through the kernel's Rust API, or in an input of `antt-core`, a stuck definition alone costs them: after the binding either can bring an item that assumes what `unfolding f` assumes. The kernel has no rule against that. Appendix A has each run.

## 4. What AnTT checks, what it warns of, what it trusts

**Checked when the session starts:** the shapes of the data type and of each operation's type, and more: Appendix B. **Checked on each payload and answer that the kernel meets:** duties 3 and 9, the first half of 4, and 5 where a literal is opened. **Trusted:** duties 1, 2, 6, 10 and 11, the second half of 4, and in 9 the order of an enumeration's constructors. The kernel sees no breach of a trusted duty, and no report shows one.

**The warning** (`crates/antt-elab/src/session/native_walk.rs`). When a session has bound an extension, ours or anyone's, it walks the kernel's table from each operation's entry, through all that each item MENTIONS: definitions with their types, data and record declarations. It warns, with the chain of names by which it came there, of
- a definition with no body (its kind, in a report: `Assumed`);
- an abstract definition that the operation does not unfold (`Abstract`);
- a bare *symbol* that does not hold where the operation is unfolded (`Symbol`; a symbol is what an `unfolding` line assumes; only a host that builds kernel terms can write one bare);
- an operation that is not abstract (`NotAbstract`), or that text outside the module and its children can unfold (`OpenedOutside`).

The last is our addition to what they asked for. An operation that is not abstract is walked too, with nothing unfolded.

It refuses nothing: the session starts, no verdict, exit status or hash moves, and `trust.clean` is what it was.

**Where it is said.**
- `antt check`, of a file or of a folder, prints each warning once, in every run that opens a session: as `antt: warning: …`, on standard output, after all that it says of the files there. (The summary follows on standard error.)
- `antt report` has them as data in `trust.native_warnings`. The list is there wherever `trust.native_extensions` names an extension, and is empty where nothing is warned of. An entry has `kind`, `extension`, `operation`, `through` (the chain) and `message` (the words). The kinds `Assumed`, `Abstract` and `Symbol` also have `met`: what the definition reaches. `OpenedOutside` has `by`: the definitions that an `unfolding` line outside the module can name. `NotAbstract` has neither. Each name is the kernel's whole name.
- A Rust host reads `Table::native_warnings` from the table of a `Checked` or a `LibraryChecked`. `report::native_warning_text` makes the words, and `report::native_warnings_json` the report's list.
- `antt nf`, `type`, `info`, `print` and `tokens`, and the editor, do not say it (run, but for the editor).
- A run that opens no session binds nothing and walks nothing, so it says nothing, whatever the flag names (run): a file that does not parse, or that is no module of a library; a project whose libraries are all missing or empty, or whose first cannot be listed; a core text (`.core.antt`). Silence from such a run says nothing about the extension.

No test shows a warning as the `antt` command prints it: the command holds only the extensions that ship, and they draw none. It was run once, on a build whose `Nat.antt` sent the sum through an abstract `hidden` and marked the sum `unfoldable`. Twelve checks, of a file and of a folder, at `-j 1` and `-j 4`, with the cache cold, warm and off, each printed the two warnings once, as the last lines on standard output. The reports of the file and of the folder listed the two. With the extension off nothing was printed, and the report had no such key. Another 40 roads that print were run, with three extensions broken at once: refusals, holes, a step limit met, a check that starts over. None printed a warning twice, out of place or on standard error.

One, as its words are made (run: a test pins them), for a sum that goes through an abstract `hidden`:

> native extension `nat`, operation `Prim.Native.Nat.◌+◌`: at literals antt takes the extension's answer and does not compare it with the operation's definition, which may get stuck there: through `Prim.Native.Nat.◌+◌.@unfolding` it reaches `Prim.Native.Nat.hidden`, which is abstract and which the operation does not unfold. Where the operation is unfolded, equality may then fail to be transitive, and a term may lose its type as it computes (antt's docs/native-extensions.md, duty 7). Mark `Prim.Native.Nat.hidden` `abbrev`, or name it on the operation's `unfolding` line, or write the operation without it.

The first name of the chain is AnTT's own name for the body of `◌+◌`.

*On seeing one:* mark the helper that it names `abbrev`, or name it on the operation's `unfolding` line; take `unfoldable`, or the operation's own `abbrev`, off. A helper that stands in another extension's module can be named on the line only if it is `unfoldable` there (section 1, *Abstract*): else write the operation without it. That extension's bound operations are allowed. The walk goes by what is abstract and not by where it stands, so the same mends silence a warning about something that stands only in a type.

*What it does not cover.* A wrong VALUE. And it is stricter than duty 7: it goes by what is mentioned, so it may name a thing that is never computed through: one that stands only in a type; a lemma applied at an end of its path, where its type gives the value; a symbol on one side of an `∨` whose other side holds (run). That a definition of which it says nothing never gets stuck is argued, not proved (section 9).

## 5. How it is switched on, and what a user sees

By the flag, `antt check --allow-native-ext nat FILE`, several names with commas (`nat,char`), or by the project file's key, `"native-extensions": ["nat"]` at the top of `antt-project.json`. The two join: a run has what either names. What an extension requires has to be named in the same list: nothing is enabled implicitly.

**No run with an extension on is clean.** `antt check`'s summary says `native code enabled (nat: --allow-native-ext)`, and in how many checks it answered (run). In `antt report`, `trust.clean` is false; `trust.native_extensions` and `trust.native_operations` say what was enabled and bound; `trust.native_answers` names each item in whose own check the extension answered.

## 6. A toy: one bit

These files are a whole extension. Two tests, which are not published, hold copies of them to this page letter for letter, and run what is said of them here. The toy is not in the `antt` command's list, and the main kernel does not know its literals: the test elaborates its modules with nothing bound, and binds it in a session of the old kernel.

The module, `Bit.antt`:

```
-- The `bit` extension's module. The kernel checks every declaration here as it checks a user's.
-- Keep the constructors' order: the extension counts them by position (off = #0, on = #1).
pub data Bit : Type 0 where
  off : Bit
  on : Bit

-- a helper of `xor`. It is an `abbrev`, so it computes wherever `xor` does.
abbrev pub flip : Bit → Bit
flip off = on
flip on = off

-- (native) These two clauses are what `xor` MEANS. It is abstract: outside this module it computes at literals alone.
pub xor : Bit → Bit → Bit
xor off b = b
xor on b = flip b

-- a second data type of the module. It is an enumeration, so an operation may answer in it.
pub data Same : Type 0 where
  differ : Same
  agree : Same

-- (native) Clauses may match on several arguments.
pub same : Bit → Bit → Same
same off off = agree
same off on = differ
same on off = differ
same on on = agree

-- a lemma for a clause with no variable. (The other three are alike.)
abbrev pub same-off-off : (i : 𝕀) → Same [ i = 0 ↦ same off off | i = 1 ↦ agree ]
unfolding same
same-off-off = λ _. agree
```

Its child, `Bit/xor.antt`:

```
-- A child of the module: each clause of `xor` as a lemma, for the users who cannot unfold it.
from Prim.Native.Bit use Bit, flip, xor

abbrev pub off : (b : Bit) → (i : 𝕀) → Bit [ i = 0 ↦ xor Bit.off b | i = 1 ↦ b ]
unfolding xor
off b = λ _. b

abbrev pub on : (b : Bit) → (i : 𝕀) → Bit [ i = 0 ↦ xor Bit.on b | i = 1 ↦ flip b ]
unfolding xor
on b = λ _. flip b
```

The Rust, `bit.rs`:

```rust
use antt_terms::native::{Field, NativeExtension, NativeModule, Peeled, Produced, ScalarLiterals};
use antt_terms::{Error, ErrorKind};

/// The `bit` extension: a value with no state.
#[derive(Debug)]
pub struct Bit;

impl NativeExtension for Bit {
    fn name(&self) -> &'static str {
        "bit"
    }
    fn summary(&self) -> &'static str {
        "one bit: use Prim.Native.Bit for its Bit, with xor and same computed by Rust at literals (trusted: Rust's ^ and == agree with the checked module)"
    }
    fn scalar(&self) -> Option<&dyn ScalarLiterals> {
        Some(self)
    }
    fn module(&self) -> Option<NativeModule> {
        Some(NativeModule {
            name: "Prim.Native.Bit",
            source: include_str!("Bit.antt"),
        })
    }
    fn children(&self) -> &'static [NativeModule] {
        &[NativeModule {
            name: "Prim.Native.Bit.xor",
            source: include_str!("Bit/xor.antt"),
        }]
    }
}

/// The payload of a literal is one byte, 0 or 1: the constructor's position.
impl ScalarLiterals for Bit {
    fn sort(&self) -> &'static str {
        "Prim.Native.Bit.Bit"
    }
    fn shape(&self) -> &'static [&'static [Field]] {
        &[&[], &[]]
    }
    fn witness(&self) -> Vec<u8> {
        vec![0]
    }
    fn peel(&self, bytes: &[u8]) -> Peeled {
        Peeled {
            con: u32::from(bytes[0]),
            fields: Vec::new(),
        }
    }
    fn construct(&self, con: u32, _fields: &[&[u8]]) -> Vec<u8> {
        vec![u8::try_from(con).expect("the kernel asks within the shape")]
    }
    fn is_canonical(&self, bytes: &[u8]) -> bool {
        matches!(bytes, [0 | 1])
    }
    fn print(&self, bytes: &[u8]) -> String {
        bytes[0].to_string()
    }
    fn parse(&self, text: &str) -> Option<Vec<u8>> {
        match text {
            "0" => Some(vec![0]),
            "1" => Some(vec![1]),
            _ => None,
        }
    }
    fn ops(&self) -> &'static [&'static str] {
        &["Prim.Native.Bit.xor", "Prim.Native.Bit.same"]
    }
    fn reduce(&self, op: usize, args: &[&[u8]]) -> Result<Produced, Error> {
        if op > 1 || args.len() != 2 {
            return Err(Error::new(
                ErrorKind::Internal,
                format!("bit: no operation #{op} of {} argument(s)", args.len()),
            ));
        }
        let (a, b) = (args[0], args[1]);
        if !matches!(a, [0 | 1]) || !matches!(b, [0 | 1]) {
            return Err(Error::new(
                ErrorKind::InvalidLiteral,
                "bit: reduce of a non-canonical payload",
            ));
        }
        let (a, b) = (a[0], b[0]);
        match op {
            0 => Ok(Produced::Lit(vec![a ^ b])),
            // (`differ` is #0, `agree` is #1)
            _ => Ok(Produced::Con(u32::from(a == b))),
        }
    }
}
```

A user's file, in core text, checked by the old kernel with `bit` on:

```
data Id (A : Type 0) (a : A) : A → Type 0 where
  idr : Id A a a

-- admitted: a closed constructor term is a literal, and at literals Rust answers
answered : Id "Prim.Native.Bit.Bit" ("Prim.Native.Bit.xor" "Prim.Native.Bit.on" "Prim.Native.Bit.on") "Prim.Native.Bit.off"
answered = idr

-- admitted: an answer in an enumeration is its constructor
alike : Id "Prim.Native.Bit.Same" ("Prim.Native.Bit.same" "Prim.Native.Bit.on" "Prim.Native.Bit.on") "Prim.Native.Bit.agree"
alike = idr

-- refused: `b` is no literal, and `xor` is sealed here
stuck : (b : "Prim.Native.Bit.Bit") → Id "Prim.Native.Bit.Bit" ("Prim.Native.Bit.xor" "Prim.Native.Bit.off" b) b
stuck = λ b. idr
```

*Which duty is kept where.* 2 to 4: the payloads are `[0]` and `[1]`, and the test goes through both. 6: `^` is `xor`'s two clauses and `==` is `same`'s four, and the test asks the kernel about each at all four inputs. 7: `flip` is an `abbrev`. Were it not, then with `xor` alone unfolded `xor on on` would stop at `flip on`: the kernel finds the term stuck (run: `the_toy_with_an_abstract_helper_is_stuck`). 8: `xor` and `same` have no mark but `pub`. 9: `reduce` returns `Ok` at all four, and counts `differ`, `agree` as the module declares them. 10: the default, one step.

## 7. Writing one, step by step

**Step 1: the identity** (`NativeExtension`). `name`: what the flag and the reports call it, in lowercase ASCII letters, digits and `-`. `summary`: one line for `antt --help`; say what is trusted. `requires`: the names of the extensions that yours builds on (`char` requires `nat`). The name need not match the module's. `scalar` and `module`: the two halves. `children`: step 2.

**Step 2: the module.** The language: `primer-language.md`, and `surface-syntax.md` for its grammar. What an author of a module needs of it:
- *Marks* stand before the name, in this order: `unfoldable`, `abbrev`, `pub`. `pub` lets other modules name the thing. Mark a helper `pub` if a lemma's type names it: a user has to be able to write it.
- *Clauses* may match on any of the arguments; a later clause may have a name or `_` where one above it has a constructor (`primer.md`, §4.5). A variable that a clause does not use draws no complaint, unless it is spelled like a constructor, or nearly so.
- *An `unfolding` line* stands between a signature and its clauses, and may name several definitions: `unfolding f g`. It holds for the checking of that one body. On an operation it says which abstract helpers the operation computes through.
- *A lemma* `abbrev pub l : … ` with `unfolding f` gives nobody the right to unfold `f`. Outside the module it is as shut as `f` is, and only its type is used.
- *`(i : 𝕀) → T [ i = 0 ↦ x | i = 1 ↦ y ]`* is the type of the paths in `T` from `x` to `y`: AnTT's equality. `λ _. x` proves it where `x` and `y` compute to the same.
- The module may declare further data types and definitions. A comment such as `-- (native)` means nothing to AnTT. There is no header line.

What holds of an extension's module in particular:
- Its name is `Prim.Native.` and ONE more segment.
- It sees the prelude, and by `use` the modules of the extensions that stand BEFORE yours in the list of step 5 and are enabled.
- Every declaration must be admitted: an `axiom`, a hole or a refusal keeps every session with the extension on from starting (run: `a_module_with_an_axiom_or_a_hole_does_not_start`).
- While it is checked nothing of YOURS is bound, so write your type's values with constructors there, not literals. The extensions before yours are bound already: `Char.antt` writes `nat`'s numerals, and its `compare` answers there.
- The kernel checks it at the start of every session with the extension on, also where it comes from the cache. Keep it small, and put further lemmas into an ordinary library, as `lib/native` is for `nat`.
- Export each clause of an operation as a lemma, proved under `unfolding`: at anything but literals that is all that a user has.
- A family of lemmas can stand in a *child module*. `children` lists them, each under its whole name, the module's and one more segment, with its text; no `mod` line declares them. They are checked in that order, after the module and before anything of yours is bound (run: `a_child_module_is_checked_before_the_binding_and_walked_after_it`). A child names the module by `use` lines, sees its private names and the children before it, and may unfold the operations. It may be spelled like a definition of the module, and not like a record or a data type. All that is said here of the module holds of it too. A user writes `use Prim.Native.Bit.xor`, and then `xor.off`.
- A child `M` may bring *core text*, listed in `children` as `M.core` (so no child is named `core`). The kernel checks it just before `M`'s own text, with no elaboration, so a large body of proofs is quick to load. The data types, constructors and definitions that it names directly under `M` are public there, with explicit arguments and no fixity. It may have no axiom, record or level parameter. `Prim.Native.Nat.Arith` is made so (`tools/arith/make.sh`).

**Step 3: the literals** (`ScalarLiterals`).
- `sort`: the data type's whole name, which begins with the module's: `Prim.Native.Bit.Bit`.
- `shape`: for each constructor, in the order declared, what each field is. `Field::Own` is the type itself (`suc : ℕ → ℕ` is `[Own]`). `Field::Of("nat")` is the type of an extension bound earlier. (`nat`'s payload, if you build on it: the number's bytes, the least significant first, with no zero byte at the end; zero is the empty string.) `Field::Proof` is a *proof field*: it has no payload, and duty 5 is about it (`char : (n : ℕ) → IsScalar n → Char` is `[Of("nat"), Proof]`).
- `peel`: one constructor layer of a payload: which constructor, and its fields' payloads, proof fields left out. `construct`: the inverse. `is_canonical`: whether bytes are a payload.
- `witness`: one payload. At the binding the kernel opens it all the way down, to see that the type has an element without literals.
- `print` and `parse`: a literal as text. In the surface language a literal is written as a numeral or as a quoted text, and means what the expected type says. `parse` is handed the number in decimal digits (`0x1f` as `31`, `1_000` as `1000`, `b'a'` as `97`; a decimal numeral keeps its leading zeros), or the quoted text with its quotes. Several texts may give one payload. `None` says that the text is no literal of yours, and the declaration that wrote it is refused. `print`'s text is what messages and goals show for a literal. Core text (`.core.antt`) cannot write a literal, but in a module that an extension ships.

**Step 4: the operations.**
- `ops`: the whole names of the definitions that you compute; an operator with its holes, `Prim.Native.Nat.◌+◌`. `reduce` and `cost` know an operation by its place in this list.
- The definition's type must be WRITTEN `S₁ → … → Sₖ → R`, with at least one argument and no level parameter. Each `Sᵢ` is a type that carries literals, yours or one bound earlier. `R` is such a type, or an *enumeration*: a data type that is in no `mutual` block, has no parameters, and whose constructors have no fields (`nat`'s `Ordering`, the toy's `Same`). It may stand in your module.
- `reduce`: returns `Result<Produced, Error>`: `Ok(Produced::Lit(payload))` where `R` carries literals, `Ok(Produced::Con(k))` for constructor number `k` of an enumeration, counted from 0. An implementation returns `Err` with `ErrorKind::Internal` for an operation index or arity it does not handle, `ErrorKind::InvalidLiteral` for a payload that is not canonical, and `ErrorKind::ResourceLimit` for a canonical payload past a bound that `cost` charges past every step limit. Called directly, the default `reduce` returns an `ErrorKind::Internal` error saying that `ops` lists the operation but `reduce` is not defined. A session never gets that far with operations that no kernel knows: it refuses the extension before it evaluates anything (read: `Chosen::of` in `crates/antt-elab/src/session/kernel.rs`).
- `cost`: the default is 1. A call too dear for the step limit never runs: `nat` charges `u64::MAX` for a power that may pass 2³⁰ bits (a direct `reduce` call for such a power or shift returns `ErrorKind::ResourceLimit`), and `string` charges for validating the whole text on every operation, including `len`, `char_at` and `slice`.

**Step 5: register it.** In `crates/antt-native`: the Rust as `src/<name>.rs`, the module's text as `modules/<Name>.antt`, and an entry in the list `ALL` of `src/lib.rs`, after what it requires, with `comes_with_antt` returning true. The `antt` command builds its registry from that list. (A host of its own builds one over its own list: `NativeRegistry::new`. Runs under registries whose added extensions state different names, requirements, operations or modules, or stand in another order, share no checked file or record pack. Two that differ only in Rust code do share them, so give each its own cache folder. Give all steps of a build one registry, because what a step hands on doesn't say under which it was made.) One with literals also wants its code in both kernels and in the elaborator's values (`native.rs` of `kernels/judge` and of `crates/antt-values`; in the proved kernel with its proof), and its sort in `session/kernel.rs`. A cached file is good for one build of AnTT alone, so no cache keeps the answers of an older `reduce` (read: `crates/antt-elab/src/artifact.rs`, "VALIDITY").

Three extensions ship there: `nat` (num-bigint's naturals), `char` and `string` (Rust's). Read them beside this page. (`list` is a name so far, and binds nothing.)

## 8. How our three are held to it, and how to hold yours

| what | looks at | cannot see |
|---|---|---|
| the warning, at every session's start | duties 7 and 8, for all inputs at once | values |
| our test of the duties (not published) | duty 6 itself, for each of our 20 operations at sampled and edge literals, asked of the kernel and of the reference checker, which trusts no extension; that the warning is silent on the three and speaks on modules that break duty 7 or 8 | inputs between the samples; a number past some hundreds of thousands on which the clauses recurse |
| `crates/antt/tests/native_ops_law.rs`, `native_text_law.rs` | the values, against a copy of each module in which everything is an `abbrev` | a stuck definition |
| `crates/antt-native/tests/nat_second_oracle`, `crates/antt/tests/native_ops_large.rs`; seven known answers that `nat` is asked at each binding | `nat`'s values at large numbers, against other arithmetic | a stuck definition |
| the unit tests in `crates/antt-native/src` | duties 2 to 4; `char`'s go over every character | |

All of these ran before every change.

**Yours, in AnTT's tree.** A change under `crates/antt-native` owes `./devloop.sh --landing --kernel`.
1. Write unit tests for duties 2 to 4 beside your Rust: over every payload, if there are few.
2. Add the extension to `ALL`. Two tests then fail until you have done what they ask: `antt-native`'s own test pins the list of names, and so does `crates/antt/tests/cli_native_flag.rs`, in the words that `--allow-native-ext` prints when its list is missing.
3. `antt check --allow-native-ext <name>` on any module of a library that parses prints the warnings on duties.


## 9. What is not shown

- **That the laws follow from the duties is argued, not proved.** `kernel/sealed.md`, "The three laws", joins the two ways in which `f` at literals computes by duty 6. It is no proof of confluence.
- **That a definition of which the warning says nothing never gets stuck is argued,** by an induction that is written down nowhere yet. Published canonicity for closed terms does not cover it: a symbol is a free variable of the logic of faces, so the induction has to run over contexts that hold such variables. At `hcom` at a type that carries literals it has not been argued through. No counterexample is known.
- **Duty 6 is sampled for our three, and for nobody else.**
- **That no breach of duty 7 shows in surface text while duty 8 is kept is run for the roads of Appendix A, and argued beyond them.** Not tried: a Rust host's own resolver or plug-in that names a module below `Prim.Native.<Name>`.
- **Stability under substitution, and under restriction to a face, with a stuck definition:** not shown either way.
- **Where an honest operation is unfolded, its definition still runs by its clauses.** At a huge literal a comparison through `u` can stop at the step limit where the same through `f` answers (argued). That is a limit met, and no wrong verdict.

## Appendix A: the runs

In the kernel an abstract `f` is a *sealed constant* `f : A [ψ ↦ u]`. `ψ`, its *face*, is a conjunction of symbols, and `f ≡ u` holds only where `ψ` is assumed (`kernel/sealed.md`).

**A wrong value** (run once). With `zero + n = suc n` put into `Nat.antt`, the kernel admitted a closed `bottom : ⊥`. A test holds that its sampling finds that module.

**Stuck, through the kernel's Rust API** (run, three scratch tests in the kernel's own harness). `f` is sealed over `u = λ m n. g (a m n)` and bound to the native sum. `a` is an honest sum. `g` is the identity, sealed under a symbol of its own. `h = λ k. k 2 3`, and `P` is ℕ at every numeral. With `ψ` assumed:
- `f ≡ u` holds and `f 2 3 ≡ u 2 3` does not: no congruence.
- `h u ≡ h f` and `h f ≡ 5` hold and `h u ≡ 5` does not: no transitivity. Among six terms eight triples break it there, and none does with nothing assumed.
- `zero : P (h f)` and `λ x. x : P (h f) → P (h u)` are admitted and `zero : P (h u)` is refused: typing is not stable under conversion of the type. That function applied to `zero` is admitted, and what it computes to is that same `zero`: no subject reduction.
- With `g` open, or with `f` not bound, nothing breaks.

**In surface text** (run). One file outside the module, with `nat` on: `◌⊕◌`, an `abbrev` with the very clauses of the module's sum; `h k = k 2 3`; `P zero = ℕ`, `P (suc n) = P n`; and nine claims, each under `unfolding ◌+◌`.
- *The module as it ships:* all nine are refused: `◌+◌` cannot be unfolded there.
- *The sum marked `unfoldable`:* the session starts, and all nine are admitted.
- *The sum through an abstract identity* (`zero + n = hidden n`)*, not marked:* all nine are refused, as for the shipped one. With the nine `unfolding` lines taken off, only `h ◌+◌ ≡ 5` is admitted, which the Rust answers: of each law's claims the first is refused already.
- *Both:* the session starts. `◌+◌ ≡ ◌⊕◌` is admitted and `2 + 3 ≡ 2 ⊕ 3` refused. `h ◌⊕◌ ≡ h ◌+◌` and `h ◌+◌ ≡ 5` are admitted and `h ◌⊕◌ ≡ 5` refused. `cast x = x : P (h ◌+◌) → P (h ◌⊕◌)` and `cast zero` are admitted, and `zero` is refused at the same type.
- *The same three refusals by two other roads:* the sum not marked, and a definition `twice` that unfolds it marked `unfoldable`, with `unfolding twice` outside; and the sum marked `abbrev`, with nothing unfolded outside.

**Other roads to a place where both equations hold** (run once, on a build of AnTT with debug assertions).
- *A module below the extension's,* which would have the right to unfold: no user's project can make one, and the extension's own children are checked before the binding. A library named `Prim`, a library named `Prim.Native.Nat`, and folders `Prim/Native/Nat/` under another library are each refused before anything is checked.
- *Core text,* which can write a symbol: with the flag on, a core text does not see the extension's module or its symbols (`UnboundName`). One that declares the same names itself gets `f ≡ u` under its symbol, and not `2 + 3 ≡ 5`, with the flag or without: `antt check` binds nothing in a core file. (`antt-core` does bind, and its inputs see the symbols, so both equations can hold there: section 3.)
- *An axiom or a hole:* none can stand in an extension's module (section 7, step 2), and the built-in modules that it can `use` declare none (read). So that part of duty 7 can be broken only by a Rust host that binds by the kernel's calls.

## Appendix B: what refuses to start

Each is a fault of the extension, not of the files checked (read).
- *When the registry is built, by a panic:* two extensions of one name; a name spelled otherwise than in step 1; a requirement that names no registered extension, or the extension itself; a `sort` or a name in `ops` that lies outside the extension's own module; more than 32 extensions.
- *When the flag or the key is read:* an unknown name, a name given twice, a requirement not named.
- *When the session starts:* a module's name of another form than in step 2; a module that does not parse, scope or elaborate, or in which some declaration is not admitted; a child's name of another form than in step 2, or one that its parent already bears as a module, a record or a data type; children listed by an extension that ships no module; a core text with no child, or with what it may not have; no data type of the name `sort`, or no definition of a name in `ops`; and what the two binding calls refuse, next.
- *At the binding of the literals* (`Globals::bind_native_literals`): the type has several sorts, parameters, level parameters, indices or a path constructor; its constructors' fields are not `shape`; a proof field's type reaches a definition that has no body to compute by and is no bound operation; the witness is not canonical or does not open.
- *At the binding of an operation* (`Globals::bind_native_op`): the definition is assumed; it has level parameters; its type is not as in step 4.

## Appendix C: the interface, as `crates/antt-terms/src/native.rs` has it

Without its comments. A test holds this listing to the source.

```rust
pub trait NativeExtension: Send + Sync + fmt::Debug + 'static {
    fn name(&self) -> &'static str;
    fn requires(&self) -> &'static [&'static str] {
        &[]
    }
    fn summary(&self) -> &'static str;
    fn scalar(&self) -> Option<&dyn ScalarLiterals> {
        None
    }
    fn module(&self) -> Option<NativeModule> {
        None
    }
    fn children(&self) -> &'static [NativeModule] {
        &[]
    }
    fn comes_with_antt(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NativeModule {
    pub name: &'static str,
    pub source: &'static str,
}

pub trait ScalarLiterals: Send + Sync {
    fn sort(&self) -> &'static str;
    fn shape(&self) -> &'static [&'static [Field]];
    fn witness(&self) -> Vec<u8>;
    fn peel(&self, bytes: &[u8]) -> Peeled;
    fn construct(&self, con: u32, fields: &[&[u8]]) -> Vec<u8>;
    fn is_canonical(&self, bytes: &[u8]) -> bool;
    fn print(&self, bytes: &[u8]) -> String;
    fn parse(&self, text: &str) -> Option<Vec<u8>>;
    fn ops(&self) -> &'static [&'static str] {
        &[]
    }
    fn reduce(&self, op: usize, _args: &[&[u8]]) -> Result<Produced, Error> {
        Err(Error::new(
            ErrorKind::Internal,
            format!("the extension lists operation #{op} in `ops` but does not define `reduce`"),
        ))
    }
    fn cost(&self, _op: usize, _args: &[&[u8]]) -> u64 {
        1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Own,
    Of(&'static str),
    Proof,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Produced {
    Lit(Vec<u8>),
    Con(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peeled {
    pub con: u32,
    pub fields: Vec<Vec<u8>>,
}
```

**What the kernel promises of the arguments that it passes** (read: `crates/antt-terms/src/eval.rs`, `peel_lit`, `fold_con`, `intern_lit`, `native_answer`; `check.rs`, the scope pass).
- `peel`, `print`, `reduce` and `cost` see canonical payloads only. A written literal has passed `is_canonical`, and so has every payload that your own methods gave back, but for the test of duty 3: what `construct` gives goes to `peel`, and what `peel` gives goes to `construct`, before `is_canonical` is asked of it. Only `is_canonical` and `parse` see arbitrary input. Nevertheless, the shipped extensions' `reduce` validates every argument and returns `ErrorKind::InvalidLiteral` for a non-canonical payload, and the kernel refuses a call whose `cost` is past its step limit before calling `reduce` (a direct call past a bound returns `ErrorKind::ResourceLimit`).
- `reduce` and `cost` get an `op` that is a place in `ops`, and one payload for each argument of the bound definition's type, each of that argument's type. The kernel charges `cost` before it calls `reduce`.
- `construct` gets a `con` within `shape`, and one canonical payload for each field that is no proof field. It is asked only where each proof field's type has computed to the record type with no fields. Where it has not, the constructor stays a constructor: `λ p. char 55296 p` is honest text and no literal.
- `con`, in `Peeled`, `construct` and `Produced::Con`, counts the constructors from 0 in the order in which the module declares them. **No check at the binding can see two constructors with the same fields change places.** That is a breach of duty 6.
- A panic in your code unwinds through the kernel as a failed check of the kernel's own does: where a load is checked in parallel it is caught for the item in hand, and at a call that admits one item it goes on to the caller (read: `peel_lit`'s comment). What the `antt` command then prints has not been tried.

## Appendix D: what registering `bit` would change

| file | change |
|---|---|
| `crates/antt-native/src/bit.rs` | the Rust above, with `include_str!("../modules/Bit.antt")`, and so for the child |
| `crates/antt-native/modules/Bit.antt`, `Bit/xor.antt` | the module and its child, above |
| `crates/antt-native/src/lib.rs` | `pub mod bit;`, and `&bit::Bit` as a further entry of `pub const ALL: &[ExtensionRef] = &[&nat::Nat, &list::List, &char::Char, &string::Text];`; the test below it pins `r.names()` |
| our test of the duties, `samples` | an arm `Some(("Prim.Native.Bit", _)) => …` that gives all four pairs, each as `Sample::new(vec!["0".to_string(), "1".to_string()], 0)`: the literals as `parse` reads them, and roughly how many layers of recursion the sample asks of the second checker |
| `docs/listing.md` | your payload's encoding, at `lit` |
