# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Each kind of dishonest row must be refused by functionality_checklist.py."""

import subprocess
import sys
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent))
import functionality_checklist as fc  # noqa: E402

HEAD = """schema: functionality-checklist-v1
document: FUNCTIONALITY-CHECKLIST
meta:
  areas: [backend]
  allowed_states:
    - "Yes"
    - "No"
    - "Owner don't need it"
    - "Owner added function"
    - "Owner override"
    - "Others"
rows:
"""

GOOD_YES = """  - id: server-serve
    area: backend
    feature: "Serve HTTP"
    rust: "hyper"
    openrattle: "Yes"
    origin: fork
    evidence: [rattle/compiler/antt/src/lib.rt]
    test_file: rattle/compiler/antt/tests/src/tests.rt
    test_name: a_true_claim_passes
    achieved_at: 2026-12-20
"""

GOOD_NO = """  - id: server-tls
    area: backend
    feature: "HTTPS"
    rust: "rustls"
    openrattle: "No"
    issue: 69
"""


OLD_TOTALS = """  row_count: 2
  openrattle_state_counts:
    "Yes": 1
    "No": 1
    "Owner don't need it": 0
    "Owner added function": 0
    "Owner override": 0
    "Others": 0
"""


def run(rows: str, head: str = HEAD):
    text = head + rows
    meta, parsed = fc.parse(text)
    return fc.problems(meta, parsed, fc.tracked())


class Checklist(unittest.TestCase):
    def test_good_rows_pass(self):
        self.assertEqual(run(GOOD_YES + GOOD_NO), [])

    def test_the_steps_of_a_part_done_row_come_in_two_lists(self):
        done, left = "    done_steps: [made, macOS - run]\n", "    open_steps: [proved]\n"
        self.assertEqual(run(GOOD_NO + done + left), [])
        for bad in (GOOD_NO + done, GOOD_NO + left, GOOD_NO + done + "    open_steps: []\n",
                    GOOD_NO + done + "    open_steps: [made]\n", GOOD_YES + done + left):
            self.assertEqual(len(run(bad)), 1, bad)

    def test_a_platforms_test_is_there_and_on_a_finished_row(self):
        there = "    web_test: rattle/compiler/antt/tests/src/tests.rt::a_false_claim_fails_at_its_tactic\n"
        self.assertEqual(run(GOOD_YES + there), [])
        for bad in (GOOD_NO + there, GOOD_YES + there.replace("a_false_", "no_"), GOOD_YES + "    macos_test: gone.py::x\n"):
            self.assertEqual(len(run(bad)), 1, bad)

    def test_the_real_file_passes(self):
        meta, rows = fc.parse((fc.ROOT / fc.NAME).read_text())
        self.assertEqual(fc.problems(meta, rows, fc.tracked()), [])

    def test_no_without_issue(self):
        found = run(GOOD_YES + GOOD_NO.replace("    issue: 69\n", ""))
        self.assertTrue(any("needs the issue" in p for p in found), found)

    def test_yes_whose_test_is_not_there(self):
        found = run(GOOD_YES.replace("a_true_claim_passes", "no_such_test") + GOOD_NO)
        self.assertTrue(any("does not contain" in p for p in found), found)

    def test_yes_whose_test_name_is_only_a_substring_or_helper(self):
        for name in ("true_claim", "axioms_after"):
            with self.subTest(name=name):
                found = run(GOOD_YES.replace("a_true_claim_passes", name) + GOOD_NO)
                self.assertTrue(any("does not contain" in p for p in found), found)

    def test_evidence_matches_declarations_and_complete_markers(self):
        cases = (
            (".js", "async function test_result() {}", "test_result", "result"),
            (".py", "def test_result(): pass", "test_result", "result"),
            (".yml", "    runner: ubuntu-24.04-arm", "ubuntu-24.04-arm", "24.04"),
            (".sh", "test $(id -u) -eq 65534", "65534", "5534"),
            (".rs", "#[test]\n// comment\n#[ignore]\nfn test_result() {}", "test_result", "result"),
        )
        with TemporaryDirectory() as directory:
            for ending, source, full, partial in cases:
                with self.subTest(ending=ending):
                    path = Path(directory) / f"sample{ending}"
                    path.write_text(source, encoding="utf-8")
                    self.assertTrue(fc.contains_test(path, full))
                    self.assertFalse(fc.contains_test(path, partial))

    def test_a_path_of_the_libraries_is_looked_at_only_where_they_are(self):
        # They have a repository of their own, whose CI lays them into stack/ and runs this check.
        rows = GOOD_YES.replace("rattle/compiler/antt/", "stack/gone/") + "    web_test: stack/gone/tests.js::it\n"
        meta, parsed = fc.parse(HEAD + rows)
        ours = {path for path in fc.tracked() if not path.startswith("stack/")}
        self.assertEqual(fc.problems(meta, parsed, ours), [])
        self.assertEqual(len(fc.problems(meta, parsed, ours | {"stack/README.md"})), 3)

    def test_yes_with_missing_evidence(self):
        found = run(GOOD_YES.replace("rattle/compiler/antt/src/lib.rt", "rattle/compiler/antt/src/gone.rt") + GOOD_NO)
        self.assertTrue(any("not a tracked" in p for p in found), found)

    def test_fork_yes_without_date(self):
        found = run(GOOD_YES.replace("    achieved_at: 2026-12-20\n", "") + GOOD_NO)
        self.assertTrue(any("needs achieved_at" in p for p in found), found)

    def test_fork_yes_with_invalid_date(self):
        for date in ("2026-02-31", "2026-02-29", "20261220"):
            with self.subTest(date=date):
                found = run(GOOD_YES.replace("2026-12-20", date) + GOOD_NO)
                self.assertTrue(any("achieved_at must" in p for p in found), found)

    def test_fork_yes_with_valid_leap_day(self):
        self.assertEqual(run(GOOD_YES.replace("2026-12-20", "2024-02-29") + GOOD_NO), [])

    def test_invented_state(self):
        found = run(GOOD_YES + GOOD_NO.replace('"No"', '"Partly"'))
        self.assertTrue(any("not an allowed state" in p for p in found), found)

    def test_others_without_reason(self):
        found = run(GOOD_YES + GOOD_NO.replace('"No"', '"Others"'))
        self.assertTrue(any("Others needs a reason" in p for p in found), found)

    def test_owner_state_without_ruling(self):
        row = GOOD_NO.replace('"No"', '"Owner don\'t need it"')
        found = run(GOOD_YES + row)
        self.assertTrue(any("owner's ruling" in p for p in found), found)

    def test_repeated_id(self):
        found = run(GOOD_YES + GOOD_YES)
        self.assertTrue(any("repeated id" in p for p in found), found)

    def test_stored_totals_are_refused(self):
        found = run(GOOD_YES + GOOD_NO, head=HEAD.replace("rows:\n", OLD_TOTALS + "rows:\n"))
        self.assertEqual(len([p for p in found if "stores a total" in p]), 2, found)

    def test_the_real_file_stores_no_totals(self):
        meta, _ = fc.parse((fc.ROOT / fc.NAME).read_text())
        self.assertEqual(meta["stored_totals"], [])

    def test_unknown_area(self):
        found = run(GOOD_YES + GOOD_NO.replace("area: backend", "area: kitchen"))
        self.assertTrue(any("not in meta.areas" in p for p in found), found)

    def test_a_renamed_row_keeps_its_old_id(self):
        _, old = fc.parse(HEAD + GOOD_YES + GOOD_NO)
        renamed = GOOD_NO.replace("id: server-tls", "id: server-https\n    renamed_from: server-tls")
        _, now = fc.parse(HEAD + GOOD_YES + renamed)
        self.assertEqual(fc.missing(old, now, "main"), [])
        self.assertEqual(run(GOOD_YES + renamed), [])

    def test_a_row_renamed_without_its_old_id_is_deleted(self):
        _, old = fc.parse(HEAD + GOOD_YES + GOOD_NO)
        _, now = fc.parse(HEAD + GOOD_YES
                          + GOOD_NO.replace("id: server-tls", "id: server-https"))
        self.assertEqual(fc.missing(old, now, "main"), ["server-tls: deleted since main; rows are append-only"])

    def test_fix_removes_stored_totals_and_nothing_else(self):
        old = HEAD.replace("rows:\n", OLD_TOTALS + "rows:\n") + GOOD_YES + GOOD_NO
        self.assertEqual(fc.fix(old), HEAD + GOOD_YES + GOOD_NO)
        self.assertEqual(fc.fix(HEAD + GOOD_YES), HEAD + GOOD_YES)

    def test_totals_are_counted_from_the_rows(self):
        meta, rows = fc.parse(HEAD + GOOD_YES + GOOD_NO)
        counts = fc.totals(rows, meta["allowed_states"])
        self.assertEqual((counts["Yes"], counts["No"], counts["Others"]), (1, 1, 0))

    def test_two_pull_requests_that_each_finish_a_row_merge_without_a_conflict(self):
        """The mistake itself: with totals in the file, both sides rewrote the
        `"Yes": N` and `"No": N` lines, and git could not merge them."""
        def git(*args, cwd):
            return subprocess.run(
                ["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", *args],
                cwd=cwd, capture_output=True, text=True)
        filler = "".join(
            GOOD_NO.replace("server-tls", f"filler-{i}") for i in range(8))
        first = GOOD_NO.replace("server-tls", "first-feature")
        last = GOOD_NO.replace("server-tls", "last-feature")
        base = HEAD + first + filler + last
        with TemporaryDirectory() as d:
            f = Path(d) / fc.NAME
            git("init", "-q", "-b", "main", cwd=d)
            f.write_text(base)
            git("add", "-A", cwd=d), git("commit", "-qm", "base", cwd=d)
            git("checkout", "-qb", "one", cwd=d)
            f.write_text(base.replace(first, first.replace('"No"', '"Others"')))
            git("commit", "-qam", "one", cwd=d)
            git("checkout", "-q", "main", cwd=d)
            f.write_text(base.replace(last, last.replace('"No"', '"Others"')))
            git("commit", "-qam", "two", cwd=d)
            merged = git("merge", "-q", "--no-edit", "one", cwd=d)
            self.assertEqual(merged.returncode, 0, merged.stdout + merged.stderr)
            meta, rows = fc.parse(f.read_text())
            self.assertEqual(fc.totals(rows, meta["allowed_states"])["Others"], 2)


if __name__ == "__main__":
    unittest.main()
