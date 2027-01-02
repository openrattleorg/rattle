#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Decide whether a pull request runs platforms.yml's Linux arm64 and Windows lanes.

Every lane runs on each push to main. On a pull request the three lanes cost
about an hour of runners, and they ran on 83 pull request runs in one day
while 100 runs waited for a runner (22 Dec 2026). They advise and do not gate
a merge, so a pull request runs them only when it can break a platform:

- it carries the label `platforms`;
- it touches the toolchain, the lock file, vendored code, a build script, the
  native or process crates, or this gate; or
- a changed line names a platform: cfg(windows), cfg(unix), cfg(target_*),
  std::os::, libc::, windows_sys, MAIN_SEPARATOR.

Anything else is caught by the next run on main, which builds every lane.

    platform_lanes.py EVENT BASE HEAD [LABEL...]   prints build=true or build=false
"""
import re
import subprocess
import sys

LABEL = "platforms"
PATHS = re.compile(
    r"^antt/(Cargo\.(lock|toml)|rust-toolchain\.toml|\.cargo/|third_party/|crates/antt-(process-sys|native)/)"
    r"|^rattle/bootstrap/(macos|linux-arm64)/"
    r"|(^|/)build\.rs$|^\.github/workflows/(platforms|macos)\.yml$|^\.github/scripts/platform_lanes\.py$")
CODE = re.compile(
    r"cfg!?\([^)\n]*\b(windows|unix|target_os|target_arch|target_family|target_env|target_pointer_width)\b"
    r"|std::os::|\blibc::|\bwindows_sys\b|\bwinapi\b|MAIN_SEPARATOR")


def needed(event, labels, files, diff):
    """True when the lanes run: always off pull requests, else by label, path or changed line."""
    if event != "pull_request" or LABEL in labels:
        return True
    if any(PATHS.search(f) for f in files):
        return True
    changed = (line[1:] for line in diff.splitlines()
               if line[:1] in "+-" and not line.startswith(("+++", "---")))
    return any(CODE.search(line) for line in changed)


def main(argv):
    event, base, head, labels = argv[1], argv[2], argv[3], set(argv[4:])
    if event != "pull_request":
        print("build=true")
        return 0
    tree = subprocess.run(["git", "merge-tree", "--write-tree", "--no-messages", base, head],
                          capture_output=True, text=True)
    if tree.returncode != 0:  # a conflict: build, as antt.yml does
        print("build=true")
        return 0
    rev = tree.stdout.split()[0]
    files = subprocess.run(["git", "diff", "--name-only", base, rev], capture_output=True, text=True,
                           check=True).stdout.split()
    diff = subprocess.run(["git", "diff", "-U0", base, rev, "--", "antt/"], capture_output=True, text=True,
                          check=True).stdout
    print(f"build={'true' if needed(event, labels, files, diff) else 'false'}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
