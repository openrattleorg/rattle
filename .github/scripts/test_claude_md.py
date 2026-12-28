"""CLAUDE.md is two lines that point at AGENTS.md; guidance is written in AGENTS.md (owner, 21 Dec 2026)."""
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class ClaudeMdTest(unittest.TestCase):
    def test_claude_md_is_a_two_line_pointer(self):
        lines = (ROOT / "CLAUDE.md").read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(lines), 2, "CLAUDE.md must stay two lines; write guidance in AGENTS.md")
        self.assertIn("@AGENTS.md", lines[0])
        self.assertIn("only in AGENTS.md", lines[1])


if __name__ == "__main__":
    unittest.main()
