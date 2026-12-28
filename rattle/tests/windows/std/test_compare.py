# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Run with python3 test_compare.py. No Windows host or compiler needed."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class Compare(unittest.TestCase):
    def test_duplicate_result(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            manifest, results = root / "manifest.json", root / "results.txt"
            manifest.write_text(json.dumps([dict(key="calls", status=42, output=None)]), encoding="ascii")
            for first, last in [(43, 42), (42, 43), (42, 42)]:
                with self.subTest(first=first, last=last):
                    results.write_text(f"RESULT calls {first} 1  \nRESULT calls {last} 2  \n", encoding="ascii")
                    run = subprocess.run(
                        [sys.executable, Path(__file__).with_name("compare.py"), manifest, results, root],
                        capture_output=True, text=True)
                    self.assertEqual(run.returncode, 1, run.stderr)
                    self.assertIn("duplicate result for calls", run.stderr)

    def test_redirected_results(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            manifest, results = root / "manifest.json", root / "results.txt"
            manifest.write_text(json.dumps([dict(key="calls", status=42, output=None)]), encoding="ascii")
            for encoding in ("utf-8", "utf-8-sig", "utf-16"):
                for status in (42, 43):
                    with self.subTest(encoding=encoding, status=status):
                        results.write_bytes(f"RESULT calls {status} 1  \r\n".encode(encoding))
                        run = subprocess.run(
                            [sys.executable, Path(__file__).with_name("compare.py"), manifest, results, root],
                            capture_output=True, text=True)
                        self.assertEqual(run.returncode, int(status != 42), run.stderr)
                        self.assertIn("1 of 1" if status == 42 else "exit 43, wanted 42", run.stdout)


if __name__ == "__main__":
    unittest.main()
