"""rattle/reference/mounts/generate.sh --check notices a copy that no longer matches the compiler."""
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MOUNTS = "rattle/reference/mounts"
READ = ("rattle/compiler/limits/src", "rattle/compiler/syntax/src", "rattle/compiler/backend/x86/assembler/src")


def new_enough_bash():
    bash = shutil.which("bash")
    said = subprocess.run([bash, "--version"], capture_output=True, text=True).stdout if bash else ""
    version = re.search(r"version (\d+)\.(\d+)", said)
    return bool(version) and (int(version[1]), int(version[2])) >= (4, 4)


@unittest.skipUnless(new_enough_bash(), "generate.sh needs bash 4.4")
class ReferenceMounts(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        for path in READ:
            shutil.copytree(ROOT / path, self.root / path)
        shutil.copytree(ROOT / MOUNTS, self.root / MOUNTS, symlinks=True)

    def check(self):
        return subprocess.run(["bash", str(self.root / MOUNTS / "generate.sh"), "--check"],
                              capture_output=True, text=True)

    def test_the_tree_is_up_to_date(self):
        done = self.check()
        self.assertEqual(done.returncode, 0, done.stderr)

    def test_a_new_parser_case_without_its_copy_is_refused(self):
        source = self.root / "rattle/compiler/syntax/src/parser/item_text.rt"
        text = source.read_text(encoding="utf-8")
        self.assertEqual(text.count("    BeforeBound,\n"), 1)
        source.write_text(text.replace("    BeforeBound,\n", "    BeforeBound,\n    Planted,\n"), encoding="utf-8")
        done = self.check()
        self.assertEqual(done.returncode, 1)
        self.assertIn("Planted", done.stderr)
        self.assertIn("Run reference/mounts/generate.sh.", done.stderr)


if __name__ == "__main__":
    unittest.main()
