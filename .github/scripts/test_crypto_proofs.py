#!/usr/bin/env python3
"""Each proof step of crypto-proofs.yml is left out when a run with the commit's own compiler has checked the commit."""
import os
import re
import unittest

WORKFLOW = os.path.join(os.path.dirname(__file__), "..", "workflows", "crypto-proofs.yml")


class CoveredRun(unittest.TestCase):
    def test_every_later_check_skips(self):
        with open(WORKFLOW, encoding="utf-8") as f:
            steps = re.split(r"\n      - ", f.read())
        start = next(i for i, s in enumerate(steps) if s.startswith("name: Check the proofs"))
        checks = [s for s in steps[start + 1:] if s.startswith("name: Check ")]
        self.assertTrue(checks)
        self.assertEqual([s.split("\n")[0] for s in checks if "steps.proofs.outputs.covered == ''" not in s], [])


if __name__ == "__main__":
    unittest.main()
