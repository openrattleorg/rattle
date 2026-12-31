# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests of antt/bench/proofs/strict.py.

The runs use small programs that stand in for antt. With ANTT set to the path of
a real one, the exercises are also checked with it.
"""

import contextlib
import copy
import io
import json
import os
import sys
import tempfile
import time
import unittest
from pathlib import Path

import exercise
import strict

HERE = Path(__file__).resolve().parent

MODULE = {
    "name": "m",
    "verdict": "accepted",
    "stopped": None,
    "elaborated_this_run": True,
    "reused_declarations": 0,
    "holes": {"declarations": 0, "goals": 0},
    "counts": {
        "admitted": 1,
        "admitted_by_signature": 0,
        "axioms": 0,
        "errors_outside": 0,
        "rejected": 0,
        "undetermined": 0,
        "with_holes": 0,
    },
}
GOOD = {
    "antt": {"kernel_build": "src-1.bid-2", "version": "0.0.0"},
    "caught": [],
    "exit_status": 0,
    "libraries": [{"name": "m", "not_checked": None, "files_that_are_no_modules": []}],
    "modules": [MODULE],
    "only": None,
    "sums": {"admitted": 1},
    "trust": {"assumed": [], "clean": True, "native_extensions": [], "on_trust_by_module": []},
    "verdict": "accepted",
}


def changed(path, value, base=GOOD):
    """`base` with the value at `path` replaced, or taken out where `value` is `...`."""
    report = copy.deepcopy(base)
    at = report
    for key in path[:-1]:
        at = at[key]
    if value is ...:
        del at[path[-1]]
    else:
        at[path[-1]] = value
    return report


def judge(report, status=None):
    return strict.judge(
        json.dumps(report).encode(), report["exit_status"] if status is None else status
    )


class Judging(unittest.TestCase):
    def test_a_full_acceptance_passes(self):
        failures, distrust, numbers = judge(GOOD)
        self.assertEqual((failures, distrust), ([], []))
        self.assertEqual(
            numbers, {"build": "src-1.bid-2", "libraries": 1, "modules": 1, "admitted": 1}
        )

    def test_each_failure_is_named_though_the_status_is_0(self):
        module, library = ("modules", 0), ("libraries", 0)
        for path, value, label in (
            (("caught",), [{"what": "x"}], "faults of AnTT's own"),
            (("libraries",), [], "projects with no library"),
            (("modules",), [], "projects with no module"),
            (("only",), "m", "checks of a part of the project"),
            (("folder",), "src/a", "checks of a part of the project"),
            ((*library, "not_checked"), "no-module", "libraries not checked"),
            ((*library, "files_that_are_no_modules"), [{}], "files that are no modules"),
            ((*module, "stopped"), {"kind": "Parse"}, "modules stopped early"),
            ((*module, "holes", "goals"), 1, "open goals"),
            ((*module, "verdict"), "rejected:user", "modules not accepted"),
            ((*module, "verdict"), "accepted:with-holes", "modules not accepted"),
            ((*module, "verdict"), "accepted:somehow", "modules not accepted"),
            *(
                ((*module, "counts", key), 1, "declarations refused or not finished")
                for key in ("rejected", "with_holes", "undetermined", "errors_outside")
            ),
        ):
            with self.subTest(path=path, value=value):
                failures, distrust, _ = judge(changed(path, value))
                self.assertEqual((failures, distrust), ([f"{label}: 1"], []))

    def test_each_kind_of_trust_is_named_apart(self):
        module = ("modules", 0)
        for path, value, label in (
            (("trust", "assumed"), ["m.a"], "names assumed"),
            (("trust", "native_extensions"), ["nat"], "native extensions"),
            (("trust", "on_trust_by_module"), [{}], "modules with items taken on trust"),
            (("trust", "clean"), False, "other trust"),
            (("axioms",), ["m.a"], "axioms used"),
            (("axioms_only_in_dependencies",), ["d.a"], "axioms used by dependencies"),
            ((*module, "counts", "axioms"), 1, "axioms declared"),
            (
                (*module, "counts", "admitted_by_signature"),
                1,
                "declarations admitted by their signature",
            ),
            ((*module, "elaborated_this_run"), False, "modules not checked in this run"),
            ((*module, "reused_declarations"), 1, "declarations not checked in this run"),
        ):
            with self.subTest(path=path, value=value):
                failures, distrust, _ = judge(changed(path, value))
                self.assertEqual((failures, distrust), ([], [f"{label}: 1"]))

    def test_antts_own_word_decides_alone(self):
        for verdict, status in (("rejected:user", 1), ("accepted:with-axioms", 0)):
            with self.subTest(verdict=verdict):
                report = changed(("exit_status",), status, changed(("verdict",), verdict))
                self.assertEqual(judge(report)[:2], (["other refusals: 1"], []))

    def test_what_cannot_be_judged_is_no_result(self):
        module = ("modules", 0)
        for path in (
            ("sums",),
            ("only",),
            ("sums", "admitted"),
            ("libraries", 0, "not_checked"),
            ("libraries", 0, "files_that_are_no_modules"),
            ("trust", "assumed"),
            ("trust", "clean"),
            ("trust", "native_extensions"),
            ("trust", "on_trust_by_module"),
            (*module, "stopped"),
            (*module, "holes"),
            (*module, "holes", "goals"),
            (*module, "counts"),
            (*module, "counts", "axioms"),
            (*module, "reused_declarations"),
        ):
            with self.subTest(missing=path), self.assertRaises(strict.NoResult):
                judge(changed(path, ...))
        for path, value in (
            (("libraries",), [None]),
            (("axioms",), {}),
            ((*module, "holes", "goals"), False),
            ((*module, "counts", "rejected"), -1),
        ):
            with self.subTest(path=path, value=value), self.assertRaises(strict.NoResult):
                judge(changed(path, value))
        with self.assertRaises(strict.NoResult):
            judge(GOOD, 1)
        for data in (b"", b"[]", b"{", b"{}", b"\xff", b'{"a": 1, "a": 2}'):
            with self.subTest(data=data), self.assertRaises(strict.NoResult):
                strict.judge(data, 0)


class Case(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.project = self.folder / "project"
        self.project.mkdir()

    def strict(self, antt, *options):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            status = strict.main(["--antt", str(antt), *options, str(self.project)])
        return status, out.getvalue()


@unittest.skipUnless(os.name == "posix", "the programs that stand in for antt are scripts")
class Running(Case):
    def setUp(self):
        super().setUp()
        (self.project / strict.PROJECT_FILE).write_text("{}")

    def program(self, body, folder=None):
        path = (folder or self.folder) / "antt"
        path.write_text(f"#!{sys.executable}\nimport json, os, subprocess, sys, time\n{body}\n")
        path.chmod(0o755)
        return path

    def writes(self, report, status=0):
        return self.program(f"sys.stdout.write({json.dumps(report)!r}); sys.exit({status})")

    def test_a_pass(self):
        status, out = self.strict(self.writes(GOOD))
        self.assertEqual(status, 0)
        self.assertTrue(out.startswith("strict check: PASS\n"), out)

    def test_a_project_that_does_not_pass(self):
        report = changed(("modules", 0, "holes", "goals"), 2)
        report.update(exit_status=1, verdict="rejected:user")
        status, out = self.strict(self.writes(report, 1))
        self.assertEqual(status, 1)
        self.assertIn("not accepted:\n  open goals: 2\n", out)
        self.assertNotIn("trust", out)

    def test_trust_fails_with_status_0(self):
        report = changed(("trust", "native_extensions"), ["nat"])
        report["trust"]["clean"] = False
        status, out = self.strict(self.writes(report))
        self.assertEqual(status, 1)
        self.assertIn("trust that a strict check does not allow:\n  native extensions: 1\n", out)
        self.assertNotIn("not accepted", out)

    def test_the_command_and_its_surroundings_are_fixed(self):
        save = self.folder / "save"
        save.mkdir()
        seen = "[sys.argv[1:], os.getcwd(), sorted(os.environ), sys.stdin.read()]"
        body = f"sys.stdout.write(json.dumps({seen}))"
        self.assertEqual(self.strict(self.program(body), "--save", str(save))[0], 2)
        arguments, folder, environment, stdin = json.loads((save / "report.json").read_text())
        self.assertEqual(arguments, ["report", "--no-cache", "-j", "1", "."])
        self.assertEqual(Path(folder), self.project.resolve())
        # (what the Python that stands in for antt, or macOS, sets for itself)
        self.assertLessEqual(set(environment), {"LC_CTYPE", "__CF_USER_TEXT_ENCODING"})
        self.assertEqual(stdin, "")

    def test_no_text_of_the_project_is_printed(self):
        evil = "\n::set-output name=x::y"
        report = changed(("modules", 0, "name"), evil)
        report["antt"]["kernel_build"] = evil
        report["trust"].update(assumed=[evil], clean=False)
        for expected, body in (
            (1, f"sys.stdout.write({json.dumps(report)!r})"),
            (2, f"sys.stdout.write({json.dumps({**report, 'verdict': evil})!r})"),
            (2, f"sys.stderr.write({evil!r}); sys.stdout.write({evil!r})"),
        ):
            status, out = self.strict(self.program(body))
            self.assertEqual(status, expected, out)
            self.assertNotIn("::", out)

    def test_no_result(self):
        good = f"sys.stdout.write({json.dumps(GOOD)!r}); sys.stdout.flush()"
        for name, body, words in (
            ("no report", "sys.exit(2)", "no report"),
            ("a cut report", f"sys.stdout.write({json.dumps(GOOD)[:-1]!r})", "malformed"),
            ("another status", f"{good}; sys.exit(1)", "contradicts"),
            ("a signal", f"{good}; os.kill(os.getpid(), 9)", "signal 9"),
        ):
            with self.subTest(name):
                status, out = self.strict(self.program(body))
                self.assertEqual(status, 2)
                self.assertTrue(out.startswith("strict check: NO RESULT\n"), out)
                self.assertIn(words, out)

    def test_a_run_past_its_time_is_stopped_with_what_it_started(self):
        late = self.folder / "late"
        child = f"import time; time.sleep(3); open({str(late)!r}, 'w')"
        antt = self.program(f"subprocess.Popen([sys.executable, '-c', {child!r}]); time.sleep(60)")
        begun = time.monotonic()
        status, out = self.strict(antt, "--timeout", "1")
        self.assertLess(time.monotonic() - begun, 30)
        self.assertEqual(status, 2)
        self.assertIn("in the time allowed", out)
        time.sleep(3)
        self.assertFalse(late.exists())

    def test_a_run_that_writes_without_end_is_stopped(self):
        for stream, words in (("stdout", "the report is over"), ("stderr", "on standard error")):
            with self.subTest(stream):
                antt = self.program(f"while True: sys.{stream}.write('x' * 65536)")
                status, out = self.strict(antt, "--timeout", "60")
                self.assertEqual(status, 2)
                self.assertIn(words, out)

    def test_what_cannot_start(self):
        (self.folder / "text").write_text("no program")
        for antt in (self.folder / "missing", self.folder, self.folder / "text"):
            with self.subTest(antt.name):
                self.assertEqual(self.strict(antt)[0], 2)

    def test_the_project_does_not_choose_its_checker(self):
        inside = self.program(f"sys.stdout.write({json.dumps(GOOD)!r})", self.project)
        link = self.folder / "link"
        link.symlink_to(inside)
        for antt in (inside, link):
            status, out = self.strict(antt)
            self.assertEqual(status, 2)
            self.assertIn("inside the project", out)

    def test_a_folder_that_is_no_project(self):
        (self.project / strict.PROJECT_FILE).unlink()
        self.assertEqual(self.strict(self.writes(GOOD))[0], 2)

    def test_a_saved_result_is_kept_and_never_read_back(self):
        save = self.folder / "save"
        save.mkdir()
        self.assertEqual(self.strict(self.writes(GOOD), "--save", str(save))[0], 0)
        self.assertEqual(json.loads((save / "report.json").read_text()), GOOD)
        self.assertTrue((save / "stderr.txt").exists())
        self.assertEqual(self.strict(self.writes(GOOD), "--save", str(save))[0], 2)

    def test_options_that_are_refused(self):
        antt = self.writes(GOOD)
        for options in (
            ("--save", str(self.project)),
            ("--save", str(self.folder / "missing")),
            ("--timeout", "0"),
            ("--timeout", "nan"),
            ("--allow-holes",),
        ):
            with (
                self.subTest(options),
                contextlib.redirect_stderr(io.StringIO()),
                self.assertRaises(SystemExit) as stop,
            ):
                self.strict(antt, *options)
            self.assertEqual(stop.exception.code, 2)


@unittest.skipUnless(os.environ.get("ANTT"), "set ANTT to the path of a built antt")
class WithAntt(Case):
    def test_every_exercise(self):
        for name, terms in json.loads((HERE / "answers.json").read_text()).items():
            for kind, term, expected in (
                ("starter", None, 1),
                ("solution", terms["solution"], 0),
                ("wrong", terms["wrong"], 1),
            ):
                with self.subTest(exercise=name, kind=kind):
                    self.project = self.folder / f"{name}-{kind}"
                    self.project.mkdir()
                    exercise.prepare(HERE / "exercises" / name, self.project, term)
                    status, out = self.strict(Path(os.environ["ANTT"]))
                    self.assertEqual(status, expected, out)

    def test_an_axiom_that_the_project_allows(self):
        exercise.prepare(HERE / "exercises/swap", self.project, None)
        (self.project / "src/Lib.antt").write_text(
            "axiom anything : (A : Type 0) → A\n", encoding="utf-8"
        )
        settings = json.loads((self.project / strict.PROJECT_FILE).read_text())
        settings["axioms"] = ["swap.anything"]
        (self.project / strict.PROJECT_FILE).write_text(json.dumps(settings))
        save = self.folder / "save"
        save.mkdir()
        status, out = self.strict(Path(os.environ["ANTT"]), "--save", str(save))
        self.assertEqual(json.loads((save / "report.json").read_text())["exit_status"], 0, out)
        self.assertEqual(status, 1, out)
        self.assertIn("trust that a strict check does not allow:", out)
        self.assertIn("axioms declared: 1", out)
        self.assertNotIn("not accepted", out)

    def test_a_native_extension_that_the_project_enables(self):
        term = json.loads((HERE / "answers.json").read_text())["swap"]["solution"]
        exercise.prepare(HERE / "exercises/swap", self.project, term)
        settings = {"name": "swap", "native-extensions": ["nat"]}
        (self.project / strict.PROJECT_FILE).write_text(json.dumps(settings))
        status, out = self.strict(Path(os.environ["ANTT"]))
        self.assertEqual(status, 1, out)
        self.assertIn("native extensions: 1", out)
        self.assertNotIn("not accepted", out)


if __name__ == "__main__":
    unittest.main()
