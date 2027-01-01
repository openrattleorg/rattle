"""A check with nothing to judge ends red, and says what it looked for."""
import contextlib
import io
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import flaky_tests
import free_ports
import functionality_checklist
import md_links
import naming
import rattle_refs
import site_assets
import subjects
import tracked_binaries
import workflow_limits

try:
    import unsafe_owners
except ImportError:  # (it reads TOML, which Python has from 3.11)
    unsafe_owners = None


class Some(unittest.TestCase):
    def test_a_list_with_entries_is_given_back(self):
        self.assertEqual(subjects.some("a-check", "files", iter(["a", "b"])), ["a", "b"])
        self.assertEqual(subjects.some("a-check", "files", ["a", "b"], fewest=2), ["a", "b"])

    def test_an_empty_list_ends_the_check_with_a_failure(self):
        with self.assertRaises(SystemExit) as ended:
            subjects.some("a-check", "source files of stack/", [])
        self.assertIn("a-check: found 0 source files of stack/, and needs 1 or more", str(ended.exception))
        # (a text is printed and gives status 1; a number or None would not)
        self.assertIsInstance(ended.exception.code, str)

    def test_fewer_than_asked_for_fails_too(self):
        with self.assertRaises(SystemExit) as ended:
            subjects.some("a-check", "files", ["a"], fewest=2)
        self.assertIn("found 1 files, and needs 2 or more", str(ended.exception))


class Tracked(unittest.TestCase):
    def test_only_tracked_files_that_match_are_listed(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in ("a.rt", "b.rs", "c.md", "not tracked.rt"):
                (root / name).write_text("")
            subprocess.run(["git", "init", "--quiet"], cwd=root, check=True)
            subprocess.run(["git", "add", "a.rt", "b.rs", "c.md"], cwd=root, check=True)
            self.assertEqual(subjects.tracked(root, "*.rt", "*.rs"), ["a.rt", "b.rs"])
            self.assertEqual(subjects.tracked(root), ["a.rt", "b.rs", "c.md"])
            self.assertEqual(subjects.tracked(root, "*.antt"), [])


class Top(unittest.TestCase):
    def test_a_folder_of_a_repository_gives_its_root(self):
        import os
        with tempfile.TemporaryDirectory() as tmp:
            subprocess.run(["git", "init", "-q"], cwd=tmp, check=True)
            Path(tmp, "deep").mkdir()
            before = os.getcwd()
            os.chdir(Path(tmp, "deep"))
            try:
                found = subjects.top("a-check")
            finally:
                os.chdir(before)
            self.assertEqual(Path(found).resolve(), Path(tmp).resolve())

    def test_outside_a_repository_the_check_fails_and_says_so(self):
        import os
        with tempfile.TemporaryDirectory() as tmp:
            before = os.getcwd()
            os.chdir(tmp)
            try:
                with unittest.mock.patch.dict(os.environ, {"GIT_CEILING_DIRECTORIES": str(Path(tmp).resolve().parent)}):
                    with self.assertRaises(SystemExit) as stop:
                        subjects.top("a-check")
            finally:
                os.chdir(before)
        self.assertIn("a-check: not started inside a git repository", str(stop.exception.code))


class CopyAndReplace(unittest.TestCase):
    def test_replace_once_replaces_a_single_match(self):
        self.assertEqual(subjects.replace_once("a = 1\n", "a = 1", "a = 2"), "a = 2\n")

    def test_replace_once_refuses_zero_and_two_matches(self):
        for text, count in (("a = 0\n", 0), ("a = 1\na = 1\n", 2)):
            with self.subTest(count=count):
                with self.assertRaises(ValueError) as raised:
                    subjects.replace_once(text, "a = 1", "a = 2", where="f.rt")
                self.assertIn(f"occurs {count} times in f.rt", str(raised.exception))

    def test_copy_tree_copies_files_and_skips_ignored_names(self):
        with tempfile.TemporaryDirectory() as tmp:
            src, dst = Path(tmp) / "src", Path(tmp) / "dst"
            (src / "sub").mkdir(parents=True)
            (src / "__pycache__").mkdir()
            (src / "sub" / "a.txt").write_text("ok", encoding="utf-8")
            (src / "__pycache__" / "a.pyc").write_text("skip", encoding="utf-8")
            subjects.copy_tree(src, dst, ("__pycache__",))
            self.assertEqual((dst / "sub" / "a.txt").read_text(encoding="utf-8"), "ok")
            self.assertFalse((dst / "__pycache__").exists())


class Checks(unittest.TestCase):
    """Each check that lists its own subjects, run where there are none. Its `main` is what the workflows run."""

    def ends(self, said, main, *arguments):
        with self.assertRaises(SystemExit) as ended:
            main(*arguments)
        self.assertIn(said, str(ended.exception))

    def tree(self, *files):
        """A checkout that tracks `files`, removed after the test."""
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        root = Path(folder.name)
        for name in files:
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            (root / name).write_text("nothing of note\n")
        subprocess.run(["git", "init", "--quiet"], cwd=root, check=True)
        subprocess.run(["git", "add", "."], cwd=root, check=True)
        return root

    def test_flaky_tests_with_no_source_file(self):
        with mock.patch.object(flaky_tests, "ROOT", self.tree("stack/a/notes.md")):
            self.ends("flaky-tests: found 0 tracked source files of stack/", flaky_tests.main, [])

    def test_free_ports_with_no_source_file(self):
        with mock.patch.object(free_ports, "ROOT", self.tree("stack/a/notes.md")):
            self.ends("free-ports: found 0 tracked source files", free_ports.main, [])

    def test_a_check_of_named_files_looks_for_none(self):
        for check in (flaky_tests, free_ports):
            with mock.patch.object(check, "ROOT", self.tree("notes.md")):
                self.assertEqual(check.main(["a file that is gone.rt"]), 0)

    def test_functionality_checklist_with_no_rows(self):
        root = self.tree(functionality_checklist.NAME)
        with mock.patch.object(functionality_checklist, "ROOT", root), \
                mock.patch.object(functionality_checklist, "parse", return_value=({}, [])), \
                mock.patch.object(functionality_checklist, "problems", return_value=[]), \
                mock.patch.object(functionality_checklist, "tracked", return_value=set()), \
                contextlib.redirect_stdout(io.StringIO()):
            self.ends("FUNCTIONALITY-CHECKLIST.yaml: found 0 rows", functionality_checklist.main, ["--check"])

    @unittest.skipIf(getattr(unsafe_owners, "tomllib", None) is None, "unsafe_owners.py needs Python 3.11")
    def test_unsafe_owners_with_no_package(self):
        tree = ([".github/CODEOWNERS", "stack/a/src/lib.rt"], {}, lambda path: "")
        with mock.patch.object(unsafe_owners, "tree", return_value=tree):
            self.ends("unsafe-owners: found 0 Cargo packages", unsafe_owners.main, [])

    def test_naming_with_no_name(self):
        with mock.patch.object(naming, "tracked", return_value=["README.md"]), \
                mock.patch.object(naming, "check", return_value=[]), contextlib.redirect_stdout(io.StringIO()):
            self.ends("naming: found 0 names of stack/ folders", naming.main, [])

    def test_rattle_refs_with_no_build_file(self):
        tree = rattle_refs.Tree(["rattle/README.md"], {}, lambda path: "")
        with mock.patch.object(rattle_refs, "checkout", return_value=tree):
            self.ends("rattle-refs: found 0 tracked BUILD.bazel files below rattle/", rattle_refs.main)

    def test_md_links_with_no_document(self):
        with mock.patch.object(md_links, "tracked_markdown", return_value=[]), \
                mock.patch.object(md_links, "tracked_pages", return_value=[]), \
                mock.patch.object(md_links, "tracked_files", return_value=set()):
            self.ends("md-links: found 0 tracked .md files", md_links.main, [])

    def test_site_assets_with_no_page(self):
        with mock.patch.object(site_assets, "SITE", self.tree("notes.md")):
            self.ends("site-assets: found 0 pages", site_assets.main, True)

    def test_workflow_limits_with_no_workflow(self):
        with mock.patch.object(workflow_limits, "ROOT", self.tree("notes.md")), \
                mock.patch.object(sys, "argv", ["workflow_limits.py", "--check"]):
            self.ends("workflow limits: found 0 workflows", workflow_limits.main)

    def test_tracked_binaries_with_an_empty_index(self):
        with mock.patch.object(tracked_binaries, "staged", return_value=[]), \
                mock.patch.object(tracked_binaries, "heads", return_value={}), contextlib.redirect_stdout(io.StringIO()):
            self.ends("tracked-binaries: found 0 files in git's index", tracked_binaries.main)


if __name__ == "__main__":
    unittest.main()
