#!/usr/bin/env python3
"""upstream-sync starts the landing gate when the synced tree needs it."""
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class UpstreamSync(unittest.TestCase):
    def test_it_dispatches_landing_for_antt_code(self):
        text = (ROOT / ".github/workflows/upstream-sync.yml").read_text(encoding="utf-8")
        self.assertIn("from red_runs import needs_landing", text)
        self.assertIn("git diff -z --no-renames --name-only main upstream-sync", text)
        self.assertIn("gh workflow run landing.yml --ref upstream-sync", text)
        self.assertIn('p.decode("utf-8", "surrogateescape")', text)
        self.assertIn("if [ \"$landing_status\" -eq 2 ]; then", text)
        self.assertIn("landing_failed=1", text)
        self.assertIn('[ "$landing_failed" -eq 0 ] || exit 1', text)


if __name__ == "__main__":
    unittest.main()
