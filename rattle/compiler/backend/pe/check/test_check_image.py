#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Gives the compiled check_image binary (check_image.rt) small images, made here: the reader takes a sound one, and its work is bounded by the file's size.

Set CHECK_IMAGE to the compiled binary (from `bazel build //compiler/backend/pe/check:check_image` or `check.sh`)."""

import hashlib
import os
import struct
import subprocess
import tempfile
import unittest
from pathlib import Path

def reader_path():
    binary = os.environ.get("CHECK_IMAGE")
    if not binary:
        raise RuntimeError(
            "set CHECK_IMAGE to the compiled check_image binary "
            "(built from check_image.rt via check.sh or //compiler/backend/pe/check:check_image)"
        )
    return binary


def image(names=("one",), dlls=1, pointers=0, directory=None):
    """A sound image: .text, .rdata (the debug entry, `pointers` relocated addresses, imports) and .reloc. Each of `dlls`
    import descriptors names the same two tables, which hold `names`."""
    base, text_va, rdata_va = 0x140000000, 0x1000, 0x2000
    rdata = bytearray(struct.pack("<IIHHIIII", 0, 0, 0, 0, 16, 36, rdata_va + 28, 0))
    rdata += struct.pack("<I", 32) + bytes(32)
    rdata += bytes(-len(rdata) % 8)
    first_pointer = rdata_va + len(rdata)
    rdata += struct.pack("<Q", base + text_va) * pointers

    def put(data):
        rdata.extend(bytes(len(rdata) % 2))
        at = rdata_va + len(rdata)
        rdata.extend(data)
        return at

    hints = {name: put(b"\0\0" + name.encode() + b"\0") for name in dict.fromkeys(names)}
    table = struct.pack(f"<{len(names) + 1}Q", *[hints[n] for n in names], 0)
    lookup, iat = put(table), put(table)
    dll_names = [put(f"d{k}.dll\0".encode()) for k in range(dlls)]
    descriptors = b"".join(struct.pack("<IIIII", lookup, 0, 0, name, iat) for name in dll_names)
    imports = put(descriptors + bytes(20))
    reloc = bytearray()
    for page in range(first_pointer // 4096, (first_pointer + 8 * pointers - 1) // 4096 + 1) if pointers else []:
        entries = [10 << 12 | (first_pointer + 8 * k) % 4096 for k in range(pointers)
                   if (first_pointer + 8 * k) // 4096 == page]
        entries += [0] * (len(entries) % 2)
        reloc += struct.pack(f"<II{len(entries)}H", page * 4096, 8 + 2 * len(entries), *entries)
    up = lambda n, a: (n + a - 1) // a * a
    reloc_va = rdata_va + up(len(rdata), 4096)
    sections = [(b".text", text_va, b"\xc3", 0x60000020), (b".rdata", rdata_va, bytes(rdata), 0x40000040),
                (b".reloc", reloc_va, bytes(reloc), 0x42000040)]
    if not reloc:
        sections.pop()
    size_image = sections[-1][1] + up(len(sections[-1][2]), 4096)
    dirs = [(0, 0)] * 16
    dirs[1] = (imports, directory or 20 * (dlls + 1))
    dirs[5] = (reloc_va, len(reloc)) if reloc else (0, 0)
    dirs[6] = (rdata_va, 28)
    dirs[12] = (iat, len(table))
    head = bytearray(512)
    head[:2] = b"MZ"
    struct.pack_into("<I", head, 0x3C, 0x40)
    head[0x40:0x44] = b"PE\0\0"
    struct.pack_into("<HHIIIHH", head, 0x44, 0x8664, len(sections), 0, 0, 0, 240, 0x22)
    o = 0x58
    struct.pack_into("<H", head, o, 0x20B)
    struct.pack_into("<II", head, o + 16, text_va, text_va)
    struct.pack_into("<QII", head, o + 24, base, 4096, 512)
    struct.pack_into("<II", head, o + 56, size_image, 512)
    struct.pack_into("<HH", head, o + 68, 3, 0x160)
    struct.pack_into("<I", head, o + 108, 16)
    for i, pair in enumerate(dirs):
        struct.pack_into("<II", head, o + 112 + 8 * i, *pair)
    body, pointer_of = bytearray(), {}
    for i, (name, va, data, flags) in enumerate(sections):
        pointer_of[name] = 512 + len(body)
        struct.pack_into("<8sIIII", head, o + 240 + 40 * i, name, len(data), va, up(len(data), 512), 512 + len(body))
        struct.pack_into("<I", head, o + 240 + 40 * i + 36, flags)
        body += data + bytes(-len(data) % 512)
    whole = head + body
    at = pointer_of[b".rdata"]
    struct.pack_into("<I", whole, at + 24, at + 28)
    whole[at + 32:at + 64] = hashlib.sha256(whole).digest()
    return bytes(whole)


class CheckImage(unittest.TestCase):
    def read(self, data):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "image.exe"
            path.write_bytes(data)
            return subprocess.run([reader_path(), str(path)], capture_output=True, text=True, timeout=60)

    def test_a_sound_image_is_taken(self):
        done = self.read(image(names=("one", "two"), dlls=1, pointers=600))
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)

    def test_descriptors_that_share_a_table_are_bounded(self):
        # 2,000 descriptors over one table of 20,000 entries: 40 million imports, from a file of less than 1 MB.
        done = self.read(image(names=("one",) * 20_000, dlls=2_000))
        self.assertEqual(done.returncode, 1, done.stderr)
        self.assertIn("room for every import", done.stdout)

    def test_a_name_that_many_imports_use_is_counted_each_time(self):
        # One name of 10,000 bytes for 5,000 imports: 50 MB of names to print, from a file of less than 100 KB.
        done = self.read(image(names=("n" * 10_000,) * 5_000))
        self.assertEqual(done.returncode, 1, done.stderr[-500:])
        self.assertIn("no longer than the file", done.stdout)

    def test_descriptors_outside_the_directory_are_refused(self):
        done = self.read(image(dlls=3, directory=40))
        self.assertIn("stay inside the directory", done.stdout)

    def test_many_relocations_take_linear_time(self):
        done = self.read(image(pointers=200_000))
        self.assertEqual(done.returncode, 0, done.stdout[:300] + done.stderr)


if __name__ == "__main__":
    unittest.main()
