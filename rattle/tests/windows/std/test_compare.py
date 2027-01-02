# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Run with python3 test_compare.py. No Windows host or compiler needed."""
import base64
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
COMPARE = HERE / "compare.py"
DIFFERENCES = HERE.parent / "programs/differences.py"


def encode_result(key, status, stdout=b"", ms=5):
    """Format one `RESULT` line matching run.ps1."""
    return f"RESULT {key} {status} {ms} {base64.b64encode(stdout).decode('ascii')} \n"


class Compare(unittest.TestCase):
    def run_compare(self, manifest_items, results_text, diffs_path=None, expected_files=None):
        """Run compare.py in a temporary folder and return the CompletedProcess."""
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name, content in (expected_files or {}).items():
                target = root / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(content)
            manifest, results = root / "manifest.json", root / "results.txt"
            manifest.write_text(json.dumps(manifest_items), encoding="utf-8")
            results.write_text(results_text, encoding="utf-8")
            cmd = [sys.executable, "-B", str(COMPARE), str(manifest), str(results), str(root)]
            if diffs_path is not None:
                cmd.append(str(diffs_path))
            return subprocess.run(cmd, capture_output=True, text=True)

    def test_duplicate_result(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            manifest, results = root / "manifest.json", root / "results.txt"
            manifest.write_text(json.dumps([dict(key="calls", status=42, output=None)]), encoding="ascii")
            for first, last in [(43, 42), (42, 43), (42, 42)]:
                with self.subTest(first=first, last=last):
                    results.write_text(f"RESULT calls {first} 1  \nRESULT calls {last} 2  \n", encoding="ascii")
                    run = subprocess.run(
                        [sys.executable, COMPARE, manifest, results, root],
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
                            [sys.executable, COMPARE, manifest, results, root],
                            capture_output=True, text=True)
                        self.assertEqual(run.returncode, int(status != 42), run.stderr)
                        self.assertIn("1 of 1" if status == 42 else "exit 43, wanted 42", run.stdout)

    def test_legacy_known_rejects_fatal_and_empty_failures(self):
        """Legacy KNOWN tuples must fail on build/link failure, timeout, unexpected crash, or empty output."""
        expected = {"sample.stdout": b"abcd"}
        with tempfile.TemporaryDirectory() as folder:
            diffs = Path(folder) / "legacy_diffs.py"
            diffs.write_text(
                "STATUS = {132: -1073741795}\n"
                "DIFFERENT = {}\n"
                "KNOWN = {'legacy_sample': ('by design', 'pending Windows run')}\n",
                encoding="utf-8",
            )
            cases = [
                ("link_failed", dict(key="legacy_sample", folder=".", name="sample", status=132,
                                     output="sample.stdout", build_failed="link_failed"), "", "link_failed"),
                ("build_failed", dict(key="legacy_sample", folder=".", name="sample", status=132,
                                      output="sample.stdout", build_failed="build_failed"), "", "build_failed"),
                ("timeout", dict(key="legacy_sample", folder=".", name="sample", status=132,
                                 output="sample.stdout"), encode_result("legacy_sample", "TIMEOUT"), "timeout"),
                ("crash", dict(key="legacy_sample", folder=".", name="sample", status=132,
                               output="sample.stdout"), encode_result("legacy_sample", -1073741819), "unexpected crash"),
                ("empty_output", dict(key="legacy_sample", folder=".", name="sample", status=132,
                                      output="sample.stdout"), encode_result("legacy_sample", -1073741795, b""), "empty output"),
            ]
            for label, entry, result, needle in cases:
                with self.subTest(case=label):
                    run = self.run_compare([entry], result, diffs_path=diffs, expected_files=expected)
                    self.assertEqual(run.returncode, 1, run.stdout + run.stderr)
                    self.assertIn(needle, run.stdout)

            # Non-fatal, non-empty diff with expected panic status still counts as known until exact output is recorded.
            run = self.run_compare(
                [dict(key="legacy_sample", folder=".", name="sample", status=132, output="sample.stdout")],
                encode_result("legacy_sample", -1073741795, b"ab"),
                diffs_path=diffs, expected_files=expected)
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            self.assertIn("1 known to fail", run.stdout)
            self.assertIn("exact output not yet recorded", run.stdout)

    def test_recorded_differences_match_exact_windows_outputs(self):
        """Converted entries in programs/differences.py reject altered stdout, wrong status, and fatal outcomes."""
        scope = {}
        exec(compile(DIFFERENCES.read_text(encoding="utf-8"), str(DIFFERENCES), "exec"), scope)
        known = scope["KNOWN"]
        for key in ("programs_linux_options__options", "programs_linux_tcp__tcp",
                    "library_io__vectored", "library_net__sockets"):
            self.assertIsInstance(known[key], dict, key)
        for key in ("library_paths__attributes", "library_paths__copies"):
            self.assertIsInstance(known[key], tuple, key)

        expected = {
            "vectored.stdout": (
                b"a pipe gave 4: [[], [97, 98], [99, 100]]\n"
                b"a file gave 4: [[], [10, 97], [98, 99]]\n"
            ),
            "sockets.output": (
                b"pair: true\n"
                b'closed: Err(Os { code: 32, kind: BrokenPipe, message: "Broken pipe" })\n'
            ),
        }
        import importlib.util
        spec = importlib.util.spec_from_file_location("differences", DIFFERENCES)
        diffs_mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(diffs_mod)
        options_win = diffs_mod.KNOWN["programs_linux_options__options"]["output"]
        tcp_win = diffs_mod.KNOWN["programs_linux_tcp__tcp"]["output"]
        self.assertIn(b"(-92, 128, 0) -92 (-92, 128, 0)\n", options_win)
        self.assertIn(b"(0, 4, 0) (0, 4, 0)\n", options_win)
        self.assertIn(b"-92 state 0, received 0, whole false\n", tcp_win)
        self.assertIn(b"WouldBlock false\n", tcp_win)
        self.assertIn(b"-38 -38 false\n", tcp_win)
        self.assertEqual(diffs_mod.KNOWN["programs_linux_tcp__tcp"]["category"], "by design, and missing")

        vectored_win = (
            b"a pipe gave 2: [[], [97, 98], [0, 0]]\n"
            b"a file gave 2: [[], [99, 100], [0, 0]]\n"
        )
        sockets_win = b"pair: true\nclosed: Ok(1)\n"
        run = self.run_compare(
            [
                dict(key="programs_linux_options__options", folder=".", name="options", status=0, output=None),
                dict(key="programs_linux_tcp__tcp", folder=".", name="tcp", status=0, output=None),
                dict(key="library_io__vectored", folder=".", name="vectored", status=132, output="vectored.stdout"),
                dict(key="library_net__sockets", folder=".", name="sockets", status=0, output="sockets.output"),
            ],
            encode_result("programs_linux_options__options", 0, options_win)
            + encode_result("programs_linux_tcp__tcp", 0, tcp_win)
            + encode_result("library_io__vectored", -1073741795, vectored_win)
            + encode_result("library_net__sockets", 0, sockets_win),
            diffs_path=DIFFERENCES,
            expected_files=expected,
        )
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
        self.assertIn("4 known to fail, 0 not as they should be", run.stdout)

        # Altered output, wrong exit status, or unexpected crash must fail on structured entries.
        for label, entry, result in (
            ("vectored_wrong_out",
             dict(key="library_io__vectored", folder=".", name="vectored", status=132, output="vectored.stdout"),
             encode_result("library_io__vectored", -1073741795, b"wrong\n")),
            ("vectored_wrong_status",
             dict(key="library_io__vectored", folder=".", name="vectored", status=132, output="vectored.stdout"),
             encode_result("library_io__vectored", 0, vectored_win)),
            ("sockets_wrong_out",
             dict(key="library_net__sockets", folder=".", name="sockets", status=0, output="sockets.output"),
             encode_result("library_net__sockets", 0, b"pair: true\nclosed: Ok(2)\n")),
            ("options_wrong_out",
             dict(key="programs_linux_options__options", folder=".", name="options", status=0, output=None),
             encode_result("programs_linux_options__options", 0, b"wrong\n")),
            ("tcp_crash",
             dict(key="programs_linux_tcp__tcp", folder=".", name="tcp", status=0, output=None),
             encode_result("programs_linux_tcp__tcp", -1073741819, b"")),
        ):
            with self.subTest(case=label):
                bad = self.run_compare([entry], result, diffs_path=DIFFERENCES, expected_files=expected)
                self.assertEqual(bad.returncode, 1, bad.stdout + bad.stderr)

    def test_structured_known_requires_exact_match(self):
        """Structured KNOWN entries accept only the exact recorded status, output/transform, or build_failed."""
        with tempfile.TemporaryDirectory() as folder:
            diffs = Path(folder) / "diffs.py"
            diffs.write_text(
                "STATUS = {132: -1073741795}\n"
                "DIFFERENT = {}\n"
                "KNOWN = {\n"
                "    'exact_out': {'category': 'by design', 'why': 'short read', 'status': -1073741795, 'output': b'ab'},\n"
                "    'exact_transform': {'category': 'test', 'why': 'diff line', 'transform': lambda b: b.replace(b'4', b'2', 1)},\n"
                "    'exact_link': {'category': 'missing', 'why': 'no symbol', 'build_failed': 'link_failed'},\n"
                "}\n",
                encoding="utf-8",
            )
            files = {"a.out": b"abcd", "b.out": b"bytes 4\n"}

            # Exact known difference + passing program succeed.
            ok_manifest = [
                dict(key="exact_out", folder=".", name="exact_out", status=132, output="a.out"),
                dict(key="exact_transform", folder=".", name="exact_transform", status=0, output="b.out"),
                dict(key="exact_link", folder=".", name="exact_link", status=0, output=None, build_failed="link_failed"),
                dict(key="passes", folder=".", name="passes", status=0, output="b.out"),
            ]
            ok_results = (
                encode_result("exact_out", -1073741795, b"ab")
                + encode_result("exact_transform", 0, b"bytes 2\n")
                + encode_result("passes", 0, b"bytes 4\n")
            )
            run = self.run_compare(ok_manifest, ok_results, diffs_path=diffs, expected_files=files)
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            self.assertIn("1 of 4 programs as they should be, 3 known to fail, 0 not as they should be", run.stdout)

            # Wrong output, crash, timeout, wrong build_failed, or unexpectedly passing all fail.
            bad_cases = [
                ("wrong_out", [dict(key="exact_out", folder=".", name="exact_out", status=132, output="a.out")],
                 encode_result("exact_out", -1073741795, b"ac")),
                ("crash", [dict(key="exact_out", folder=".", name="exact_out", status=132, output="a.out")],
                 encode_result("exact_out", -1073741819, b"ab")),
                ("timeout", [dict(key="exact_out", folder=".", name="exact_out", status=132, output="a.out")],
                 encode_result("exact_out", "TIMEOUT", b"")),
                ("link_failed_unlisted", [dict(key="exact_out", folder=".", name="exact_out", status=132,
                                               output="a.out", build_failed="link_failed")], ""),
                ("wrong_build_failed", [dict(key="exact_link", folder=".", name="exact_link", status=0,
                                             output=None, build_failed="build_failed")], ""),
                ("passes_but_known", [dict(key="exact_transform", folder=".", name="exact_transform", status=0,
                                           output="b.out")], encode_result("exact_transform", 0, b"bytes 4\n")),
            ]
            for label, manifest, results in bad_cases:
                with self.subTest(case=label):
                    run = self.run_compare(manifest, results, diffs_path=diffs, expected_files=files)
                    self.assertEqual(run.returncode, 1, run.stdout + run.stderr)

    def test_invalid_known_entry_fails_loudly(self):
        """Unknown keys or malformed KNOWN entries must raise an error instead of silently matching."""
        bad_entries = [
            ("unknown keys", "KNOWN = {'x': {'category': 'test', 'why': 'typo', 'stdout': b'ab'}}\n"),
            ("at least one of", "KNOWN = {'x': {'category': 'test', 'why': 'no expectation'}}\n"),
            ("cannot combine", "KNOWN = {'x': {'category': 'test', 'why': 'both', 'build_failed': 'link_failed', 'output': b''}}\n"),
            ("build_failed' or 'link_failed", "KNOWN = {'x': {'category': 'test', 'why': 'bad build', 'build_failed': 'oops'}}\n"),
            ("must be bytes", "KNOWN = {'x': {'category': 'test', 'why': 'str out', 'output': 'ab'}}\n"),
            ("must be callable", "KNOWN = {'x': {'category': 'test', 'why': 'bad fn', 'transform': 123}}\n"),
            ("must be an integer exit code", "KNOWN = {'x': {'category': 'test', 'why': 'timeout status', 'status': 'TIMEOUT', 'output': b''}}\n"),
            ("must be an integer exit code", "KNOWN = {'x': {'category': 'test', 'why': 'bool status', 'status': True, 'output': b''}}\n"),
        ]
        with tempfile.TemporaryDirectory() as folder:
            for expected_msg, content in bad_entries:
                with self.subTest(expected=expected_msg):
                    diffs = Path(folder) / "bad_diffs.py"
                    diffs.write_text(content, encoding="utf-8")
                    run = self.run_compare([dict(key="x", folder=".", name="x", status=0, output=None)],
                                           encode_result("x", 0, b"ab"), diffs_path=diffs)
                    self.assertNotEqual(run.returncode, 0)
                    self.assertIn(expected_msg, run.stderr)


if __name__ == "__main__":
    unittest.main()
