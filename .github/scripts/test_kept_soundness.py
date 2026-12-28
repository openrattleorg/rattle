import unittest
from pathlib import Path

import kept_soundness as K

FRESH = "2 commits.\n\n## Soundness\n\n<!-- Read each change above. -->\n"


class Kept(unittest.TestCase):
    def test_what_a_maintainer_wrote_is_kept_apart_from_soundness(self):
        old = "1 commit.\n\n## Soundness\n\nI read lib.rs.\n"
        self.assertEqual(K.kept(old), "\n## Checked before this refresh\n\nI read lib.rs.\n")
        # The new text still has an empty Soundness, so the trusted-base check asks for the new commits.
        self.assertEqual(K.soundness_text(FRESH + K.kept(old)).strip(), "")

    def test_a_second_refresh_keeps_both(self):
        old = FRESH.replace("<!-- Read each change above. -->", "Second.") + "\n## Checked before this refresh\n\nFirst.\n"
        self.assertEqual(K.kept(old), "\n## Checked before this refresh\n\nFirst.\n\nSecond.\n")
        self.assertEqual(K.kept(FRESH + K.kept(old)), K.kept(old))

    def test_what_the_refresh_itself_wrote_is_not_kept(self):
        self.assertEqual(K.kept(FRESH), "")
        workflow = (Path(__file__).resolve().parents[1] / "workflows/upstream-sync.yml").read_text()
        self.assertIn(K.WRITTEN_BY_THE_REFRESH, workflow)
        self.assertEqual(K.kept(f"## Soundness\n\n{K.WRITTEN_BY_THE_REFRESH}\n"), "")

    def test_a_note_after_the_paragraph_of_the_refresh_is_kept(self):
        old = f"## Soundness\n\n{K.WRITTEN_BY_THE_REFRESH}\n\nI read lib.rs.\n"
        self.assertEqual(K.kept(old), "\n## Checked before this refresh\n\nI read lib.rs.\n")
        old = f"## Soundness\n\nI read lib.rs first.\n\n{K.WRITTEN_BY_THE_REFRESH}\n\nThen a.rs.\n"
        self.assertEqual(K.kept(old), "\n## Checked before this refresh\n\nI read lib.rs first.\n\nThen a.rs.\n")

    def test_the_refresh_reads_the_old_text_before_it_writes(self):
        workflow = (Path(__file__).resolve().parents[1] / "workflows/upstream-sync.yml").read_text()
        self.assertLess(workflow.index("kept_soundness.py"), workflow.index("git push --force origin upstream-sync"))
        self.assertLess(workflow.index('echo "$kept" >> "$body"'), workflow.index("gh pr edit upstream-sync"))


if __name__ == "__main__":
    unittest.main()
