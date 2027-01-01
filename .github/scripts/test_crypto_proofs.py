#!/usr/bin/env python3
"""Each proof step of crypto-proofs.yml is left out when a run with the commit's own compiler has checked the commit."""
import os
import re
import unittest
from pathlib import Path

from workflow_limits import steps

WORKFLOW = os.path.join(os.path.dirname(__file__), "..", "workflows", "crypto-proofs.yml")


class CoveredRun(unittest.TestCase):
    def test_every_later_check_skips(self):
        with open(WORKFLOW, encoding="utf-8") as f:
            found = steps(f.read())
        start = next(i for i, s in enumerate(found) if s.startswith("      - name: Check the proofs"))
        checks = [s for s in found[start + 1:] if s.startswith("      - name: Check ")]
        self.assertTrue(checks)
        self.assertEqual([s.split("\n")[0] for s in checks if "steps.proofs.outputs.covered == ''" not in s], [])


class EveryProof(unittest.TestCase):
    def test_each_proof_of_the_stack_is_checked_here(self):
        # A folder of stack/ with its own MODULE.bazel is in no other build, so a proof that this file doesn't name is checked nowhere.
        stack = Path(__file__).resolve().parents[2] / "stack"
        folders = sorted(it.parent.name for it in stack.glob("*/MODULE.bazel"))
        self.assertIn("crypto", folders)
        text = Path(WORKFLOW).read_text(encoding="utf-8")
        starts = re.search(r'\n  pull_request:\n    paths:\n((?:      - ".*"\n)+)', text)
        self.assertTrue(starts, "no list of paths starts this workflow for a pull request")
        # A path that is taken out again could be one of these.
        self.assertNotIn('"!', starts[1])
        checks = [s for s in steps(text) if s.startswith("      - name: Check ")]
        # A check may skip without a compiler, or when another run has covered it, and for no other reason.
        cold = "        if: steps.compiler_state.outputs.cold != 'true'"
        for check in checks:
            self.assertIn(re.findall(r"^        if: .*", check, re.M), ([cold], [cold + " && steps.proofs.outputs.covered == ''"]))
        # A command of the step, with the lines it goes on in: Bazel on targets, or a script of the folder.
        bazel = re.compile(r"^ +(?:if )?bazel (?:build|test) (?:.*\\\n)*.* (?://|\$TARGETS)", re.M)
        for name in folders:
            with self.subTest(name):
                self.assertIn(f'      - "stack/{name}/**"\n', starts[1])
                script = re.compile(rf"^ +python3 -B stack/{name}/\w+\.py ", re.M)
                self.assertTrue([s for s in checks if script.search(s) or f"working-directory: stack/{name}\n" in s and bazel.search(s)])


if __name__ == "__main__":
    unittest.main()
