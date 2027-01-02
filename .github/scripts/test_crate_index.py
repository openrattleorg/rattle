# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests for crate_index.py: the RFC's example rebuilt byte for byte, one vector per refusal, and the hostile inputs.
The archive part (V4 to V6, from `ZIP_CASES` on) builds its hostile zips here from bytes, and fakes the network.

The vectors are files in crate_index_vectors/ (see its README.md): this test is one reader of them, and
stack/cargo-rattle will be another. Each vector runs twice, on trees in memory and on folders on disk.
"""
import ast
import contextlib
import hashlib
import io
import itertools
import json
import os
import random
import re
import socket
import ssl
import stat
import string
import struct
import tempfile
import time
import unittest
from unittest import mock
import zipfile
import zlib
from pathlib import Path

import crate_index as B

HERE = Path(__file__).resolve().parent
VECTORS = HERE / "crate_index_vectors"
SOURCE = (HERE / "crate_index.py").read_text(encoding="utf-8")
PATH = "packages/ht/http.json"


def read_tree(folder):
    """Every file below `folder`, as {path: bytes}, with the bytes exactly as stored."""
    found = {}
    for here, _, names in os.walk(folder):
        for name in names:
            path = Path(here) / name
            found[path.relative_to(folder).as_posix()] = path.read_bytes()
    return found


VALID = read_tree(VECTORS / "valid")
CASES = json.loads((VECTORS / "cases.json").read_text(encoding="utf-8"))
BUILDS = json.loads((VECTORS / "build.json").read_text(encoding="utf-8"))


def change_files(files, change):
    """`files` ({path: bytes or (bytes, executable)}) with a vector's `change` applied, as a new dict."""
    out = dict(files)
    for path, entry in change.items():
        if entry is None:
            out.pop(path, None)
            continue
        before = out.get(path, b"")
        before, executable = before if isinstance(before, tuple) else (before, False)
        if isinstance(entry, str):
            out[path] = entry.encode("utf-8")
        elif "symlink" in entry:
            out[path] = ("symlink", entry["symlink"])
        else:
            data = before
            if "append" in entry or "append_hex" in entry:
                piece = entry["append"].encode("utf-8") if "append" in entry else bytes.fromhex(entry["append_hex"])
                data = before + piece * entry.get("repeat", 1)
            out[path] = (data, entry.get("executable", executable))
    return out


def case_trees(case):
    old = change_files(VALID, case.get("old_change", {}))
    return old, change_files(old, case["change"])


def run_mem(case):
    old, new = case_trees(case)
    return run_case(case, B.MemTree(old), B.MemTree(new))


def write_disk(root, files):
    for path, content in files.items():
        target = Path(root) / path
        target.parent.mkdir(parents=True, exist_ok=True)
        if isinstance(content, tuple) and content[0] == "symlink":
            os.symlink(content[1], target)
            continue
        data, executable = content if isinstance(content, tuple) else (content, False)
        target.write_bytes(data)
        if executable:
            target.chmod(target.stat().st_mode | stat.S_IXUSR)


def run_disk(case):
    old, new = case_trees(case)
    with tempfile.TemporaryDirectory() as tmp:
        write_disk(Path(tmp) / "old", old)
        write_disk(Path(tmp) / "new", new)
        try:
            trees = B.DirTree(Path(tmp) / "old"), B.DirTree(Path(tmp) / "new")
        except B.Stop as stop:  # a folder tree that cannot be read is refused as it is listed
            return stop.status, stop.code, stop.detail
        return run_case(case, *trees)


def run_case(case, old, new):
    """The (status, code) that the validator gives a vector's trees."""
    try:
        if case.get("command", "check") == "lint":
            verdict = B.lint(new)
        else:
            verdict = B.check(old, new, author=case["author"], approved=case.get("approved", []),
                              recent_new_names=case.get("recent_new_names"), author_login=case.get("author_login"),
                              logins={int(k): v for k, v in case.get("approved_logins", {}).items()})
    except B.Stop as stop:
        verdict = B.Verdict(stop.status, stop.code, stop.detail)
    return verdict.status, verdict.code, verdict.detail


def can_symlink():
    with tempfile.TemporaryDirectory() as tmp:
        try:
            os.symlink("x", Path(tmp) / "l")
        except (OSError, NotImplementedError):
            return False
    return True


def can_chmod():
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "f"
        path.write_bytes(b"")
        path.chmod(0o755)
        return bool(path.stat().st_mode & stat.S_IXUSR)


class Vectors(unittest.TestCase):
    def test_every_case_in_memory(self):
        for case in CASES:
            if case.get("needs") in ("symlink", "disk"):
                continue
            with self.subTest(case["id"]):
                status, code, detail = run_mem(case)
                self.assertEqual((status, code), (case["expect"]["status"], case["expect"].get("code", "")), detail)

    def test_every_case_on_disk(self):
        for case in CASES:
            needs = case.get("needs")
            if (needs == "symlink" and not can_symlink()) or (needs == "mode" and not can_chmod()):
                continue
            with self.subTest(case["id"]):
                status, code, detail = run_disk(case)
                self.assertEqual((status, code), (case["expect"]["status"], case["expect"].get("code", "")), detail)

    def test_every_code_has_a_vector(self):
        covered = {it["expect"].get("code") for it in CASES} | {it["expect"].get("code") for it in BUILDS}
        self.assertEqual(sorted(set(B.CODES) - covered), [])

    def test_every_code_is_in_the_table(self):
        used = set(re.findall(r'\b(?:refuse|hold)\(\s*"([a-z0-9-]+)"', SOURCE)) | set(re.findall(r'_Bad\(\s*"([a-z0-9-]+)"', SOURCE))
        used |= set(re.findall(r'_whole_number\(.*?, "([a-z0-9-]+)", "', SOURCE))
        self.assertEqual(sorted(used - set(B.CODES)), [])
        self.assertEqual(sorted(set(B.CODES) - used), [])

    def test_each_code_has_the_status_that_its_vectors_expect(self):
        for case in CASES:
            code = case["expect"].get("code")
            if code:
                self.assertEqual(B.CODES[code][1], case["expect"]["status"], case["id"])

    def test_the_vectors_have_unique_ids_and_are_ascii(self):
        ids = [it["id"] for it in CASES]
        self.assertEqual(len(ids), len(set(ids)))
        for name in ("cases.json", "build.json"):
            (VECTORS / name).read_bytes().decode("ascii")

    def test_the_valid_index_is_the_rfc_example(self):
        lines = VALID[PATH].split(b"\n")
        self.assertEqual(len(lines), 5)
        self.assertEqual([len(it) for it in lines[:4]], [58, 304, 304, 89])
        self.assertEqual(VALID["reserved.txt"], b"rattle\ncargo\nantt\n")

    def test_the_valid_index_has_the_package_that_the_example_requires_and_the_hosts_of_a_download(self):
        import hashlib
        owners, version, rest = VALID["packages/as/ascii.json"].split(b"\n")
        self.assertEqual((rest, json.loads(owners)["github"][0]["id"]), (b"", 1000001))
        self.assertEqual(json.loads(version)["sha256"], hashlib.sha256(b"ascii-0.2.0 example archive").hexdigest())
        self.assertEqual(json.loads(VALID[PATH].split(b"\n")[1])["requires"], {"ascii": json.loads(version)["vers"]})
        self.assertEqual(VALID["hosts.txt"], b"github.com\nrelease-assets.githubusercontent.com\n")

    def test_a_vector_changes_what_it_says(self):
        """A refusal vector that passes by chance would test nothing: it has to differ from the valid index."""
        for case in CASES:
            if case["id"] not in ("no-change-1", "lint-ok"):
                old, new = case_trees(case)
                self.assertNotEqual(old if case.get("command") != "lint" else VALID, new, case["id"])


class Builder(unittest.TestCase):
    def build(self, vector):
        text = vector["manifest_text"] if "manifest_text" in vector else json.dumps(vector["manifest"])
        return B.build_version(B.read_manifest(text), **vector["args"])

    def test_every_build_vector(self):
        for vector in BUILDS:
            with self.subTest(vector["id"]):
                if "line" in vector["expect"]:
                    self.assertEqual(self.build(vector), vector["expect"]["line"].encode("utf-8"))
                else:
                    with self.assertRaises(B.Stop) as caught:
                        self.build(vector)
                    self.assertEqual(caught.exception.code, vector["expect"]["code"])

    def test_the_rfc_example_lines_are_rebuilt_byte_for_byte(self):
        lines = VALID[PATH].split(b"\n")
        manifest = {"name": "http", "version": "0.1.0", "crates": {"http": {"path": "."}}, "requires": {"ascii": "0.2.0"}}
        args = dict(url="https://github.com/someone/http/releases/download/v0.1.0/http-0.1.0.zip", description="An HTTP/1.1 parser",
                    sha256="53d60abdb42fd37a50a40c2d55ec8ca1a9e049bb4301035c13eafb6fa31753bb", size=48211, license="Apache-2.0")
        self.assertEqual(B.build_version(manifest, **args), lines[1] + b"\n")
        args.update(url=args["url"].replace("0.1.0", "0.1.1"), size=48390,
                    sha256="b2bc88467c1dc2631530efd32d636ecca9c60eb32e458be6627638e58e6e7d86")
        self.assertEqual(B.build_version(dict(manifest, version="0.1.1"), **args), lines[2] + b"\n")
        self.assertEqual(B.build_owners([(1000001, "someone")]), lines[0] + b"\n")
        self.assertEqual(B.build_yank("0.1.0", "unsound contract of Request::parse, fixed in 0.1.1"), lines[3] + b"\n")
        self.assertEqual(B.build_unyank("0.1.0"), b'{"t":"unyank","vers":"0.1.0"}\n')

    def test_the_rfc_example_hashes_are_those_of_its_strings(self):
        import hashlib
        for vers, want in (("0.1.0", "53d60abd"), ("0.1.1", "b2bc8846")):
            self.assertTrue(hashlib.sha256(("http-%s example archive" % vers).encode()).hexdigest().startswith(want))

    def test_what_the_builder_writes_the_validator_accepts(self):
        """Over many forms of the same manifest: the line is canonical, so the validator takes it back as it is."""
        rng = random.Random(7)
        for _ in range(300):
            crates = {"http" + rng.choice(["", "_a", "_b", "_z9"]): {} for _ in range(rng.randint(1, 3))}
            requires = {rng.choice(["ascii", "zlib", "json", "a1b"]): "%d.%d.%d" % (rng.randint(0, 9), rng.randint(0, 99), rng.randint(0, 99))
                        for _ in range(rng.randint(0, 3))}
            manifest = {"name": "http", "version": "%d.%d.%d" % (rng.randint(0, 99), rng.randint(0, 99), rng.randint(0, 99)),
                        "crates": crates, "requires": requires}
            if rng.random() < 0.5:
                manifest["rattle"] = "%040x" % rng.getrandbits(160)
            line = B.build_version(manifest, url="https://example.org/a/b%d.zip" % rng.randint(0, 99), sha256="%064x" % rng.getrandbits(256),
                                   size=rng.randint(22, 32 << 20), license="MIT OR (Apache-2.0 WITH LLVM-exception)",
                                   description=rng.choice([None, "x", "\u00fc\u00df \"q\" \\ /"]))
            self.assertEqual(B.parse_line(line[:-1], "http", "line"), json.loads(line))
            self.assertTrue(line.endswith(b"\n") and line.count(b"\n") == 1)

    def test_the_cli_builds_the_line(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "Rattle.json"
            path.write_text(json.dumps({"name": "http", "version": "0.1.0", "crates": {"http": {"path": "."}}, "requires": {"ascii": "0.2.0"}}, indent=2) + "\n")
            out = io.BytesIO()
            text = io.TextIOWrapper(out, encoding="utf-8", newline="")
            with contextlib.redirect_stdout(text):
                text.buffer  # the CLI writes to sys.stdout.buffer
                code = B.main(["build", str(path), "--url", "https://github.com/someone/http/releases/download/v0.1.0/http-0.1.0.zip",
                               "--sha256", "53d60abdb42fd37a50a40c2d55ec8ca1a9e049bb4301035c13eafb6fa31753bb", "--size", "48211",
                               "--license", "Apache-2.0", "--description", "An HTTP/1.1 parser"])
            text.flush()
        self.assertEqual(code, 0)
        self.assertEqual(out.getvalue(), VALID[PATH].split(b"\n")[1] + b"\n")


class Hostile(unittest.TestCase):
    """Inputs built to hurt: each is refused with a reason from the table and never raises."""

    def verdict(self, tail, **kw):
        old = B.MemTree(VALID)
        new = B.MemTree(change_files(VALID, {PATH: {"append": tail}}))
        return B.check(old, new, author=kw.get("author", 1000001), approved=kw.get("approved", []), recent_new_names=0)

    def test_hostile_lines(self):
        lines = [
            b"", b"\n", b"\r\n", b"{", b"}", b"[", b"null\n", b"1\n", b'""\n', b"\xef\xbb\xbf" + b'{"t":"unyank","vers":"0.1.0"}\n',
            b"\xff\xfe\n", b"\x00\n", b'{"t":"unyank","vers":"0.1.0"}\x00\n', b'{"t":"unyank","vers":"0.1.0"}\r\n',
            b'{"t":"unyank","vers":"0.1.0"}{"t":"unyank","vers":"0.1.0"}\n', b"[" * 100000 + b"\n", b"{" * 100000 + b"\n",
            b'{"a":' * 5000 + b"\n", b'{"t":"unyank","vers":"' + b"9" * 5000 + b'"}\n', b'{"t":"unyank","vers":"0.1.0","x":' + b"1" * 5000 + b"}\n",
            b'{"t":"yank","vers":"0.1.1","reason":' + b"9" * 4300 + b"}\n", b'{"t":"yank","vers":"0.1.1","reason":1e999}\n',
            b'{"t":"yank","vers":"0.1.1","reason":-0}\n', b'{"t":"yank","vers":"0.1.1","reason":Infinity}\n',
            b'{"t":"yank","vers":"0.1.1","reason":"\\ud800\\udc00"}\n', b'{"t":"yank","vers":"0.1.1","reason":"\\udc00"}\n',
            b'{"t":"yank","vers":"0.1.1","reason":"\xed\xa0\x80"}\n', b'{"t":"yank","vers":"0.1.1","reason":"\xc0\x80"}\n',
            b'{"t":"unyank","vers":"0.1.0"}\n' + b"\n", b'\n{"t":"unyank","vers":"0.1.0"}\n', b'{"t":{"t":"x"}}\n', b'{"t":["unyank"]}\n',
            b'{"t":"yank","vers":["0.1.1"],"reason":"x"}\n', b'{"t":"yank","vers":{"a":1},"reason":"x"}\n', b'{"t":"yank","vers":null,"reason":"x"}\n',
            b'{"t":"owners","github":{"id":1}}\n', b'{"t":"owners","github":[[]]}\n', b'{"t":"owners","github":[{"id":true,"login":"a"}]}\n',
            b'{"t":"owners","github":[{"id":1,"login":"a"},{"id":2,"login":"A"}]}\n', b'{"t":"owners","github":[{"id":1,"login":"\xe2\x80\xae"}]}\n',
            b'{"t":"unyank","vers":"0.1.0"}' + b" " * 5000 + b"\n", b"x" * (1 << 21) + b"\n",
        ]
        for raw in lines:
            with self.subTest(raw[:60]):
                verdict = B.check(B.MemTree(VALID), B.MemTree(dict(VALID, **{PATH: VALID[PATH] + raw})), author=1000001, recent_new_names=0)
                self.assertEqual(verdict.status, "refuse")
                self.assertIn(verdict.code, B.CODES)
                self.assertTrue(verdict.detail.isascii() and "\n" not in verdict.detail and "\r" not in verdict.detail)

    def test_text_in_a_reason_cannot_carry_a_line_break_or_close_a_code_block(self):
        """The bot posts reasons into a pull request, in a fenced code block: a name or a field that the author chose
        is quoted and escaped, and has no backtick."""
        evil = 'x\\n::set-output name=a::b\\u202e\\"\\u0000'
        verdict = self.verdict('{"t":"yank","vers":"0.1.1","reason":"%s"}\n' % evil)
        self.assertEqual(verdict.code, "text-form")
        files = {"packages/ev/ev\u202eil.json": ASCII_FILE}
        verdict = B.check(B.MemTree(VALID), B.MemTree(dict(VALID, **files)), author=1000002, recent_new_names=0)
        self.assertEqual(verdict.code, "name-form")
        self.assertTrue(verdict.detail.isascii())
        self.assertNotIn("\u202e", verdict.detail)
        verdict = self.verdict('{"t":"unyank","vers":"0.1.0","```\\n@everyone":1}\n')
        self.assertEqual(verdict.code, "key-unknown")
        self.assertIn('"\\u0060\\u0060\\u0060\\n@everyone"', verdict.detail)
        self.assertNotIn("```", verdict.detail)

    def test_q_quotes_and_cuts(self):
        self.assertEqual(B.q("a\nb"), '"a\\nb"')
        self.assertEqual(B.q("x" * 100), '"' + "x" * 48 + '"...')
        self.assertEqual(B.q("\ud800"), '"\\ud800"')
        self.assertEqual(B.q("a`b"), '"a\\u0060b"')
        self.assertEqual(json.loads(B.q("a`b\\u0060")), "a`b\\u0060")
        self.assertEqual(B.q(None), '"None"')

    def test_the_depth_limit_is_not_the_recursion_limit(self):
        with self.assertRaises(B._Bad) as caught:
            B.loads("[" * 50000)
        self.assertEqual(caught.exception.code, "json-depth")

    def test_a_valid_description_of_many_scripts_is_taken(self):
        line = B.build_version({"name": "http", "version": "0.1.0", "crates": {"http": {}}}, url="https://example.org/x.zip", sha256="0" * 64,
                               size=100, license="MIT", description="\u00fc \u4e2d\u6587 \U0001f600")
        self.assertEqual(B.parse_line(line[:-1], "http", "x")["description"], "\u00fc \u4e2d\u6587 \U0001f600")

    def test_private_use_and_noncharacters_are_refused(self):
        for char in ("\ue000", "\U000f0000", "\ufffe", "\U0001ffff", "\u2028", "\u00ad", "\U000e0001", "\u061c"):
            with self.subTest(hex(ord(char))):
                with self.assertRaises(B.Stop) as caught:
                    B.build_yank("0.1.0", "a%sb" % char)
                self.assertEqual(caught.exception.code, "text-form")

    # Characters that change what a line of text reads as, or that show nothing: the controls of direction (U+061C, U+200E and
    # U+200F, U+202A to U+202E, U+2066 to U+2069), zero width ones, spaces that are not U+0020, fillers, variation selectors.
    HIDING = ([0x00a0, 0x00ad, 0x034f, 0x061c, 0x115f, 0x1160, 0x1680, 0x17b4, 0x17b5, 0x2800, 0x3000, 0x3164, 0xfeff, 0xffa0]
              + list(range(0x180b, 0x1810)) + list(range(0x2000, 0x2010)) + list(range(0x2028, 0x2030)) + list(range(0x205f, 0x2070))
              + list(range(0xfe00, 0xfe10)) + [0x85, 0x9f, 0xe0001, 0xe0020, 0xe007f, 0xe0100, 0xe01ef])

    def test_no_text_that_is_shown_has_a_character_that_hides_or_reorders(self):
        """The website and the bot show `description`, `reason` and the `login`s: no such character is in any of them."""
        for number in self.HIDING:
            char = chr(number)
            with self.subTest(hex(number)):
                for build in (lambda: B.build_yank("0.1.0", "a%sb" % char),
                              lambda: B.build_version({"name": "http", "version": "0.1.0", "crates": {"http": {}}}, url="https://github.com/x/y.zip",
                                                      sha256="0" * 64, size=100, license="MIT", description="a%sb" % char),
                              lambda: B.build_owners([(1, "a%sb" % char)]),
                              lambda: B.build_version({"name": "http", "version": "0.1.0", "crates": {"http": {}}}, url="https://github.com/x/y.zip",
                                                      sha256="0" * 64, size=100, license="MIT" + char),
                              lambda: B.build_version({"name": "http", "version": "0.1.0", "crates": {"http": {}}}, url="https://github.com/x%s.zip" % char,
                                                      sha256="0" * 64, size=100, license="MIT"),
                              lambda: B.build_version({"name": "http", "version": "0.1.0", "crates": {"http": {}}}, url="https://github.com/x/y.zip",
                                                      sha256="0" * 64, size=100, license="MIT", repository="https://github.com/x/y%s" % char),
                              lambda: B.build_version({"name": "http", "version": "0.1.0", "crates": {"http": {}}, "requires": {"as%s" % char: "1.0.0"}},
                                                      url="https://github.com/x/y.zip", sha256="0" * 64, size=100, license="MIT")):
                    with self.assertRaises(B.Stop):
                        build()

    def test_a_character_that_is_not_listed_is_taken_where_a_description_may_have_it(self):
        for char in ("\u00fc", "\u4e2d", "\U0001f600", "\u0301", "\u00b7", "\u2013", "\u2019", "\u00e9"):
            line = B.build_version({"name": "http", "version": "0.1.0", "crates": {"http": {}}}, url="https://github.com/x/y.zip", sha256="0" * 64,
                                   size=100, license="MIT", description="a%sb" % char)
            self.assertEqual(B.parse_line(line[:-1], "http", "x")["description"], "a%sb" % char)

    URL = "https://github.com/someone/http/releases/download/v0.1.2/http-0.1.2.zip"

    def test_which_urls_are_taken(self):
        taken = [self.URL, "https://example.org", "https://example.org/", "https://a-b.example.org/x/", "https://xn--bcher-kva.example/x",
                 self.URL + "?"[:0] + "%2B%C3%A9", "https://example.org/%25", "https://example.org/a~b_c-d.e/%20x"]
        refused = ["http://example.org/x", "https://example.org:443/x", "https://example.org:8443/x", "https://Example.org/x", "https://example.org/x?a=1",
                   "https://example.org/x#a", "https://user@example.org/x", "https://example.org\\@evil.example/x", "https://example.org/a b",
                   "https://example.org/a%2fb", "https://example.org/a%2Fb", "https://example.org/a%5Cb", "https://example.org/a%5cb", "https://example.org/%41",
                   "https://example.org/%7e", "https://example.org/%2E%2E/x", "https://example.org/%00", "https://example.org/%1f", "https://example.org/%7F",
                   "https://example.org/%", "https://example.org/%4", "https://example.org/%GG", "https://example.org//x", "https://example.org/a//b",
                   "https://example.org/./x", "https://example.org/a/..", "https://example.org/a+b", "https://example.org/a:b", "https://example.org/a@b",
                   "https://example.org/a;b", "https://example.org/a,b", "https://example.org/a'b", "https://example.org/a(b)", "https://example.org/a!b",
                   "https://example.org/a$b", "https://example.org/a&b", "https://example.org/a=b", "https://example.org/a*b", "https://example.org/a[b]",
                   "https://example.org/a\\b", "https://example.org/a\nb", "https://example.org/a\u00e9", "https://example.org/a\u202eb",
                   "https://exa_mple.org/x", "https://example.org./x", "https://.example.org/x", "https://127.0.0.1/x", "https://[::1]/x", "https://localhost/x",
                   "https://example/x", "https://example.org/" + "a" * 1100, "file:///x.zip", "", "https://", "https:///x"]
        for text in taken:
            with self.subTest(text[:60]):
                self.assertIsNone(B._url_problem(text))
        for text in refused:
            with self.subTest(text[:60]):
                self.assertIsNotNone(B._url_problem(text))

    def test_a_url_of_the_longest_kind_is_read_in_linear_time(self):
        import time
        started = time.perf_counter()
        for text in ("https://example.org/" + "/a" * 500, "https://example.org/" + "%41" * 330, "https://example.org/" + "/" * 1000, "https://" + "a." * 500 + "b"):
            B._url_problem(text)
        self.assertLess(time.perf_counter() - started, 1.0)

    def test_numbers_of_other_scripts_are_no_digits(self):
        for text in ("\u0660.1.0", "\uff10.1.0", "0.1.\u0663", "0.1.0\n", "0.1.0 ", " 0.1.0"):
            with self.assertRaises(B.Stop):
                B.build_unyank(text)

    def test_the_sha_regex_does_not_take_a_trailing_newline(self):
        with self.assertRaises(B.Stop) as caught:
            B.build_version({"name": "http", "version": "0.1.0", "crates": {"http": {}}}, url="https://example.org/x.zip",
                            sha256="0" * 64 + "\n", size=100, license="MIT")
        self.assertEqual(caught.exception.code, "sha256-form")

    def test_the_limits(self):
        with self.assertRaises(B.Stop) as caught:  # a file one byte over
            B.parse_file(b"x" * (B.MOST_FILE + 1), "http", "f")
        self.assertEqual(caught.exception.code, "file-size")
        B.build_version({"name": "http", "version": "0.1.0", "crates": {"http": {}}}, url="https://example.org/x.zip", sha256="0" * 64,
                        size=32 << 20, license="MIT")  # exactly 32 MiB is allowed, as crates.bzl allows it
        B.build_version({"name": "http", "version": "0.1.0", "crates": {"http": {}}}, url="https://example.org/x.zip", sha256="0" * 64,
                        size=22, license="MIT", description="d" * 280)
        with self.assertRaises(B.Stop):
            B.build_version({"name": "http", "version": "0.1.0", "crates": {"http": {}}}, url="https://example.org/x.zip", sha256="0" * 64,
                            size=21, license="MIT")

    def test_a_line_of_exactly_4096_bytes_is_read_and_one_more_is_not(self):
        head = b'{"t":"yank","vers":"0.1.1","reason":"'
        for size, expected in ((4096, "text-form"), (4097, "record-size")):  # the first is past the size check
            line = head + b"a" * (size - len(head) - 2) + b'"}'
            self.assertEqual(len(line), size)
            with self.assertRaises(B.Stop) as caught:
                B.parse_line(line, "http", "x")
            self.assertEqual(caught.exception.code, expected)

    def test_the_tree_file_limit(self):
        old = B.MOST_TREE_FILES
        try:
            B.MOST_TREE_FILES = 3
            with tempfile.TemporaryDirectory() as tmp:
                for number in range(4):
                    (Path(tmp) / ("f%d" % number)).write_bytes(b"")
                with self.assertRaises(B.Stop) as caught:
                    B.DirTree(tmp)
                self.assertEqual(caught.exception.code, "tree-limit")
        finally:
            B.MOST_TREE_FILES = old

    def test_a_dot_git_folder_at_the_top_is_ignored_and_one_below_is_not(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / ".git").mkdir()
            (Path(tmp) / ".git" / "HEAD").write_bytes(b"x")
            (Path(tmp) / "packages").mkdir()
            (Path(tmp) / "packages" / ".git").write_bytes(b"x")
            self.assertEqual(sorted(B.DirTree(tmp).files), ["packages/.git"])

    @unittest.skipUnless(can_symlink(), "this machine makes no symbolic links")
    def test_a_link_is_never_followed(self):
        with tempfile.TemporaryDirectory() as tmp:
            outside = Path(tmp) / "outside"
            outside.mkdir()
            (outside / "secret").write_bytes(b"secret")
            (Path(tmp) / "tree").mkdir()
            os.symlink(outside, Path(tmp) / "tree" / "link")
            with self.assertRaises(B.Stop) as caught:
                B.DirTree(Path(tmp) / "tree")
            self.assertEqual(caught.exception.code, "tree-special")


ASCII_FILE = (b'{"t":"owners","github":[{"id":1000002,"login":"other"}]}\n')


class Names(unittest.TestCase):
    def test_the_confusable_key(self):
        self.assertEqual(B.confusable_key("rnodern"), B.confusable_key("modern"))
        self.assertEqual(B.confusable_key("m0dern"), B.confusable_key("modern"))
        self.assertEqual(B.confusable_key("ratt1e"), "rattle")
        self.assertEqual(B.confusable_key("rrnn"), "rmn")
        self.assertEqual(B.confusable_key("http"), "http")

    def test_neighbors_are_the_names_one_edit_away(self):
        near = B._neighbors("http")
        for name in ("htp", "httpx", "xhttp", "httq", "htpt", "thtp", "ttp"):
            self.assertIn(name, near)
        for name in ("http", "ht", "hhttpp", "ahttpb"):
            self.assertNotIn(name, near)

    def test_every_windows_device_name_is_refused(self):
        for name in ("con", "prn", "aux", "nul", "com1", "com9", "lpt1", "com0"):
            with self.assertRaises(B.Stop) as caught:
                B.check_name(name, [], [])
            self.assertEqual(caught.exception.code, "name-reserved")

    def test_package_name_reads_a_path(self):
        self.assertEqual(B.package_name("packages/ht/http.json"), "http")
        for path in ("packages/xx/http.json", "packages/ht/Http.json", "packages/ht/http.txt", "packages/ht/http.json/x", "packages/h/http.json",
                     "packages/ht/../http.json", "packages//http.json", "packages/ht/.json", "x/ht/http.json", "packages/ht/http.JSON"):
            self.assertIsNone(B.package_name(path), path)


class Spdx(unittest.TestCase):
    def test_forms(self):
        for good in ("MIT", "Apache-2.0", "Apache-2.0 OR MIT", "MIT AND (Apache-2.0 OR BSD-3-Clause)", "GPL-2.0+", "Apache-2.0 WITH LLVM-exception",
                     "LicenseRef-mine", "DocumentRef-x:LicenseRef-y", "((MIT))", "MIT OR Apache-2.0 OR ISC"):
            self.assertTrue(B._spdx(good), good)
        for bad in ("", " ", "MIT ", " MIT", "MIT  OR ISC", "MIT or ISC", "MIT OR", "OR MIT", "(MIT", "MIT)", "()", "MIT OR()", "MIT AND AND ISC",
                    "MIT WITH", "MIT+ +", "Apache 2.0", "MIT,ISC", "(MIT)ISC", "(MIT)OR ISC", "MIT\n", "AND", "MIT WITH AND", "-MIT", "MIT/ISC",
                    "(" * 20 + "MIT" + ")" * 20, "LicenseRef-", "DocumentRef-x", "DocumentRef-x:foo"):
            self.assertFalse(B._spdx(bad), repr(bad))


class Command(unittest.TestCase):
    def run_cli(self, *argv):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            try:
                code = B.main(list(argv))
            except SystemExit as stop:
                code = stop.code
        return code, out.getvalue(), err.getvalue()

    def trees(self, change, tmp):
        old = Path(tmp) / "old"
        new = Path(tmp) / "new"
        write_disk(old, VALID)
        write_disk(new, change_files(VALID, change))
        return str(old), str(new)

    def test_exit_codes(self):
        with tempfile.TemporaryDirectory() as tmp:
            old, new = self.trees({PATH: {"append": '{"t":"unyank","vers":"0.1.0"}\n'}}, tmp)
            code, out, err = self.run_cli("check", old, new, "--author", "1000001")
            self.assertEqual((code, out.startswith("ok: "), err), (0, True, ""))
            self.assertEqual(self.run_cli("check", old, new, "--author", "7")[0], 1)
            code, out, _ = self.run_cli("check", old, new, "--author", "7", "--json")
            self.assertEqual(json.loads(out), {"status": "refuse", "code": "owner-author", "rule": "V3", "detail": json.loads(out)["detail"]})
            old, new = self.trees({PATH: {"append": B.build_owners([(1000001, "someone"), (1000002, "other")]).decode()}}, tmp)
            code, out, _ = self.run_cli("check", old, new, "--author", "1000001")
            self.assertEqual((code, out.split(":")[0]), (2, "hold owners-approval"))
            self.assertEqual(self.run_cli("check", old, new, "--author", "1000001", "--approved", "1000002")[0], 1)  # no login given
            self.assertEqual(self.run_cli("check", old, new, "--author", "1000001", "--approved", "1000002",
                                          "--approved-login", "1000002=other")[0], 0)
            self.assertEqual(self.run_cli("check", old, new, "--author", "1000001", "--approved", "1000002",
                                          "--approved-login", "1000002=nobody")[0], 1)
            self.assertEqual(self.run_cli("check", old, new, "--author", "1000001", "--approved-login", "other")[0], 3)

    def test_unreadable_input_and_bad_arguments_are_no_verdict(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(self.run_cli("check", tmp + "/nope", tmp + "/nope2", "--author", "1")[0], 3)
            self.assertEqual(self.run_cli("check", tmp, tmp)[0], 3)
            self.assertEqual(self.run_cli("check", tmp, tmp, "--author", "-1")[0], 3)
            self.assertEqual(self.run_cli("check", tmp, tmp, "--author", "x")[0], 3)
            self.assertEqual(self.run_cli("nonsense")[0], 3)
            self.assertEqual(self.run_cli()[0], 3)
            self.assertEqual(self.run_cli("build", tmp + "/nope", "--url", "u", "--sha256", "s", "--size", "1", "--license", "MIT")[0], 3)

    def test_a_new_name_needs_the_count_of_recent_names(self):
        case = next(it for it in CASES if it["id"] == "accept-new-name")
        with tempfile.TemporaryDirectory() as tmp:
            old, new = self.trees(case["change"], tmp)
            self.assertEqual(self.run_cli("check", old, new, "--author", "1000002")[0], 3)
            self.assertEqual(self.run_cli("check", old, new, "--author", "1000002", "--recent-new-names", "0")[0], 0)
            self.assertEqual(self.run_cli("check", old, new, "--author", "1000002", "--recent-new-names", "3")[0], 1)
            self.assertEqual(self.run_cli("check", old, new, "--author", "1000002", "--recent-new-names", "0", "--author-login", "nobody")[0], 1)

    def test_a_bug_is_exit_4_and_no_traceback(self):
        original = B.check
        B.check = lambda *a, **k: 1 / 0
        try:
            with tempfile.TemporaryDirectory() as tmp:
                old, new = self.trees({PATH: {"append": '{"t":"unyank","vers":"0.1.0"}\n'}}, tmp)
                code, out, err = self.run_cli("check", old, new, "--author", "1")
        finally:
            B.check = original
        self.assertEqual((code, out), (4, ""))
        self.assertIn("internal error (ZeroDivisionError)", err)
        self.assertNotIn("Traceback", err)

    def test_lint_and_explain(self):
        code, out, _ = self.run_cli("lint", str(VECTORS / "valid"))
        self.assertEqual((code, out), (0, "ok: 2 packages, 3 versions\n"))
        code, out, _ = self.run_cli("--explain")
        self.assertEqual(code, 0)
        self.assertEqual(len(out.splitlines()), len(B.CODES))

    def test_build_refusal_goes_to_stderr_with_exit_1(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "m.json"
            path.write_text('{"name":"http","name":"x"}')
            code, out, err = self.run_cli("build", str(path), "--url", "https://example.org/x.zip", "--sha256", "0" * 64, "--size", "100", "--license", "MIT")
            self.assertEqual((code, out), (1, ""))
            self.assertTrue(err.startswith("refuse json-duplicate-key: "))


class Fuzz(unittest.TestCase):
    """A short, seeded run. The long runs of the review are not part of the test suite."""

    def test_random_mutations_are_taken_or_refused_with_a_known_reason(self):
        rng = random.Random(20261220)
        source = VALID[PATH]
        alphabet = b'{}[]":,\\ \n\r0123456789abcdefxyz.-+eE\xc3\xa4\xff'
        taken = 0
        for _ in range(3000):
            data = bytearray(source)
            for _ in range(rng.randint(1, 4)):
                where = rng.randrange(len(data) + 1)
                action = rng.randrange(4)
                if action == 0 and data:
                    del data[min(where, len(data) - 1)]
                elif action == 1:
                    data.insert(where, rng.choice(alphabet))
                elif action == 2 and data:
                    data[min(where, len(data) - 1)] = rng.choice(alphabet)
                else:
                    start = rng.randrange(len(data) + 1)
                    data[where:where] = data[start:start + rng.randint(0, 50)]
            try:
                state = B.parse_file(bytes(data), "http", "f")
            except B.Stop as stop:
                self.assertIn(stop.code, B.CODES)
                continue
            taken += 1
            self.assertEqual(b"".join(B.line_bytes(it) for it in state.records), bytes(data))
        self.assertGreater(taken, 0)


# ---------------------------------------------------------------------------------------------------------------------
# V5 and V6: hostile zips, built here from bytes (no archive is a file of this repository), and the good archive.

NAME, VERS = "larger", "0.1.0"
PREFIX = NAME + "-" + VERS
REGULAR = 0o100644 << 16
FOLDER = 0o040755 << 16 | 0x10
PACKAGES = HERE.parents[1] / "rattle" / "tests" / "packages"
MANIFEST = {"name": NAME, "version": VERS, "rattle": "347c7abccbaeb4e9160bfd1e9bba4b22986b2ebc",
            "crates": {"larger": {"path": "."}, "larger_again": {"path": "again", "deps": ["std", "larger"], "threads": 2, "const_eval": True}}}
LICENSE, URL = "Apache-2.0", "https://example.org/larger-0.1.0.zip"


def deflate(data, level=9):
    packer = zlib.compressobj(level, zlib.DEFLATED, -15)
    return packer.compress(data) + packer.flush()


def deflate_zeros(count):
    """(the deflate stream, its CRC-32) of `count` zero bytes, made in pieces: the stream is a few hundred KiB."""
    packer, out, crc, block = zlib.compressobj(9, zlib.DEFLATED, -15), bytearray(), 0, bytes(1 << 20)
    for _ in range(count >> 20):
        out += packer.compress(block)
        crc = zlib.crc32(block, crc)
    rest = bytes(count & ((1 << 20) - 1))
    return bytes(out) + packer.compress(rest) + packer.flush(), zlib.crc32(rest, crc)


def entry(name, data=b"", **kw):
    """The description of one entry for `zip_bytes`. Every field can be set to a wrong value: `crc`, `csize`, `usize`
    (what the central directory says), `local_*` (what the local header says), `packed` (the stored bytes)."""
    base = dict(name=name, data=data, method=0, attr=REGULAR, flags=0, made=(3 << 8) | 20, needed=20, extra=b"", local_extra=b"",
                comment=b"", time=0, date=0x21, descriptor=None, gap=b"")
    base.update(kw)
    return base


def zip_bytes(entries, *, comment=b"", before=b"", after=b"", end=None, relative=False, central_gap=b"", reverse=False, between=b""):
    """A zip, byte by byte, as a writer that does what it is told. `end` overrides the fields of the end record."""
    out = bytearray(before)
    central, pieces = bytearray(), []
    for item in entries:
        name = item["name"].encode("latin-1") if isinstance(item["name"], str) else item["name"]
        data = item["data"]
        packed = item["packed"] if "packed" in item else (deflate(data) if item["method"] == 8 else data)
        crc, csize, usize = item.get("crc", zlib.crc32(data)), item.get("csize", len(packed)), item.get("usize", len(data))
        flags = item["flags"] | (8 if item["descriptor"] else 0)
        local = dict(name=name, crc=crc, csize=csize, usize=usize, flags=flags, method=item["method"], time=item["time"], date=item["date"])
        for key in list(local):
            local[key] = item.get("local_" + key, local[key])
        if item["descriptor"]:
            local.update(crc=item.get("local_crc", 0), csize=item.get("local_csize", 0), usize=item.get("local_usize", 0))
        offset = item.get("offset", len(out) - (len(before) if relative else 0))
        out += struct.pack("<4sHHHHHIIIHH", b"PK\x03\x04", item.get("local_needed", item["needed"]), local["flags"], local["method"],
                           local["time"], local["date"],
                           local["crc"], local["csize"], local["usize"], len(local["name"]), len(item["local_extra"]))
        out += local["name"] + item["local_extra"] + packed + item["gap"]
        if item["descriptor"]:
            out += (b"PK\x07\x08" if item["descriptor"] == "sig" else b"") + struct.pack(
                "<III", item.get("desc_crc", crc), item.get("desc_csize", csize), item.get("desc_usize", usize))
        piece = struct.pack("<4sHHHHHHIIIHHHHHII", b"PK\x01\x02", item["made"], item["needed"], flags, item["method"], item["time"],
                            item["date"], crc, csize, usize, len(name), len(item["extra"]), len(item["comment"]), 0, 0, item["attr"], offset)
        pieces.append(piece + name + item["extra"] + item["comment"])
        central += pieces[-1]
    directory = len(out) - (len(before) if relative else 0)
    out += central_gap
    if reverse:
        central = b"".join(reversed(pieces))
    fields = dict(disk=0, directory_disk=0, here=len(entries), total=len(entries), size=len(central), offset=directory, comment=len(comment))
    fields.update(end or {})
    out += central + between + struct.pack("<4sHHHHIIH", b"PK\x05\x06", fields["disk"], fields["directory_disk"], fields["here"], fields["total"],
                                 fields["size"], fields["offset"], fields["comment"]) + comment + after
    return bytes(out)


def manifest_bytes(manifest=MANIFEST):
    return json.dumps(manifest, indent=2).encode("utf-8") + b"\n"


def base(extra=(), method=0, manifest=None):
    return [entry(PREFIX + "/Rattle.json", manifest if manifest is not None else manifest_bytes(), method=method),
            entry(PREFIX + "/src/lib.rt", b"fn main() {}\n", method=method)] + list(extra)


def record_for(data, manifest=MANIFEST, **kw):
    """The record that the builder makes from `manifest` for these bytes (a dict, keys in order)."""
    args = dict(url=URL, sha256=hashlib.sha256(data).hexdigest(), size=max(len(data), 22), license=LICENSE)
    args.update(kw)
    return json.loads(B.build_version(manifest, **args))


def check(data, record=None, name=NAME, vers=VERS):
    return B.check_archive(data, name, vers, record if record is not None else record_for(data))


def refusal(test, data, code, record=None):
    """`data` is refused with `code`, and the reason is one line of ASCII."""
    with test.assertRaises(B.Stop) as caught:
        check(data, record)
    stop = caught.exception
    test.assertEqual((stop.status, stop.code), ("refuse", code), stop.detail)
    test.assertTrue(stop.detail.isascii() and "\n" not in stop.detail and "\r" not in stop.detail and "```" not in stop.detail, stop.detail)
    test.assertTrue(code in B.ARCHIVE_CODES or code in B.CODES)
    return stop


def pack_like_check_sh(folder, top=PREFIX, compression=zipfile.ZIP_STORED, directories=False):
    """The archive of a package folder as `rattle/tests/packages/check.sh` makes it (stored, files only), or as
    `cargo rattle pack` does (deflated, manifest first)."""
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", compression) as z:
        for here, dirs, files in os.walk(folder):
            for name in sorted(dirs + files):
                path = os.path.join(here, name)
                inside = top + "/" + os.path.relpath(path, folder).replace(os.sep, "/")
                if os.path.isfile(path):
                    z.write(path, inside)
                elif directories and os.path.isdir(path):
                    z.write(path, inside + "/")
    return buffer.getvalue()


class CountingZlib:
    """Stands in for `zlib` in the module, and counts the bytes that were inflated."""

    error = zlib.error
    crc32 = staticmethod(zlib.crc32)

    def __init__(self):
        self.inflated = 0

    def decompressobj(self, *args):
        outer, real = self, zlib.decompressobj(*args)

        class Counting:
            def decompress(self, data, max_length=0):
                out = real.decompress(data, max_length)
                outer.inflated += len(out)
                return out

            def __getattr__(self, name):
                return getattr(real, name)

        return Counting()


ZEROS = {}


def zeros(count):
    if count not in ZEROS:
        ZEROS[count] = deflate_zeros(count)
    return ZEROS[count]


def bomb_entries(count, usize=None, extra=()):
    packed, crc = zeros(count)
    return base([entry(PREFIX + "/zeros", b"", method=8, packed=packed, crc=crc, usize=usize if usize is not None else count)] + list(extra))


def junk_entries():
    """One entry with a name that the case sets: the rest is a package that is fine."""
    return lambda name, **kw: zip_bytes(base([entry(name, b"x", **kw)]))


def swapped(record):
    items = list(record.items())
    items[2], items[3] = items[3], items[2]
    return dict(items)


def with_manifest(text):
    return zip_bytes(base(manifest=text))


def hidden_directory_entry():
    """A third entry in the central directory that the end record does not count: a second name for the bytes of the
    first entry. A reader that walks the directory to its end sees it, and one that counts does not."""
    data = zip_bytes(base())
    end = len(data) - 22
    signature, disk, directory_disk, here, total, size, offset, comment = struct.unpack_from("<4sHHHHIIH", data, end)
    name = (PREFIX + "/Rattle.json").encode()
    first = data[offset:offset + 46 + len(name)]
    assert first[46:] == name
    hidden = first[:46] + (PREFIX + "/hidden.json").encode()
    assert len(hidden) == len(first)
    return data[:end] + hidden + struct.pack("<4sHHHHIIH", signature, disk, directory_disk, here, total, size + len(hidden), offset, comment)


# (id, the code that has to refuse it, how it is made: bytes, or (bytes, record)).
def zip_cases():
    good = zip_bytes(base())
    two = base([entry(PREFIX + "/src/two.rt", b"fn two() {}\n")])
    cases = [
        # The end record and the central directory.
        ("cut-short", "zip-structure", lambda: good[:-10]),
        ("a-comment", "zip-structure", lambda: zip_bytes(base(), comment=b"hello")),
        ("bytes-after", "zip-structure", lambda: zip_bytes(base(), after=b"\x00")),
        ("bytes-before-with-true-offsets", "zip-layout", lambda: zip_bytes(base(), before=b"MZjunk")),
        ("bytes-before-with-relative-offsets", "zip-structure", lambda: zip_bytes(base(), before=b"MZjunk", relative=True)),
        ("a-gap-before-the-directory", "zip-structure", lambda: zip_bytes(base(), central_gap=b"padding")),
        ("directory-offset-wrong", "zip-structure", lambda: zip_bytes(base(), end=dict(offset=3))),
        ("directory-size-wrong", "zip-structure", lambda: zip_bytes(base(), end=dict(size=5))),
        ("more-entries-than-there-are", "zip-structure", lambda: zip_bytes(base(), end=dict(total=3, here=3))),
        ("fewer-entries-than-there-are", "zip-structure", lambda: zip_bytes(base(), end=dict(total=1, here=1))),
        ("a-directory-entry-that-is-not-counted", "zip-structure", hidden_directory_entry),
        ("a-comment-length-with-no-comment", "zip-structure", lambda: zip_bytes(base(), end=dict(comment=5))),
        ("directory-signature", "zip-structure", lambda: good.replace(b"PK\x01\x02", b"PK\x01\x03", 1)),
        ("local-signature", "zip-structure", lambda: good.replace(b"PK\x03\x04", b"PK\x03\x05", 1)),
        ("no-entry", "zip-entries", lambda: zip_bytes([])),
        ("10001-entries", "zip-entries", lambda: zip_bytes([entry(PREFIX + "/f%d" % i) for i in range(10001)])),
        ("a-comment-of-an-entry-past-the-end", "zip-structure",
         lambda: zip_bytes([entry(PREFIX + "/Rattle.json", manifest_bytes(), comment=b"x" * 40)]).replace(
            struct.pack("<H", 40) + b"\x00\x00\x00\x00", struct.pack("<H", 60000) + b"\x00\x00\x00\x00", 1)),
        # Things that are not taken.
        ("zip64-end-record", "zip-feature", lambda: zip_bytes(base(), end=dict(total=0xFFFF, here=0xFFFF))),
        ("zip64-directory-offset", "zip-feature", lambda: zip_bytes(base(), end=dict(offset=0xFFFFFFFF))),
        ("zip64-locator", "zip-feature", lambda: zip_bytes(base(), between=b"PK\x06\x07" + bytes(16))),
        ("zip64-extra", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/z", b"x", extra=struct.pack("<HH", 1, 8) + bytes(8))]))),
        ("zip64-sizes", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/z", b"x", csize=0xFFFFFFFF, usize=0xFFFFFFFF, needed=45)]))),
        ("version-needed-45", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/z", b"x", needed=45)]))),
        ("several-disks", "zip-feature", lambda: zip_bytes(base(), end=dict(disk=1))),
        ("several-disks-directory", "zip-feature", lambda: zip_bytes(base(), end=dict(directory_disk=1))),
        ("entries-on-this-disk-differ", "zip-feature", lambda: zip_bytes(base(), end=dict(here=1))),
        ("encrypted", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", flags=1)]))),
        ("strong-encryption", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", flags=0x40)]))),
        ("a-flag-that-is-not-taken", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", flags=0x2000)]))),
        ("bzip2", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", method=12)]))),
        ("lzma", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", method=14)]))),
        ("deflate64", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", method=9)]))),
        ("aes", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", method=99, extra=struct.pack("<HH", 0x9901, 7) + bytes(7))]))),
        ("unicode-path-extra", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", extra=struct.pack("<HH", 0x7075, 5) + bytes(5))]))),
        ("local-unicode-path-extra", "zip-feature", lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", local_extra=struct.pack("<HH", 0x7075, 5) + bytes(5))]))),
        ("extra-cut-short", "zip-structure", lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", extra=b"\x55\x54\x05")]))),
        ("extra-longer-than-itself", "zip-structure", lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", extra=struct.pack("<HH", 0x5455, 9) + bytes(2))]))),
        ("local-extra-longer-than-itself", "zip-structure",
         lambda: zip_bytes(base([entry(PREFIX + "/s", b"x", local_extra=struct.pack("<HH", 0x5455, 9) + bytes(2))]))),
        # Names.
        ("duplicate-name", "zip-name-duplicate", lambda: zip_bytes(base([entry(PREFIX + "/src/lib.rt", b"other")]))),
        ("duplicate-after-case-folding", "zip-name-duplicate", lambda: zip_bytes(base([entry(PREFIX + "/SRC/LIB.rt", b"other")]))),
        ("two-folders-of-one-name-after-case-folding", "zip-name-duplicate", lambda: zip_bytes(base([entry(PREFIX + "/SRC/more.rt", b"other")]))),
        ("two-folders-of-one-name-deeper", "zip-name-duplicate",
         lambda: zip_bytes(base([entry(PREFIX + "/specs/a/x", b"x"), entry(PREFIX + "/specs/a-b/x", b"x"), entry(PREFIX + "/specs/A/y", b"x")]))),
        ("a-folder-entry-in-another-case-than-its-files", "zip-name-duplicate",
         lambda: zip_bytes(base([entry(PREFIX + "/Specs/", b"", attr=FOLDER), entry(PREFIX + "/specs/x", b"x")]))),
        ("the-top-folder-in-two-cases", "zip-name-prefix", lambda: zip_bytes(base([entry(PREFIX.upper() + "/more.rt", b"x")]))),
        ("a-folder-and-a-file-of-one-name", "zip-name-duplicate",
         lambda: zip_bytes(base([entry(PREFIX + "/src/", b"", attr=0o040755 << 16 | 0x10, method=0), entry(PREFIX + "/SRC", b"x")]))),
        ("a-file-that-is-a-folder-too", "zip-name-conflict", lambda: zip_bytes(base([entry(PREFIX + "/src/lib.rt/deep", b"x")]))),
        ("a-file-that-is-a-folder-too-in-other-case", "zip-name-conflict", lambda: zip_bytes(base([entry(PREFIX + "/SRC/LIB.RT/deep", b"x")]))),
        ("dotdot-first", "zip-name-dots", lambda: zip_bytes(base([entry("../x", b"x")]))),
        ("dotdot-inside", "zip-name-dots", lambda: zip_bytes(base([entry(PREFIX + "/../x", b"x")]))),
        ("dotdot-deep", "zip-name-dots", lambda: zip_bytes(base([entry(PREFIX + "/a/b/../../../x", b"x")]))),
        ("dotdot-last", "zip-name-dots", lambda: zip_bytes(base([entry(PREFIX + "/a/..", b"x")]))),
        ("dot-part", "zip-name-dots", lambda: zip_bytes(base([entry(PREFIX + "/./x", b"x")]))),
        ("empty-part", "zip-name-dots", lambda: zip_bytes(base([entry(PREFIX + "//x", b"x")]))),
        ("trailing-dot", "zip-name-dots", lambda: zip_bytes(base([entry(PREFIX + "/x.", b"x")]))),
        ("trailing-space", "zip-name-dots", lambda: zip_bytes(base([entry(PREFIX + "/x ", b"x")]))),
        ("leading-slash", "zip-name-absolute", lambda: zip_bytes(base([entry("/" + PREFIX + "/x", b"x")]))),
        ("absolute-path", "zip-name-absolute", lambda: zip_bytes(base([entry("/etc/passwd", b"x")]))),
        ("backslash", "zip-name-backslash", lambda: zip_bytes(base([entry(PREFIX + "\\x", b"x")]))),
        ("backslash-dotdot", "zip-name-backslash", lambda: zip_bytes(base([entry(PREFIX + "/..\\..\\x", b"x")]))),
        ("windows-drive", "zip-name-prefix", lambda: zip_bytes(base([entry("C:/x", b"x")]))),
        ("another-top-folder", "zip-name-prefix", lambda: zip_bytes(base([entry("other-0.1.0/x", b"x")]))),
        ("no-top-folder", "zip-name-prefix", lambda: zip_bytes(base([entry("x", b"x")]))),
        ("the-folder-name-as-a-file", "zip-name-prefix", lambda: zip_bytes(base([entry(PREFIX, b"x")]))),
        ("prefix-in-another-case", "zip-name-prefix", lambda: zip_bytes(base([entry("Larger-0.1.0/x", b"x")]))),
        ("prefix-without-the-slash", "zip-name-prefix", lambda: zip_bytes(base([entry(PREFIX + "x/y", b"x")]))),
        ("another-version", "zip-name-prefix", lambda: zip_bytes(base([entry("larger-0.1.1/x", b"x")]))),
        ("empty-name", "zip-name-form", lambda: zip_bytes(base([entry(b"", b"x")]))),
        ("long-name", "zip-name-form", lambda: zip_bytes(base([entry(PREFIX + "/" + "a" * 1100, b"x")]))),
        ("nul-in-name", "zip-name-form", lambda: zip_bytes(base([entry(PREFIX + "/a\x00b", b"x")]))),
        ("newline-in-name", "zip-name-form", lambda: zip_bytes(base([entry(PREFIX + "/a\nb", b"x")]))),
        ("del-in-name", "zip-name-form", lambda: zip_bytes(base([entry(PREFIX + "/a\x7fb", b"x")]))),
        ("utf8-name", "zip-name-form", lambda: zip_bytes(base([entry((PREFIX + "/caf\u00e9").encode("utf-8"), b"x", flags=0x800)]))),
        ("cp437-name", "zip-name-form", lambda: zip_bytes(base([entry(PREFIX.encode() + b"/caf\x82", b"x")]))),
        ("bidi-name", "zip-name-form", lambda: zip_bytes(base([entry((PREFIX + "/a\u202eb").encode("utf-8"), b"x", flags=0x800)]))),
        ("name-of-201-bytes", "zip-name-form", lambda: zip_bytes(base([entry(PREFIX + "/" + "/".join(["a" * 60] * 3) + "/" + "a" * (201 - len(PREFIX) - 3 * 61 - 1), b"x")]))),
        ("part-of-65-bytes", "zip-name-form", lambda: zip_bytes(base([entry(PREFIX + "/" + "a" * 65, b"x")]))),
        ("folder-17-deep", "zip-name-depth", lambda: zip_bytes(base([entry(PREFIX + "/d" * 17 + "/x", b"x")]))),
        ("folder-entry-17-deep", "zip-name-depth", lambda: zip_bytes(base([entry(PREFIX + "/d" * 17 + "/", b"", attr=FOLDER)]))),
        ("a-device-name-of-windows", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/src/con", b"x")]))),
        ("a-device-name-with-an-extension", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/src/NUL.rt", b"x")]))),
        ("a-device-name-with-two-extensions", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/src/aux.tar.rt", b"x")]))),
        ("a-device-name-of-a-folder", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/prn/x.rt", b"x")]))),
        ("a-numbered-device-name", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/Com1.txt", b"x")]))),
        ("the-console-input-device", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/src/conin$", b"x")]))),
        ("the-console-output-device-with-an-extension", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/src/CONOUT$.rt", b"x")]))),
        ("a-device-name-with-a-space-before-the-dot", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/src/con .txt", b"x")]))),
        ("a-device-name-with-spaces-before-the-dot", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/src/nul   .rt", b"x")]))),
        ("a-numbered-printer-name", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/lpt9", b"x")]))),
        ("a-colon-in-a-name", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/a:b", b"x")]))),
        ("a-data-stream-name", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/Rattle.json:x", b"x")]))),
        ("a-star-in-a-name", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/a*b", b"x")]))),
        ("a-question-mark-in-a-name", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/a?b", b"x")]))),
        ("a-quote-in-a-name", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + '/a"b', b"x")]))),
        ("a-pipe-in-a-name", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/a|b", b"x")]))),
        ("an-angle-bracket-in-a-name", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/a<b", b"x")]))),
        ("a-space-at-the-start-of-a-part", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/ a", b"x")]))),
        ("a-short-name-of-windows", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/LIBRAR~1.RT", b"x")]))),
        ("the-short-name-of-a-source", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/src/library~2.rt", b"x")]))),
        ("the-short-name-of-a-folder", "zip-name-windows", lambda: zip_bytes(base([entry(PREFIX + "/SRC~1/more.rt", b"x")]))),
        ("a-git-folder", "zip-name-git", lambda: zip_bytes(base([entry(PREFIX + "/.git/x", b"x")]))),
        ("a-git-folder-in-other-case-below-a-folder", "zip-name-git", lambda: zip_bytes(base([entry(PREFIX + "/src/.GIT/HEAD", b"x")]))),
        ("a-git-file", "zip-name-git", lambda: zip_bytes(base([entry(PREFIX + "/src/.git", b"x")]))),
        ("a-build-file", "zip-name-bazel", lambda: zip_bytes(base([entry(PREFIX + "/BUILD", b"x")]))),
        ("a-build-bazel-file", "zip-name-bazel", lambda: zip_bytes(base([entry(PREFIX + "/src/build.bazel", b"x")]))),
        ("a-build-bazel-file-in-other-case", "zip-name-bazel", lambda: zip_bytes(base([entry(PREFIX + "/Build.Bazel", b"x")]))),
        ("a-module-file", "zip-name-bazel", lambda: zip_bytes(base([entry(PREFIX + "/MODULE.bazel", b"x")]))),
        ("a-repo-file", "zip-name-bazel", lambda: zip_bytes(base([entry(PREFIX + "/specs/REPO.bazel", b"x")]))),
        ("a-workspace-file", "zip-name-bazel", lambda: zip_bytes(base([entry(PREFIX + "/WORKSPACE", b"x")]))),
        ("a-workspace-bazel-file", "zip-name-bazel", lambda: zip_bytes(base([entry(PREFIX + "/workspace.bazel", b"x")]))),
        ("a-bzl-file", "zip-name-bazel", lambda: zip_bytes(base([entry(PREFIX + "/proofs/defs.bzl", b"x")]))),
        ("a-bzl-file-in-other-case", "zip-name-bazel", lambda: zip_bytes(base([entry(PREFIX + "/DEFS.BZL", b"x")]))),
        ("a-folder-named-build", "zip-name-bazel", lambda: zip_bytes(base([entry(PREFIX + "/src/build/lib.rt", b"x")]))),
        ("a-folder-entry-named-build", "zip-name-bazel", lambda: zip_bytes(base([entry(PREFIX + "/build/", b"", attr=FOLDER)]))),
        # Links and special files.
        ("symlink", "zip-symlink", lambda: zip_bytes(base([entry(PREFIX + "/src/link.rt", b"lib.rt", attr=0o120777 << 16)]))),
        ("symlink-to-outside", "zip-symlink", lambda: zip_bytes(base([entry(PREFIX + "/src/link.rt", b"../../../../etc/hostname", attr=0o120777 << 16)]))),
        ("symlink-from-windows-host", "zip-symlink", lambda: zip_bytes(base([entry(PREFIX + "/src/link.rt", b"x", attr=0o120777 << 16, made=20)]))),
        ("symlink-from-mac-host", "zip-symlink", lambda: zip_bytes(base([entry(PREFIX + "/src/link.rt", b"x", attr=0o120777 << 16, made=(19 << 8) | 20)]))),
        ("symlink-deflated", "zip-symlink", lambda: zip_bytes(base([entry(PREFIX + "/src/link.rt", b"lib.rt", attr=0o120777 << 16, method=8)]))),
        ("symlink-to-a-folder", "zip-symlink", lambda: zip_bytes(base([entry(PREFIX + "/src/more", b"../specs", attr=0o120755 << 16 | 0x10)]))),
        ("fifo", "zip-special", lambda: zip_bytes(base([entry(PREFIX + "/pipe", b"", attr=0o010644 << 16)]))),
        ("character-device", "zip-special", lambda: zip_bytes(base([entry(PREFIX + "/null", b"", attr=0o020666 << 16)]))),
        ("socket", "zip-special", lambda: zip_bytes(base([entry(PREFIX + "/sock", b"", attr=0o140755 << 16)]))),
        ("folder-name-with-a-file-mode", "zip-special", lambda: zip_bytes(base([entry(PREFIX + "/dir/", b"", attr=REGULAR)]))),
        ("file-name-with-a-folder-mode", "zip-special", lambda: zip_bytes(base([entry(PREFIX + "/dir", b"x", attr=0o040755 << 16)]))),
        ("file-with-the-dos-folder-bit", "zip-special", lambda: zip_bytes(base([entry(PREFIX + "/dir", b"x", attr=REGULAR | 0x10)]))),
        ("a-folder-with-data", "zip-special", lambda: zip_bytes(base([entry(PREFIX + "/dir/", b"x", attr=0o040755 << 16 | 0x10)]))),
        # Local headers.
        ("local-name-differs", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"x", local_name=(PREFIX + "/b.rt").encode())]))),
        ("local-name-is-dotdot", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"x", local_name=b"../../a.rt")]))),
        ("local-name-in-another-case", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"x", local_name=(PREFIX + "/A.rt").encode())]))),
        ("local-crc-differs", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"x", local_crc=1)]))),
        ("local-compressed-size-differs", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"xy", local_csize=1)]))),
        ("local-size-differs", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"xy", local_usize=1)]))),
        ("local-method-differs", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"x", local_method=8)]))),
        ("local-flags-differ", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"x", local_flags=0x800)]))),
        ("local-time-differs", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"x", local_time=5)]))),
        ("local-date-differs", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"x", local_date=5)]))),
        ("descriptor-crc-differs", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"x", descriptor="sig", desc_crc=7)]))),
        ("descriptor-size-differs", "zip-local-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"x", descriptor="nosig", desc_usize=99)]))),
        ("descriptor-missing", "zip-local-mismatch",
         lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"x", descriptor="sig")])).replace(b"PK\x07\x08", b"PK\x07\x09", 1)),
        ("descriptor-with-sizes-in-the-local-header-that-lie", "zip-local-mismatch",
         lambda: zip_bytes(base([entry(PREFIX + "/a.rt", b"xy", descriptor="sig", local_usize=1)]))),
        ("two-entries-at-one-offset", "zip-layout", lambda: zip_bytes(base([entry(PREFIX + "/other.rt", b"x", offset=0)]))),
        ("gap-between-entries", "zip-layout",
         lambda: zip_bytes([entry(PREFIX + "/Rattle.json", manifest_bytes(), gap=b"hidden"), entry(PREFIX + "/a", b"x")])),
        ("gap-before-the-directory", "zip-layout",
         lambda: zip_bytes([entry(PREFIX + "/Rattle.json", manifest_bytes()), entry(PREFIX + "/a", b"x", gap=b"hidden")])),
        ("data-runs-past-its-place", "zip-layout", lambda: zip_bytes(base([entry(PREFIX + "/a", b"xy", csize=50, usize=50)]))),
        ("entry-offset-in-the-middle-of-another", "zip-layout", lambda: zip_bytes(base([entry(PREFIX + "/a", b"x", offset=10)]))),
        # What is inside the data.
        ("deflate-is-not-deflate", "zip-deflate",
         lambda: zip_bytes(base([entry(PREFIX + "/a", b"x" * 40, method=8, packed=b"\xff" * 20, crc=zlib.crc32(b"x" * 40), usize=40)]))),
        ("deflate-is-cut-short", "zip-deflate",
         lambda: zip_bytes(base([entry(PREFIX + "/a", b"x" * 40, method=8, packed=deflate(b"hello world" * 20)[:-3], usize=220, crc=0)]))),
        ("deflate-then-more-bytes", "zip-deflate", lambda: zip_bytes(base([entry(PREFIX + "/a", b"abc", method=8, packed=deflate(b"abc") + b"junk")]))),
        ("deflate-then-a-second-stream", "zip-deflate",
         lambda: zip_bytes(base([entry(PREFIX + "/a", b"abc", method=8, packed=deflate(b"abc") + deflate(b"def"))]))),
        ("deflate-with-no-data", "zip-deflate", lambda: zip_bytes(base([entry(PREFIX + "/a", b"", method=8, packed=b"", crc=0)]))),
        ("deflate-with-a-zlib-header", "zip-deflate", lambda: zip_bytes(base([entry(PREFIX + "/a", b"abc", method=8, packed=zlib.compress(b"abc"))]))),
        ("stored-sizes-differ", "zip-size-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a", b"abc", usize=2)]))),
        ("deflate-gives-more-than-the-size", "zip-size-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a", b"abcdef", method=8, usize=3)]))),
        ("deflate-gives-less-than-the-size", "zip-size-mismatch", lambda: zip_bytes(base([entry(PREFIX + "/a", b"abc", method=8, usize=30)]))),
        ("crc-differs", "zip-crc", lambda: zip_bytes(base([entry(PREFIX + "/a", b"abc", crc=zlib.crc32(b"abd"))]))),
        ("crc-differs-deflated", "zip-crc", lambda: zip_bytes(base([entry(PREFIX + "/a", b"abc", method=8, crc=0)]))),
        ("crc-of-the-manifest-differs", "zip-crc", lambda: zip_bytes([entry(PREFIX + "/Rattle.json", manifest_bytes(), crc=5)])),
        # Bombs.
        ("a-bomb-by-its-size", "zip-bomb", lambda: zip_bytes(bomb_entries(300 << 20))),
        ("a-bomb-of-three-entries", "zip-bomb",
         lambda: zip_bytes(base([entry(PREFIX + "/z%d" % i, b"", method=8, packed=zeros(100 << 20)[0], crc=zeros(100 << 20)[1],
                                       usize=100 << 20) for i in range(3)]))),
        ("a-bomb-that-lies-about-its-size", "zip-size-mismatch", lambda: zip_bytes(bomb_entries(200 << 20, usize=10))),
        ("a-bomb-over-the-limit-by-one-byte", "zip-bomb",
         lambda: zip_bytes(base([entry(PREFIX + "/z", b"", method=8, packed=zeros(256 << 20)[0], crc=zeros(256 << 20)[1], usize=(256 << 20) + 1)]))),
        # The manifest (V6).
        ("no-manifest", "manifest-missing", lambda: zip_bytes([entry(PREFIX + "/src/lib.rt", b"x")])),
        ("manifest-in-a-folder-below", "manifest-missing", lambda: zip_bytes([entry(PREFIX + "/src/Rattle.json", manifest_bytes())])),
        ("manifest-in-another-case", "manifest-missing", lambda: zip_bytes([entry(PREFIX + "/rattle.json", manifest_bytes())])),
        ("manifest-is-a-folder", "manifest-missing", lambda: zip_bytes([entry(PREFIX + "/Rattle.json/", b"", attr=0o040755 << 16 | 0x10)])),
        ("manifest-over-1-mib", "manifest-size", lambda: zip_bytes([entry(PREFIX + "/Rattle.json", b" " * ((1 << 20) + 1), method=8)])),
        ("manifest-duplicate-key", "json-duplicate-key", lambda: with_manifest(b'{"name":"larger","version":"0.1.0","crates":{"larger":{}},"name":"other"}')),
        ("manifest-duplicate-key-inside", "json-duplicate-key",
         lambda: with_manifest(b'{"name":"larger","version":"0.1.0","crates":{"larger":{"path":".","path":"x"}}}')),
        ("manifest-too-deep", "json-depth", lambda: with_manifest(b'{"name":"larger","version":"0.1.0","crates":' + b'{"a":' * 30 + b"1" + b"}" * 30 + b"}")),
        ("manifest-not-json", "json-syntax", lambda: with_manifest(b"{")),
        ("manifest-with-trailing-data", "json-trailing", lambda: with_manifest(manifest_bytes() + b"{}")),
        ("manifest-with-nan", "json-constant", lambda: with_manifest(b'{"name":"larger","version":"0.1.0","crates":{"larger":NaN}}')),
        ("manifest-with-a-float", "json-number", lambda: with_manifest(b'{"name":"larger","version":"0.1.0","crates":{"larger":{"threads":1.5}}}')),
        ("manifest-not-utf8", "utf8", lambda: with_manifest(b'{"name":"larger","version":"0.1.0","crates":{"larger":{}},"x":"\xff"}')),
        ("manifest-with-a-byte-order-mark", "bom", lambda: with_manifest(b"\xef\xbb\xbf" + manifest_bytes())),
        ("manifest-is-a-list", "manifest-form", lambda: with_manifest(b"[]")),
        ("manifest-has-a-key-that-bazel-does-not-take", "manifest-form",
         lambda: with_manifest(b'{"name":"larger","version":"0.1.0","crates":{"larger":{}},"scripts":{}}')),
        ("manifest-has-no-crates", "manifest-form", lambda: with_manifest(b'{"name":"larger","version":"0.1.0"}')),
        ("manifest-names-another-package", "manifest-identity", lambda: with_manifest(manifest_bytes(dict(MANIFEST, name="evil")))),
        ("manifest-names-another-version", "manifest-identity", lambda: with_manifest(manifest_bytes(dict(MANIFEST, version="0.1.1")))),
        ("manifest-version-is-not-text", "manifest-identity", lambda: with_manifest(manifest_bytes(dict(MANIFEST, version=1)))),
        ("record-names-other-crates", "manifest-mismatch", lambda: (zip_bytes(base()), dict(record_for(zip_bytes(base())), crates=["larger"]))),
        ("record-has-another-rattle", "manifest-mismatch", lambda: (zip_bytes(base()), dict(record_for(zip_bytes(base())), rattle="0" * 40))),
        ("record-has-a-requirement-the-manifest-lacks", "manifest-mismatch",
         lambda: (zip_bytes(base()), dict(record_for(zip_bytes(base())), requires={"ascii": "0.2.0"}))),
        ("record-lacks-the-rattle-of-the-manifest", "manifest-mismatch",
         lambda: (zip_bytes(base()), {k: v for k, v in record_for(zip_bytes(base())).items() if k != "rattle"})),
        ("record-has-the-keys-in-another-order", "record-type", lambda: (zip_bytes(base()), dict(reversed(list(record_for(zip_bytes(base())).items()))))),
        ("record-has-two-keys-swapped", "key-order", lambda: (zip_bytes(base()), swapped(record_for(zip_bytes(base()))))),
        ("record-of-an-older-manifest", "manifest-mismatch",
         lambda: (zip_bytes(base()), record_for(zip_bytes(base()), manifest=dict(MANIFEST, rattle="1" * 40)))),
        # V4: the bytes are not what the record says.
        ("another-hash", "dl-hash", lambda: (zip_bytes(base()), dict(record_for(zip_bytes(base())), sha256="0" * 64))),
        ("another-length", "dl-length", lambda: (zip_bytes(base()), dict(record_for(zip_bytes(base())), size=len(zip_bytes(base())) + 1))),
        ("one-byte-over-32-mib", "dl-too-big", lambda: (bytes((32 << 20) + 1), dict(record_for(zip_bytes(base())), size=32 << 20))),
    ]
    del two
    return cases


ZIP_CASES = zip_cases()


class Archive(unittest.TestCase):
    """V5 and V6."""

    def test_the_archive_of_tests_packages_passes_as_check_sh_makes_it(self):
        manifest = json.loads((PACKAGES / "larger" / "Rattle.json").read_text(encoding="utf-8"))
        for how in (dict(), dict(compression=zipfile.ZIP_DEFLATED), dict(directories=True), dict(compression=zipfile.ZIP_DEFLATED, directories=True)):
            with self.subTest(**how):
                data = pack_like_check_sh(PACKAGES / "larger", **how)
                record = record_for(data, manifest=manifest)
                found = check(data, record)
                self.assertEqual(found.manifest, manifest)
                walked = list(os.walk(PACKAGES / "larger"))
                folders = sum(len(dirs) for _, dirs, _ in walked) if how.get("directories") else 0
                self.assertEqual(found.entries, sum(len(files) for _, _, files in walked) + folders)
                self.assertGreater(found.unpacked, 0)

    def test_the_record_made_from_that_manifest_is_the_expected_one(self):
        manifest = json.loads((PACKAGES / "larger" / "Rattle.json").read_text(encoding="utf-8"))
        data = pack_like_check_sh(PACKAGES / "larger")
        line = B.build_version(manifest, url=URL, sha256=hashlib.sha256(data).hexdigest(), size=len(data), license=LICENSE)
        self.assertEqual(line.decode("utf-8"), (
            '{"t":"version","vers":"0.1.0","url":"https://example.org/larger-0.1.0.zip","sha256":"%s","size":%d,"crates":["larger","larger_again"],'
            '"requires":{"smaller":"0.2.0"},"rattle":"347c7abccbaeb4e9160bfd1e9bba4b22986b2ebc","license":"Apache-2.0"}\n') % (hashlib.sha256(data).hexdigest(), len(data)))
        self.assertEqual(check(data, json.loads(line)).manifest["name"], NAME)

    def test_the_command_that_the_rfc_names_for_the_good_archive_is_the_same_archive(self):
        """cargo rattle pack (deflate, the manifest first) is what authors run: its archive passes too."""
        data = zip_bytes(base(method=8))
        self.assertEqual(check(data).entries, 2)

    def test_what_zipfile_writes_passes_whether_or_not_it_streams(self):
        buffer = io.BytesIO()

        class Stream(io.RawIOBase):  # a file that cannot seek, so that zipfile writes data descriptors
            def writable(self):
                return True

            def write(self, data):
                buffer.write(data)
                return len(data)

        with zipfile.ZipFile(Stream(), "w", zipfile.ZIP_DEFLATED) as z:
            z.writestr(PREFIX + "/Rattle.json", manifest_bytes())
            z.writestr(PREFIX + "/src/lib.rt", b"fn main() {}\n" * 100)
        data = buffer.getvalue()
        self.assertIn(b"PK\x07\x08", data)
        self.assertEqual(check(data).entries, 2)

    def test_data_descriptors_with_and_without_signature_and_with_the_sizes_in_the_header(self):
        for kind in ("sig", "nosig"):
            for sizes in ({}, dict(local_crc=zlib.crc32(b"x"), local_csize=1, local_usize=1)):
                with self.subTest(kind, **sizes):
                    data = zip_bytes(base([entry(PREFIX + "/a.rt", b"x", descriptor=kind, **sizes)]))
                    self.assertEqual(check(data).entries, 3)

    def test_empty_files_are_taken_stored_and_deflated(self):
        for method in (0, 8):
            data = zip_bytes(base([entry(PREFIX + "/empty.rt", b"", method=method)], method=method))
            self.assertEqual(check(data).entries, 3)

    def test_extra_fields_that_are_well_formed_are_taken_and_may_differ_between_the_headers(self):
        timestamp = struct.pack("<HHBI", 0x5455, 5, 1, 0)  # the Info-ZIP timestamp: the local one is longer than the central one
        unix = struct.pack("<HHBBHBH", 0x7875, 7, 1, 2, 1000, 2, 1000)
        data = zip_bytes(base([entry(PREFIX + "/a.rt", b"x", extra=timestamp, local_extra=timestamp + unix),
                               entry(PREFIX + "/b.rt", b"y", extra=b"", local_extra=unix)]))
        self.assertEqual(check(data).entries, 4)

    def test_what_cannot_be_reached_by_a_whole_archive_is_still_refused_by_itself(self):
        with self.assertRaises(B.Stop) as caught:
            B._end_record(b"PK\x05\x06")
        self.assertEqual(caught.exception.code, "zip-structure")
        data = zip_bytes(base(method=8))
        entries, directory = B._central(data, PREFIX)
        B._local(data, entries, directory)
        with self.assertRaises(B.Stop) as caught:
            B._read(data, entries[1], 5, False)  # the running total: 5 bytes are left, and this entry has 13
        self.assertEqual(caught.exception.code, "zip-bomb")
        self.assertEqual(B._read(data, entries[1], 13, False)[1], 13)

    def test_a_deflate_stream_that_makes_no_progress_is_refused(self):
        class Stuck:
            error = zlib.error
            crc32 = staticmethod(zlib.crc32)

            def decompressobj(self, *args):
                class Object:
                    eof = False
                    unconsumed_tail = b"x"

                    def decompress(self, data, max_length=0):
                        return b""
                return Object()
        original, B.zlib = B.zlib, Stuck()
        try:
            refusal(self, zip_bytes(base([entry(PREFIX + "/a", b"abc", method=8)])), "zip-deflate")
        finally:
            B.zlib = original

    def test_names_at_the_limit_and_names_that_only_look_like_a_refused_one_are_taken(self):
        longest = PREFIX + "/" + "/".join(["a" * 60] * 3) + "/" + "a" * (200 - len(PREFIX) - 3 * 61 - 1)
        self.assertEqual(len(longest), 200)
        for name in (longest, PREFIX + "/" + "a" * 64, PREFIX + "/d" * 16 + "/x", PREFIX + "/d" * 16 + "/",
                     PREFIX + "/src/console.rt", PREFIX + "/src/connect", PREFIX + "/src/null.rt", PREFIX + "/src/com10.rt",
                     PREFIX + "/src/auxiliary.rt", PREFIX + "/src/build.rs", PREFIX + "/src/BUILDING.md", PREFIX + "/src/rebuild.rt",
                     PREFIX + "/src/workspace_test.rt", PREFIX + "/src/bzl", PREFIX + "/src/a.bzl.rt", PREFIX + "/src/a b.rt",
                     PREFIX + "/src/a'b", PREFIX + "/src/a(1).rt", PREFIX + "/src/lib+x.rt", PREFIX + "/src/.hidden",
                     PREFIX + "/.gitignore", PREFIX + "/src/.github", PREFIX + "/src/git", PREFIX + "/src/a~b.rt", PREFIX + "/src/lib.rt~",
                     PREFIX + "/src-2/lib.rt", PREFIX + "/Src2/lib.rt"):
            with self.subTest(name=name):
                data = zip_bytes(base([entry(name, attr=FOLDER) if name.endswith("/") else entry(name)]))
                self.assertGreaterEqual(check(data).entries, 3)

    def test_every_windows_device_name_is_refused_as_a_part_of_an_entry(self):
        for device in sorted(B._WINDOWS_FILE_DEVICES):
            for spelling in (device, device.upper(), device + ".rt", device.title() + ".tar.gz", device + " .rt", device + "  .tar.gz"):
                with self.subTest(name=spelling):
                    refusal(self, zip_bytes(base([entry(PREFIX + "/src/" + spelling, b"x")])), "zip-name-windows")

    def test_the_names_that_the_extension_refuses_are_the_names_of_the_validator(self):
        """`crates.bzl` lists the names of build files in `_BUILD_FILES`, and refuses a `.bzl` file."""
        bzl = (HERE.parents[1] / "rattle" / "bazel" / "crates.bzl").read_text(encoding="utf-8")
        listed = json.loads(re.search(r"_BUILD_FILES = (\[.*?\])", bzl).group(1))
        self.assertEqual(sorted(listed), sorted(B._BAZEL_FILES))
        self.assertIn('name.endswith(".bzl")', bzl)

    def test_the_limits_are_taken_exactly(self):
        many = [entry(PREFIX + "/Rattle.json", manifest_bytes())] + [entry(PREFIX + "/f%d" % i) for i in range(9999)]
        self.assertEqual(check(zip_bytes(many)).entries, 10000)
        rest = (256 << 20) - len(manifest_bytes())
        packed, crc = zeros(rest)
        data = zip_bytes([entry(PREFIX + "/Rattle.json", manifest_bytes()), entry(PREFIX + "/zeros", b"", method=8, packed=packed, crc=crc, usize=rest)])
        self.assertEqual(check(data).unpacked, 256 << 20)

    def test_a_manifest_of_exactly_one_mib_is_read(self):
        text = manifest_bytes()
        text += b" " * ((1 << 20) - len(text))
        self.assertEqual(check(zip_bytes([entry(PREFIX + "/Rattle.json", text, method=8)])).manifest, MANIFEST)

    def test_entries_may_come_in_any_order_and_folders_may_be_listed(self):
        data = zip_bytes([entry(PREFIX + "/src/lib.rt", b"x"), entry(PREFIX + "/src/", b"", attr=0o040755 << 16 | 0x10),
                          entry(PREFIX + "/", b"", attr=0o040755 << 16 | 0x10), entry(PREFIX + "/Rattle.json", manifest_bytes())])
        self.assertEqual(check(data).entries, 4)

    def test_a_directory_in_another_order_than_the_data_is_taken(self):
        self.assertEqual(check(zip_bytes(base(), reverse=True)).entries, 2)

    def test_each_hostile_zip_is_refused_with_its_code(self):
        for case, code, make in ZIP_CASES:
            with self.subTest(case):
                made = make()
                data, record = made if isinstance(made, tuple) else (made, None)
                refusal(self, data, code, record)

    def test_every_code_of_a_zip_or_a_manifest_has_a_hostile_zip(self):
        wanted = {code for code, (rule, _, _) in B.ARCHIVE_CODES.items() if rule in ("V5", "V6")} | {"dl-hash", "dl-length", "dl-too-big"}
        self.assertEqual(sorted(wanted - {code for _, code, _ in ZIP_CASES}), [])
        ids = [case for case, _, _ in ZIP_CASES]
        self.assertEqual(len(ids), len(set(ids)))

    def test_the_hostile_zips_are_not_binary_files_of_the_repository(self):
        self.assertEqual([p for p in HERE.rglob("*") if p.suffix in (".zip", ".jar", ".whl")], [])

    def test_a_reason_names_the_entry_and_quotes_it(self):
        stop = refusal(self, zip_bytes(base([entry(PREFIX + "/../x", b"x")])), "zip-name-dots")
        self.assertIn('"larger-0.1.0/../x"', stop.detail)
        stop = refusal(self, zip_bytes(base([entry(PREFIX + "/`@everyone\u0000", b"x")])), "zip-name-form")
        self.assertNotIn("`", stop.detail)
        self.assertNotIn("\u0000", stop.detail)

    def test_a_bomb_is_refused_before_it_expands(self):
        counter = CountingZlib()
        original, B.zlib = B.zlib, counter
        try:
            refusal(self, zip_bytes(bomb_entries(300 << 20)), "zip-bomb")
            self.assertEqual(counter.inflated, 0)
            refusal(self, zip_bytes(bomb_entries(200 << 20, usize=10)), "zip-size-mismatch")
            self.assertLessEqual(counter.inflated, 10 + 2 * (1 << 16))
            counter.inflated = 0
            refusal(self, zip_bytes(bomb_entries(200 << 20, usize=100 << 20)), "zip-size-mismatch")
            self.assertLessEqual(counter.inflated, (100 << 20) + 2 * (1 << 16))
        finally:
            B.zlib = original

    def test_an_archive_is_never_inflated_past_the_most_whatever_the_directory_says(self):
        """Two entries that each say 128 MiB and really are 200 MiB: the first is refused at 128 MiB and a bit."""
        packed, crc = zeros(200 << 20)
        counter = CountingZlib()
        original, B.zlib = B.zlib, counter
        try:
            data = zip_bytes(base([entry(PREFIX + "/z%d" % i, b"", method=8, packed=packed, crc=crc, usize=128 << 20) for i in range(2)]))
            refusal(self, data, "zip-bomb")
            self.assertEqual(counter.inflated, 0)
            data = zip_bytes(base([entry(PREFIX + "/z%d" % i, b"", method=8, packed=packed, crc=crc, usize=100 << 20) for i in range(2)]))
            refusal(self, data, "zip-size-mismatch")
            self.assertLessEqual(counter.inflated, (100 << 20) + (1 << 16))
        finally:
            B.zlib = original

    def test_the_archive_is_not_read_by_zipfile(self):
        self.assertNotRegex(SOURCE, r"(?m)^\s*(import|from)\s+(zipfile|tarfile|shutil|subprocess|urllib|http|requests)\b")
        self.assertNotIn("zipfile.", SOURCE)

    def test_zipfile_would_have_taken_what_this_refuses(self):
        """The reason for reading the bytes ourselves: each of these opens in zipfile (the last one with a warning)."""
        import warnings
        data = zip_bytes(base([entry(PREFIX + "/src/lib.rt", b"other")]))
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            self.assertEqual(len(zipfile.ZipFile(io.BytesIO(data)).namelist()), 3)
        mismatched = zip_bytes(base([entry(PREFIX + "/a.rt", b"x", local_name=b"../../a.rt")]))
        self.assertEqual(len(zipfile.ZipFile(io.BytesIO(mismatched)).namelist()), 3)

    def test_the_name_of_the_package_and_the_version_come_from_the_caller(self):
        data = zip_bytes(base())
        with self.assertRaises(B.Stop) as caught:
            B.check_archive(data, "other", VERS, record_for(data))
        self.assertIn(caught.exception.code, ("crates-form", "manifest-identity", "zip-name-prefix"))
        with self.assertRaises(ValueError):
            B.check_archive(data, NAME, "0.1.1", record_for(data))
        with self.assertRaises(ValueError):
            B.check_archive(data, NAME, VERS, dict(record_for(data), t="yank"))

    def test_a_record_that_the_index_would_refuse_is_refused(self):
        data = zip_bytes(base())
        with self.assertRaises(B.Stop) as caught:
            B.check_archive(data, NAME, VERS, dict(record_for(data), size=3))
        self.assertEqual(caught.exception.code, "size-range")

    def test_archive_codes_are_apart_from_the_codes_of_the_vectors(self):
        self.assertEqual(set(B.ARCHIVE_CODES) & set(B.CODES), set())
        for code, (rule, status, words) in B.ARCHIVE_CODES.items():
            self.assertIn(rule, ("V4", "V5", "V6"), code)
            self.assertEqual(status, "refuse", code)
            self.assertTrue(words.isascii() and not words.endswith("."), code)
        used = set(re.findall(r'\b_no\(\s*"([a-z0-9-]+)"', SOURCE))
        self.assertEqual(sorted(used - set(B.ARCHIVE_CODES)), [])
        self.assertEqual(sorted(set(B.ARCHIVE_CODES) - used), [])
        self.assertEqual(B.code_rule("zip-crc"), "V5")
        self.assertEqual(B.code_rule("json-depth"), "V1")


# ---------------------------------------------------------------------------------------------------------------------
# V4: the download, against fakes. No test opens a socket.

GOOD_HOST, GOOD_ADDRESS = "files.example.org", "93.184.216.34"
HOSTS = ["example.org", "files.example.org", "cdn.example.org", "internal.example.org"]  # the hosts.txt of these tests
GOOD_URL = "https://files.example.org/a.zip"
A_ZIP = (GOOD_HOST, "/a.zip")


def http(status=200, body=b"", headers=(), reason="OK", length=True):
    """An answer as bytes."""
    lines = ["HTTP/1.1 %d %s" % (status, reason)] + (["Content-Length: %d" % len(body)] if length else []) + list(headers)
    return ("\r\n".join(lines) + "\r\n\r\n").encode("latin-1") + body


def chunked(body, size=1000):
    out = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n"
    for at in range(0, len(body), size):
        piece = body[at:at + size]
        out += b"%x\r\n" % len(piece) + piece + b"\r\n"
    return out + b"0\r\n\r\n"


def redirect(to, status=302):
    return http(status, b"", ["Location: " + to], reason="Found")


def hops(count, final=b"data"):
    """`count` redirects (each to the next path of one host), then the file."""
    if count == 0:
        return {A_ZIP: http(200, final)}
    pages = {A_ZIP: redirect("/h1")}
    for i in range(1, count):
        pages[(GOOD_HOST, "/h%d" % i)] = redirect("/h%d" % (i + 1))
    pages[(GOOD_HOST, "/h%d" % count)] = http(200, final)
    return pages


class FakeClock:
    def __init__(self):
        self.now = 1000.0

    def __call__(self):
        return self.now


class FakeConnection:
    """A socket that serves `pieces` (bytes, an exception to raise, or a function that gives the next piece), one for each
    `recv` that has nothing left from the one before."""

    def __init__(self, net):
        self.net, self.pieces, self.sent, self.closed, self.timeouts = net, iter(()), b"", False, []
        self.pending = memoryview(b"")

    def settimeout(self, seconds):
        self.timeouts.append(seconds)

    def sendall(self, data):
        self.sent += data
        path = re.match(rb"GET (\S+) HTTP/1\.1", data).group(1).decode("ascii")
        page = self.net.pages[(self.host, path)]
        self.pieces = iter(page if isinstance(page, list) else [page])

    def recv(self, most):
        self.net.clock.now += self.net.tick
        if not len(self.pending):
            piece = next(self.pieces, b"")
            if callable(piece):
                piece = piece()
            if isinstance(piece, BaseException):
                raise piece
            self.pending = memoryview(piece)
        out, self.pending = self.pending[:most], self.pending[most:]
        self.net.served += len(out)
        return bytes(out)

    def close(self):
        self.closed = True


class FakeNet:
    """DNS and servers, by host name and path: `answers[host]` are the addresses, `pages[(host, path)]` what is served."""

    def __init__(self, pages, answers=None, tick=0.0):
        self.pages, self.answers, self.tick = pages, answers or {}, tick
        self.clock, self.served = FakeClock(), 0
        self.resolved, self.connected, self.connections = [], [], []
        self.refuse_addresses = set()
        self.hosts, self.lookup_seconds, self.lookup_timeouts = HOSTS, 0.0, []

    def resolve(self, host, timeout):
        self.resolved.append(host)
        self.lookup_timeouts.append(timeout)
        self.clock.now += self.lookup_seconds
        found = self.answers.get(host, [GOOD_ADDRESS])
        if isinstance(found, BaseException):
            raise found
        return list(found)

    def connect(self, host, port, address, timeout):
        self.connected.append((host, port, address))
        if address in self.refuse_addresses:
            raise ConnectionRefusedError()
        connection = FakeConnection(self)
        connection.host = host
        self.connections.append(connection)
        return connection

    def downloader(self, **kw):
        return B.Download(self.resolve, self.connect, self.hosts, self.clock, **kw)


def fetch(pages, url=GOOD_URL, answers=None, size=None, tick=0.0, **kw):
    net = FakeNet(pages, answers, tick)
    return net, net.downloader(**kw).fetch(url, size)


def refused_download(test, pages, code, url=GOOD_URL, answers=None, tick=0.0, size=None, **kw):
    net = FakeNet(pages, answers, tick)
    with test.assertRaises(B.Stop) as caught:
        net.downloader(**kw).fetch(url, size)
    stop = caught.exception
    test.assertEqual((stop.status, stop.code), ("refuse", code), stop.detail)
    test.assertTrue(stop.detail.isascii() and "\n" not in stop.detail and "```" not in stop.detail, stop.detail)
    test.assertNotIn("secretmark", stop.detail.lower(), "a word of the server is in the reason")
    test.assertIn(code, B.ARCHIVE_CODES)
    test.assertTrue(all(it.closed for it in net.connections))
    return net, stop


def served(*pieces):
    """A server that sends a header and then many pieces: for a body that never ends."""
    return list(pieces)


MORE_THAN_32_MIB = (32 << 20) + 1

# (id, the code that has to refuse it, what the servers say, the URL, what DNS says).
NET_CASES = [
    ("http-url", "dl-scheme", {}, "http://files.example.org/a.zip", None),
    ("ftp-url", "dl-scheme", {}, "ftp://files.example.org/a.zip", None),
    ("file-url", "dl-scheme", {}, "file:///etc/passwd", None),
    ("scheme-in-capitals", "dl-scheme", {}, "HTTPS://files.example.org/a.zip", None),
    ("no-scheme", "dl-scheme", {}, "files.example.org/a.zip", None),
    ("user-and-password", "dl-url", {}, "https://user:pass@files.example.org/a.zip", None),
    ("user-only", "dl-url", {}, "https://user@files.example.org/a.zip", None),
    ("an-at-sign-that-hides-the-host", "dl-url", {}, "https://files.example.org@127.0.0.1/a.zip", None),
    ("ipv4-literal", "dl-url", {}, "https://127.0.0.1/a.zip", None),
    ("ipv4-literal-public", "dl-url", {}, "https://93.184.216.34/a.zip", None),
    ("ipv6-literal", "dl-url", {}, "https://[::1]/a.zip", None),
    ("ipv6-literal-mapped", "dl-url", {}, "https://[::ffff:127.0.0.1]/a.zip", None),
    ("decimal-literal", "dl-url", {}, "https://2130706433/a.zip", None),
    ("hex-literal", "dl-url", {}, "https://0x7f000001/a.zip", None),
    ("dotted-hex-literal", "dl-url", {}, "https://0x7f.0.0.1/a.zip", None),
    ("octal-literal", "dl-url", {}, "https://017700000001/a.zip", None),
    ("short-literal", "dl-url", {}, "https://127.1/a.zip", None),
    ("literal-with-a-port", "dl-url", {}, "https://10.0.0.1:8443/a.zip", None),
    ("localhost", "dl-url", {}, "https://localhost/a.zip", None),
    ("localhost-in-capitals", "dl-url", {}, "https://LOCALHOST/a.zip", None),
    ("a-name-below-localhost", "dl-host", {}, "https://evil.localhost/a.zip", None),
    ("a-name-ending-in-a-dot", "dl-url", {}, "https://files.example.org./a.zip", None),
    ("a-name-with-no-dot", "dl-url", {}, "https://intranet/a.zip", None),
    ("an-empty-host", "dl-url", {}, "https:///a.zip", None),
    ("a-fragment", "dl-url", {}, "https://files.example.org/a.zip#x", None),
    ("a-space", "dl-url", {}, "https://files.example.org/a b.zip", None),
    ("a-port-out-of-range", "dl-url", {}, "https://files.example.org:99999/a.zip", None),
    ("an-underscore-in-the-host", "dl-url", {}, "https://a_b.example.org/a.zip", None),
    ("a-dotdot-path", "dl-url", {}, "https://files.example.org/../a.zip", None),
    ("a-name-that-is-not-ascii", "dl-url", {}, "https://b\u00fccher.example.org/a.zip", None),
    ("a-very-long-url", "dl-url", {}, "https://files.example.org/" + "a" * 1100, None),
    ("port-443-spelled-out", "dl-url", {}, "https://files.example.org:443/a.zip", None),
    ("a-port-of-a-service", "dl-url", {}, "https://files.example.org:8443/a.zip", None),
    ("a-query-on-the-first-url", "dl-url", {}, "https://files.example.org/a.zip?x=1", None),
    ("a-host-in-capitals", "dl-url", {}, "https://FILES.example.org/a.zip", None),
    ("an-escape-for-a-slash", "dl-url", {}, "https://files.example.org/a%2fb.zip", None),
    ("an-escape-in-lower-case", "dl-url", {}, "https://files.example.org/a%2e%2e/b", None),
    ("a-host-that-is-not-listed", "dl-host", {}, "https://other.example.org/a.zip", None),
    ("a-subdomain-of-a-listed-host", "dl-host", {}, "https://evil.files.example.org/a.zip", None),
    ("a-host-that-ends-like-a-listed-one", "dl-host", {}, "https://notfiles.example.org/a.zip", None),
    ("a-listed-host-as-the-start-of-another", "dl-host", {}, "https://files.example.org.evil.org/a.zip", None),
    ("resolves-to-loopback", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["127.0.0.1"]}),
    ("resolves-to-a-public-and-a-private-address", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: [GOOD_ADDRESS, "10.0.0.1"]}),
    ("resolves-to-a-private-address-after-public-ones", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["8.8.8.8", "1.1.1.1", "169.254.169.254"]}),
    ("resolves-to-ipv4-mapped-loopback", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["::ffff:127.0.0.1"]}),
    ("resolves-to-ipv4-mapped-public", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["::ffff:8.8.8.8"]}),
    ("resolves-to-nat64-public", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["64:ff9b::808:808"]}),
    ("resolves-to-6to4", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["2002:808:808::1"]}),
    ("resolves-to-teredo", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["2001:0:4136:e378:8000:63bf:3fff:fdd2"]}),
    ("resolves-to-ipv4-compatible", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["::8.8.8.8"]}),
    ("resolves-to-a-range-that-no-list-has-heard-of", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["4000::1"]}),
    ("resolves-to-azure-host-service", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["168.63.129.16"]}),
    ("resolves-to-multicast", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["224.0.0.1"]}),
    ("resolves-to-an-address-with-a-zone", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["2606:4700::1%eth0"]}),
    ("does-not-resolve", "dl-unreachable", {}, GOOD_URL, {GOOD_HOST: socket.gaierror(-2, "no name")}),
    ("resolves-to-nothing", "dl-unreachable", {}, GOOD_URL, {GOOD_HOST: []}),
    ("resolves-to-text-that-is-no-address", "dl-host-private", {}, GOOD_URL, {GOOD_HOST: ["files.example.org"]}),
    ("resolves-to-something-that-is-not-text", "dl-unreachable", {}, GOOD_URL, {GOOD_HOST: [b"\x7f\x00\x00\x01"]}),
    ("redirect-to-a-private-address", "dl-url", {A_ZIP: redirect("https://10.0.0.1/a.zip")}, GOOD_URL, None),
    ("redirect-to-the-metadata-address", "dl-url", {A_ZIP: redirect("https://169.254.169.254/latest/meta-data/")}, GOOD_URL, None),
    ("redirect-to-a-name-that-resolves-private", "dl-host-private", {A_ZIP: redirect("https://internal.example.org/a.zip")}, GOOD_URL,
     {"internal.example.org": ["192.168.1.5"]}),
    ("redirect-to-an-unlisted-host", "dl-host", {A_ZIP: redirect("https://other.example.org/a.zip")}, GOOD_URL, None),
    ("redirect-to-a-listed-host-on-another-port", "dl-url", {A_ZIP: redirect("https://cdn.example.org:8443/b.zip")}, GOOD_URL, None),
    ("redirect-to-port-443-spelled-out", "dl-url", {A_ZIP: redirect("https://cdn.example.org:443/b.zip")}, GOOD_URL, None),
    ("redirect-with-a-fragment", "dl-url", {A_ZIP: redirect("https://cdn.example.org/b.zip#x")}, GOOD_URL, None),
    ("redirect-with-a-relative-path-and-a-fragment", "dl-url", {A_ZIP: redirect("/b#x")}, GOOD_URL, None),
    ("redirect-with-a-quote-in-the-query", "dl-url", {A_ZIP: redirect('https://cdn.example.org/b.zip?a="b"')}, GOOD_URL, None),
    ("redirect-with-a-bad-escape-in-the-query", "dl-url", {A_ZIP: redirect("https://cdn.example.org/b.zip?a=%zz")}, GOOD_URL, None),
    ("redirect-with-a-bare-percent-sign-in-the-query", "dl-url", {A_ZIP: redirect("https://cdn.example.org/b.zip?a=%")}, GOOD_URL, None),
    ("redirect-with-an-escaped-backslash-in-the-path", "dl-url", {A_ZIP: redirect("https://cdn.example.org/a%5Cb")}, GOOD_URL, None),
    ("redirect-with-a-dotdot-path", "dl-url", {A_ZIP: redirect("https://cdn.example.org/a/../b")}, GOOD_URL, None),
    ("redirect-in-capitals", "dl-scheme", {A_ZIP: redirect("HTTPS://cdn.example.org/b.zip")}, GOOD_URL, None),
    ("redirect-to-http", "dl-scheme", {A_ZIP: redirect("http://files.example.org/a.zip")}, GOOD_URL, None),
    ("redirect-to-file", "dl-scheme", {A_ZIP: redirect("file:///etc/passwd")}, GOOD_URL, None),
    ("redirect-to-gopher", "dl-scheme", {A_ZIP: redirect("gopher://x/")}, GOOD_URL, None),
    ("redirect-with-credentials", "dl-url", {A_ZIP: redirect("https://user:pass@other.example.org/a.zip")}, GOOD_URL, None),
    ("redirect-with-credentials-that-hide-the-host", "dl-url", {A_ZIP: redirect("https://files.example.org@evil.example.org/")}, GOOD_URL, None),
    ("redirect-to-localhost", "dl-url", {A_ZIP: redirect("https://localhost:8080/")}, GOOD_URL, None),
    ("redirect-without-a-location", "dl-redirect-form", {A_ZIP: http(302, b"", [], reason="Found")}, GOOD_URL, None),
    ("redirect-with-two-locations", "dl-redirect-form", {A_ZIP: http(302, b"", ["Location: /a", "Location: /b"], reason="Found")}, GOOD_URL, None),
    ("redirect-with-an-empty-location", "dl-redirect-form", {A_ZIP: http(302, b"", ["Location:"], reason="Found")}, GOOD_URL, None),
    ("redirect-to-a-relative-path", "dl-redirect-form", {A_ZIP: redirect("other.zip")}, GOOD_URL, None),
    ("redirect-to-a-path-with-no-scheme-and-a-host", "dl-redirect-form", {A_ZIP: redirect("//evil.example.org/a.zip")}, GOOD_URL, None),
    ("redirect-to-a-very-long-location", "dl-redirect-form", {A_ZIP: redirect("/" + "a" * 3000)}, GOOD_URL, None),
    ("a-fourth-redirect", "dl-redirects", hops(4), GOOD_URL, None),
    ("a-ninth-redirect", "dl-redirects", hops(9), GOOD_URL, None),
    ("a-redirect-to-itself", "dl-redirects", {A_ZIP: redirect("/a.zip")}, GOOD_URL, None),
    ("not-found", "dl-status", {A_ZIP: http(404, b"no", reason="Not Found")}, GOOD_URL, None),
    ("a-server-error", "dl-status", {A_ZIP: http(500, b"no", reason="Error")}, GOOD_URL, None),
    ("partial-content", "dl-status", {A_ZIP: http(206, b"no", reason="Partial")}, GOOD_URL, None),
    ("continue-as-the-answer", "dl-status", {A_ZIP: http(100, b"", reason="Continue")}, GOOD_URL, None),
    ("not-modified", "dl-status", {A_ZIP: http(304, b"", reason="Not Modified")}, GOOD_URL, None),
    ("not-http", "dl-response", {A_ZIP: b"SSH-2.0-OpenSSH\r\n\r\n"}, GOOD_URL, None),
    ("a-status-line-of-http-2", "dl-response", {A_ZIP: b"HTTP/2 200\r\n\r\n"}, GOOD_URL, None),
    ("a-header-line-without-a-colon", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nbad header\r\n\r\n"}, GOOD_URL, None),
    ("a-folded-header", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nX-A: a\r\n b\r\n\r\n"}, GOOD_URL, None),
    ("a-long-header-line-that-is-not-ascii", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nX-A:" + b" " * 6000 + b"\x80\r\n\r\n"}, GOOD_URL, None),
    ("a-header-that-never-ends", "dl-response", {A_ZIP: [b"HTTP/1.1 200 OK\r\n"] + [b"X-A: " + b"a" * 1000 + b"\r\n"] * 40}, GOOD_URL, None),
    ("the-answer-ends-in-the-header", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\n"}, GOOD_URL, None),
    ("a-content-encoding", "dl-response", {A_ZIP: http(200, b"abc", ["Content-Encoding: gzip"])}, GOOD_URL, None),
    ("a-content-length-and-chunks", "dl-response",
     {A_ZIP: b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n"}, GOOD_URL, None),
    ("a-transfer-encoding-that-is-not-only-chunked", "dl-response",
     {A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip, chunked\r\n\r\n0\r\n\r\n"}, GOOD_URL, None),
    ("two-different-content-lengths", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nContent-Length: 4\r\n\r\nabc"}, GOOD_URL, None),
    ("a-content-length-that-is-no-number", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nContent-Length: -1\r\n\r\nabc"}, GOOD_URL, None),
    ("a-body-shorter-than-its-length", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nabc"}, GOOD_URL, None),
    ("a-body-longer-than-its-length", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nabc"}, GOOD_URL, None),
    ("a-chunk-with-an-extension", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3;x=y\r\nabc\r\n0\r\n\r\n"}, GOOD_URL, None),
    ("a-chunk-size-that-is-no-number", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\nabc\r\n0\r\n\r\n"}, GOOD_URL, None),
    ("a-chunk-that-does-not-end-in-crlf", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabcXX0\r\n\r\n"}, GOOD_URL, None),
    ("chunks-cut-short", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nab"}, GOOD_URL, None),
    ("a-content-length-over-32-mib", "dl-too-big", {A_ZIP: http(200, b"", ["Content-Length: %d" % MORE_THAN_32_MIB], length=False)}, GOOD_URL, None),
    ("a-chunk-size-line-that-never-ends", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n" + b"f" * 20000}, GOOD_URL, None),
    ("the-connection-ends-in-a-chunk-size", "dl-response", {A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3"}, GOOD_URL, None),
    ("too-many-trailer-lines", "dl-response",
     {A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n" + b"X-T: 1\r\n" * 101 + b"\r\n"}, GOOD_URL, None),
    ("a-chunk-over-32-mib", "dl-too-big", {A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n%x\r\n" % MORE_THAN_32_MIB}, GOOD_URL, None),
    ("the-server-stops-answering", "dl-timeout", {A_ZIP: [b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nab", TimeoutError()]}, GOOD_URL, None),
    ("the-connection-breaks", "dl-unreachable", {A_ZIP: [b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nab", ConnectionResetError()]}, GOOD_URL, None),
]


class Network(unittest.TestCase):
    """V4, with the resolver, the connector and the clock faked."""

    def test_each_hostile_url_answer_or_address_is_refused_with_its_code(self):
        for case, code, pages, url, answers in NET_CASES:
            with self.subTest(case):
                net, stop = refused_download(self, pages, code, url, answers)
                if not pages and code in ("dl-scheme", "dl-url", "dl-host"):
                    self.assertEqual((net.resolved, net.connected), ([], []), "refused before anything was looked up")
                if code == "dl-host-private" and not pages:
                    self.assertEqual(net.connected, [], "no connection to a host that has a private address")

    def test_a_certificate_that_is_not_valid_is_refused(self):
        net = FakeNet({A_ZIP: b""})

        def connect(host, port, address, timeout):
            raise ssl.SSLCertVerificationError("certificate verify failed")
        net.connect = connect
        with self.assertRaises(B.Stop) as caught:
            net.downloader().fetch(GOOD_URL)
        self.assertEqual(caught.exception.code, "dl-unreachable")

    def test_every_code_of_the_download_has_a_case(self):
        wanted = {code for code, (rule, _, _) in B.ARCHIVE_CODES.items() if rule == "V4"}
        self.assertEqual(sorted(wanted - {code for _, code, _, _, _ in NET_CASES} - {"dl-hash", "dl-length"}), [])
        ids = [case for case, *_ in NET_CASES]
        self.assertEqual(len(ids), len(set(ids)))

    def test_a_plain_download(self):
        net, body = fetch({A_ZIP: http(200, b"hello")})
        self.assertEqual(body, b"hello")
        self.assertEqual(net.connected, [(GOOD_HOST, 443, GOOD_ADDRESS)])
        self.assertEqual(net.resolved, [GOOD_HOST])
        self.assertTrue(net.connections[0].closed)
        self.assertEqual(net.connections[0].sent, (
            b"GET /a.zip HTTP/1.1\r\nHost: files.example.org\r\nUser-Agent: crate-index-validator\r\nAccept: */*\r\n"
            b"Accept-Encoding: identity\r\nConnection: close\r\n\r\n"))

    def test_a_redirect_may_have_a_query_and_it_is_sent_on_with_no_credentials_or_cookies(self):
        query = "sp=r&sv=2018-11-09&se=2026-12-20T19%3A27%3A39Z&rscd=attachment%3B+filename%3Dx.zip&sig=ab%2Bc%3D&jwt=eyJ0e.eyJ1_2-3.sig-_"
        net, body = fetch({A_ZIP: redirect("https://cdn.example.org/b.zip?" + query), ("cdn.example.org", "/b.zip?" + query): http(200, b"x")})
        self.assertEqual(body, b"x")
        sent = net.connections[1].sent
        self.assertTrue(sent.startswith(b"GET /b.zip?" + query.encode() + b" HTTP/1.1\r\nHost: cdn.example.org\r\n"))
        self.assertNotIn(b"Authorization", sent)
        self.assertNotIn(b"Cookie", sent)
        self.assertEqual(sent.count(b"\r\n"), 7)

    def test_a_github_release_download_in_the_shape_that_github_answers_with(self):
        """The release URL of the example record, one redirect to the host of GitHub's release assets with a long query."""
        first = "https://github.com/someone/http/releases/download/v0.1.0/http-0.1.0.zip"
        query = ("sp=r&sv=2018-11-09&sr=b&spr=https&se=2026-12-20T19%3A27%3A39Z&rscd=attachment%3B+filename%3Dhttp-0.1.0.zip"
                 "&rsct=application%2Foctet-stream&skoid=aaaa-bbbb&sktid=cccc&skt=2026-12-20T19%3A26%3A55Z&sks=b&skv=2018-11-09"
                 "&sig=Ab%2Fc%2BdEf%3D&jwt=" + "eyJ0eXAiOiJKV1QifQ." * 20 + "x-_")
        asset = "/github-production-release-asset/123456/0a1b2c3d-1111-2222-3333-444455556666"
        net = FakeNet({("github.com", "/someone/http/releases/download/v0.1.0/http-0.1.0.zip"): redirect("https://release-assets.githubusercontent.com" + asset + "?" + query, 302),
                       ("release-assets.githubusercontent.com", asset + "?" + query): http(200, b"zip bytes")},
                      {"github.com": ["140.82.112.3"], "release-assets.githubusercontent.com": ["185.199.108.133"]})
        net.hosts = ["github.com", "release-assets.githubusercontent.com"]
        self.assertEqual(net.downloader().fetch(first), b"zip bytes")
        self.assertEqual([it[0] for it in net.connected], ["github.com", "release-assets.githubusercontent.com"])

    def test_a_query_in_a_relative_redirect_is_kept_and_the_host_is_the_same(self):
        net, body = fetch({A_ZIP: redirect("/b?x=1"), (GOOD_HOST, "/b?x=1"): http(200, b"b")})
        self.assertEqual((body, net.resolved), (b"b", [GOOD_HOST, GOOD_HOST]))

    def test_every_connection_is_to_port_443_and_the_request_names_the_host_only(self):
        net, _ = fetch({A_ZIP: redirect("https://cdn.example.org/b.zip"), ("cdn.example.org", "/b.zip"): http(200, b"x")})
        self.assertEqual([port for _, port, _ in net.connected], [443, 443])
        self.assertIn(b"Host: files.example.org\r\n", net.connections[0].sent)
        self.assertIn(b"Host: cdn.example.org\r\n", net.connections[1].sent)

    def test_the_connection_goes_to_the_checked_address_and_not_to_the_name(self):
        net, _ = fetch({A_ZIP: http(200, b"x")}, answers={GOOD_HOST: ["8.8.8.8", "8.8.4.4"]})
        self.assertEqual(net.connected, [(GOOD_HOST, 443, "8.8.8.8")])
        for host, port, address in net.connected:
            self.assertNotEqual(address, host)
            self.assertIsNone(B.address_problem(address))

    def test_the_name_is_looked_up_once_so_a_changed_answer_does_not_matter(self):
        """DNS rebinding: the second answer for the name is a private address. The name is not asked a second time."""
        answers = iter([["8.8.8.8"], ["127.0.0.1"], ["127.0.0.1"]])
        net = FakeNet({A_ZIP: http(200, b"x")})
        net.resolve = lambda host, timeout: next(answers)
        self.assertEqual(net.downloader().fetch(GOOD_URL), b"x")
        self.assertEqual(net.connected, [(GOOD_HOST, 443, "8.8.8.8")])

    def test_a_redirect_is_looked_up_and_checked_again(self):
        net, body = fetch({A_ZIP: redirect("https://cdn.example.org/b.zip"), ("cdn.example.org", "/b.zip"): http(200, b"cdn")},
                          answers={"cdn.example.org": ["1.1.1.1"]})
        self.assertEqual(body, b"cdn")
        self.assertEqual(net.resolved, [GOOD_HOST, "cdn.example.org"])
        self.assertEqual(net.connected, [(GOOD_HOST, 443, GOOD_ADDRESS), ("cdn.example.org", 443, "1.1.1.1")])
        self.assertTrue(all(it.closed for it in net.connections))

    def test_the_first_address_may_fail_and_the_next_is_tried_but_only_a_checked_one(self):
        net = FakeNet({A_ZIP: http(200, b"x")}, {GOOD_HOST: ["8.8.8.8", "1.1.1.1"]})
        net.refuse_addresses = {"8.8.8.8"}
        self.assertEqual(net.downloader().fetch(GOOD_URL), b"x")
        self.assertEqual([it[2] for it in net.connected], ["8.8.8.8", "1.1.1.1"])
        net = FakeNet({A_ZIP: http(200, b"x")}, {GOOD_HOST: ["8.8.8.8", "1.1.1.1"]})
        net.refuse_addresses = {"8.8.8.8", "1.1.1.1"}
        with self.assertRaises(B.Stop) as caught:
            net.downloader().fetch(GOOD_URL)
        self.assertEqual(caught.exception.code, "dl-unreachable")

    def test_three_redirects_are_followed_and_the_fourth_is_not(self):
        for count in (0, 1, 2, 3):
            with self.subTest(count):
                self.assertEqual(fetch(hops(count))[1], b"data")
        net, stop = refused_download(self, hops(4), "dl-redirects")
        self.assertEqual(len(net.connections), 4)

    def test_every_redirect_status_is_followed(self):
        for status in (301, 302, 303, 307, 308):
            self.assertEqual(fetch({A_ZIP: redirect("/b", status), (GOOD_HOST, "/b"): http(200, b"b")})[1], b"b")

    def test_a_redirect_to_a_host_that_is_not_listed_is_not_even_looked_up(self):
        net, stop = refused_download(self, {A_ZIP: redirect("https://other.example.org/b.zip")}, "dl-host")
        self.assertEqual(net.resolved, [GOOD_HOST])
        net = FakeNet({A_ZIP: redirect("https://cdn.example.org/b.zip"), ("cdn.example.org", "/b.zip"): http(200, b"x")})
        net.hosts = [GOOD_HOST]
        with self.assertRaises(B.Stop) as caught:
            net.downloader().fetch(GOOD_URL)
        self.assertEqual(caught.exception.code, "dl-host")

    def test_no_word_of_the_server_is_in_a_reason(self):
        mark = "secretmark"
        pages = [
            ({A_ZIP: redirect("https://%s.example.org/x" % mark)}, "dl-host"), ({A_ZIP: redirect("http://%s.example.org/x" % mark)}, "dl-scheme"),
            ({A_ZIP: redirect("ftp://%s/" % mark)}, "dl-scheme"), ({A_ZIP: redirect("//%s.example.org/" % mark)}, "dl-redirect-form"),
            ({A_ZIP: redirect(mark + ".zip")}, "dl-redirect-form"), ({A_ZIP: redirect("https://cdn.example.org/%s?a=%%zz" % mark)}, "dl-url"),
            ({A_ZIP: redirect("https://cdn.example.org:99/" + mark)}, "dl-url"), ({A_ZIP: http(404, b"", reason=mark)}, "dl-status"),
            ({A_ZIP: b"HTTP/1.1 200 OK\r\n%s\r\n\r\n" % mark.encode()}, "dl-response"),
            ({A_ZIP: http(200, b"x", ["Content-Encoding: " + mark])}, "dl-response"),
            ({A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: %s\r\n\r\n" % mark.encode()}, "dl-response"),
            ({A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n%s\r\n" % mark.encode()}, "dl-response"),
            ({A_ZIP: http(302, b"", ["Location: " + mark * 300], reason="Found")}, "dl-redirect-form"),
        ]
        for page, code in pages:
            with self.subTest(code=code):
                refused_download(self, page, code)  # the helper looks for the mark
        for address in (mark, "%s::1" % mark, "1.1.1.1 " + mark):
            refused_download(self, {}, "dl-host-private", answers={GOOD_HOST: [address]})
        refused_download(self, {}, "dl-unreachable", answers={GOOD_HOST: OSError(mark)})

    def test_chunked_and_close_delimited_bodies_and_pieces_of_any_size(self):
        body = bytes(range(256)) * 20
        self.assertEqual(fetch({A_ZIP: chunked(body, 700)})[1], body)
        self.assertEqual(fetch({A_ZIP: chunked(body, 1)})[1], body)
        self.assertEqual(fetch({A_ZIP: b"HTTP/1.1 200 OK\r\n\r\n" + body})[1], body)
        page = http(200, body)
        self.assertEqual(fetch({A_ZIP: [page[:20], page[20:300], page[300:]]})[1], body)
        self.assertEqual(fetch({A_ZIP: [page[i:i + 1] for i in range(len(page))]})[1], body)
        self.assertEqual(fetch({A_ZIP: b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n0\r\nX-T: 1\r\n\r\n"})[1], b"abc")
        self.assertEqual(fetch({A_ZIP: b"HTTP/1.0 200 OK\r\nContent-Encoding: identity\r\nContent-Length: 0\r\n\r\n"})[1], b"")

    def test_a_body_of_exactly_32_mib_is_taken(self):
        self.assertEqual(len(fetch({A_ZIP: http(200, bytes(32 << 20))})[1]), 32 << 20)
        self.assertEqual(len(fetch({A_ZIP: chunked(bytes(32 << 20), 1 << 20)})[1]), 32 << 20)

    def test_one_byte_over_32_mib_is_refused_while_the_body_is_read(self):
        """A server that never stops: the read ends at the first byte past the limit, and does not go on to the end."""
        head = b"HTTP/1.1 200 OK\r\n\r\n"
        net, _ = refused_download(self, {A_ZIP: [head] + [lambda: bytes(1 << 20)] * 100}, "dl-too-big")
        self.assertEqual(net.served, len(head) + (32 << 20) + 1)
        head = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n"
        net, _ = refused_download(self, {A_ZIP: [head] + [lambda: b"100000\r\n" + bytes(1 << 20) + b"\r\n"] * 100}, "dl-too-big")
        self.assertLess(net.served, len(head) + (34 << 20))
        refused_download(self, {A_ZIP: http(200, bytes(MORE_THAN_32_MIB))}, "dl-too-big")
        refused_download(self, {A_ZIP: chunked(bytes(MORE_THAN_32_MIB), 1 << 20)}, "dl-too-big")

    def test_a_content_length_over_the_limit_is_refused_before_one_byte_of_the_body(self):
        head = http(200, b"", ["Content-Length: %d" % MORE_THAN_32_MIB], length=False)
        net, _ = refused_download(self, {A_ZIP: [head, lambda: bytes(1 << 20)]}, "dl-too-big")
        self.assertEqual(net.served, len(head))

    def test_the_size_of_the_record_stops_the_read_at_the_first_byte_past_it(self):
        head = b"HTTP/1.1 200 OK\r\n\r\n"
        net, _ = refused_download(self, {A_ZIP: [head] + [lambda: bytes(1 << 16)] * 100000}, "dl-length", size=1000)
        self.assertEqual(net.served, len(head) + 1001)
        refused_download(self, {A_ZIP: http(200, bytes(1001))}, "dl-length", size=1000)
        refused_download(self, {A_ZIP: chunked(bytes(1001), 500)}, "dl-length", size=1000)
        self.assertEqual(len(fetch({A_ZIP: http(200, bytes(1000))}, size=1000)[1]), 1000)
        self.assertEqual(len(fetch({A_ZIP: http(200, bytes(999))}, size=1000)[1]), 999)  # shorter: the length check comes after

    def test_the_time_limit_is_for_the_whole_download_not_for_each_read(self):
        """Each read is quick (one second) and the body is endless: the limit still ends it."""
        head = http(200, b"", ["Content-Length: 1000000"], length=False)
        net, _ = refused_download(self, {A_ZIP: [head] + [lambda: b"x"] * 10000}, "dl-timeout", tick=1.0, seconds=30)
        self.assertLessEqual(net.served, len(head) + 30)
        self.assertGreaterEqual(net.clock.now - 1000.0, 30)

    def test_spaces_and_tabs_around_the_value_of_a_header_are_not_part_of_it(self):
        net = FakeNet({A_ZIP: b"HTTP/1.1 200 OK\r\nContent-Length: \t 3 \t\r\nX-Empty:\r\nX-Blank:   \r\n\r\nabc"})
        self.assertEqual(net.downloader().fetch(GOOD_URL), b"abc")
        net = FakeNet({A_ZIP: b"HTTP/1.1 302 Found\r\nLocation:   /h1 \t\r\nContent-Length: 0\r\n\r\n", (GOOD_HOST, "/h1"): http(200, b"moved")})
        self.assertEqual(net.downloader().fetch(GOOD_URL), b"moved")

    def test_a_read_that_ends_after_the_limit_is_too_late_even_if_nothing_more_is_needed(self):
        refused_download(self, {A_ZIP: http(200, b"complete in one piece")}, "dl-timeout", tick=100.0, seconds=60)

    def test_a_server_that_is_slow_in_the_header_is_stopped(self):
        refused_download(self, {A_ZIP: [b"HTTP/1.1 200 OK\r\n"] + [lambda: b"X: y\r\n"] * 1000}, "dl-timeout", tick=1.0, seconds=20)

    def test_redirects_share_the_one_time_limit(self):
        refused_download(self, hops(3), "dl-timeout", tick=5.0, seconds=12)

    def test_the_lookup_is_inside_the_time_limit(self):
        net = FakeNet({A_ZIP: http(200, b"x")})
        net.lookup_seconds = 100.0
        with self.assertRaises(B.Stop) as caught:
            net.downloader(seconds=60).fetch(GOOD_URL)
        self.assertEqual(caught.exception.code, "dl-timeout")
        self.assertEqual(net.connected, [], "no connection after a lookup that took the whole time")
        # the limit that nobody names is 60 seconds
        net = FakeNet({A_ZIP: http(200, b"x")})
        net.lookup_seconds = 59.0
        self.assertEqual(net.downloader().fetch(GOOD_URL), b"x")
        net = FakeNet({A_ZIP: http(200, b"x")})
        net.lookup_seconds = 61.0
        with self.assertRaises(B.Stop) as caught:
            net.downloader().fetch(GOOD_URL)
        self.assertEqual(caught.exception.code, "dl-timeout")

    def test_the_lookup_gets_the_time_that_is_left_and_a_lookup_that_gives_up_is_a_timeout(self):
        net = FakeNet({A_ZIP: redirect("https://cdn.example.org/b.zip"), ("cdn.example.org", "/b.zip"): http(200, b"x")})
        net.lookup_seconds = 10.0
        net.downloader(seconds=60).fetch(GOOD_URL)
        self.assertEqual(net.lookup_timeouts, [60.0, 50.0])
        net = FakeNet({A_ZIP: http(200, b"x")}, {GOOD_HOST: TimeoutError("the lookup took too long")})
        with self.assertRaises(B.Stop) as caught:
            net.downloader().fetch(GOOD_URL)
        self.assertEqual(caught.exception.code, "dl-timeout")

    def test_a_failed_download_is_one_refusal_and_not_a_retry(self):
        addresses = ["8.8.8.8", "1.1.1.1", "9.9.9.9", "8.8.4.4", "4.4.4.4"]
        net = FakeNet({A_ZIP: http(200, b"x")}, {GOOD_HOST: addresses})
        net.refuse_addresses = set(addresses)
        with self.assertRaises(B.Stop) as caught:
            net.downloader().fetch(GOOD_URL)
        self.assertEqual(caught.exception.code, "dl-unreachable")
        self.assertEqual(net.resolved, [GOOD_HOST], "one lookup")
        self.assertEqual(len(net.connected), 4, "at most four addresses of that one lookup")

    def test_the_connection_gets_the_time_that_is_left(self):
        net = FakeNet({A_ZIP: http(200, b"x")}, tick=1.0)
        seconds, original = [], net.connect
        net.connect = lambda host, port, address, timeout: seconds.append(timeout) or original(host, port, address, timeout)
        net.downloader(seconds=30).fetch(GOOD_URL)
        self.assertEqual(seconds, [30.0])
        times = net.connections[0].timeouts
        self.assertTrue(times and all(0 < t <= 30 for t in times))
        self.assertEqual(times, sorted(times, reverse=True))

    def test_time_runs_out_between_two_addresses(self):
        net = FakeNet({A_ZIP: http(200, b"x")}, {GOOD_HOST: ["8.8.8.8", "1.1.1.1"]})

        def connect(host, port, address, timeout):
            net.clock.now += 100
            raise ConnectionRefusedError()
        net.connect = connect
        with self.assertRaises(B.Stop) as caught:
            net.downloader(seconds=60).fetch(GOOD_URL)
        self.assertEqual(caught.exception.code, "dl-timeout")

    def test_a_connection_that_breaks_when_the_request_is_sent_or_closed(self):
        net = FakeNet({A_ZIP: http(200, b"x")})
        original = net.connect

        def connect(host, port, address, timeout):
            connection = original(host, port, address, timeout)

            def broken(data):
                raise BrokenPipeError()
            connection.sendall = broken
            return connection
        net.connect = connect
        with self.assertRaises(B.Stop) as caught:
            net.downloader().fetch(GOOD_URL)
        self.assertEqual(caught.exception.code, "dl-unreachable")
        net = FakeNet({A_ZIP: http(200, b"x")})
        original = net.connect

        def connect(host, port, address, timeout):
            connection = original(host, port, address, timeout)
            connection.close = lambda: (_ for _ in ()).throw(OSError("already closed"))
            return connection
        net.connect = connect
        self.assertEqual(net.downloader().fetch(GOOD_URL), b"x")

    def test_the_time_a_connection_takes_counts(self):
        net = FakeNet({A_ZIP: http(200, b"x")})
        original = net.connect
        net.connect = lambda host, port, address, timeout: setattr(net.clock, "now", net.clock.now + 100) or original(host, port, address, timeout)
        with self.assertRaises(B.Stop) as caught:
            net.downloader(seconds=60).fetch(GOOD_URL)
        self.assertEqual(caught.exception.code, "dl-timeout")

    def test_download_archive_checks_the_hash_and_the_length_against_the_record(self):
        data = zip_bytes(base())
        record = record_for(data)
        pages = {("example.org", "/larger-0.1.0.zip"): http(200, data)}
        net = FakeNet(pages)
        self.assertEqual(B.download_archive(net.downloader(), record), data)
        self.assertEqual(net.resolved, ["example.org"], "the url of the record is the one that is fetched")
        for change, code in ((dict(sha256="0" * 64), "dl-hash"), (dict(size=len(data) + 1), "dl-length"), (dict(size=len(data) - 1), "dl-length")):
            with self.subTest(change):
                with self.assertRaises(B.Stop) as caught:
                    B.download_archive(FakeNet(pages).downloader(), dict(record, **change))
                self.assertEqual(caught.exception.code, code)

    def test_check_download_gives_the_hash_of_what_came_even_when_it_is_refused(self):
        data = zip_bytes(base())
        record = record_for(data)
        pages = {("example.org", "/larger-0.1.0.zip"): http(200, data)}
        verdict, digest = B.check_download(FakeNet(pages).downloader(), NAME, record)
        self.assertEqual((verdict.status, digest), ("ok", hashlib.sha256(data).hexdigest()))
        verdict, digest = B.check_download(FakeNet(pages).downloader(), NAME, dict(record, sha256="0" * 64))
        self.assertEqual((verdict.status, verdict.code, digest), ("refuse", "dl-hash", hashlib.sha256(data).hexdigest()))
        bad = zip_bytes(base([entry(PREFIX + "/../escape", b"x")]))
        verdict, digest = B.check_download(FakeNet({("example.org", "/larger-0.1.0.zip"): http(200, bad)}).downloader(), NAME, record_for(bad))
        self.assertEqual((verdict.code, digest), ("zip-name-dots", hashlib.sha256(bad).hexdigest()))
        verdict, digest = B.check_download(FakeNet({}, {"example.org": ["10.0.0.1"]}).downloader(), NAME, record)
        self.assertEqual((verdict.code, digest), ("dl-host-private", None))

    def test_a_download_then_the_archive_rules_are_one_chain(self):
        data = zip_bytes(base([entry(PREFIX + "/../escape", b"x")]))
        record = record_for(data)
        got = B.download_archive(FakeNet({("example.org", "/larger-0.1.0.zip"): http(200, data)}).downloader(), record)
        with self.assertRaises(B.Stop) as caught:
            B.check_archive(got, NAME, VERS, record)
        self.assertEqual(caught.exception.code, "zip-name-dots")


class Addresses(unittest.TestCase):
    NOT_PUBLIC = [
        "0.0.0.0", "0.1.2.3", "10.0.0.1", "10.255.255.255", "100.64.0.1", "100.127.255.255", "127.0.0.1", "127.255.255.254", "169.254.169.254",
        "172.16.0.1", "172.31.255.255", "192.0.0.1", "192.0.2.1", "192.88.99.1", "192.168.0.1", "198.18.0.1", "198.19.255.255", "198.51.100.1",
        "203.0.113.1", "224.0.0.1", "239.255.255.255", "240.0.0.1", "255.255.255.255", "168.63.129.16",
        "::", "::1", "::2", "::7f00:1", "::127.0.0.1", "fe80::1", "fe80::1%eth0", "febf::1", "fc00::1", "fd12:3456::1", "fec0::1", "ff02::1", "ff0e::1",
        "100::1", "2001:db8::1", "2001::1", "2001:0:4136:e378:8000:63bf:3fff:fdd2", "2001:10::1", "2002::1", "2002:a00:1::1", "2002:808:808::1",
        "2002:7f00:1::1", "3fff::1", "64:ff9b:1::1",
        "::ffff:127.0.0.1", "::ffff:10.0.0.1", "::ffff:169.254.169.254", "::ffff:192.168.0.1", "::ffff:0.0.0.0", "::ffff:7f00:1",
        "64:ff9b::a00:1", "64:ff9b::7f00:1", "64:ff9b::a9fe:a9fe", "64:ff9b::c0a8:1",
        # what carries a public IPv4 address, or is outside 2000::/3, is refused too
        "::ffff:8.8.8.8", "::ffff:1.1.1.1", "64:ff9b::808:808", "64:ff9b::101:101", "::8.8.8.8", "::808:808", "2002:808:808::1",
        "4000::1", "8000::1", "c000::1", "e000::1", "3fff:fff::1", "192.88.99.255", "224.0.0.251", "239.1.1.1",
        "", " ", "localhost", "example.org", "1.2.3", "256.1.1.1", "1.2.3.4.5", "0x7f.0.0.1", "127.1", "2130706433", "[::1]", "::1/128", "1.1.1.1 ",
    ]
    PUBLIC = ["1.1.1.1", "8.8.8.8", "93.184.216.34", "168.63.129.15", "168.63.129.17",
              "100.63.255.255", "100.128.0.1", "172.15.255.255", "172.32.0.1", "192.0.1.1", "192.169.0.1",
              "198.17.255.255", "198.20.0.1", "223.255.255.255", "2606:4700:4700::1111", "2a00:1450:4001::200e", "2620:fe::fe",
              "2001:4860:4860::8888", "2600::1", "2a03:2880::1", "2400:cb00::1"]

    def test_what_is_not_public(self):
        for address in self.NOT_PUBLIC:
            with self.subTest(address):
                self.assertIsNotNone(B.address_problem(address))

    def test_what_is_public(self):
        for address in self.PUBLIC:
            with self.subTest(address):
                self.assertIsNone(B.address_problem(address))

    SPECIAL = ["0.0.0.0/8", "10.0.0.0/8", "100.64.0.0/10", "127.0.0.0/8", "169.254.0.0/16", "172.16.0.0/12", "192.0.0.0/24", "192.0.2.0/24",
               "192.88.99.0/24", "192.168.0.0/16", "198.18.0.0/15", "198.51.100.0/24", "203.0.113.0/24", "224.0.0.0/4", "240.0.0.0/4",
               "168.63.129.16/32", "::/3", "4000::/2", "8000::/1", "2001::/23", "2001:db8::/32", "2002::/16", "3fff::/20", "fc00::/7"]

    def test_each_special_range_is_refused_at_its_edges_and_middle(self):
        """The table is written out here, apart from the module's own, and holds on every Python the gate runs."""
        import ipaddress
        for text in self.SPECIAL:
            net = ipaddress.ip_network(text)
            for ip in (net[0], net[-1], net[net.num_addresses // 2]):
                with self.subTest(text, ip=str(ip)):
                    self.assertIsNotNone(B.address_problem(str(ip)))

    def test_what_is_just_outside_a_special_range_is_taken(self):
        for address in ("9.255.255.255", "11.0.0.0", "100.63.255.255", "100.128.0.0", "126.255.255.255", "128.0.0.0", "169.253.255.255", "169.255.0.0",
                        "172.15.255.255", "172.32.0.0", "192.0.1.0", "192.167.255.255", "192.169.0.0", "198.17.255.255", "198.20.0.0", "223.255.255.254",
                        "168.63.129.15", "168.63.129.17"):
            with self.subTest(address):
                self.assertIsNone(B.address_problem(address))

    def test_an_ipv6_address_is_taken_only_in_2000_3(self):
        for text in ("2000::1", "2606:4700:4700::1111", "3fee::1"):
            self.assertIsNone(B.address_problem(text), text)
        for text in ("1fff:ffff:ffff:ffff:ffff:ffff:ffff:ffff", "4000::", "ffff::1"):
            self.assertIsNotNone(B.address_problem(text), text)

    def test_the_ranges_that_the_python_version_may_not_know_are_in_the_module_s_own_list(self):
        import ipaddress
        for text in ("168.63.129.16/32", "192.88.99.0/24", "3fff::/20"):
            self.assertIn(ipaddress.ip_network(text), B._ALSO_NOT_PUBLIC)

    def test_the_reason_is_a_fixed_text_that_names_no_address(self):
        for address in ("::ffff:10.0.0.1", "64:ff9b::7f00:1", "10.0.0.1", "fe80::1%eth0", "not an address"):
            self.assertNotIn(address.split("%")[0], B.address_problem(address))


class ArchiveCommand(unittest.TestCase):
    """`crate_index.py archive`: the same checks from the command line."""

    def run_cli(self, *argv):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            try:
                code = B.main(list(argv))
            except SystemExit as stop:
                code = stop.code
        return code, out.getvalue(), err.getvalue()

    def files(self, tmp, data, record=None):
        zip_path, record_path = Path(tmp) / "larger-0.1.0.zip", Path(tmp) / "record.json"
        zip_path.write_bytes(data)
        record_path.write_bytes(B.line_bytes(record if record is not None else record_for(data)))
        return str(record_path), str(zip_path)

    def test_a_good_archive_is_ok(self):
        with tempfile.TemporaryDirectory() as tmp:
            record, path = self.files(tmp, zip_bytes(base()))
            code, out, err = self.run_cli("archive", NAME, record, "--file", path)
            self.assertEqual((code, err), (0, ""))
            self.assertTrue(out.startswith("ok: the archive of larger 0.1.0 has 2 entries and "), out)
            code, out, _ = self.run_cli("archive", NAME, record, "--file", path, "--json")
            self.assertEqual((code, json.loads(out)["status"]), (0, "ok"))

    def test_a_hostile_archive_is_refused_with_exit_1_and_its_code_and_rule(self):
        with tempfile.TemporaryDirectory() as tmp:
            record, path = self.files(tmp, zip_bytes(base([entry(PREFIX + "/src/link.rt", b"lib.rt", attr=0o120777 << 16)])))
            code, out, err = self.run_cli("archive", NAME, record, "--file", path)
            self.assertEqual((code, err), (1, ""))
            self.assertTrue(out.startswith("refuse zip-symlink: "), out)
            code, out, _ = self.run_cli("archive", NAME, record, "--file", path, "--json")
            self.assertEqual((code, json.loads(out)["code"], json.loads(out)["rule"]), (1, "zip-symlink", "V5"))

    def test_the_other_rules_have_their_rule_in_the_json(self):
        with tempfile.TemporaryDirectory() as tmp:
            data = zip_bytes(base())
            record, path = self.files(tmp, data, dict(record_for(data), sha256="1" * 64))
            code, out, _ = self.run_cli("archive", NAME, record, "--file", path, "--json")
            self.assertEqual((code, json.loads(out)["code"], json.loads(out)["rule"]), (1, "dl-hash", "V4"))
            data = zip_bytes(base(manifest=manifest_bytes(dict(MANIFEST, rattle="0" * 40))))
            record, path = self.files(tmp, data, record_for(data))
            code, out, _ = self.run_cli("archive", NAME, record, "--file", path, "--json")
            self.assertEqual((code, json.loads(out)["code"], json.loads(out)["rule"]), (1, "manifest-mismatch", "V6"))

    def test_input_that_cannot_be_read_or_used_is_no_verdict(self):
        with tempfile.TemporaryDirectory() as tmp:
            record, path = self.files(tmp, zip_bytes(base()))
            self.assertEqual(self.run_cli("archive", NAME, record, "--file", tmp + "/nope")[0], 3)
            self.assertEqual(self.run_cli("archive", NAME, tmp + "/nope", "--file", path)[0], 3)
            self.assertEqual(self.run_cli("archive", NAME, record)[0], 3)
            self.assertEqual(self.run_cli("archive", NAME, record, "--file", path, "--download")[0], 3)
            Path(record).write_bytes(B.build_yank("0.1.0", "x"))
            code, _, err = self.run_cli("archive", NAME, record, "--file", path)
            self.assertEqual(code, 3)
            self.assertIn("`version` record", err)
            Path(record).write_bytes(b"{\n")
            self.assertEqual(self.run_cli("archive", NAME, record, "--file", path)[0], 1)  # not JSON: a refusal of the record
            Path(record).write_bytes(B.line_bytes(record_for(zip_bytes(base())))[:-1])
            self.assertEqual(self.run_cli("archive", NAME, record, "--file", path)[0], 3)
            Path(record).write_bytes(b"x" * 5000 + b"\n")
            self.assertEqual(self.run_cli("archive", NAME, record, "--file", path)[0], 3)

    HEAD = "0123456789abcdef0123456789abcdef01234567"

    def index_with_hosts(self, tmp, name="main", hosts="example.org\n"):
        index = Path(tmp) / name
        index.mkdir()
        if hosts is not None:
            (index / "hosts.txt").write_text(hosts, newline="")
        return str(index)

    def test_download_uses_the_url_of_the_record_with_the_system_functions(self):
        data = zip_bytes(base())
        net = FakeNet({("example.org", "/larger-0.1.0.zip"): http(200, data)})
        with tempfile.TemporaryDirectory() as tmp:
            record, _ = self.files(tmp, data)
            index = self.index_with_hosts(tmp)
            with mock.patch.object(B, "system_resolve", net.resolve), mock.patch.object(B, "system_connect", net.connect):
                code, out, err = self.run_cli("archive", NAME, record, "--download", "--index", index)
                self.assertEqual((code, err), (0, ""))
                self.assertTrue(out.startswith("ok: "), out)
                self.assertEqual(net.resolved, ["example.org"])
                net.answers["example.org"] = ["127.0.0.1"]
                code, out, _ = self.run_cli("archive", NAME, record, "--download", "--index", index)
                self.assertEqual((code, out.split(":")[0]), (1, "refuse dl-host-private"))

    def test_the_json_has_number_head_archive_hash_and_verdict_for_every_way_it_ends(self):
        data = zip_bytes(base())
        digest = hashlib.sha256(data).hexdigest()
        net = FakeNet({("example.org", "/larger-0.1.0.zip"): http(200, data)})
        keys = ["number", "head", "archive_sha256", "status", "code", "rule", "detail"]
        with tempfile.TemporaryDirectory() as tmp:
            record, path = self.files(tmp, data)
            index = self.index_with_hosts(tmp)
            args = ("--number", "17", "--head", self.HEAD, "--json")
            with mock.patch.object(B, "system_resolve", net.resolve), mock.patch.object(B, "system_connect", net.connect):
                code, out, err = self.run_cli("archive", NAME, record, "--download", "--index", index, *args)
                got = json.loads(out)
                self.assertEqual((code, err, list(got)), (0, "", keys))
                self.assertEqual((got["number"], got["head"], got["archive_sha256"], got["status"], got["code"], got["rule"]),
                                 (17, self.HEAD, digest, "ok", "", ""))
                # a hash that is not the record's: refused, and the hash of what came is still there
                other, _ = self.files(tmp, data, dict(record_for(data), sha256="1" * 64))
                code, out, _ = self.run_cli("archive", NAME, other, "--download", "--index", index, *args)
                got = json.loads(out)
                self.assertEqual((code, got["code"], got["rule"], got["archive_sha256"], got["number"], got["head"]),
                                 (1, "dl-hash", "V4", digest, 17, self.HEAD))
                # a refusal before any byte came: the hash is null
                net.answers["example.org"] = ["10.0.0.1"]
                code, out, _ = self.run_cli("archive", NAME, record, "--download", "--index", index, *args)
                got = json.loads(out)
                self.assertEqual((code, got["code"], got["archive_sha256"], got["number"]), (1, "dl-host-private", None, 17))
                # an index with no hosts.txt: a refusal with the same keys
                code, out, _ = self.run_cli("archive", NAME, record, "--download", "--index", self.index_with_hosts(tmp, "nohosts", None), *args)
                got = json.loads(out)
                self.assertEqual((code, list(got), got["code"], got["archive_sha256"], got["number"], got["head"]),
                                 (1, keys, "hosts-invalid", None, 17, self.HEAD))
            # --file: the same keys, the hash of the file, and number and head null when they are not given
            record, path = self.files(tmp, data)
            code, out, _ = self.run_cli("archive", NAME, record, "--file", path, "--json")
            got = json.loads(out)
            self.assertEqual((code, list(got), got["number"], got["head"], got["archive_sha256"], got["status"]), (0, keys, None, None, digest, "ok"))

    def test_download_needs_the_index_and_the_options_must_be_well_formed(self):
        with tempfile.TemporaryDirectory() as tmp:
            record, path = self.files(tmp, zip_bytes(base()))
            self.assertEqual(self.run_cli("archive", NAME, record, "--download")[0], 3)
            for bad in (("--number", "x"), ("--number", "-1"), ("--head", "abc"), ("--head", self.HEAD.upper()), ("--head", self.HEAD + "0")):
                self.assertEqual(self.run_cli("archive", NAME, record, "--file", path, *bad)[0], 3, bad)

    def test_a_hosts_file_that_is_not_valid_is_a_refusal_of_the_download(self):
        data = zip_bytes(base())
        net = FakeNet({("example.org", "/larger-0.1.0.zip"): http(200, data)})
        with tempfile.TemporaryDirectory() as tmp:
            record, _ = self.files(tmp, data)
            with mock.patch.object(B, "system_resolve", net.resolve), mock.patch.object(B, "system_connect", net.connect):
                for number, text in enumerate(("example.org", "Example.org\n", "example.org\nexample.org\n", "10.0.0.1\n", "a/b.org\n", "\n"), 1):
                    index = self.index_with_hosts(tmp, "main%d" % number, text)
                    code, out, _ = self.run_cli("archive", NAME, record, "--download", "--index", index)
                    self.assertEqual((code, out.split(":")[0]), (1, "refuse hosts-invalid"), text)
        self.assertEqual(net.resolved, [], "nothing was looked up")

    def test_a_host_that_hosts_txt_does_not_list_is_refused_before_a_lookup(self):
        data = zip_bytes(base())
        net = FakeNet({("example.org", "/larger-0.1.0.zip"): http(200, data)})
        with tempfile.TemporaryDirectory() as tmp:
            record, _ = self.files(tmp, data)
            index = self.index_with_hosts(tmp, hosts="github.com\n")
            with mock.patch.object(B, "system_resolve", net.resolve), mock.patch.object(B, "system_connect", net.connect):
                code, out, _ = self.run_cli("archive", NAME, record, "--download", "--index", index)
        self.assertEqual((code, out.split(":")[0]), (1, "refuse dl-host"))
        self.assertEqual(net.resolved, [])

    def test_system_resolve_gives_up_on_a_lookup_that_hangs_and_passes_the_rest_on(self):
        import threading
        release = threading.Event()

        def hang(*args, **kw):
            release.wait(10)
            return []
        with mock.patch.object(socket, "getaddrinfo", hang):
            started = time.monotonic()
            with self.assertRaises(TimeoutError):
                B.system_resolve("files.example.org", 0.2)
            self.assertLess(time.monotonic() - started, 5)
        release.set()
        one, two = (socket.AF_INET, socket.SOCK_STREAM, 6, "", ("8.8.8.8", 0)), (socket.AF_INET, socket.SOCK_STREAM, 6, "", ("1.1.1.1", 0))
        with mock.patch.object(socket, "getaddrinfo", lambda *args, **kw: [one, two, one]):
            self.assertEqual(B.system_resolve("files.example.org", 5), ["1.1.1.1", "8.8.8.8"])
        with mock.patch.object(socket, "getaddrinfo", side_effect=socket.gaierror(-2, "no name")):
            with self.assertRaises(socket.gaierror):
                B.system_resolve("files.example.org", 5)

    def test_system_connect_goes_to_the_address_with_tls_for_the_name_and_a_floor_of_1_2(self):
        calls = {}

        class Sock:
            closed = False

            def settimeout(self, seconds):
                calls["settimeout"] = seconds

            def close(self):
                self.closed = True

        class Context:
            def wrap_socket(self, sock, server_hostname):
                calls["server_hostname"] = server_hostname
                return ("tls", sock)
        context = Context()
        sock = Sock()
        with mock.patch.object(socket, "create_connection", lambda address, timeout: calls.update(address=address, timeout=timeout) or sock), \
                mock.patch.object(ssl, "create_default_context", lambda: context):
            got = B.system_connect("files.example.org", 443, "93.184.216.34", 12.5)
        self.assertEqual(got, ("tls", sock))
        self.assertEqual((calls["address"], calls["timeout"], calls["server_hostname"]), (("93.184.216.34", 443), 12.5, "files.example.org"))
        self.assertEqual(context.minimum_version, ssl.TLSVersion.TLSv1_2)

        class Failing(Context):
            def wrap_socket(self, sock, server_hostname):
                raise ssl.SSLCertVerificationError("no")
        sock = Sock()
        with mock.patch.object(socket, "create_connection", lambda address, timeout: sock), mock.patch.object(ssl, "create_default_context", Failing):
            with self.assertRaises(ssl.SSLCertVerificationError):
                B.system_connect("files.example.org", 443, "93.184.216.34", 5)
        self.assertTrue(sock.closed, "the socket is closed when TLS fails")

    def test_explain_archive_lists_each_code_once(self):
        code, out, _ = self.run_cli("--explain-archive")
        self.assertEqual(code, 0)
        lines = out.splitlines()
        self.assertEqual([line.split()[0] for line in lines], list(B.ARCHIVE_CODES))
        self.assertEqual(self.run_cli("--explain")[1].splitlines()[0].split()[0], next(iter(B.CODES)))

    def test_only_the_two_real_network_functions_touch_a_socket(self):
        """socket and ssl are imported inside system_resolve and system_connect, and nowhere else, so that no other path can
        reach the network. Both are run by tests with the standard library's calls replaced, and by none against a real server."""
        self.assertEqual(re.findall(r"(?m)^(?:import|from)\s+(?:socket|ssl|threading)\b", SOURCE), [])
        self.assertEqual(re.findall(r"(?m)^    import (socket|ssl|threading)$", SOURCE), ["socket", "threading", "socket", "ssl"])
        inside = {node.name for node in ast.walk(ast.parse(SOURCE)) if isinstance(node, ast.FunctionDef) and any(
            isinstance(it, ast.Import) and any(name.name in ("socket", "ssl") for name in it.names) for it in ast.walk(node))}
        self.assertEqual(inside, {"system_resolve", "system_connect"})


# ---------------------------------------------------------------------------------------------------------------------
# Damage and nonsense: the checker only ever says yes or refuses with a code of its own.


NASTY_NAMES = [PREFIX + "/a", PREFIX + "/a/", PREFIX + "/../a", PREFIX + "/A", PREFIX + "/a/b", PREFIX, "../a", "/a", PREFIX + "\\a", "",
               PREFIX + "/Rattle.json", PREFIX + "/Rattle.json/", PREFIX + "/a.", PREFIX + "//a", PREFIX + "/\x00", PREFIX + "/\u00e9"]


def random_entry(rng, data):
    name = rng.choice(NASTY_NAMES)
    kw = dict(method=rng.choice([0, 0, 8, 8, 8, 9, 12, 99]), flags=rng.choice([0, 0, 0, 8, 1, 0x800, 0x2000]),
              attr=rng.choice([REGULAR, REGULAR, 0o120777 << 16, 0o040755 << 16 | 0x10, 0o010644 << 16, 0, 0x10]),
              made=rng.choice([0x031e, 0x031e, 20, 0x1314]), needed=rng.choice([20, 20, 10, 45]))
    if rng.random() < 0.3:
        kw["descriptor"] = rng.choice(["sig", "nosig"])
    for key in ("crc", "csize", "usize", "local_crc", "local_csize", "local_usize", "offset"):
        if rng.random() < 0.05:
            kw[key] = rng.choice([0, 1, 5, 0xFFFFFFFF, rng.getrandbits(32), 22, 1 << 20])
    for key in ("local_method", "local_flags", "local_time", "local_date"):
        if rng.random() < 0.05:
            kw[key] = rng.choice([0, 1, 8, 9, 0x800, 0xFFFF])
    if rng.random() < 0.05:
        kw["local_name"] = rng.choice(NASTY_NAMES).encode("latin-1", "replace")
    if rng.random() < 0.05:
        kw["packed"] = bytes(rng.getrandbits(8) for _ in range(rng.randint(0, 30)))
    if rng.random() < 0.05:
        kw["extra"] = bytes(rng.getrandbits(8) for _ in range(rng.randint(0, 12)))
    if rng.random() < 0.05:
        kw["local_extra"] = bytes(rng.getrandbits(8) for _ in range(rng.randint(0, 12)))
    return entry(name.encode("latin-1", "replace") if isinstance(name, str) else name, data, **kw)


def damaged(rng, data):
    data = bytearray(data)
    for _ in range(rng.choice([1, 1, 1, 2, 3, 8])):
        kind = rng.randrange(7)
        at = rng.randrange(len(data) + 1)
        if rng.random() < 0.6 and len(data) > 22:  # near a header: the first bytes of the archive, or the last 80
            at = rng.choice([rng.randrange(min(len(data), 70)), max(0, len(data) - 1 - rng.randrange(min(len(data), 80)))])
        if kind == 0 and data:
            data[min(at, len(data) - 1)] ^= 1 << rng.randrange(8)
        elif kind == 1 and data:
            data[min(at, len(data) - 1)] = rng.choice([0, 0xFF, 0x50, 0x4B, 1, 2, 3, 4])
        elif kind == 2:
            del data[at:at + rng.randint(1, 12)]
        elif kind == 3:
            data[at:at] = bytes(rng.getrandbits(8) for _ in range(rng.randint(1, 12)))
        elif kind == 4:
            data = data[:at]
        elif kind == 5:
            start = rng.randrange(len(data) + 1)
            data[at:at] = data[start:start + rng.randint(0, 60)]
        elif data:
            data[min(at, len(data) - 1):min(at, len(data) - 1) + 4] = rng.choice([b"\xff\xff\xff\xff", b"\x00\x00\x00\x00", b"PK\x05\x06", b"PK\x03\x04"])
    return bytes(data)


def zip_seeds():
    seeds = [zip_bytes(base()), zip_bytes(base(method=8)), zip_bytes(base([entry(PREFIX + "/d/", b"", attr=0o040755 << 16 | 0x10)])),
             zip_bytes(base([entry(PREFIX + "/a.rt", b"xyz" * 50, descriptor="sig", method=8), entry(PREFIX + "/b.rt", b"x", descriptor="nosig")])),
             pack_like_check_sh(PACKAGES / "larger"), pack_like_check_sh(PACKAGES / "larger", compression=zipfile.ZIP_DEFLATED, directories=True),
             zip_bytes(base([entry(PREFIX + "/z", b"", method=8, packed=zeros(4 << 20)[0], crc=zeros(4 << 20)[1], usize=4 << 20)]))]
    for case, _, make in ZIP_CASES:
        if "bomb" in case or "10001" in case or "32-mib" in case or "1-mib" in case:
            continue
        made = make()
        seeds.append(made[0] if isinstance(made, tuple) else made)
    return seeds


def run_one(test, data):
    """One input: yes, or a refusal with a code of ours and one line of ASCII. Anything else is raised."""
    try:
        found = B.check_archive(data, NAME, VERS, record_for(data))
    except B.Stop as stop:
        test.assertEqual(stop.status, "refuse")
        test.assertTrue(stop.code in B.ARCHIVE_CODES or stop.code in B.CODES, stop.code)
        test.assertTrue(stop.detail.isascii() and "\n" not in stop.detail and "\r" not in stop.detail, stop.detail)
        return None
    # What this accepts, zipfile reads the same way: the names, the bytes and the CRCs.
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        test.assertIsNone(z.testzip())
        names = z.namelist()
        test.assertEqual(len(names), found.entries)
        test.assertEqual(len({n.casefold().rstrip("/") for n in names}), len(names))
        test.assertTrue(all(n.startswith(PREFIX + "/") and ".." not in n.split("/") and "\\" not in n for n in names))
        test.assertEqual(json.loads(z.read(PREFIX + "/Rattle.json").decode("utf-8")), found.manifest)
        test.assertEqual(sum(i.file_size for i in z.infolist()), found.unpacked)
    return found


class Damage(unittest.TestCase):
    def test_the_seeds_are_what_they_say(self):
        seeds = zip_seeds()
        self.assertGreater(len(seeds), 100)
        taken = [it for it in seeds if self.accepted(it)]
        self.assertGreaterEqual(len(taken), 6)

    def accepted(self, data):
        try:
            B.check_archive(data, NAME, VERS, record_for(data))
            return True
        except B.Stop:
            return False

    def test_truncation_at_every_byte_and_a_flip_of_every_byte_of_good_archives(self):
        for seed in (zip_bytes(base()), zip_bytes(base(method=8)), zip_bytes(base([entry(PREFIX + "/a.rt", b"x", descriptor="sig")]))):
            for cut in range(len(seed)):
                run_one(self, seed[:cut])
            for at in range(len(seed)):
                for bit in (0x01, 0x80):
                    run_one(self, seed[:at] + bytes([seed[at] ^ bit]) + seed[at + 1:])

    def test_the_memory_stays_small_whatever_the_input(self):
        import tracemalloc
        inputs = zip_seeds()[:12] + [zip_bytes(bomb_entries(200 << 20, usize=10)), zip_bytes(bomb_entries(300 << 20))]
        for data in inputs:
            record = record_for(data)
            tracemalloc.start()
            try:
                B.check_archive(data, NAME, VERS, record)
            except B.Stop:
                pass
            finally:
                peak = tracemalloc.get_traced_memory()[1]
                tracemalloc.stop()
            self.assertLess(peak, 16 << 20)

    @staticmethod
    def deep_names(count, length=B.MOST_NAME_BYTES):
        """Entries named NAME-VERS/<four letters>/aaa.../aaa...: no two share a prefix, and each name is as long as a name may
        be, so a check that makes a string for each prefix of each name needs about count * length * parts bytes."""
        letters = itertools.product(string.ascii_lowercase, repeat=4)
        names = [PREFIX + "/" + "".join(four) for _, four in zip(range(count), letters)]
        part = "/" + "a" * 40
        return [entry(PREFIX + "/Rattle.json", manifest_bytes())] + [entry(it + part * ((length - len(it)) // len(part))) for it in names]

    def test_names_that_are_deep_and_all_different_need_memory_of_their_own_size_only(self):
        import tracemalloc
        data = zip_bytes(self.deep_names(2000))
        record = record_for(data)
        tracemalloc.start()
        try:
            found = B.check_archive(data, NAME, VERS, record)
        finally:
            peak = tracemalloc.get_traced_memory()[1]
            tracemalloc.stop()
        self.assertEqual(found.entries, 2001)
        self.assertLess(peak, 32 << 20, "peak %d bytes" % peak)

    def test_the_names_are_checked_in_sorted_order_not_by_neighbors(self):
        # `-` sorts before `/`, so `p/a-b` is between `p/a` and `p/a/c`.
        for order in ([PREFIX + "/p/a", PREFIX + "/p/a-b", PREFIX + "/p/a/c"], [PREFIX + "/p/a/c", PREFIX + "/p/a-b", PREFIX + "/p/a"],
                      [PREFIX + "/p/a-b", PREFIX + "/p/a/c", PREFIX + "/p/a"], [PREFIX + "/p/a", PREFIX + "/p/a/c/d"],
                      [PREFIX + "/p/A", PREFIX + "/p/a/c"], [PREFIX + "/p/a/c", PREFIX + "/p/A"]):
            with self.subTest(order=order):
                data = zip_bytes(base([entry(it) for it in order]))
                refusal(self, data, "zip-name-conflict")
        # A file `p/a` and a folder `p/a/` of its own are one name twice, and a folder with something in it is fine.
        refusal(self, zip_bytes(base([entry(PREFIX + "/p/a"), entry(PREFIX + "/p/a/", attr=FOLDER)])), "zip-name-duplicate")
        for order in ([PREFIX + "/p/a/", PREFIX + "/p/a/c"], [PREFIX + "/p/a/c", PREFIX + "/p/a/"], [PREFIX + "/p/a-b", PREFIX + "/p/a/c"]):
            with self.subTest(order=order):
                check(zip_bytes(base([entry(it, attr=FOLDER) if it.endswith("/") else entry(it) for it in order])))

    def test_the_reason_for_a_file_that_is_a_folder_names_both_entries(self):
        reason = refusal(self, zip_bytes(base([entry(PREFIX + "/p/a"), entry(PREFIX + "/p/a-b"), entry(PREFIX + "/p/a/c")])), "zip-name-conflict").detail
        self.assertIn("larger-0.1.0/p/a", reason)
        self.assertIn("larger-0.1.0/p/a/c", reason)

    def test_the_comment_of_an_entry_is_taken_and_the_comment_of_the_archive_is_not(self):
        check(zip_bytes(base([entry(PREFIX + "/c.rt", b"x", comment=b"a comment")])))
        refusal(self, zip_bytes(base(), comment=b"a comment"), "zip-structure")

    def test_a_local_header_that_needs_a_newer_reader_is_refused_like_the_directory_s_copy(self):
        refusal(self, zip_bytes(base([entry(PREFIX + "/c.rt", b"x", local_needed=45)])), "zip-feature")

    def test_random_damage_and_random_archives(self):
        count = int(os.environ.get("CARGO_RATTLE_FUZZ", "3000"))
        seeds = zip_seeds()
        rng = random.Random(int(os.environ.get("CARGO_RATTLE_FUZZ_SEED", "20261220")))
        taken = longest = 0
        import time
        for number in range(count):
            if rng.random() < 0.5:
                data = damaged(rng, rng.choice(seeds))
            else:
                data = zip_bytes([random_entry(rng, rng.choice([b"", b"x", manifest_bytes(), b"abc" * 40])) for _ in range(rng.randint(0, 4))] +
                                 ([entry(PREFIX + "/Rattle.json", manifest_bytes(), method=rng.choice([0, 8]))] if rng.random() < 0.7 else []),
                                 comment=b"" if rng.random() < 0.9 else b"c",
                                 end=rng.choice([None, None, None, dict(total=rng.randrange(5)), dict(offset=rng.randrange(300))]))
            started = time.perf_counter()
            taken += run_one(self, data) is not None
            longest = max(longest, time.perf_counter() - started)
        self.assertLess(longest, 5.0)
        if count >= 3000:
            self.assertGreater(taken, 0)


if __name__ == "__main__":
    unittest.main()
