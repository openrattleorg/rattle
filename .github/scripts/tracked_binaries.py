#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Refuse build outputs and other huge files in the index.

#1069 committed build/rattle and build/libantt_facade.dylib, about 110 MB of
macOS binaries left by a local bootstrap, with `git add -A` (21 Dec 2026).
Every clone pays for them for good. The tree holds only what a person
writes or a script regenerates, so this refuses, in what is staged:

- an executable or a static library (ELF, Mach-O, PE or ar) over EXECUTABLE bytes: a build output.
  The x86 model's examples are hand-assembled ELF files of a few hundred
  bytes, and stay allowed;
- any file over LARGEST bytes. The largest files we keep are mathlib name
  tables of about 4.4 MB.

    python3 -B .github/scripts/tracked_binaries.py
"""
import subprocess
import sys
import tempfile

import subjects

EXECUTABLE = 64 * 1024
LARGEST = 8 * 1024 * 1024
MAGIC = {b"\x7fELF": "an ELF executable", b"\xcf\xfa\xed\xfe": "a Mach-O executable",
         b"\xfe\xed\xfa\xcf": "a Mach-O executable", b"\xca\xfe\xba\xbe": "a Mach-O universal binary",
         b"\xce\xfa\xed\xfe": "a 32-bit Mach-O executable", b"\xfe\xed\xfa\xce": "a 32-bit Mach-O executable",
         b"MZ": "a Windows executable", b"!<arch>\n": "a static library"}
HEAD = max(map(len, MAGIC))


def kind(head):
    """What an executable header says the file is, or None."""
    for magic, name in MAGIC.items():
        if head.startswith(magic):
            return name
    return None


def why_refused(size, head):
    """The reason a file of SIZE bytes starting with HEAD may not be committed, or None."""
    if size > LARGEST:
        return f"{size} bytes, over the {LARGEST} a file may have"
    what = kind(head)
    if what and size > EXECUTABLE:
        return f"{what} of {size} bytes: a build output, not source"
    return None


def git(*args, data=None):
    return subprocess.run(["git", *args], input=data, capture_output=True, check=True).stdout


def staged():
    """[(path, blob id, size)] of every file in the index."""
    # A clone made with --filter lacks the files that its sparse checkout leaves out. Git would fetch them one at a
    # time, for hours. They are in the history already, but for those that differ from HEAD: a change stays staged when
    # its folder is left out afterwards.
    promisors = subprocess.run(["git", "config", "--type=bool", "--get-regexp", r"^remote\..*\.promisor$"],
                               capture_output=True).stdout
    partial = any(line.endswith(b" true") for line in promisors.splitlines())
    changed = set(git("diff", "--cached", "--name-only", "--no-renames", "-z").split(b"\0")) if partial else set()
    rows = []
    for line in git("ls-files", "-s", "-t", "-z").split(b"\0"):
        if line:
            meta, path = line.split(b"\t", 1)
            tag, mode, blob = meta.split()[:3]
            left_out = partial and tag == b"S" and path not in changed
            if mode != b"160000" and not left_out:  # a submodule is a commit, not a blob
                rows.append((path.decode(), blob.decode()))
    sizes = git("cat-file", "--batch-check=%(objectsize)", data="".join(b + "\n" for _, b in rows).encode())
    return [(p, b, int(s)) for (p, b), s in zip(rows, sizes.split())]


def heads(blobs):
    """{blob id: its first HEAD bytes}, read by one git process.

    The tree has about 1,800 files over EXECUTABLE bytes. A process for each took minutes per commit.
    """
    found = {}
    with tempfile.TemporaryFile() as ids:
        ids.write("".join(b + "\n" for b in blobs).encode())
        ids.seek(0)
        with subprocess.Popen(["git", "cat-file", "--batch"], stdin=ids, stdout=subprocess.PIPE) as cat:
            for blob in blobs:
                left = int(cat.stdout.readline().split()[2]) + 1  # and the newline behind it
                found[blob] = cat.stdout.read(min(HEAD, left))
                left -= len(found[blob])
                while left:
                    left -= len(cat.stdout.read(min(left, 1 << 20)))
    if cat.returncode:
        raise subprocess.CalledProcessError(cat.returncode, cat.args)
    return found


def main():
    bad = []
    files = [row for row in subjects.some("tracked-binaries", "files in git's index", staged()) if row[2] > EXECUTABLE]
    head = heads([blob for _, blob, size in files if size <= LARGEST])
    for path, blob, size in files:
        reason = why_refused(size, head.get(blob, b""))
        if reason:
            bad.append(f"{path}: {reason}")
    for line in bad:
        print(f"::error::{line}", file=sys.stderr)
    if bad:
        print("tracked-binaries: remove these with `git rm --cached` and keep build outputs out of the tree", file=sys.stderr)
        return 1
    print("tracked-binaries: no build output or huge file is tracked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
