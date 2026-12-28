# SPDX-License-Identifier: Apache-2.0
"""Reference observations reduced to the fields used by the benchmark."""

import unittest

from verdict import check_report


def observation(case):
    status, verdict, admitted, rejected, holes, assumed = {
        "starter": (1, "rejected:user", 0, 0, 1, False),
        "draft": (0, "accepted:with-holes", 0, 0, 1, True),
        "solution": (0, "accepted", 1, 0, 0, False),
        "wrong": (1, "rejected:user", 0, 1, 0, False),
    }[case]
    decl = {
        "status": "has-holes" if holes else "rejected",
        "assumed": assumed,
        "errors": [{"kind": "TypeMismatch"}] if rejected else [],
        "obligations": [],
        "goal_count": holes,
        "goals": [{"name": "answer", "goal": {"glued": "A"}}] if holes else [],
    }
    module = {
        "verdict": verdict,
        "stopped": None,
        "elaborated_this_run": True,
        "reused_declarations": 0,
        "kernel_checked": bool(admitted),
        "holes": {"declarations": holes, "goals": holes},
        "counts": {
            "admitted": admitted,
            "admitted_by_signature": int(assumed),
            "rejected": rejected,
            "with_holes": holes,
            "undetermined": 0,
            "axioms": 0,
            "errors_outside": 0,
        },
        "declaration_reports": [] if admitted else [decl],
    }
    return {
        "exit_status": status,
        "verdict": verdict,
        "caught": [],
        "trust": {
            "clean": not assumed,
            "assumed": ["exercise.identity"] if assumed else [],
            "on_trust_by_module": [],
        },
        "libraries": [{"not_checked": None, "files_that_are_no_modules": []}],
        "modules": [module],
        "sums": {
            "libraries": 1,
            "modules": 1,
            "admitted": admitted,
            "not_admitted": status,
            "modules_with_errors": status,
            "modules_stopped_early": 0,
            "modules_at_a_limit": 0,
            "libraries_unchecked": 0,
            "files_that_are_no_modules": 0,
        },
    }


class VerdictTests(unittest.TestCase):
    def test_reference_cases(self):
        for case in ("starter", "draft", "solution", "wrong"):
            with self.subTest(case=case):
                report = observation(case)
                self.assertIsNone(check_report(report, report["exit_status"], case))

    def test_wrong_case_even_with_same_exit(self):
        for case, other in (("starter", "wrong"), ("solution", "draft")):
            report = observation(case)
            with self.assertRaises(ValueError):
                check_report(report, report["exit_status"], other)

    def test_exit_and_verdict(self):
        report = observation("solution")
        for status in (1, -9, False, 0.0):
            with self.assertRaisesRegex(ValueError, "exit"):
                check_report(report, status, "solution")
        for change in ({"exit_status": 1}, {"verdict": "accepted:with-axioms"}):
            with self.assertRaises(ValueError):
                check_report({**report, **change}, 0, "solution")

    def test_starters_need_one_named_goal_even_in_strict_mode(self):
        for case in ("starter", "draft"):
            for change in (
                {"goal_count": 0},
                {"goals": []},
                {"goals": [{"name": "answer"}] * 2},
                {"goals": [{"name": "other"}]},
                {"goals": [None]},
                {"status": "skipped"},
                {"errors": [{"kind": "Scope"}]},
                {"assumed": case == "starter"},
            ):
                with self.subTest(case=case, change=change):
                    report = observation(case)
                    report["modules"][0]["declaration_reports"][0].update(change)
                    with self.assertRaises(ValueError):
                        check_report(report, report["exit_status"], case)

    def test_wrong_requires_type_mismatch(self):
        for errors in (
            [],
            [{"kind": "Scope", "message": "TypeMismatch"}],
            [{"kind": "TypeMismatch"}, {"kind": "Internal"}],
            [None],
        ):
            report = observation("wrong")
            report["modules"][0]["declaration_reports"][0]["errors"] = errors
            with self.assertRaises(ValueError):
                check_report(report, 1, "wrong")

    def test_solution_with_a_note_still_requires_zero_goals(self):
        report = observation("solution")
        decl = {
            "status": "admitted",
            "assumed": False,
            "goal_count": 0,
            "goals": [],
            "obligations": [],
            "errors": [],
            "notes": [{"kind": "implicit-binders"}],
        }
        report["modules"][0]["declaration_reports"].append(decl)
        self.assertIsNone(check_report(report, 0, "solution"))
        decl["goals"] = [{"name": "answer"}]
        with self.assertRaisesRegex(ValueError, "goals"):
            check_report(report, 0, "solution")

    def test_solution_requires_a_checked_admission(self):
        report = observation("solution")
        module = report["modules"][0]
        for obj, key, value in (
            (report, "caught", [{"during": "elaboration"}]),
            (report["trust"], "clean", False),
            (report["trust"], "clean", 1),
            (report["sums"], "admitted", 0),
            (report["sums"], "libraries_unchecked", 1),
            (report["libraries"][0], "not_checked", "not-reached"),
            (module, "stopped", {"kind": "Parse"}),
            (module, "kernel_checked", False),
            (module["counts"], "admitted", 0),
            (module["counts"], "admitted_by_signature", 1),
            (module["holes"], "goals", 1),
        ):
            with self.subTest(key=key, value=value):
                original = obj[key]
                obj[key] = value
                with self.assertRaisesRegex(ValueError, key):
                    check_report(report, 0, "solution")
                obj[key] = original

    def test_missing_and_malformed_data(self):
        report = observation("solution")
        with self.assertRaisesRegex(ValueError, "case"):
            check_report(report, 0, "unknown")
        for bad in (None, {}, [], dict(report, modules=[None]), dict(report, sums=[])):
            with self.assertRaises(ValueError):
                check_report(bad, 0, "solution")
        del report["libraries"][0]["not_checked"]
        with self.assertRaisesRegex(ValueError, "not_checked"):
            check_report(report, 0, "solution")
        report = observation("starter")
        del report["modules"][0]["declaration_reports"][0]["goals"]
        with self.assertRaisesRegex(ValueError, "goals"):
            check_report(report, 1, "starter")
