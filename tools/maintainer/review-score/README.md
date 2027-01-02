# Scoring review bots on changes with known defects

For step 5 of [#2118](https://github.com/openrattleorg/rattle/issues/2118). Needs Python 3, `gh` for the real defects, and a checkout of the repository, which is only read.

```sh
S=~/review-sets   # outside of any repository: whoever has the pool, the list or the answers can tell the defects
python3 make_cases.py --checkout ~/rattle --pool $S/pool.json --out $S/1 --answers $S/1.answers.json   # planted bugs
python3 make_real.py --list $S/real.json --out $S/2 --answers $S/2.answers.json --cache $S/cache       # real defects
# Give the reviewer one file of $S/1/review at a time, and nothing else: no tools, no connectors, no repository.
# It answers in the form of .github/REVIEW.md, with the commit that the case names. Save that as
# $S/bot-a/case-01.md and so on.
python3 score.py --cases $S/1 --answers $S/1.answers.json --reviews $S/bot-a --pairs $S/bot-a.pairs.json
# A person or a blind judge answers each pair: bot-a.judged.json is {"id of the pair": "yes" or "no"}.
python3 score.py --cases $S/1 --answers $S/1.answers.json --reviews $S/bot-a --judged $S/bot-a.judged.json
python3 check_form.py review.md --pr 1893   # the form of a real review
```

The tests are `.github/scripts/test_review_score.py`, where CI runs them.

**How it counts.** A defect is found if a finding names one of its places (the file, and a line at most 3 lines away), and the judge says that it describes the wrong behaviour. Every other finding is a false alarm; those that would block are also counted apart. The score also says how many defects were found as blocking. A missing review, or one in the wrong form, finds nothing, and its false alarms can't be counted: compare those over the cases with a valid review. More than 5 findings near over half of the new lines count as naming no place.

**Planted bugs.** Each case adds one function to its file, either as main has it or with a bug from `stack/controls.py` (clone [openrattleorg/stack](https://github.com/openrattleorg/stack) into the folder `stack/` first). A random draw decides which, and how many, after all else is fixed. Leave the seed random, and don't tell the reviewer how many cases have a defect.

The pool is a JSON list of at least 24 rows, `["crate/src/file.rs", "part of the old text", "part of the new text"]`. Each has to fit exactly one row of `controls.py`, one for each file. Pick bugs that can be seen in the function alone, that keep the number of lines, and whose text doesn't look planted (no `if false`). Leave out security code.

**Real defects.** Each case is the whole diff of a pull request at a head where a review found a defect that the author then repaired, or the clean head that was merged. `make_real.py --help` shows the form of the list. Write what goes wrong from the repairing commit, name every place where it can be seen, and describe the change without a hint. The script checks that the places exist, that the diff shows one, and that the repair comes later and touches a file of the defect.

**What it can't show**

- **The planted bugs are too easy for strong models.** On one set, two Claude models each found 14 of 14 (27 December 2026). They can show that a small model is not good enough, not which of two strong ones is better.
- **The real defects are harder, but one set doesn't rank two close models.** Of 26 defects in one set, Claude Sonnet found 15 and Claude Opus 16, in one run each, judged by a Claude that wasn't told which of them wrote a finding (27 December 2026). A difference of one says nothing.
- A planted bug of one line is easier than a real one. A good score on planted bugs doesn't mean that a bot finds real defects: missing limits, races, a caller that no longer fits, a test that proves nothing.
- `controls.py`, the right code and the pull requests with their reviews are public. A model may know them: newer ones are better. For the same reason a reviewer with the repository or a search tool can look the answer up: give it only the case.
- The reviewer sees a function without its callers and tests. Some defects are harder to be sure of that way.
- A clean case is only clean as far as anybody knows. Read the false alarms: one may be a real fault in main. If it is a security weakness, report it as SECURITY.yaml says, not in public.
- A real head may have more defects than the list names, so read the false alarms there before you quote their number. Clean and defective heads also differ in size and subject, which planted cases don't.
- Every planted case is the addition of one function in Rust under `stack/`. Neither kind covers security code.
- With so few defects, one more or less is 4 to 10 points. Compare bots on the same set, use several sets, and don't read much into a small difference.
- The judge can be wrong. Don't tell it which bot wrote a finding, and let a person check some of its replies.
