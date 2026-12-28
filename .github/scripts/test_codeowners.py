"""Exercise the drift checker against the repository and isolated policy fixtures."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import codeowners as C

HUMAN = """Fallback
M: @alice
F: *

Tools
M: @bob
F: /tools/

Open area
M: @carol
F: stack/
"""
ENFORCED = """# Keep this order
* @alice
/stack/

# Trusted rules
/tools/    @bob
"""


class Policy(unittest.TestCase):
    def test_real_tree_is_in_sync(self):
        self.assertEqual(C.main(["--check"]), 0)

    def test_ownerless_path_stays_open(self):
        self.assertEqual(C.render(HUMAN.replace("@carol", "@dana"), ENFORCED), ENFORCED)

    def test_multiple_owners_and_cross_tree_rules_keep_their_order(self):
        human = HUMAN.replace("M: @bob", "M: @bob\nM: @org/team")
        human += "\nToolchains\nM: @alice\nF: **/lean-toolchain\n"
        enforced = ENFORCED + "**/lean-toolchain @alice\n"
        self.assertEqual(C.render(human, enforced),
                         enforced.replace("@bob", "@bob @org/team"))

    def test_wrong_owned_inventory_fails_closed(self):
        for changed in (
            ENFORCED.replace("/tools/    @bob\n", ""),
            ENFORCED.replace("/tools/    @bob", "/tools/"),
            ENFORCED.replace("/stack/", "/stack/ @carol"),
            ENFORCED + "/new/ @bob\n",
        ):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                C.render(HUMAN, changed)

    def test_rejects_bad_rules(self):
        for changed in (
            ENFORCED.replace("* @alice\n", ""),
            ENFORCED.replace("* @alice", "*"),
            ENFORCED + "/later/\n",
            ENFORCED + "/tools/ @bob\n",
            ENFORCED.replace("/tools/", "/tools*/"),
            ENFORCED.replace("/tools/", "/tools/../"),
            ENFORCED.replace("@bob", "!bob"),
            ENFORCED.replace("@bob", "@bob @bob"),
        ):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                C.render(HUMAN, changed)

    def test_rejects_bad_human_entries(self):
        for changed in (
            HUMAN.replace("F: /tools/", "F: /tools/ trailing"),
            HUMAN.replace("F: /tools/", "F: /tools/\nF: tools/"),
            HUMAN.replace("M: @bob\n", ""),
            HUMAN.replace("M: @bob", "M: bob"),
            HUMAN.replace("F: /tools/", "F: /tools*/"),
            HUMAN.replace("\n\nTools", "\nTools"),
        ):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                C.render(changed, ENFORCED)

    def test_cli_preserves_crlf_bytes(self):
        with tempfile.TemporaryDirectory() as work:
            human = Path(work) / "MAINTAINERS"
            enforced = Path(work) / "CODEOWNERS"
            human.write_bytes(HUMAN.replace("\n", "\r\n").encode())
            expected = ENFORCED.replace("\n", "\r\n").encode()
            enforced.write_bytes(expected.replace(b"@bob", b"@eve"))
            args = [sys.executable, "-B", C.__file__, "--maintainers", str(human),
                    "--codeowners", str(enforced)]
            self.assertEqual(subprocess.check_output(args), expected)

    def test_cli_detects_drift_then_accepts_generated_owners(self):
        with tempfile.TemporaryDirectory() as work:
            human = Path(work) / "MAINTAINERS"
            enforced = Path(work) / "CODEOWNERS"
            human.write_text(HUMAN.replace("@bob", "@eve"))
            enforced.write_text(ENFORCED)
            args = [sys.executable, "-B", C.__file__, "--maintainers", str(human),
                    "--codeowners", str(enforced)]
            initial = subprocess.run([*args, "--check"], capture_output=True, text=True)
            self.assertEqual(initial.returncode, 1)
            self.assertIn("-/tools/    @bob", initial.stderr)
            self.assertIn("+/tools/    @eve", initial.stderr)
            updated = subprocess.run(args, capture_output=True, text=True, check=True).stdout
            self.assertEqual(updated, ENFORCED.replace("@bob", "@eve"))
            self.assertEqual(enforced.read_text(), ENFORCED)
            enforced.write_text(updated)
            subprocess.run([*args, "--check"], capture_output=True, text=True, check=True)


if __name__ == "__main__":
    unittest.main()
