# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""platform_lanes.py: a pull request builds every platform only when it can break one."""
import re
import unittest
from pathlib import Path

import platform_lanes as P

ROOT = Path(__file__).resolve().parents[2]
PR = "pull_request"


def diff(*lines):
    return "--- a/x.rs\n+++ b/x.rs\n@@ -1 +1 @@\n" + "\n".join(lines) + "\n"


class Decide(unittest.TestCase):
    def test_main_and_dispatch_always_build(self):
        for event in ("push", "workflow_dispatch", "schedule"):
            self.assertTrue(P.needed(event, set(), ["antt/README.md"], ""), event)

    def test_a_plain_change_skips_the_lanes(self):
        self.assertFalse(P.needed(PR, {"good first issue"}, ["antt/crates/antt-elab/src/lib.rs"],
                                  diff("+    let x = elaborate(term);", "-    let x = 1;")))

    def test_the_label_builds(self):
        self.assertTrue(P.needed(PR, {P.LABEL}, ["antt/README.md"], ""))

    def test_platform_paths_build(self):
        for f in ("antt/Cargo.lock", "antt/Cargo.toml", "antt/rust-toolchain.toml", "antt/third_party/x/a.c",
                  "antt/crates/antt-native/src/lib.rs", "antt/crates/antt-process-sys/src/win.rs",
                  "antt/crates/antt-core/build.rs", ".github/workflows/platforms.yml",
                  ".github/scripts/platform_lanes.py"):
            self.assertTrue(P.needed(PR, set(), [f], ""), f)

    def test_a_changed_line_that_names_a_platform_builds(self):
        for line in ('+#[cfg(windows)]', '-#[cfg(not(unix))]', '+if cfg!(target_os = "windows") {',
                     '+#[cfg(all(feature = "x", target_arch = "aarch64"))]', '+use std::os::unix::fs::PermissionsExt;',
                     '+unsafe { libc::getpid() }', '+use windows_sys::Win32;', '+let s = std::path::MAIN_SEPARATOR;'):
            self.assertTrue(P.needed(PR, set(), ["antt/crates/antt/src/a.rs"], diff(line)), line)

    def test_context_and_file_headers_do_not_count(self):
        # Only changed lines count: the header of a file named after a platform, or an
        # unchanged line, says nothing about the change.
        text = "--- a/cfg(windows).rs\n+++ b/cfg(windows).rs\n@@ -1 +1 @@\n #[cfg(windows)]\n+let y = 2;\n"
        self.assertFalse(P.needed(PR, set(), ["antt/crates/antt/src/a.rs"], text))


class Workflow(unittest.TestCase):
    TEXT = (ROOT / ".github/workflows/platforms.yml").read_text(encoding="utf-8")

    def test_the_lanes_wait_for_the_gate(self):
        build = self.TEXT[self.TEXT.index("\n  build:\n"):]
        self.assertIn("needs: gate", build)
        self.assertIn("if: needs.gate.outputs.build == 'true'", build)
        self.assertIn("platform_lanes.py", self.TEXT[self.TEXT.index("\n  gate:\n"):self.TEXT.index("\n  build:\n")])

    def test_main_pushes_still_build_every_lane(self):
        on = self.TEXT[self.TEXT.index("\non:\n"):self.TEXT.index("\npermissions:")]
        self.assertRegex(on, r"push:\n    branches: \[main\]")
        self.assertNotIn("labeled", re.sub(r"(?s)pull_request:.*", "", on))

    def test_another_label_does_not_cancel_a_run(self):
        self.assertIn("github.event.label.name != 'platforms' && format('-{0}', github.run_id)", self.TEXT)
        self.assertIn("if: github.event.action != 'labeled' || github.event.label.name == 'platforms'", self.TEXT)


if __name__ == "__main__":
    unittest.main()
