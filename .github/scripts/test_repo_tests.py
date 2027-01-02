# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests for repo_tests.py: which test modules a change runs, and that READS is held to what they read."""
import contextlib
import io
import os
import tempfile
import textwrap
import threading
import unittest
from pathlib import Path
from unittest import mock

import ci_controls
import repo_tests as R
from test_ci_queue import jobs, workflow_texts

KNOWN = ["test_a", "test_b", "test_c", "test_d"]
READS = {"test_b": ("data/one.txt", "lists/"), "test_c": ("*",)}


class Scope(unittest.TestCase):
    def test_a_change_of_github_runs_every_module(self):
        self.assertEqual(R.tests_for([".github/workflows/x.yml"], KNOWN, READS), KNOWN)
        self.assertEqual(R.tests_for(["docs/a.md", ".github/CODEOWNERS"], KNOWN, {}), KNOWN)

    def test_a_change_elsewhere_runs_the_modules_that_read_it(self):
        self.assertEqual(R.tests_for(["docs/a.md"], KNOWN, READS), ["test_c"])
        self.assertEqual(R.tests_for(["data/one.txt"], KNOWN, READS), ["test_b", "test_c"])
        self.assertEqual(R.tests_for(["docs/a.md", "lists/deep/new.txt"], KNOWN, READS), ["test_b", "test_c"])
        self.assertEqual(R.tests_for(["docs/a.md"], KNOWN, {}), [])
        self.assertEqual(R.tests_for([], KNOWN, READS), [])

    def test_a_row_for_a_file_names_that_file_alone(self):
        self.assertEqual(R.tests_for(["data/one.txt.old", "data/two.txt", "more/data/one.txt"], KNOWN, {"test_b": ("data/one.txt",)}), [])
        self.assertEqual(R.tests_for(["lists", "listsome/a.txt"], KNOWN, {"test_b": ("lists/",)}), [])

    def test_planted_bugs_run_only_for_a_change_inside_their_copy(self):
        reads = {"test_b": ("in/b.txt", "out/"), "test_c": ("*",)}

        def found(files, with_rows=("test_a", "test_b", "test_c")):
            return R.controls_for(files, KNOWN, lambda path: path.startswith("in/"), set(with_rows), reads)
        # test_b reads out/ and test_c the whole tree, but no control of theirs can see a file that is not copied for it.
        self.assertEqual(found(["out/x", "docs/a.md"]), [])
        self.assertEqual(found(["in/b.txt", "out/x"]), ["test_b", "test_c"])
        self.assertEqual(found(["in/other"]), ["test_c"])

    def test_a_module_without_a_planted_bug_is_not_named_for_them(self):
        found = R.controls_for(["in/b.txt"], KNOWN, lambda path: True, {"test_c"}, {"test_b": ("in/b.txt",), "test_c": ("*",)})
        self.assertEqual(found, ["test_c"])


class RealTable(unittest.TestCase):
    def test_every_row_is_for_a_module_that_is_there(self):
        self.assertEqual(sorted(set(R.READS) - set(R.modules())), [])
        for module, rows in R.READS.items():
            self.assertTrue(rows and isinstance(rows, tuple), module)
            for row in rows:
                self.assertFalse(row.startswith((".github/", "/", "./")) or row == "", f"{module}: {row}")

    def lines(self, *files, **how):
        return dict(line.split("=", 1) for line in R.scope(list(files), **how))

    def test_a_page_of_docs_runs_the_few_modules_that_read_the_whole_tree_and_no_planted_bug(self):
        said = self.lines("docs/a.md")
        self.assertEqual(sorted(said), ["repo_controls", "repo_tests"])
        tests = said["repo_tests"].split()
        self.assertEqual(tests, [module for module in R.modules() if R.READS.get(module) == ("*",)])
        self.assertIn("test_tree_checks", tests)
        self.assertLess(len(tests), len(R.modules()) // 4)
        self.assertEqual(said["repo_controls"], "none")

    def test_a_lesson_runs_the_tests_of_the_lessons_and_their_planted_bugs(self):
        said = self.lines("MISTAKES.yaml")
        self.assertIn("test_mistakes", said["repo_tests"].split())
        self.assertIn("test_mistakes", said["repo_controls"].split())
        self.assertNotIn("test_ci_slots", said["repo_tests"].split())
        self.assertNotIn("test_ci_slots", said["repo_controls"].split())

    def test_a_script_of_ci_and_a_whole_run_run_everything(self):
        with_rows = {ci_controls.module_of(row) for row in ci_controls.CONTROLS}
        for said in (self.lines(".github/scripts/plan.py"), self.lines(everything=True), self.lines("docs/a.md", everything=True)):
            self.assertEqual(said["repo_tests"].split(), R.modules())
            self.assertEqual(set(said["repo_controls"].split()), with_rows)

    def test_no_change_at_all_is_said_with_a_word(self):
        # An empty value would read as "no word", and no word runs everything.
        self.assertEqual(self.lines(), {"repo_tests": "none", "repo_controls": "none"})


class Workflow(unittest.TestCase):
    def setUp(self):
        self.jobs = jobs(workflow_texts()["antt.yml"])

    def test_the_scope_is_asked_for_what_changed_and_for_a_whole_run(self):
        changes = self.jobs["changes"]
        self.assertIn("""            printf '%s\\n' "$files" | python3 -B .github/scripts/repo_tests.py scope\n          } >> "$GITHUB_OUTPUT"\n""", changes)
        whole = changes.split("          everything() {\n")[1].split("          }\n")[0]
        self.assertIn("""echo cargo_rattle=true; echo libraries=true; python3 -B .github/scripts/repo_tests.py scope --all; } >> "$GITHUB_OUTPUT"\n""", whole)
        for name in ("repo_tests", "repo_controls"):
            self.assertIn("      %s: ${{ steps.diff.outputs.%s }}\n" % (name, name), changes)

    def test_the_repo_checks_job_runs_what_the_scope_names(self):
        repo = self.jobs["repo-tests"]
        for output, command in (("repo_tests", "repo_tests.py run"), ("repo_controls", "ci_controls.py")):
            self.assertIn("          MODULES: ${{ needs.changes.outputs.%s }}\n        run: |\n"
                          "          # shellcheck disable=SC2086 # MODULES is split into words on purpose\n"
                          "          python3 -B .github/scripts/%s $MODULES\n" % (output, command), repo)
        self.assertNotIn("unittest discover -s .github/scripts", repo)


class Watched(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(os.path.realpath(folder.name), "repo")
        for path, text in ((".github/scripts/helper.txt", "h"), ("data/one.txt", "1"), ("data/two.txt", "2"), ("lists/a.txt", "a")):
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            (self.root / path).write_text(text, encoding="utf-8")

    def module(self, body, name="test_a"):
        text = ("import os, subprocess, sys, unittest\nfrom pathlib import Path\n\nROOT = Path(__file__).resolve().parents[2]\n\n\n"
                "class T(unittest.TestCase):\n    def test_it(self):\n" + textwrap.indent(textwrap.dedent(body), " " * 8))
        (self.root / ".github/scripts" / f"{name}.py").write_text(text, encoding="utf-8")
        return name

    def ends(self, body, *rows):
        passed, said, _ = R.run_one(self.module(body), self.root, {"test_a": rows})
        return passed, said

    def test_a_module_that_reads_github_and_its_own_folders_passes_without_a_row(self):
        passed, said = self.ends("""
            self.assertEqual((ROOT / ".github/scripts/helper.txt").read_text(), "h")
            os.listdir(ROOT / ".github")
            (ROOT / "data/written.txt").write_text("w")  # written, not read
            """)
        self.assertTrue(passed, said)

    def test_a_file_that_no_row_names_fails_the_module_and_is_named(self):
        body = """self.assertEqual((ROOT / "data/one.txt").read_text(), "1")\n"""
        passed, said = self.ends(body)
        self.assertFalse(passed)
        self.assertIn("test_a read what READS of repo_tests.py does not name for it: data/one.txt\n", said)
        self.assertFalse(self.ends(body, "data/two.txt")[0])
        self.assertTrue(self.ends(body, "data/one.txt")[0])
        self.assertTrue(self.ends(body, "data/")[0])
        self.assertTrue(self.ends(body, "*")[0])

    def test_a_folder_that_is_listed_needs_a_row_for_all_of_it(self):
        body = """self.assertEqual(sorted(p.name for p in (ROOT / "lists").iterdir()), ["a.txt"])\n"""
        passed, said = self.ends(body, "lists/a.txt")
        self.assertFalse(passed)
        self.assertIn("does not name for it: lists/\n", said)
        self.assertTrue(self.ends(body, "lists/")[0])

    def test_a_python_that_the_module_starts_is_watched_too(self):
        body = """
            subprocess.run([sys.executable, "-c", "import os; open(os.environ['WHERE']).read()"], check=True,
                           cwd=ROOT / ".github", env={**os.environ, "WHERE": str(ROOT / "data/two.txt")})
            """
        passed, said = self.ends(body)
        self.assertFalse(passed)
        self.assertIn("does not name for it: data/two.txt\n", said)
        self.assertTrue(self.ends(body, "data/two.txt")[0])

    def test_a_program_is_seen_by_its_words_and_by_the_folder_it_starts_in(self):
        named = """subprocess.run([sys.executable, "-c", "pass", str(ROOT / "data/one.txt")], check=True, cwd=ROOT / ".github")\n"""
        passed, said = self.ends(named)
        self.assertIn("does not name for it: data/one.txt\n", said)
        self.assertTrue(self.ends(named, "data/one.txt")[0])
        # Started in the root, a program can read any file: only the row for the whole tree names that.
        inside = """subprocess.run([sys.executable, "-c", "pass"], check=True, cwd=ROOT)\n"""
        passed, said = self.ends(inside, "data/", "lists/")
        self.assertFalse(passed)
        self.assertIn("does not name for it: ./\n", said)
        self.assertTrue(self.ends(inside, "*")[0])

    def test_a_test_that_fails_fails_the_module_with_what_it_said(self):
        passed, said = self.ends("""self.assertEqual(1, 2)\n""", "*")
        self.assertFalse(passed)
        self.assertIn("FAIL: test_it", said)

    def test_a_module_without_a_test_has_not_passed(self):
        (self.root / ".github/scripts/test_a.py").write_text("HELPER = 1\n", encoding="utf-8")
        passed, said, _ = R.run_one("test_a", self.root, {})
        self.assertFalse(passed)
        self.assertIn("test_a ran no test", said)


class Run(unittest.TestCase):
    def test_modules_run_side_by_side_and_are_told_in_order(self):
        both = threading.Barrier(2)

        def one(module, root, reads):
            with contextlib.suppress(threading.BrokenBarrierError):
                both.wait(20)
                return module != "test_b", f"{module} said", 1.0
            return False, "ran alone", 1.0

        said = []
        self.assertEqual(R.run(["test_a", "test_b"], say=said.append, one=one), ["test_b"])
        self.assertEqual(said, ["ok       test_a (1 s)", "FAILED   test_b", "test_b said:\ntest_b said"])

    def test_why_a_module_failed_comes_after_the_list(self):
        said = []
        R.run(["test_a", "test_b"], say=said.append, one=lambda module, root, reads: (module != "test_a", "the reason", 1.0))
        self.assertEqual(said, ["FAILED   test_a", "ok       test_b (1 s)", "test_a said:\nthe reason"])

    def main(self, *argv, failed=()):
        ran, said = [], io.StringIO()
        with mock.patch.object(R, "modules", return_value=["test_a", "test_b"]), \
                mock.patch.object(R, "run", side_effect=lambda asked: ran.extend(asked) or list(failed)), \
                contextlib.redirect_stdout(said), contextlib.redirect_stderr(said):
            return R.main(list(argv)), ran, said.getvalue()

    def test_no_name_runs_every_module_and_the_word_none_runs_none(self):
        self.assertEqual(self.main("run")[:2], (0, ["test_a", "test_b"]))
        self.assertEqual(self.main("run", "test_b")[:2], (0, ["test_b"]))
        code, ran, said = self.main("run", "none")
        self.assertEqual((code, ran), (0, []))
        self.assertIn("none run", said)

    def test_a_failed_module_and_a_name_of_no_module_are_no_pass(self):
        code, _, said = self.main("run", failed=["test_b"])
        self.assertEqual(code, 1)
        self.assertIn("1 of 2 modules failed: test_b", said)
        self.assertEqual(self.main("run", "test_nowhere")[:2], (2, []))
        self.assertEqual(self.main("run", "none", "test_a")[:2], (2, []))
        self.assertEqual(self.main("discover")[:2], (2, []))


if __name__ == "__main__":
    unittest.main()
