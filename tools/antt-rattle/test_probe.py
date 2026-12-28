# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests of probe.py that need no compiler: python3 -B -m unittest discover -s tools/antt-rattle"""
import tempfile
import unittest
from pathlib import Path

import probe


def workspace(members, **crates):
    """An antt/ of these crates: the name of each folder and the lines of its [dependencies]."""
    root = Path(tempfile.mkdtemp()).resolve()
    (root / "Cargo.toml").write_text(f"[workspace]\nmembers = {members}\n")
    for name, needs in crates.items():
        (root / name / "src").mkdir(parents=True)
        (root / name / "src/lib.rs").write_text("")
        (root / name / "Cargo.toml").write_text(f'[package]\nname = "x-{name}"\n[dependencies]\n{needs}\n')
    return root


class Order(unittest.TestCase):
    def test_a_crate_comes_after_what_it_needs_and_a_crate_below_a_member_is_found(self):
        root = workspace('["a"]', a='b = { path = "../b" }', b="libc.workspace = true")
        order = probe.crates(root)
        self.assertEqual([c.package for c in order], ["x-b", "x-a"])
        self.assertEqual(order[1].name, "x_a")
        self.assertEqual(probe.why_it_waits(order[0], {}), "waits for libc")

    def test_a_package_that_nobody_listed_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "needs serde"):
            probe.crates(workspace('["a"]', a='serde = "1"'))

    def test_a_circle_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "needs itself"):
            probe.crates(workspace('["a"]', a='b = { path = "../b" }', b='a = { path = "../a" }'))

    def test_the_real_crates_are_all_found(self):
        if not (probe.ANTT / "Cargo.toml").is_file():
            self.skipTest("a copy without antt/")
        names = [c.package for c in probe.crates()]
        self.assertEqual(len(names), len(set(names)))
        self.assertLess(names.index("antt-elab"), names.index("antt"))
        self.assertIn("antt-proved-kernel", names)


class Known(unittest.TestCase):
    def test_both_directions(self):
        known = {"a": "error: x", "b": "error: y", "c": "error: z"}
        failed = {"a": "error: x", "b": "error: other", "d": "error: new"}
        wrong = probe.disagreements(failed, known, ["a", "b", "c", "d"])
        self.assertEqual(len(wrong), 3)
        self.assertIn("b stops at something else", wrong[0])
        self.assertIn("c builds now", wrong[1])
        self.assertIn("d does not build", wrong[2])

    def test_a_crate_that_was_not_tried_is_not_judged(self):
        self.assertEqual(probe.disagreements({}, {"a": "error: x"}, []), [])

    def test_a_crate_waits_for_one_that_failed(self):
        order = probe.crates(workspace('["a"]', a='b = { path = "../b" }', b=""))
        self.assertEqual(probe.why_it_waits(order[1], {"x-b": "error: x"}), "waits for x-b")
        self.assertIsNone(probe.why_it_waits(order[1], {}))

    def test_the_file_keeps_its_format(self):
        self.assertEqual(probe.read_known("# words\na|error: b|c\n"), {"a": "error: b|c"})
        for text in ("a\n", "a|\n", "a|x\na|y\n"):
            with self.assertRaises(SystemExit):
                probe.read_known(text)

    def test_the_first_error_is_found_below_warnings(self):
        text = "warning: w\n --> f.rs:1:1\nerror[E1]: bad\n --> f.rs:2:1\nerror: worse\n"
        self.assertEqual(probe.first_error(text), "error[E1]: bad")
        self.assertIsNone(probe.first_error("warning: an error: no\n"))


if __name__ == "__main__":
    unittest.main()
