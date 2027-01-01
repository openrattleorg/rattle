"""pages.yml only builds the web page. It is published from the maintainer's Mac (tools/maintainer/deploy-site.sh)."""
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGES = ROOT / ".github/workflows/pages.yml"
# What a workflow needs to publish: a secret, or a tool that uploads the site.
PUBLISHES = re.compile(r"\bsecrets\b|wrangler|pages deploy|indexnow|id-token|contents: write", re.I)


def publishing_lines(text: str) -> list[str]:
    """The lines, without comments, that a publish would need."""
    return [line.strip() for line in text.splitlines() if PUBLISHES.search(line.split("#")[0])]


class PagesWorkflow(unittest.TestCase):
    def test_the_workflow_only_builds(self):
        """Whoever can push a branch can start a workflow with the repository's secrets, so no login of the site is one."""
        text = PAGES.read_text(encoding="utf-8")
        self.assertIn("build_site.sh", text)
        self.assertEqual(publishing_lines(text), [])

    def test_a_publish_step_is_noticed(self):
        for line in ("          TOKEN: ${{ secrets.CLOUDFLARE_API_TOKEN }}", "          npx wrangler pages deploy site",
                     "          TOKEN: ${{ secrets['ANY'] }}", "  id-token: write"):
            self.assertEqual(publishing_lines("steps:\n" + line), [line.strip()])


if __name__ == "__main__":
    unittest.main()
