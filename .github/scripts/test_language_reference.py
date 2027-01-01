# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for language_reference.py. Run: python3 -B .github/scripts/test_language_reference.py"""

import os
import subprocess
import sys
import tempfile
import unittest

import language_reference as C

HERE = os.path.dirname(os.path.abspath(__file__))


class Tree:
    """A scratch repository with the three folders the script reads."""

    def __init__(self):
        self.folder = tempfile.TemporaryDirectory()
        self.root = self.folder.name

    def write(self, path, text=""):
        full = os.path.join(self.root, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8", newline="\n") as handle:
            handle.write(text)

    def page(self, name, text):
        self.write(f"rattle/docs/language/{name}.md", text)

    def program(self, folder, text):
        self.write(f"rattle/tests/language/{folder}/BUILD.bazel", "")
        self.write(f"rattle/tests/language/{folder}/main.rt", text)

    def refusal(self, name, text, stderr=True):
        self.write(f"rattle/tests/errors/reference/{name}.rt", text)
        if stderr:
            self.write(f"rattle/tests/errors/reference/{name}.stderr", "error: x\n")

    def check(self):
        return C.check(self.root)

    def close(self):
        self.folder.cleanup()


def good():
    tree = Tree()
    tree.page("let", "# let\n\nr[let.mut]\nA binding is fixed unless it is `mut`.\n\nr[let.late] differs\nSomething else.\n")
    tree.program("reference/let", "// reference: let.mut\nfn main() {}\n// reference: let.late\n")
    return tree


class CheckTest(unittest.TestCase):
    def setUp(self):
        self.tree = good()
        self.addCleanup(self.tree.close)

    def messages(self):
        return "\n".join(self.tree.check()[0])

    def test_a_page_with_a_test_for_each_statement_passes(self):
        problems, rows = self.tree.check()
        self.assertEqual(problems, [])
        self.assertEqual(rows, [("let.md", 2, 1, 2)])

    def test_a_statement_without_a_test_fails(self):
        self.tree.page("let", "r[let.mut]\nx\n\nr[let.late]\ny\n\nr[let.type]\nz\n")
        self.assertIn("`let.type` has no test", self.messages())

    def test_a_test_for_a_statement_that_is_gone_fails(self):
        self.tree.page("let", "r[let.mut]\nx\n")
        self.assertIn("no page has a statement `let.late`", self.messages())

    def test_one_comment_may_name_several_statements(self):
        self.tree.program("reference/let", "// reference: let.mut, let.late\n")
        self.assertEqual(self.tree.check()[0], [])

    def test_a_label_twice_on_a_page_fails(self):
        self.tree.page("let", "r[let.mut]\nx\n\nr[let.mut]\ny\n\nr[let.late]\nz\n")
        self.assertIn("`let.mut` is labelled twice", self.messages())

    def test_a_label_on_two_pages_fails(self):
        self.tree.page("other", "r[let.mut]\nagain\n")
        self.assertIn("`let.mut` is also labelled in rattle/docs/language/", self.messages())

    def test_a_name_has_to_be_dotted_lower_case(self):
        for bad in ("Let.mut", "let", "let..mut", "let.Mut"):
            with self.subTest(bad=bad):
                self.tree.page("let", f"r[let.mut]\nx\n\nr[let.late]\ny\n\nr[{bad}]\nz\n")
                self.assertIn("is not a dotted lower case name", self.messages())

    def test_a_label_in_a_code_block_is_not_a_statement(self):
        self.tree.page("let", "r[let.mut]\nx\n\nr[let.late]\ny\n\n```\nr[let.never]\n```\n")
        self.assertEqual(self.tree.check()[0], [])

    def test_a_label_with_text_after_it_fails(self):
        self.tree.page("let", "r[let.mut]\nx\n\nr[let.late]\ny\n\nr[let.type] and more\n")
        self.assertIn("a label has to be alone on its line", self.messages())

    def test_a_comment_that_names_nothing_fails(self):
        self.tree.program("reference/other", "// reference:\n")
        self.assertIn("`reference:` names nothing", self.messages())

    def test_a_refusal_needs_its_stderr(self):
        self.tree.refusal("let_mut", "// reference: let.mut\n", stderr=False)
        self.assertIn("the refusal has no .stderr beside it", self.messages())
        self.tree.refusal("let_mut", "// reference: let.mut\n", stderr=True)
        self.assertEqual(self.tree.check()[0], [])

    def test_a_program_needs_a_build_file(self):
        os.remove(os.path.join(self.tree.root, "rattle/tests/language/reference/let/BUILD.bazel"))
        self.assertIn("the program has no BUILD.bazel in its folder", self.messages())

    def test_a_build_file_in_a_folder_above_is_not_enough_for_a_program_below(self):
        self.tree.write("rattle/tests/language/reference/let/proved/main.rt", "// reference: let.mut\n")
        self.assertIn("the program has no BUILD.bazel in its folder", self.messages())

    def test_a_proof_crate_is_built_by_the_folder_above_its_src(self):
        self.tree.write("rattle/tests/language/reference/let/proved/BUILD.bazel", "")
        self.tree.write("rattle/tests/language/reference/let/proved/src/main.rt", "// reference: let.mut\n")
        self.assertEqual(self.tree.check()[0], [])
        os.remove(os.path.join(self.tree.root, "rattle/tests/language/reference/let/proved/BUILD.bazel"))
        self.assertIn("the program has no BUILD.bazel in its folder", self.messages())

    def test_a_program_needs_the_output_that_its_build_file_names(self):
        self.tree.write("rattle/tests/language/reference/let/BUILD.bazel", 'program_test(\n    output = "main.stdout",\n)\n')
        self.assertIn("the program has no main.stdout beside its BUILD.bazel", self.messages())
        self.tree.write("rattle/tests/language/reference/let/main.stdout", "")
        self.assertEqual(self.tree.check()[0], [])

    def test_a_label_without_a_sentence_fails(self):
        self.tree.page("let", "# let\n\nr[let.mut]\n\nr[let.late]\nSomething else.\n")
        self.assertIn("`let.mut` has no sentence under it", self.messages())
        self.tree.page("let", "# let\n\nr[let.mut]\nr[let.late]\nSomething else.\n")
        self.assertIn("`let.mut` has no sentence under it", self.messages())
        self.tree.page("let", "# let\n\nr[let.mut]\nA sentence.\n\nr[let.late]\n")
        self.assertIn("`let.late` has no sentence under it", self.messages())

    def test_a_test_outside_the_two_folders_fails(self):
        self.tree.write("rattle/tests/first_programs/x/main.rt", "// reference: let.mut\n")
        self.assertIn("belongs in rattle/tests/language or rattle/tests/errors", self.messages())

    def test_a_snippet_must_be_in_its_source(self):
        self.tree.page("let", "r[let.mut]\nx\n\nr[let.late]\ny\n\n```rattle from=rattle/tests/language/reference/let/main.rt\nfn main() {}\n```\n")
        self.assertEqual(self.tree.check()[0], [])
        self.tree.page("let", "r[let.mut]\nx\n\nr[let.late]\ny\n\n```rattle from=rattle/tests/language/reference/let/main.rt\nfn main() { 1 }\n```\n")
        self.assertIn("the block's lines are not in rattle/tests/language/reference/let/main.rt", self.messages())

    def test_a_snippet_ignores_blank_lines_and_the_marks(self):
        self.tree.program("reference/let", "// reference: let.mut\nlet a = 1;\n\n// reference: let.late\nlet b = 2;\n")
        self.tree.page("let", "r[let.mut]\nx\n\nr[let.late]\ny\n\n```rattle from=rattle/tests/language/reference/let/main.rt\nlet a = 1;\nlet b = 2;\n```\n")
        self.assertEqual(self.tree.check()[0], [])

    def test_a_snippet_may_be_indented_differently(self):
        self.tree.program("reference/let", "// reference: let.mut\n    let a = 1;\n// reference: let.late\n")
        self.tree.page("let", "r[let.mut]\nx\n\nr[let.late]\ny\n\n```rattle from=rattle/tests/language/reference/let/main.rt\nlet a = 1;\n```\n")
        self.assertEqual(self.tree.check()[0], [])

    def test_a_snippet_with_a_missing_source_fails(self):
        self.tree.page("let", "r[let.mut]\nx\n\nr[let.late]\ny\n\n```rattle from=nowhere.rt\nfn main() {}\n```\n")
        self.assertIn("nowhere.rt, which isn't there", self.messages())

    def test_a_block_without_a_source_is_free(self):
        self.tree.page("let", "r[let.mut]\nx\n\nr[let.late]\ny\n\n```text\nanything\n```\n")
        self.assertEqual(self.tree.check()[0], [])

    def test_an_unclosed_block_fails(self):
        self.tree.page("let", "r[let.mut]\nx\n\nr[let.late]\ny\n\n```rattle\nfn main() {}\n")
        self.assertIn("never closed", self.messages())

    def test_the_readme_is_not_a_page(self):
        self.tree.page("README", "r[not.a.statement]\nx\n")
        self.assertEqual(self.tree.check()[0], [])

    def test_an_antt_file_marks_a_test_with_dashes(self):
        self.tree.write("rattle/tests/language/reference/let/proofs/Lib.antt", "-- reference: let.late\n")
        self.assertEqual(self.tree.check()[0], [])


class CommandTest(unittest.TestCase):
    def run_script(self, root):
        return subprocess.run([sys.executable, "-B", os.path.join(HERE, "language_reference.py"), "--root", root],
                              capture_output=True, text=True)

    def test_exit_status_follows_the_problems(self):
        tree = good()
        self.addCleanup(tree.close)
        done = self.run_script(tree.root)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn("let.md: 2 statements, 1 differ from Rust, 2 tested", done.stdout)
        tree.page("let", "r[let.mut]\nx\n\nr[let.late]\ny\n\nr[let.type]\nz\n")
        done = self.run_script(tree.root)
        self.assertEqual(done.returncode, 1)
        self.assertIn("error: rattle/docs/language/let.md:7: `let.type` has no test", done.stdout)

    def test_a_tree_with_no_page_fails(self):
        with tempfile.TemporaryDirectory() as empty:
            done = self.run_script(empty)
        self.assertEqual(done.returncode, 1)
        self.assertIn("has no page to check", done.stdout)

    def test_the_repository_itself_passes(self):
        done = self.run_script(os.path.abspath(os.path.join(HERE, "..", "..")))
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)


if __name__ == "__main__":
    unittest.main()
