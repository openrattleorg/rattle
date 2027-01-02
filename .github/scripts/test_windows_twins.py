"""twins/check.py and seam/gen.py: a file of the standard library that changes without its Windows twin is found."""
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

RATTLE = Path(__file__).resolve().parents[2] / "rattle"
CHECK = RATTLE / "tests/unproved/std_windows/twins/check.py"
GENERATOR = RATTLE / "tests/unproved/std_windows/seam/gen.py"


class Twins(unittest.TestCase):
    def check(self, old="", new=""):
        """Runs the check on a copy of the library in which net/dns/settings.rt has `new` in the place of `old`."""
        with tempfile.TemporaryDirectory() as folder:
            library = Path(folder, "src")
            shutil.copytree(RATTLE / "library/std/src", library)
            file = library / "net/dns/settings.rt"
            text = file.read_text(encoding="utf-8")
            if old:
                self.assertIn(old, text)
            file.write_text(text.replace(old, new) if old else text, encoding="utf-8")
            return subprocess.run([sys.executable, "-B", str(CHECK), str(library)], capture_output=True, text=True)

    def test_the_library_as_it_is_passes(self):
        run = self.check()
        self.assertEqual(run.returncode, 0, run.stdout)

    def test_a_change_inside_a_function_is_found(self):
        run = self.check('"options".as_bytes()', '"option".as_bytes()')
        self.assertEqual(run.returncode, 1)
        self.assertIn("not twins/settings.diff any more", run.stdout)

    def test_a_changed_header_is_found(self):
        run = self.check("pub fn parse(text: &[u8])", "pub fn parse(text: &[u8], more: bool)")
        self.assertEqual(run.returncode, 1)
        self.assertIn("the interface differs", run.stdout)

    def test_a_system_call_changed_without_its_generated_twin_is_found(self):
        with tempfile.TemporaryDirectory() as folder:
            library = Path(folder, "src")
            shutil.copytree(RATTLE / "library/std/src", library)
            command = [sys.executable, "-B", str(GENERATOR), "--check", str(library)]
            run = subprocess.run(command, capture_output=True, text=True)
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            file = library / "os/linux.rt"
            line = '    #[system_call = "sethostname"]\n'
            text = file.read_text(encoding="utf-8")
            self.assertEqual(text.count(line), 1)
            file.write_text(text.replace(line, "    /// Sets the host's name.\n" + line), encoding="utf-8")
            run = subprocess.run(command, capture_output=True, text=True)
            self.assertEqual(run.returncode, 1)
            self.assertIn("linux.windows.rt", run.stdout + run.stderr)


if __name__ == "__main__":
    unittest.main()
