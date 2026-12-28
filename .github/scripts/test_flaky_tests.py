"""flaky_tests.py refuses tight clocks and folders shared by the tests of one process."""
import contextlib
import io
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import flaky_tests


class TightClocks(unittest.TestCase):
    def test_a_tight_elapsed_bound_is_refused(self):
        for text in ('assert!(start.elapsed() < Duration::from_millis(250), "slow");\n',
                     'assert!(\n    start.elapsed() <= std::time::Duration::from_secs(2),\n    "slow"\n);\n',
                     'let took = start.elapsed();\nassert!(took >= wait && took < Duration::from_millis(1_500));\n'):
            self.assertEqual(len(flaky_tests.problems("a.rs", text)), 1, text)

    def test_a_wide_bound_a_lower_bound_and_a_loop_pass(self):
        text = ('assert!(start.elapsed() < Duration::from_secs(5));\n'
                'assert!(start.elapsed() >= Duration::from_millis(200));\n'
                'while start.elapsed() < Duration::from_millis(100) {}\n'
                'assert!(limit < Duration::from_secs(1), "a setting, not a clock");\n')
        self.assertEqual(flaky_tests.problems("a.rs", text), [])


class SharedFolders(unittest.TestCase):
    PATH = '    let dir = std::env::temp_dir().join(format!("%s", std::process::id()%s));\n}\n'

    def test_a_helper_with_only_the_process_id_is_refused(self):
        text = '#[cfg(panic = "unwind")]\nfn compile(body: &str) {\n' + self.PATH % ("ui-{}", "")
        self.assertEqual([p.split(":")[1] for p in flaky_tests.problems("a.rs", text)], ["3"])

    def test_a_counter_a_name_or_a_single_test_passes(self):
        for text in ("fn compile() {\n" + self.PATH % ("ui-{}-{}", ", next()"),
                     "fn compile(name: &str) {\n" + self.PATH % ("ui-{}-{name}", ""),
                     "#[test]\n// (needs rustc)\n#[cfg(unix)]\nfn one() {\n" + self.PATH % ("ui-one-{}", "")):
            self.assertEqual(flaky_tests.problems("a.rs", text), [], text)

    @unittest.skipUnless((flaky_tests.ROOT / ".git").exists(), "ci_controls.py runs a copy that git does not know")
    def test_the_tree_has_none(self):
        self.assertEqual(flaky_tests.main([]), 0)

    def test_a_new_file_ends_in_rt_and_is_read_too(self):
        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / "stack/a/src").mkdir(parents=True)
            (Path(folder) / "stack/a/src/tests.rt").write_text('assert!(start.elapsed() < Duration::from_secs(1));\n')
            for command in (["init", "-q"], ["add", "."]):
                subprocess.run(["git", *command], cwd=folder, check=True)
            with mock.patch.object(flaky_tests, "ROOT", Path(folder)), contextlib.redirect_stdout(io.StringIO()) as shown:
                self.assertEqual(flaky_tests.main([]), 1)
        self.assertIn("tests.rt:1:", shown.getvalue())


if __name__ == "__main__":
    unittest.main()
