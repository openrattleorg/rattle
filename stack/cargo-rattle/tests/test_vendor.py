# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for `cargo rattle vendor`: the folders it writes, what it prints, what a
second run does, and each refusal. No test opens a connection: a download is a
replaced function that serves a local file and fails on any other address.

Run: python3 -m unittest discover -s tests -v
"""

import email.message
import hashlib
import io
import json
import socket
import tempfile
import unittest
import urllib.error
import urllib.request
import urllib.response
import zipfile
from pathlib import Path
from unittest import mock

from test_cargo_rattle import _cwd, cargo_rattle, run_cargo_rattle
from test_metadata import no_network, write_program


def make_archive(folder, name, version, files=None, requires=None, manifest_name=None,
                 extra_names=()):
    """NAME-VERSION.zip in FOLDER with a manifest and FILES (a dict of path to text).
    Returns (path, sha256)."""
    top = "%s-%s" % (name, version)
    manifest = {"name": manifest_name or name, "version": version,
                "crates": {name: {"path": "."}}}
    if requires is not None:
        manifest["requires"] = requires
    path = Path(folder) / (top + ".zip")
    with zipfile.ZipFile(path, "w") as z:
        z.writestr(top + "/Rattle.json", json.dumps(manifest))
        for rel, text in (files or {"src/lib.rt": "pub fn f() {}\n"}).items():
            z.writestr(top + "/" + rel, text)
        for raw in extra_names:
            z.writestr(raw, "x")
    return path, hashlib.sha256(path.read_bytes()).hexdigest()


def served(answer):
    """Every download gets what `answer(url)` gives: bytes, or an exception it raises. No
    connection is opened."""
    class Reply(io.BytesIO):
        def info(self):
            return {}

    def open_(_self, request, *_args, **_kwargs):
        return Reply(answer(getattr(request, "full_url", request)))

    return mock.patch.object(urllib.request.OpenerDirector, "open", open_)


class VendorTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.dir = Path(self._tmp.name)
        self.prog = self.dir / "prog"
        self.prog.mkdir()
        self.cache = self.dir / "cache"
        self.cache.mkdir()

    def file_entry(self, name, version="0.1.0", **kw):
        path, digest = make_archive(self.cache, name, version, **kw)
        return {"version": version, "url": path.as_uri(), "sha256": digest}

    def https_entry(self, name, version="0.1.0", **kw):
        _, digest = make_archive(self.cache, name, version, **kw)
        return {"version": version, "sha256": digest,
                "url": "https://example.org/%s-%s.zip" % (name, version)}

    def vendor(self, *argv, code=0):
        with mock.patch.object(urllib.request, "urlopen", no_network), \
                mock.patch.object(urllib.request, "urlretrieve", no_network), \
                mock.patch.object(socket, "create_connection", no_network), \
                _cwd(self.prog):
            got, out, err = run_cargo_rattle("vendor", *argv)
        self.assertEqual(got, code, err)
        return out, err

    def snippet(self, out):
        return json.loads(out)["packages"]

    def test_every_package_is_copied_into_its_folder_and_the_paths_are_printed(self):
        write_program(self.prog, {
            "http": self.file_entry("http", files={"src/lib.rt": "A\n", "specs/s.antt": "B\n"}),
            "core": self.file_entry("core")})
        out, err = self.vendor()
        vendor = self.prog / "vendor"
        self.assertEqual((vendor / "http" / "src" / "lib.rt").read_text(), "A\n")
        self.assertEqual((vendor / "http" / "specs" / "s.antt").read_text(), "B\n")
        self.assertTrue((vendor / "http" / "Rattle.json").is_file())
        self.assertTrue((vendor / "core" / "Rattle.json").is_file())
        self.assertFalse((vendor / "http-0.1.0").exists())  # the top folder is not kept
        self.assertEqual(self.snippet(out), {
            "core": {"version": "0.1.0", "path": "vendor/core"},
            "http": {"version": "0.1.0", "path": "vendor/http"}})
        self.assertIn("vendored http 0.1.0", err)
        self.assertIn("vendored core 0.1.0", err)

    def test_the_folder_is_the_one_given_and_paths_are_from_the_manifest(self):
        write_program(self.prog, {"http": self.file_entry("http")})
        out, _ = self.vendor("third-party/crates")
        self.assertTrue((self.prog / "third-party" / "crates" / "http" / "Rattle.json").is_file())
        self.assertEqual(self.snippet(out)["http"]["path"], "third-party/crates/http")
        out, _ = self.vendor("../elsewhere")
        self.assertEqual(self.snippet(out)["http"]["path"], "../elsewhere/http")

    def test_a_manifest_path_names_another_program(self):
        other = self.dir / "other"
        other.mkdir()
        write_program(other, {"http": self.file_entry("http")})
        out, _ = self.vendor("--manifest-path", str(other / "Rattle.json"), str(other / "v"))
        self.assertTrue((other / "v" / "http" / "Rattle.json").is_file())
        self.assertEqual(self.snippet(out)["http"]["path"], "v/http")
        self.assertFalse((self.prog / "vendor").exists())

    def test_archives_of_https_entries_come_from_the_archives_folder(self):
        write_program(self.prog, {"http": self.https_entry("http")})
        out, _ = self.vendor("--archives", str(self.cache), "--offline")
        self.assertTrue((self.prog / "vendor" / "http" / "src" / "lib.rt").is_file())
        self.assertEqual(self.snippet(out)["http"]["path"], "vendor/http")

    def test_an_https_archive_is_downloaded_when_it_is_not_here(self):
        entry = self.https_entry("http")
        write_program(self.prog, {"http": entry})
        asked = []

        def serve(url):
            asked.append(url)
            return (self.cache / "http-0.1.0.zip").read_bytes()

        with served(serve), _cwd(self.prog):
            code, out, err = run_cargo_rattle("vendor")
        self.assertEqual(code, 0, err)
        self.assertEqual(asked, [entry["url"]])
        self.assertTrue((self.prog / "vendor" / "http" / "Rattle.json").is_file())

    def test_a_failed_download_is_named_and_writes_nothing(self):
        write_program(self.prog, {"http": self.https_entry("http")})

        def fail(url):
            raise urllib.error.URLError("no route")

        with served(fail), _cwd(self.prog):
            code, out, err = run_cargo_rattle("vendor")
        self.assertEqual(code, 1)
        self.assertIn("http: could not download https://example.org/http-0.1.0.zip", err)
        self.assertFalse((self.prog / "vendor").exists())
        self.assertEqual(out, "")

    def test_a_download_stops_at_the_size_limit(self):
        write_program(self.prog, {"http": self.https_entry("http")})
        replies = []

        class Endless(io.RawIOBase):
            """An answer with no end that counts what is read of it."""
            given = 0

            def info(self):
                return {}

            def read(self, size=-1):
                if self.given > 1 << 20:
                    raise OSError("read on past the limit")
                size = 1 << 21 if size < 0 else size
                self.given += size
                return b"x" * size

        def open_(_self, _request, *_args, **_kwargs):
            replies.append(Endless())
            return replies[-1]

        with mock.patch.object(cargo_rattle, "MOST_BYTES", 1000), \
                mock.patch.object(urllib.request.OpenerDirector, "open", open_), \
                _cwd(self.prog):
            code, _, err = run_cargo_rattle("vendor")
        self.assertEqual(code, 1)
        self.assertEqual([r.given for r in replies], [1001], err)
        self.assertIn("more than 1000 bytes", err)

    def test_a_redirect_that_leaves_https_is_not_followed(self):
        write_program(self.prog, {"http": self.https_entry("http")})
        plain = []

        def reply(request, code, body, **headers):
            message = email.message.Message()
            for key, value in headers.items():
                message[key] = value
            got = urllib.response.addinfourl(io.BytesIO(body), message, request.full_url, code)
            got.msg = "text"
            return got

        def https_open(_self, request):
            return reply(request, 302, b"", Location="http://example.org/http-0.1.0.zip")

        def http_open(_self, request):
            plain.append(request.full_url)
            return reply(request, 200, (self.cache / "http-0.1.0.zip").read_bytes())

        with mock.patch.object(urllib.request.HTTPSHandler, "https_open", https_open), \
                mock.patch.object(urllib.request.HTTPHandler, "http_open", http_open), \
                _cwd(self.prog):
            code, _, err = run_cargo_rattle("vendor")
        self.assertEqual((code, plain), (1, []), err)
        self.assertIn("leaves https", err)

    def test_a_name_or_a_version_that_is_not_one_is_refused_before_a_download(self):
        entry = self.https_entry("http")
        for name, version in (("http\n", "0.1.0"), ("http", "../0.1.0"), ("http", "0.1.0\n"),
                              ("http", "/../../0.1.0"), ("http", "0.1")):
            with self.subTest(name=name, version=version):
                write_program(self.prog, {name: dict(entry, version=version)})
                asked = []
                with served(lambda url: asked.append(url) or b""), _cwd(self.prog):
                    code, _, _ = run_cargo_rattle("vendor")
                self.assertEqual((code, asked), (1, []))
                self.assertFalse((self.prog / "vendor").exists())

    def test_offline_without_the_archive_is_refused_and_writes_nothing(self):
        write_program(self.prog, {"http": self.https_entry("http"),
                                  "core": self.file_entry("core")})
        _, err = self.vendor("--offline", code=1)
        self.assertIn("nothing was vendored; 1 of 2 package(s)", err)
        self.assertIn("http: its archive is not here and --offline", err)
        self.assertFalse((self.prog / "vendor").exists())  # core was fine, and is not written

    def test_a_sha256_that_does_not_match_is_refused_and_writes_nothing(self):
        entry = self.file_entry("http")
        entry["sha256"] = "0" * 64
        write_program(self.prog, {"http": entry, "core": self.file_entry("core")})
        out, err = self.vendor(code=1)
        self.assertIn("http: the archive has the sha256", err)
        self.assertIn("and the entry names " + "0" * 64, err)
        self.assertFalse((self.prog / "vendor").exists())
        self.assertEqual(out, "")

    def test_a_wrong_archive_in_the_archives_folder_is_not_replaced_by_a_download(self):
        entry = self.https_entry("http")
        entry["sha256"] = "1" * 64
        write_program(self.prog, {"http": entry})
        _, err = self.vendor("--archives", str(self.cache), code=1)  # a download would fail the test
        self.assertIn("the archive has the sha256", err)

    def test_a_second_run_changes_nothing(self):
        write_program(self.prog, {"http": self.file_entry("http")})
        first, _ = self.vendor()
        mark = self.prog / "vendor" / "http" / "Rattle.json"
        before = mark.stat().st_mtime_ns
        second, err = self.vendor()
        self.assertEqual(first, second)
        self.assertIn("unchanged http 0.1.0", err)
        self.assertEqual(mark.stat().st_mtime_ns, before)

    def test_a_second_run_puts_back_an_edited_file_and_drops_an_added_one(self):
        write_program(self.prog, {"http": self.file_entry("http")})
        self.vendor()
        folder = self.prog / "vendor" / "http"
        (folder / "src" / "lib.rt").write_text("edited\n")
        (folder / "src" / "new.rt").write_text("added\n")
        _, err = self.vendor()
        self.assertIn("updated http 0.1.0", err)
        self.assertEqual((folder / "src" / "lib.rt").read_text(), "pub fn f() {}\n")
        self.assertFalse((folder / "src" / "new.rt").exists())

    def test_a_new_version_replaces_the_old_files(self):
        write_program(self.prog, {"http": self.file_entry("http", files={"src/old.rt": "o"})})
        self.vendor()
        write_program(self.prog, {"http": self.file_entry("http", "0.2.0", files={"src/new.rt": "n"})})
        out, err = self.vendor()
        folder = self.prog / "vendor" / "http"
        self.assertTrue((folder / "src" / "new.rt").is_file())
        self.assertFalse((folder / "src" / "old.rt").exists())
        self.assertEqual(self.snippet(out)["http"], {"version": "0.2.0", "path": "vendor/http"})

    def test_a_package_that_no_entry_names_is_removed_and_other_files_stay(self):
        write_program(self.prog, {"http": self.file_entry("http"), "core": self.file_entry("core")})
        self.vendor()
        (self.prog / "vendor" / "README.txt").write_text("mine\n")
        (self.prog / "vendor" / "notes").mkdir()
        write_program(self.prog, {"http": self.file_entry("http")})
        _, err = self.vendor()
        self.assertIn("removed core", err)
        self.assertFalse((self.prog / "vendor" / "core").exists())
        self.assertTrue((self.prog / "vendor" / "http").is_dir())
        self.assertTrue((self.prog / "vendor" / "README.txt").is_file())
        self.assertTrue((self.prog / "vendor" / "notes").is_dir())

    def test_no_delete_keeps_the_package_that_no_entry_names(self):
        write_program(self.prog, {"http": self.file_entry("http"), "core": self.file_entry("core")})
        self.vendor()
        write_program(self.prog, {"http": self.file_entry("http")})
        self.vendor("--no-delete")
        self.assertTrue((self.prog / "vendor" / "core" / "Rattle.json").is_file())

    def test_a_path_entry_stays_as_it_is_and_its_folder_is_never_removed(self):
        mine = self.prog / "vendor" / "mine"
        mine.mkdir(parents=True)
        (mine / "Rattle.json").write_text(json.dumps({"name": "mine", "version": "0.1.0"}))
        write_program(self.prog, {"mine": {"version": "0.1.0", "path": "vendor/mine"},
                                  "http": self.file_entry("http")})
        out, _ = self.vendor()
        self.assertEqual(self.snippet(out)["mine"], {"version": "0.1.0", "path": "vendor/mine"})
        self.assertTrue((mine / "Rattle.json").is_file())

    def test_the_printed_entries_run_again_without_removing_what_they_name(self):
        write_program(self.prog, {"http": self.file_entry("http")})
        out, _ = self.vendor()
        write_program(self.prog, self.snippet(out))
        again, err = self.vendor()
        self.assertEqual(self.snippet(again), self.snippet(out))
        self.assertTrue((self.prog / "vendor" / "http" / "Rattle.json").is_file())
        self.assertNotIn("removed", err)

    def test_a_vendor_folder_that_holds_a_path_package_is_refused(self):
        other = self.prog / "vendor" / "http"
        other.mkdir(parents=True)
        (other / "Rattle.json").write_text("{}")
        write_program(self.prog, {"http": self.file_entry("http"),
                                  "mine": {"version": "0.1.0", "path": "vendor/http"}})
        _, err = self.vendor(code=1)
        self.assertIn("same folder or one holds the other", err)
        self.assertEqual((other / "Rattle.json").read_text(), "{}")

    def test_each_folder_has_cargos_checksum_file(self):
        entry = self.file_entry("http", files={"src/lib.rt": "A\n", "specs/s.antt": "B\n"})
        write_program(self.prog, {"http": entry})
        self.vendor()
        folder = self.prog / "vendor" / "http"
        record = json.loads((folder / ".cargo-checksum.json").read_text(encoding="utf-8"))
        self.assertEqual(sorted(record), ["files", "package"])
        self.assertEqual(record["package"], entry["sha256"])
        self.assertEqual(record["files"], {
            "Rattle.json": hashlib.sha256((folder / "Rattle.json").read_bytes()).hexdigest(),
            "src/lib.rt": hashlib.sha256(b"A\n").hexdigest(),
            "specs/s.antt": hashlib.sha256(b"B\n").hexdigest()})

    def test_a_package_named_like_a_folder_of_the_user_is_refused_and_the_folder_stays(self):
        mine = self.prog / "src"
        mine.mkdir()
        (mine / "main.rt").write_text("mine\n")
        write_program(self.prog, {"src": self.file_entry("src"),
                                  "core": self.file_entry("core")})
        out, err = self.vendor(".", code=1)
        self.assertIn("src: ", err)
        self.assertIn("was not written by `cargo rattle vendor`; move it away", err)
        self.assertEqual((mine / "main.rt").read_text(), "mine\n")
        self.assertFalse((self.prog / "core").exists())  # all or nothing
        self.assertEqual(out, "")

    def test_a_file_where_a_package_goes_is_refused_and_stays(self):
        (self.prog / "vendor").mkdir()
        (self.prog / "vendor" / "http").write_text("a file\n")
        write_program(self.prog, {"http": self.file_entry("http")})
        _, err = self.vendor(code=1)
        self.assertIn("was not written by `cargo rattle vendor`", err)
        self.assertEqual((self.prog / "vendor" / "http").read_text(), "a file\n")

    def test_a_folder_without_the_checksum_file_is_never_removed_or_replaced(self):
        write_program(self.prog, {"http": self.file_entry("http")})
        self.vendor()
        for name in ("mine", "other"):
            folder = self.prog / "vendor" / name
            folder.mkdir()
            (folder / "Rattle.json").write_text(json.dumps({"name": name, "version": "0.1.0"}))
        self.vendor()
        self.assertTrue((self.prog / "vendor" / "mine" / "Rattle.json").is_file())
        self.assertTrue((self.prog / "vendor" / "other" / "Rattle.json").is_file())
        self.vendor("--no-delete")
        self.assertTrue((self.prog / "vendor" / "mine" / "Rattle.json").is_file())

    def test_a_folder_whose_checksum_file_names_another_archive_is_updated(self):
        write_program(self.prog, {"http": self.file_entry("http")})
        self.vendor()
        mark = self.prog / "vendor" / "http" / ".cargo-checksum.json"
        record = json.loads(mark.read_text(encoding="utf-8"))
        record["package"] = "0" * 64
        mark.write_text(json.dumps(record), encoding="utf-8")
        _, err = self.vendor()
        self.assertIn("updated http 0.1.0", err)
        self.assertNotEqual(json.loads(mark.read_text(encoding="utf-8"))["package"], "0" * 64)

    def test_an_archive_with_a_name_that_leaves_its_folder_is_refused(self):
        _, digest = make_archive(self.cache, "evil", "0.1.0", extra_names=["evil-0.1.0/../x"])
        write_program(self.prog, {"evil": {
            "version": "0.1.0", "sha256": digest,
            "url": (self.cache / "evil-0.1.0.zip").as_uri()}})
        _, err = self.vendor(code=1)
        self.assertIn("evil: the archive is refused (zip-name-dots)", err)
        self.assertFalse((self.prog / "vendor").exists())
        self.assertFalse((self.dir / "x").exists())

    def test_a_manifest_of_another_package_is_refused(self):
        entry = self.file_entry("http", manifest_name="other")
        write_program(self.prog, {"http": entry})
        _, err = self.vendor(code=1)
        self.assertIn("http: the archive is refused (manifest-identity)", err)

    def test_a_name_that_is_a_path_is_refused(self):
        write_program(self.prog, {"../escape": self.file_entry("http")})
        _, err = self.vendor(code=1)
        self.assertIn("not a package name", err)
        self.assertFalse((self.dir / "escape").exists())

    def test_every_problem_is_listed_at_once(self):
        write_program(self.prog, {"a": self.https_entry("a"), "b": self.https_entry("b")})
        _, err = self.vendor("--offline", code=1)
        self.assertIn("2 of 2 package(s)", err)
        self.assertIn("  a: ", err)
        self.assertIn("  b: ", err)

    def test_a_program_without_packages_makes_an_empty_folder(self):
        write_program(self.prog, {})
        out, _ = self.vendor()
        self.assertEqual(self.snippet(out), {})
        self.assertEqual(list((self.prog / "vendor").iterdir()), [])

    def test_a_missing_manifest_is_refused(self):
        _, err = self.vendor(code=1)
        self.assertIn("there is no Rattle.json in this folder", err)

    def test_metadata_reads_the_vendored_packages_from_their_folders(self):
        write_program(self.prog, {"http": self.file_entry("http", requires={"core": "0.1.0"}),
                                  "core": self.file_entry("core")})
        out, _ = self.vendor()
        write_program(self.prog, self.snippet(out))
        with mock.patch.object(urllib.request, "urlopen", no_network), \
                mock.patch.object(urllib.request, "urlretrieve", no_network):
            code, meta, err = run_cargo_rattle("metadata", str(self.prog))
        self.assertEqual(code, 0, err)
        packages = {p["name"]: p for p in json.loads(meta)["packages"]}
        self.assertEqual({n: p["status"] for n, p in packages.items()},
                         {"core": "path", "http": "path"})
        self.assertEqual(packages["http"]["dependencies"],
                         [{"name": "core", "req": "0.1.0", "found": True, "compatible": True}])


if __name__ == "__main__":
    unittest.main()
