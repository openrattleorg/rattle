# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""stack/test.sh: it hands the crates to rattle.sh with the compiler that was named, and a failure is never green.

What rattle.sh then does is test_stack_controls.py's.
"""
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

STACK = Path(__file__).resolve().parents[2] / "stack"
RATTLE_SH = '#!/bin/bash\nprintf "%s\\n" "$@" > "$STACK_OUT/asked"\nexit "$RATTLE_SAYS"\n'


@unittest.skipIf(os.name == "nt", "test.sh runs on Linux and macOS")
class Driver(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name).resolve()
        self.stack, self.package, self.out = (self.root / name for name in ("stack", "package", "out"))
        for path in (self.stack, self.package / "std-unwind", self.out):
            path.mkdir(parents=True)
        (self.package / "rattle").write_text("#!/bin/sh\n")
        (self.package / "rattle").chmod(0o755)
        (self.package / "std-unwind/std.rti").write_text("")
        for name in ("test.sh", "compiler.sh"):
            (self.stack / name).write_bytes((STACK / name).read_bytes())
        (self.stack / "rattle.sh").write_text(RATTLE_SH)

    def run_it(self, *names, says=0, package=None):
        env = {k: v for k, v in os.environ.items() if not k.startswith("STACK_")}
        env.update(STACK_RATTLE=str(package or self.package), STACK_OUT=str(self.out), RATTLE_SAYS=str(says))
        done = subprocess.run(["bash", str(self.stack / "test.sh"), *names], capture_output=True, text=True, env=env, timeout=60)
        asked = self.out / "asked"
        return done.returncode, asked.read_text().split() if asked.exists() else None, done.stderr

    def test_the_named_crates_go_to_rattle_with_the_named_compiler(self):
        self.assertEqual(self.run_it("ui", "http")[:2], (0, [str(self.package), "ui", "http"]))
        self.assertEqual(self.run_it()[:2], (0, [str(self.package)]))

    def test_a_failure_of_rattle_sh_fails_the_run(self):
        code, _, said = self.run_it(says=1)
        self.assertEqual(code, 1)
        self.assertIn("test.sh: failures", said)

    def test_a_check_in_python_that_fails_does_not_hide_the_build(self):
        (self.stack / "app").mkdir()
        (self.stack / "cloud").mkdir()
        (self.stack / "app/release_test.py").write_text("raise SystemExit(1)\n")
        (self.stack / "cloud/deploy_test.py").write_text("")
        code, asked, said = self.run_it()
        self.assertEqual((code, asked), (1, [str(self.package)]))
        self.assertIn("app/release_test.py failed", said)

    def test_an_unknown_crate_builds_nothing(self):
        code, asked, said = self.run_it("ui", "nope")
        self.assertEqual((code, asked), (2, None))
        self.assertIn("unknown crate nope", said)

    def test_without_a_compiler_nothing_stands_in(self):
        code, asked, said = self.run_it(package=self.root)
        self.assertNotEqual(code, 0)
        self.assertIsNone(asked)
        self.assertIn("is not a package of the Rattle compiler", said)


if __name__ == "__main__":
    unittest.main()
