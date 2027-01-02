# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for doctor and watch.

The compiler is the stand-in of test_build.py. For watch, a stand-in takes the place of the started
command and of the wait between two looks, so nothing here waits for a real clock.

Run: python3 -m unittest discover -s tests -v
"""

import os
import unittest
from unittest import mock

from test_build import POSIX, Base, write
from test_cargo_rattle import cargo_rattle


class Doctor(Base):
    def lines(self, out):
        return {line[8:18].strip(): (line[:7].strip(), line[20:]) for line in out.splitlines() if line[20:]}

    def test_all_is_well(self):
        folder = self.project()
        code, out, err = self.run_in(folder, "doctor", "--compiler", str(self.compiler))
        self.assertEqual(code, 0, err)
        found = self.lines(out)
        self.assertEqual(found["compiler"][0], "ok")
        self.assertIn(str(self.compiler), found["compiler"][1])
        self.assertEqual(found["project"], ("ok", str(folder / "Rattle.json")))
        self.assertEqual(found["bazel"][0], "note")
        self.assertIn("ready to build", out)
        self.assertEqual(self.fake.calls[-1][0][1:], ["--print", "compiler-path"])

    def test_no_compiler_is_a_problem_and_the_rest_is_still_said(self):
        code, out, _ = self.run_in(self.project(), "doctor")
        self.assertEqual(code, 1)
        found = self.lines(out)
        self.assertEqual(found["compiler"][0], "problem")
        self.assertIn("no Rattle compiler found", found["compiler"][1])
        self.assertEqual(found["project"][0], "ok")
        self.assertIn("1 problem\n", out)

    def test_a_compiler_that_does_not_start(self):
        self.fake.status, self.fake.say_err = 127, "libfoo.so: cannot open\n"
        code, out, _ = self.run_in(self.project(), "doctor", "--compiler", str(self.compiler))
        self.assertEqual(code, 1)
        self.assertIn("exit status: 127): libfoo.so: cannot open", self.lines(out)["compiler"][1])

    def test_a_broken_manifest(self):
        folder = self.project()
        write(folder / "Rattle.json", "{")
        code, out, _ = self.run_in(folder, "doctor", "--compiler", str(self.compiler))
        self.assertEqual(code, 1)
        self.assertEqual(self.lines(out)["project"][0], "problem")
        self.assertIn("is not valid JSON", self.lines(out)["project"][1])

    def test_no_project_is_only_a_note(self):
        code, out, _ = self.run_in(self.work, "doctor", "--compiler", str(self.compiler))
        self.assertEqual(code, 0, out)
        self.assertEqual(self.lines(out)["project"][0], "note")

    def test_a_compiler_in_the_project_is_not_started(self):
        folder = self.project()
        self.compiler.rename(folder / cargo_rattle.compiler_names()[1])
        code, out, _ = self.run_in(folder, "doctor")
        self.assertEqual(code, 1)
        self.assertIn("must not supply its own compiler", self.lines(out)["compiler"][1])
        self.assertEqual(self.fake.calls, [])


class Watched(Base):
    def names(self, root):
        return {os.path.relpath(p, root).replace(os.sep, "/") for p in cargo_rattle.watched_files(root)}

    def test_sources_count_and_output_does_not(self):
        folder = self.project()
        before = self.names(folder)
        self.assertLessEqual({"Rattle.json", "src/main.rt"}, before)
        write(folder / "target/debug/hello", "x")
        write(folder / ".git/HEAD", "x")
        self.assertEqual(self.names(folder), before)
        write(folder / "src/target/mod.rt", "x")  # a module may have that name
        self.assertEqual(self.names(folder), before | {"src/target/mod.rt"})

    @unittest.skipUnless(POSIX, "needs symbolic links")
    def test_no_link_is_followed(self):
        folder = self.project()
        before = self.names(folder)
        write(self.tmp / "else/a.rt", "x")
        (folder / "src/away").symlink_to(self.tmp / "else")
        (folder / "src/b.rt").symlink_to(self.tmp / "else/a.rt")
        self.assertEqual(self.names(folder), before)


class Watch(Base):
    def watch(self, folder, *argv, statuses=(), saves=()):
        """Run watch: each started command ends with the next of statuses, and each look at the
        files comes after the next of saves. When these run out, Ctrl+C is pressed."""
        ran, statuses, saves = [], list(statuses), list(saves)

        def start(command):
            ran.append(command)
            status = statuses.pop(0) if statuses else 0
            if callable(status):
                status()
                status = 0
            return status

        def wait(_seconds):
            if not saves:
                raise KeyboardInterrupt
            saves.pop(0)()

        with mock.patch.object(cargo_rattle, "_watch_run", start), \
                mock.patch.object(cargo_rattle.time, "sleep", wait):
            code, _, err = self.run_in(folder, "watch", *argv)
        return code, ran, err

    def test_a_save_starts_one_more_run(self):
        folder = self.project()
        save = lambda: write(folder / "src/main.rt", "fn main() { /* longer than it was */ }\n" * 9)
        nothing = lambda: None
        code, ran, _ = self.watch(folder, saves=[nothing, save, nothing, nothing])
        self.assertEqual(code, 130)
        self.assertEqual(ran, [["check"], ["check"]])

    def test_saves_that_go_on_start_one_run(self):
        folder = self.project()
        saves = [lambda n=n: write(folder / ("src/m%d.rt" % n), "x") for n in range(3)]
        _, ran, _ = self.watch(folder, saves=saves + [lambda: None])
        self.assertEqual(len(ran), 2)

    def test_a_file_saved_during_the_run_starts_another(self):
        folder = self.project()
        during = lambda: write(folder / "src/late.rt", "x")
        _, ran, _ = self.watch(folder, statuses=[during], saves=[lambda: None, lambda: None])
        self.assertEqual(len(ran), 2)

    def test_the_commands_run_in_order_until_one_fails(self):
        folder = self.project()
        _, ran, _ = self.watch(folder, "-x", "check", "-x", "test 'two words'")
        self.assertEqual(ran, [["check"], ["test", "two words"]])
        _, ran, err = self.watch(folder, "-x", "check", "-x", "test", statuses=[101])
        self.assertEqual(ran, [["check"]])
        self.assertIn("exit status: 101", err)

    def test_what_cannot_be_run_is_refused(self):
        folder = self.project()
        for text, why in (("watch", "another command"), ("", "needs a command"), ("test 'a", "cannot be read")):
            code, ran, err = self.watch(folder, "-x", text)
            self.assertNotEqual(code, 0)
            self.assertEqual(ran, [])
            self.assertIn(why, err)

    def test_outside_a_project(self):
        code, ran, err = self.watch(self.work)
        self.assertNotEqual(code, 0)
        self.assertEqual(ran, [])
        self.assertIn("could not find", err)


if __name__ == "__main__":
    unittest.main()
