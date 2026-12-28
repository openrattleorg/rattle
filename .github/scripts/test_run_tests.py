"""Exercise the Bazel test runner with an ordinary and a failing test."""
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

RUNNER = Path(__file__).resolve().parents[2] / "rattle/bazel/run_tests.sh"


@unittest.skipUnless(shutil.which("bash") and shutil.which("timeout"), "needs bash and timeout")
class TestList(unittest.TestCase):
    def test_final_failure_with_and_without_newline(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            harness = folder / "harness"
            harness.write_bytes(b'#!/bin/bash\nif [ "$1" = 1 ]; then exit 50; fi\nexit 51\n')
            harness.chmod(0o755)
            for ending in [b"", b"\n"]:
                with self.subTest(ending=ending):
                    (folder / "cases").write_bytes(b"1 first\n2 last" + ending)
                    run = subprocess.run(
                        ["bash", RUNNER.as_posix(), "./harness", "./harness", "cases"],
                        cwd=work, capture_output=True, text=True, timeout=30,
                    )
                    self.assertEqual(run.returncode, 1, run.stderr)
                    self.assertIn("FAILED  last: returned an error", run.stdout)
                    self.assertIn("1 passed, 1 failed", run.stdout)


if __name__ == "__main__":
    unittest.main()
