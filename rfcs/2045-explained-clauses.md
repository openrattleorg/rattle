- Start date: 2026-12-26
- RFC PR: (fill in after opening)
- Tracking issue: (none yet)

# Summary

Keep the reason for a contract next to the contract. A named clause gets one line of plain English in its function's doc comment, with the ID of the requirement that it states, if there is one. A command, `rattle clauses`, lists clauses with those lines and warns when a line names a clause that the function doesn't have. It can't tell whether a line says what its clause means. Nothing changes in the language, in what a contract means or in any proof.

# Motivation

People review contracts, and much of the code and many proofs below them are written by agents. A reviewer who doesn't read AnTT can't tell what a clause is for. One who does can tell what it says, but not whether that is what was asked for. The README has this as an open question, contract legibility.

Rattle already has half of the answer: a clause can have a name, as in `ensures sum { .. }`. What is missing is a place for what the name means. I counted with a throwaway script that matches lines, so the numbers are approximate. In the `.rt` files of `rattle/examples` at 3c9cbf602, about 890 clauses have 278 names (`io` left out), and a doc comment mentions at most 4 of those names.

Other projects have started to do this, each in its own way:

- [rattled](https://github.com/embedder-dev/rattled) names a clause after its requirement, `ensures sr_042 { .. }`, so a failed proof names the requirement too.
- [to-do-rattle](https://github.com/boriswaguia/to-do-rattle) describes itself as tracing each plain-language rule to its spec, contract and examples.

One convention would let tools, reviewers and agents read all of them. It helps:

- a reviewer, who can compare the sentence with the clause;
- someone whose requirement changed, who can find each clause that states it;
- an agent, which can read a function's purpose without opening a separate document.

# Guide-level explanation

Name the clause, then explain the name in the function's doc comment:

```rattle
/// Splits a payment into two parts.
///
/// - `pay_12`: No cent is lost: the parts add up to the payment. (PAY-12)
/// - `ordered`: The first part is never the larger one.
pub fn halves(n: u8) -> (u8, u8)
    requires small { n < 100 }
    ensures pay_12 { result.0 + result.1 ≡ n }
    ensures ordered { result.0 ≤ result.1 }
```

This is `halves` from `tests/programs/by_hand/clauses`, with one clause renamed and a doc comment added. `rattle clauses` would print:

```text
halves  src/lib.rt:5
  requires small     (not explained)
  ensures  pay_12    No cent is lost: the parts add up to the payment.  PAY-12
  ensures  ordered   The first part is never the larger one.
  tests    splits_an_odd_payment
```

A test is listed if its own doc comment mentions the clause as `` `halves.pay_12` ``. That keeps the requirement, the reason, the contract and the examples in one place.

`rattle clauses --requirement PAY-12` prints only the clauses with that ID, and `--json` prints the same data for tools.

# Reference-level explanation

**The convention.** A doc comment's list item that starts with a clause's name in backquotes and a colon explains that clause. An ID in parentheses at the end is a requirement. An ID is one or more capital letters, a hyphen and digits. An unnamed clause can't be explained this way, so it is listed as `(no name)`.

Clauses of different kinds can share a name. `greet`, in the same test program as `halves`, has `requires io`, `always io` and `ensures io`. So what identifies a clause is its kind and its name together. A list item can give both, and has to when the name alone fits more than one clause:

```rattle
/// - `requires io`: Nothing has been read or written before.
/// - `always io`: It makes at most one system call.
/// - `ensures io`: It has made exactly one when it returns.
```

A name alone is short for the only clause that has it. A test follows the same rule: `` `halves.pay_12` ``, or `` `greet.ensures.io` `` where the name is shared.

**The command.** It reads only the source, and runs no proof. It warns about:

- an explanation that matches no clause of the function, which is what a rename leaves behind;
- an explanation whose name alone fits more than one clause;
- two explanations of one clause, by kind and name;
- a test that mentions a clause which doesn't exist, or a name that fits more than one.

These compare names only. None of them checks that a sentence agrees with its clause.

A clause with no explanation is listed but gives no warning, so nothing changes for a crate that doesn't use this.

**Steps**, each a pull request of its own:

1. Describe the convention in `rattle/docs/GUIDE.md` and use it in one example crate.
2. Add `rattle clauses` with its text output and the warnings, and a test for each.
3. Add `--requirement` and `--json`.

Step 1 is useful even if the others never land.

# Soundness and the trusted base

Nothing becomes trusted. The command reads source text, writes no artifact and has no part in a verdict. Doc comments already have no effect on a proof.

There is one risk to a reader: a sentence can say more than its clause does. The output has to present the sentences as the author's claims, and the docs have to say that nothing checks them. I would add that to the threat model's part on reading contracts.

# Drawbacks

- A sentence can go out of date when its clause changes. The command finds a changed name, not a changed meaning.
- A clause's name is part of its proof goal (`returns-clause-pay_12`) and of its callers' facts (`.ensures.pay_12`). Renaming a clause after a requirement means editing the proofs that use the name, and so does renumbering the requirement. Keeping a descriptive name, with the ID only in the comment, avoids this. The guide should recommend that for existing code.
- It is one more thing to write.

# Alternatives

- **An attribute, such as `#[requirement("PAY-12")]`.** The compiler could check its form, but it is new syntax for what a name and a comment already do.
- **A comment above each clause.** It is closer to the clause. I don't know whether the parser keeps doc comments there, and a function's docs are where readers and editors look already.
- **A separate table of requirements.** It goes out of date when code moves, and an agent has to know that it exists.
- **Do nothing.** Projects keep their own conventions, and no tool can read all of them.

# Prior art

- Rattle's own named clauses, which this builds on.
- Rust's `# Safety` and `# Panics` sections: a convention in doc comments, later supported by lints such as Clippy's `missing_safety_doc`.
- [APL](https://github.com/Ganeshv2002/Apl), a small research language of mine with Z3-checked contracts. Each function can carry a requirement ID and its intent, and a tool lists the requirements that a change affects. I haven't measured what the IDs contribute on their own.

[rattle-witness](https://github.com/burhankhatri/rattle-witness) checks contracts against tests and examples. This proposal only links them, so the two can be used together.

# Unresolved questions

To settle here:

- Should this be a command of its own or part of `rattle lint`?
- Is a list in the function's doc comment the right place?
- Is the form of a requirement's ID too narrow?

These can wait:

- Should a crate be able to require an explanation for each clause of a public function?
- Should `rattle clauses` compare two versions, to show which requirements a change touches?

# Revisions

- 2026-12-26: first draft.
- 2026-12-26: after review, a clause is identified by its kind and its name, and the summary says that the warnings compare names, not meaning.
