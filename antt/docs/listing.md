# The listing: what `antt print X.oantt` writes

*The grammar of a checked module's listing: its items and the s-expression notation of their terms.
How names, binders and the mark `x@k` work, and what is promised about the format, is `packaging.md` §4.3a; this file adds the heads and the order of their parts.
The printer is `print` in `crates/antt-text/src/binary.rs`, which is the list of record.*

Where this grammar comes from, so that nobody overrates it: it was written down from the reader of the reference checker, which was itself made from samples and from a description of the printer.
Measured once, the reader read all 34,948 items of lib, the ports, the built-in modules and the accepted surface fixtures by it, and the reference checker then accepted all but nine, on which it had no answer, so a head those items use is read as the kernel means it.
Without the heads `def` and `eapp`, and the mark on every variable that is applied, three kinds of text could be read two ways (`packaging.md` §4.3a).
Five heads occurred in none of them then (surface texts draw all five now): `box`, `cap`, `tcoe`, `fcoe`, `clam`.
For those the items of all 303 core fixtures under `fixtures/accept` were printed once as listings, with a separate tool: each of the five occurs in 6 to 15 of them, and the reference accepted all 2,083 items.
`lit` (new in format 16) occurs in lib/native's modules, in the built-in modules `Prim.Native.Char` and `Prim.Native.String`, and in what uses them.

## The file

Lines that start with `--@` come first: the artifact's header, one `key value` a line (`module`, one `import` per imported module, `natives`, and others: `tooling.md`, "A checked file as JSON", has a table of every line).
Then the items, each after what it mentions and starting in column 0. A module that was not admitted whole has a listing too: the header's `refused` and `skipped` lines name the declarations that were not admitted. A part of a module (`packaging.md` §4.3a, "Parts") has a comment line before each cluster of items, and a definition whose body the part leaves out has no `=` line: only the comment line after it tells it from an assumed one. A source-only mark has its header alone.
Then comment lines (`--`) on what the module read of other modules.
A term is written out as a tree, though the file's nodes are shared. An item that has more than 5,000,000 nodes as a tree, or nests too deep for the stack, has no listing: `antt print` puts comment lines in its place, with its name and, if that can be listed, its type, lists the other items and exits 3 (nothing is wrong with the file). A listing that would be longer than 512 MiB, or a file whose names, counted at each use, pass the reader's allowance, is refused whole, also with exit status 3.
The tokens, comments, quoting and layout are the core text format's (`crates/antt-text/src/lib.rs`; for what stands between a name's quotes, "Names" below).
The printer writes no comment but whole lines that begin with `--`.
Where it cannot print a part of an item there is no listing.
A reader whose yes is to cover the whole listing (the reference checker) takes any other comment, and any name that begins with `‹`, for an error all the same.
That reader also takes bare digits that begin with a zero, `0` apart, for a name and no number; it stops where an external field's type is `I` or names a sort of its own declaration, and at a system as an index term of a sort in a header.
A name stands bare only if it reads back as that one name whatever stands before and after it; otherwise it is quoted. So a name that begins or ends with `-` is quoted: `{-a}` would open a block comment and `{b-}` close one. Most names that AnTT made hold an `@`, and those are quoted too: `"M.f.@unfolding"`, and with a mark `"f.@elim"@0`.
A number stands bare as a label of a `Sg` or `rec`, as a projection's label, and where a variable means such a label (a label binds in the fields after it, and a variable is written as its binder is), if it is spelled as one writes a number, in at most nine digits: `01` is quoted. Everywhere else a name spelled like a number is quoted: `(lam "7" "7")`, `(def "7")`, `{"0"}`. So a declared record's field `7` is `"7" : t` in the header and `"7"` as a variable, and `(. r 7)` in a projection. (An honest module can have one: an auxiliary definition made under an unnamed component of a `×` type has binders spelled `0`, `1`.) For the mark `x@k` a label `7` and a binder `"7"` are one spelling.
A character that cannot stand for itself between quotes is escaped ("Names", below).

```
definition   f {α β} : t                    -- the level parameters are left out when there are none
             f = t
assumed      f {α β} : t                    -- no = line: admitted by its type alone (an axiom; under --allow-holes also a body that has holes or was refused)
sealed       sealed f {α β} : t             -- no = line: a sealed constant (kernel/sealed.md)
symbol       symbol p ≤ t                   -- a proposition symbol with its bound, always written, ⊤ too (kernel/sealed.md)
record       record R {α β} (p : t) … : Type ℓ where
               l : t                        -- one field a line
data         data {α β} (p : t) … X : (x : t) → … → Type ℓ | Y : … where
               c : (x : G) → … → X p … e … [φ ↦ t | …]      -- one constructor a line; the boundary only if it has one
field type   G ::= t                        -- an external field
                 | 𝕀                        -- a dimension
                 | X p … e …                -- a recursive field; X is a sort of this declaration ("A sort in a header", below);
                                            -- the parameters p are variables, marked by the same rule as any
                 | ((z : t) → … → X p … e …)    -- the same with infinitary domains
```

In a `data` header the level parameters and parameters come before the first sort's name, unlike in the text format.
After `Type` in a header a level needs no brackets.

**A sort in a header.** In a constructor's line the sorts of the declaration are names like any other, bound outside everything else in the line.
A sort is written as a variable so bound would be. It stands bare where no nearer name has its spelling and it is none of the seven constant words (`I i0 i1 F top bot *`). Otherwise it has the mark: `D@1` under one nearer `D`, `F@0` for a sort named `F`.
So one bare word as a field's type is read as it would be in a term: one of the seven words is the constant, and any other word is the nearest name of its spelling. If that name is a sort, the field is recursive.
- **Which names a sort's mark counts**: those a variable's mark counts at the same place. At a field's type and at the target's head these are the parameters and the external fields before it, and in a recursive field's type also the binders of its domains. A recursive field and a dimension bind in the boundary only, so they are not counted: `c : (D : D) → D`, a recursive field named like its sort, is all bare.
- **The sorts are bound outside the parameters**, those of a `mutual` declaration alike. With a parameter `D` the sort `D` is `D@1` in every constructor's line, and `D@2` under one more `D`.
- **Only a lone word can be either.** `D p e`, several words with no brackets around them, can only be a sort applied. A head there that does not mean a sort by this rule, such as a bare `D` under a variable `D`, is a fault of the listing, and a reader refuses it.
- **A listing does not say which printer wrote it.** In `data D : Type 1 | E : Type 1 where`, `c : (D : (Type 0)) → (r : D) → E`, an older listing's `(r : D)` meant the sort. By this rule it is an external field: another declaration, and well formed. So a listing is read by the reader of its printer's own commit.

Core text has a declaration's own sorts in the same place, outside the local bindings ("What a name means in core text", below). What a mark counts differs: in core text a recursive field and a dimension count too.
A sort named `_` goes by the same rule. Every name that a mark counts there is counted even if it is spelled `_`, an unnamed external field's included: in `data _ : Type 1 where`, `c : (_ : (Type 0)) → _@1`, the target is the sort.
(Were a sort to stand bare whatever is nearer, a variable of its spelling, as a lone field's type, would be written `D@0`. A header in which a sort is spelled like a nearer name or like a constant word could then be read two ways, and the reference checker's reader would stop there. An honest file could meet that: one that belongs to no project and declares `data F`. No command lists such a file yet; a Rust caller can.)

## Names

*How a name that a text could not otherwise hold is written between quotes, in core text and in listings alike. The kernel does not refuse such a name, so the printers escape. Both readers and the printers take it (`antt_text::names`; the reference checker's lexer). "Today" below is the state before any of that, and "then" the state since.*

*Where AnTT falls short of it: a message of AnTT's about a core file states a name as it is, and the whole message is then made fit for one line, with an escape for the line end and for every character no text may hold. So a double quote or a backslash in a name stays as it is there, and the empty name is written as nothing. As a variable `_` has a spelling only where it is a label or a declared record's field. (`"_"` and `_` are one token.) In core text a name that cannot be renamed (a label, a declared record's field, the `*` under which `λ [φ].` binds its proof) hides whatever else is spelled like it. What is meant past it the printers write with a mark, `c@1`, `"*"@1` ("What a name means in core text", below); printed without the mark it would be read as something else. `antt nf` and `antt type` take the name on the command line as it is, not by its pieces. The `--@` header lines of an artifact are printed as the file has them.*

**The characters that cannot stand for themselves in a quoted name**, called E below, are exactly:
- `"` (U+0022) and `\` (U+005C);
- the line end, U+000A;
- every character that no AnTT text may hold anywhere: a control character (General_Category Cc), white space (the property White_Space) other than the space and the line end, and every character of the generated table `crates/antt-text/src/invisible_table.rs` (invisible, blank, format, private-use, right-to-left and unassigned characters, by Unicode 15.1.0).

The space is not in E, also at a name's ends. In a lexer with a test `is_forbidden` for the characters that no text may hold: `c == '"' || c == '\\' || c == '\n' || is_forbidden(c)`.

**A quoted name** is `"`, then zero or more pieces, then `"`. A piece is
- a character that is not in E, which stands for itself; or
- `\u{H}`, which stands for the character with the code H, and that character must be in E. H is one to six hexadecimal digits, in lower case, with no leading zero, except that U+0000 is `\u{0}`.

**Everything else is a lexical error**:
- inside quotes, a backslash that does not begin such a piece (`\n`, `\\`, `\u{}`, `\u{12`, seven digits, upper case, a leading zero, a code that is no Unicode scalar value);
- an escape of a character that is not in E (`\u{61}`);
- a backslash outside quotes and comments, wherever it stands, also in a word or after a projection's dot (but AnTT's own reader takes a native literal, `\nat 5`, in core text);
- an opening quote with no closing quote on its line (a raw line end is in E, so it is no piece).

So a name has exactly one quoted spelling, for one version of the table.

**`""` is the empty name**, a name like any other, also as a label. **No reader may use the empty string, or any other string that a text can spell, inside itself for a binder that cannot be named.** With the escape a text can spell every string. So the placeholder is no string at all: an option, or a flag beside the name. (`_` alone will not do in core text's readers: they find a label `_`.) With the empty string, `Path A "" ""` would resolve to the hidden dimension of the path, which is a false reading.

**In a comment line and in a line of a report a name is never written raw.** It is written as its pieces, without the quotes, that is the inside of its quoted spelling; or, where the line has it in quotes today (a listing's `-- "NAME": assumed — …`), in its quoted spelling. The empty name alone always keeps its quotes: `""`. Neither form holds a line end or a control character, so a name cannot end a line or forge the next. A name with no character of E in it is written as it is today. This holds of the comment lines a printer writes (`--   interface    Prim.Id 45bf…`) and of every line or message in which a READER states a name it has read: `PATH: accept NAME`, `reject […] NAME: why`, "`x` is not in scope". Also of a name inside a term, a type or a token that a message shows, and of `x@k`. Where a line is searched for a name, it is searched for the pieces.

**Reading the pieces back.** Two names never have one pieces form: the backslash is in E, so a backslash there always begins an escape, and a raw `"` never stands there, so `""` can only be the empty name. After `accept ` and `ASSUMED ` the pieces run to the end of the line, and nothing may trim them: a name may begin or end with spaces, or be nothing but spaces. In the other three kinds a name that holds `: ` cannot be cut from the reason, as today. Where a comment line holds more than one name, or a name and something else (`NAME HASH`, `DATA CONSTRUCTOR`, `a, b`), a name with a space or a comma in it cannot be cut out, as today. So no verdict may rest on a comment line.

| the name | today | then, in a term | then, in a comment or report |
|---|---|---|---|
| `a"b` | core text: `"a"b"`, which reads as something else; listing: refused | `"a\u{22}b"` | `a\u{22}b` |
| `a`, line end, `b` | the same | `"a\u{a}b"` | `a\u{a}b` |
| `a\b` | `a\b`, bare | `"a\u{5c}b"` | `a\u{5c}b` |
| a zero-width space | written bare, and both readers then refuse the whole text | `"\u{200b}"` | `\u{200b}` |
| the empty name | `""`, a lexical error | `""` | `""` |
| `std.Path.refl`, `-a`, `a b` | `"std.Path.refl"`, `"-a"`, `"a b"` | the same | `std.Path.refl`, `-a`, `a b`, as today |

**A later Unicode table.** Both readers and the printers of one build share one table. A newer table takes code points out of E (Unicode 16.0 and 17.0 have already assigned 9,988 that this table refuses). A listing from an older build that escapes one of them is then refused by the newer reader as a needless escape, and a newer listing is refused by an older reader, as it is today. Neither is ever read as something else. A program that gives no verdict, such as a translator, may decode any well-formed escape and needs no table.

**Why one form, and not `\"`, `\\`, `\n` beside it.** Each short form is one more rule in two lexers and a printer. **What it costs**: the backslash is an ordinary name character in the surface language, and `◌\◌` is a natural name for set difference. None exists today, but one would print as `"◌\u{5c}◌"` in core text and listings. If that weighs more, `\\` as the backslash's only spelling keeps every property above.

**Why not Lean's way** (anything up to the closing mark, line breaks included): a text holds only what a reader sees, no token runs over a line's end in either lexer, and the closing mark itself would still have no spelling.

**Bare or quoted is still two spellings to a reader**: `x` and `"x"` read alike, as today. People write core text too, so needless quotes are not to be refused.

**A name that begins with `‹`** is refused in a listing by the reference checker's reader, because the printer's marks began so. No listing with a mark comes out of the printer; an older listing can hold one. The lock can be lifted some day, with the line in `docs/listing.md` that states it, or such names stay unjudgeable: it is kept for now.

## What a name means in core text

*The rule of what binds what, and of the mark for a name that a nearer binding hides, for both readers of core text to be built from. It was written by whoever keeps the printer (`crates/antt-text`). Both readers read so, and the printers write so.*

**What binds a spelling `x` in a term**, and where:
- `λ x (i : 𝕀) (φ : 𝔽). t` and `⟨i j⟩ t`: each name in `t`;
- `(x : A) → B`: in `B`. In a group, `(x y : A) → B`, both names bind in `B` alone: `A` is read outside the group and sees neither;
- `let x : A = t in u`: in `u` alone;
- `Ext (i j. A) [φ ↦ u | …]`: in `A` and in every `φ` and `u`;
- a line `(i. A)`, of `PathP`, `coe`, `fcoe`, `tcoe` or a side of `box`: in `A` alone, so not in `PathP`'s ends, `tcoe`'s `⟨ē⟩` or the `u` of `φ ↦ (i. B) u`;
- a tube `φ ↦ i. u`, of `hcom` or `cap`: in `u` alone, not in `φ`;
- a named component `(x : A) ×`: in the later components. The place numbers of a `×` type bind nothing, not even beside a named component;
- a label `x` of a record type `{x : A; …}`: in the later fields' types. A label binds whatever its spelling, `_` too: in `{_ : A; z : _}` the type of `z` is the first field. A label that is a number binds under that number: after `{7 : A; …` a later field means it by `"7"`;
- `λ [φ]. t`: it binds the proof in `t`, under the spelling `*`. Bare `*` is the constant; `"*"` is the variable;
- a declared record's parameters: each in the later parameters' types, the universe and every field's type. Each field: in the later fields' types, a field `_` too;
- a data declaration's parameters: each in the later parameters' types, every sort's declared type and every constructor's type. (A parameter `_` binds nothing, and a constructor's target names the parameters: so a declaration with such a parameter can have no constructor in core text. Core text's printers give it another name.) A declared type and a constructor's type are terms, and their `(x : A) →` bind as any other does. So an index's name reaches the later indices and no constructor; a field's or a dimension's name reaches the rest of its constructor's type, the target and the faces included;
- in every other of these places `_` binds nothing: `λ _.`, `(_ : A) →` (a constructor's field too), `(_ : A) ×`, `let _`, a line, a tube, a parameter. Neither does an unnamed `A →`, `[φ] →` or `A ×`, a label of a literal `record {x = t; …}`, a face `φ ↦ t`, or `Path A a b`.

Where one binder binds several names, `λ x x.`, `(x x : A) →`, `(i i : 𝕀)`, `(φ φ : 𝔽)`, `⟨i i⟩`, `Ext (i i. A)`, the later of two alike is the nearer.

These are the **local bindings**. Outside them stand, in this order: in the types of a data declaration's constructors, and nowhere else in it, the sorts of that declaration; the **top-level item** named `x`, which is a definition, sort or record declared before this declaration, or else the constructors of that name (never both); the **built-in** `Prim.x`. The constructors of a name are those of earlier declarations and, in a constructor's type, those of its own declaration that were read before it. Together they are ONE binding. Where a name, unmarked or marked, reaches a binding of two or more constructors, that is `AmbiguousName`.
The spelling `_` has for local bindings the labels of record types and the fields of declared records so named. Outside them it is a name like any other: a declaration's own sort in its constructors' types, or a top-level item, which may be a definition, a sealed definition or a symbol too (`_ : A`, `_ = t`, `symbol _`). That is what `_` means where no such label or field is in view, also under `λ _.`; past one label `_` it is `_@1`, as with any other name. (Behind a declaration's own sort stands no item of its name, `_` or any other: a sort may bear no name that is taken, nor may a constructor of the declaration repeat a sort's name.)

**Nothing else is a top-level item, but a built-in under its full name** (`"Prim.Equiv"`, below). The kernel's four own definitions for the Kan rules (`hcom:V`, `coe:V/along`, `coe:V/across`, `hcom:composite`; `docs/kernel/universe.md`) are no items that a text can mean: `t = "hcom:V"` is `UnboundName`. But their names are taken: a text that declares one is `DuplicateDefinition`. (Which of two faults in one declaration is reported, the rule does not say, and the readers differ: of a definition or record whose name is taken and whose type or body means a name that is not in scope, AnTT says `UnboundName`, the reference checker `DuplicateDefinition`.)

**The bindings of `x` at a place** are its local bindings there, and then what stands outside them, nearest first.
**An unmarked name `x` means the first of them. A marked name, `x@k`, means the one after `k` of them have been passed over.** If there is none, `x` is not in scope (`UnboundName`).

**Where no marked name may stand** (a parse error): where a level is read (levels are a namespace of their own, and no binding of a term's spelling; there `_` is a name like any other: `g {_} : Type (_ + 1)` has the level parameter `_`, and `g {_ _}` declares it twice, a parse error); after `elim`, where the name is looked up among the sorts of earlier declarations alone, so that nothing hides it; where a label is declared or given; and wherever a name is bound (a binder, a parameter, a level parameter, the name of a declaration, constructor or field, and the name that begins `f = t`).
After a projected label, and after the `c` of `D.c`, an `@` is never a mark (see below).
**A marked name stands wherever else an unmarked name may**: with level arguments, `c@1 {ℓ}`, and before a dot. `x.f` is the constructor `f` if what `x` means is a sort, and otherwise a projection; `x@k.f` is read likewise, with what `x@k` means in the place of `x`. So `D@1.c` is the constructor `c` of the sort `D` that one nearer `D` hides. **Parentheses count there**: only a name that itself stands right before the dot is read so. `(x).f` is the projection `f` from the term `x`, whatever `x` means: `(D).c` is a projection from the sort's type former and not the constructor, and so are `(D@1).c` and `((D)).c`; `(Prim).x` is a projection from what `Prim` means, and `UnboundName` where it means nothing. (Level arguments themselves stand right after a name, or after the one label that follows a name, and never after a `)`: `(g) {ℓ}`, `(X.c) {ℓ}`, `(X).c {ℓ}` and `x.a.b {ℓ}` are parse errors. A `{` there begins an argument, a record type: `(g) {}` and `(r).f {x : A}` are applications. Right after a name, or after that one label, a `{` that is followed by `}`, or by a label and `:`, begins a record type too: `g {}`, `g {x : A}` and `x.a {}` are applications. Not so after `elim X`, where a `{` always begins the level arguments: `elim D {}` and `elim D {x : A}` are parse errors. Level arguments after the label want a sort before the dot, or the module `Prim` where nothing is bound under that name: `Prim.Equiv {ℓ} A B` is the built-in at its level arguments, and `Prim.nope {0}` is `UnboundName`. Else `x.f {ℓ}` is a parse error, also where `x` means nothing at all or two constructors, and that is said before `UnboundName` or `AmbiguousName` would be.)

**A point constructor takes its fields from the application that its own name heads, and parentheses end an application** — `c t …`, or `D.c t …`, is the constructor at exactly its fields: it has as many arguments as the constructor has fields, or it is a parse error. In `(c t …) u` the arguments are those inside the parentheses, and the whole is that term applied to `u`. So `(suc zero) zero` is `suc zero` applied to `zero`, and `(zero) zero` is `zero` applied to `zero`; `(cons a) b` gives `cons` one field and `(suc) zero` gives `suc` none, and both are parse errors; so is `(suc).f`. For every other name at a head they make no difference: `(f a) b` and `f a b` are one term.
The printers write these parentheses for the two kinds of term that need them: a point constructor at its fields that is applied further, and a sort's type former without level arguments that is projected from. No typing rule accepts either, so they stand only under a face that cannot hold (`kernel/raw-terms.md`, section 8).

**The module `Prim` is no binding.** `Prim.x` is the built-in only where the spelling `Prim` has no binding at all: a local, a label or a top-level item of that name hides the module. `Prim@k.x` is never the module: it is read like any `y@k.x`. The built-in can be written `"Prim.x"`, which only a local of that whole spelling hides.
A built-in under its full name, `"Prim.Equiv"`, is one quoted name, and a top-level item of that name that stands before every declaration: a text that declares that name is `DuplicateDefinition`, and a local of that spelling hides it.

**When `@` is a mark**: exactly when the last character of a name, or its closing quote, stands right before it and one of the ten characters `0` to `9` right after it. A name, here, is a word that is neither reserved nor made of the ten digits alone, or a quoted name, and no dot touches it on its left. `_` is a name, and so is `𝟏`. Then the digits up to the next character that is none are `k`. If that next character could continue a word, as in `c@12x` or `c@1-- note`, it is a lexical error. (AnTT reports it at the digits, the reference checker at the name.) Otherwise the next token begins there: `c@1"x"` and `c@1(x)` are applications. A mark ends its name: in `c@1@2` the second `@` is extension application. Everywhere else `@` is extension application. A lexical error and a parse error are both of the kind `Parse`.
So `c@1`, `_@1`, `"a.b"@2`, `"7"@1` and `"*"@1` are marked names. These are not, and are cut as extension applications: `c @ 1`, `c @1`, `c@ 1`, `p@i`, `(f x)@1`, `c{- -}@1`, `7@1`, `*@1`, `r.f@1`, `r."f"@1`, `𝕀@1`, `?@1`, `p@𝟏`, `p@₁`.
`k` is written as one writes a number, and fits 32 bits: `c@01` and `c@4294967296` are lexical errors.
**`x@0` is a lexical error too**: a name has one spelling, as with the escape. (In a listing `x@0` has uses of its own.)
**A number has one spelling too, wherever it stands**. A word that is made of ASCII digits alone is a number, and is written as one writes a number: `0`, or digits that do not begin with `0`; and it fits 32 bits. Any other such word is a lexical error, reported at its first digit (`07x` is no such word: it is a name, and `r.07x` the label `07x`): at a label (`{07 : A}`, `record {07 = t}`), right after a dot (`r.07`, `D.07`, `r.4294967296`), as a level (`Type 01`, `ℓ + 01`), as an endpoint (`coe 00 1 (i. A) t`). After a dot this is the one exception to the rule that a word there is kept as it is written (`r.in` is the label `in`). A label or a constructor whose name is those very characters is written in quotes: `{"07" : A}`, `r."07"`, `D."07"`. The printers write a number in no other way. (The digits that may follow `?` belong to the hole's token, and are not read as a number. A listing has a rule of its own: there bare digits that begin with a zero are a name.) Without this rule `07` would be the number 7 at a label and wherever else a number stands, and after a dot the label `07`: one spelling, two labels. And `r.4294967296` was read.
The printers write a mark only where something is hidden. (What `Equiv@1` means under one local depends on whether an item `Equiv` was declared above. The printers write a built-in by its full name, `"Prim.Equiv"`, which does not.)

**How it differs from the listing's mark**: there `k` counts local bindings only, and no global is reached by it but a declaration's own sorts in its header ("A sort in a header", above); the proof is `*@k`, unquoted; white space around `@` does not matter; and every binder spelled `_` counts there, not the labels and fields alone.
**Why tight white space is no new idea here**: a projection's dot is told from a binder's dot by the white space around it, in both lexers. Printed text has spaces around the `@` of an extension application, always.

## Terms

A term is a word or `(head part …)`.
Where a term stands, an unmarked word after `(` is one of the heads below, whatever is in scope and whatever the file's items are called.

```
x   x@k                          a variable (packaging.md §4.3a); one that is applied is always marked
I  F  i0  i1  top  bot  *        𝕀, 𝔽, 0, 1, ⊤, ⊥ and the proof

(def f ℓ …)                      the definition f at its level arguments
(data X ℓ …)  (record R ℓ …)     a sort's, a declared record's type former
(elim X ℓ … κ)                   the eliminator of the sort X; the motives' universe comes last
(pcon X.c ℓ …)                   the constructor c of X, one with dimensions: a constant
(con X.c t …)                    the point constructor c of X at exactly its fields
(lit x [b b …])                  a native literal: the extension's name, then the payload's bytes in
                                 stored order, two hex digits each (for nat, little-endian with no
                                 trailing zero byte; for char and string, the text's UTF-8)
(t u)                            application, one argument at a time; t is x@k or begins with (

(Type ℓ)
(Pi x A B)                       also [φ] → B, as (Pi x (Prf φ) B)
(lam x t)  (ilam i t)  (clam α t)    λ over a term, a dimension, a cofibration
(lam* φ t)                       λ [φ]. t
(let x A t u)  (the A t)
(Sg (l A) …)  (rec (l t) …)  (. t l)     record type, record literal, projection t.l

(Prf φ)                          [φ]
(= r s)  (and φ ψ)  (or φ ψ)
(sym f)                          Υ f, the proposition symbol that `symbol f ≤ …` declares (kernel/sealed.md)
(sys (φ t) …)                    [φ ↦ t | …]
(Ext i (A (sys (φ u) …)))        Ext (i. A) [φ ↦ u | …]; more dimensions nest: (Ext i (Ext j (A (sys …))))
(elam i t)                       ⟨i⟩ t
(eapp e r)                       e @ r; more dimensions: (eapp e r s). Nothing is written after them
(Sub A φ u)  (in_s t)  (out_s t)

(coe r s (i A) t)  (fcoe r s (z A) t)
(tcoe r s (z X) t e …)           the index terms come last
(hcom r s A b φ (i u) ψ (j v) …) the cap b comes before the tubes
(cap r s A t φ (i B) …)          so does what cap is applied to
(box r s A a φ (i B) u …)        the cap a, then per side its face, its tube, the side
(V r A B e)  (vin r A B e u v)  (vproj r A B e t)
```

Levels are the text format's, `ℓ ::= n | α | α + n | (ℓ) | (ℓ) + n | ℓ ⊔ ℓ`. Beside a `⊔` the printer puts a sum in brackets: `(α + 1) ⊔ β`.
Nothing separates the levels of a row: `(def f α ⊔ β γ + 1)` has two.

## What has no listing

A listing holds one module's items.
Two kinds of item a module may mention are in no artifact, and so in no listing: what every surface session installs under `Prim` before the first module (`Prim.Id`, `Prim.J`, `Prim.Unit` and the rest; `docs/elaborator/s1-pipeline.md` §1.4), and a native extension's own module (`Prim.Native.Nat`, `Prim.Native.Char`, `Prim.Native.String`) with its child modules.
Whoever re-checks a module from listings alone has to get those elsewhere.
Their texts (`crates/antt-elab/prelude/*.antt`, `crates/antt-native/modules/**/*.antt`) checked as ordinary modules give items under other names.
They should be the items the binary has compiled in, but no listing holds those. (`antt print --standalone FILE` writes those that FILE rests on, as core text.)
