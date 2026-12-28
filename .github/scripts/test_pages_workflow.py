"""pages.yml publishes to Cloudflare Pages only from main."""
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGES = ROOT / ".github/workflows/pages.yml"
PUBLISH = "Publish to Cloudflare Pages"
MAIN_ONLY = "github.ref == 'refs/heads/main'"


def publish_step(text: str) -> str:
    """The Publish step's own lines."""
    lines = text.splitlines()
    for i, line in enumerate(lines):
        if line.strip() == f"- name: {PUBLISH}":
            out = [line]
            for nxt in lines[i + 1:]:
                if re.match(r"^\s*- ", nxt):
                    break
                out.append(nxt)
            return "\n".join(out)
    raise AssertionError(f"pages.yml has no step named {PUBLISH!r}")


def publishes_only_from_main(text: str) -> bool:
    step = publish_step(text)
    found = re.search(r"(?m)^\s+if:\s*(.+?)\s*$", step)
    if found is None:
        return False
    cond = found[1]
    if cond.startswith("${{") and cond.endswith("}}"):
        cond = cond[3:-2].strip()
    return cond == MAIN_ONLY


class PagesWorkflow(unittest.TestCase):
    def test_publish_runs_only_on_main(self):
        """A manual run on another branch may build, but must never deploy that branch."""
        text = PAGES.read_text(encoding="utf-8")
        self.assertIn("--branch=main", publish_step(text))
        self.assertTrue(
            publishes_only_from_main(text),
            f"{PUBLISH} must have `if: {MAIN_ONLY}` so another branch cannot publish",
        )

    def test_removing_the_condition_fails_the_check(self):
        text = PAGES.read_text(encoding="utf-8")
        removed = re.sub(r"(?m)^\s+if:.*github\.ref.*\n", "", text, count=1)
        self.assertNotEqual(removed, text, "pages.yml has no github.ref condition to remove")
        self.assertFalse(publishes_only_from_main(removed))


if __name__ == "__main__":
    unittest.main()
