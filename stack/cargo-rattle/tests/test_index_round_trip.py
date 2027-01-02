# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""The whole way of a package through an index, in one test: `new --lib`, `publish` against a copy of the
index, the validator's checks of that change (what the index's bot runs on a pull request), `search`,
`add NAME` in a program, and a build of the program with the package.

The tests copy the index layout from tests/fixtures/index. The submission case runs the real client
command, records its requests with the test substitutes, checks the resulting local Git branch and
fast-forwards the copy. The archive is served from a local file and the build takes it from
`--archives` with `--offline`. The test needs no network or account.

The first class uses the stand-in for the compiler, so it runs on any system. The second builds and runs
the program with the real compiler, and runs only when $RATTLE_COMPILER names a compiler package
(tests/real_compiler.py makes one).

Run: python3 -m unittest discover -s tests -v
"""

import base64
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import unittest
import urllib.request
from pathlib import Path
from unittest import mock

from test_build import Fake, make_compiler, write
from test_cargo_rattle import SCRIPT, _cwd, cargo_rattle, run_cargo_rattle
from test_metadata import no_network
from test_publish import FakeGh

HERE = Path(__file__).resolve().parent
VALIDATOR = HERE.parents[2] / ".github/scripts/crate_index.py"
OWNER, LOGIN = "1000001", "someone"  # invented, as in the RFC's example
URL = "https://github.com/someone/greet/releases/download/v0.1.0/greet-0.1.0.zip"
MAIN = 'fn main() {\n    println!("Twice 21 is {}.", greet::double(21));\n}\n'
POSIX = os.name != "nt"
REAL = os.environ.get("RATTLE_COMPILER")
GIT = shutil.which("git")
GREET_PATH = "packages/gr/greet.json"


class Way:
    """The steps, for a `cargo(folder, *argv)` that returns (code, stdout, stderr)."""

    def start(self):
        self._tmp = tempfile.TemporaryDirectory(prefix="cargo-rattle-index-")
        self.addCleanup(self._tmp.cleanup)
        self.tmp = Path(self._tmp.name).resolve()
        self.index = self.tmp / "index"
        self.index.mkdir()
        for name in ("config.json", "hosts.txt", "reserved.txt"):
            shutil.copy(HERE / "fixtures/index" / name, self.index / name)
        self.shelf = self.tmp / "shelf"
        self.shelf.mkdir()

    def ok(self, folder, *argv):
        code, out, err = self.cargo(folder, *argv)
        self.assertEqual(code, 0, out + err)
        return out, err

    def publish(self):
        """Make the package, and put what `publish` prints into the index, as a merged pull request would.
        Returns the lines."""
        self.ok(self.tmp, "new", "--lib", "greet")
        out, _ = self.ok(self.tmp, "publish", "greet", "--index", str(self.index), "--url", URL,
                         "--license", "Apache-2.0", "--description", "Doubles a small number",
                         "--owner", "%s=%s" % (OWNER, LOGIN))
        self.assertIn("The index file is packages/gr/greet.json (a new file)", out)
        self.assertIn("Nothing was sent.", out)
        lines = [line for line in out.splitlines() if line.startswith('{"t":')]
        self.assertEqual([json.loads(line)["t"] for line in lines], ["owners", "version"])
        shutil.copytree(self.index, self.tmp / "before")
        write(self.index / "packages/gr/greet.json", "".join(line + "\n" for line in lines))
        shutil.copy(self.tmp / "greet-0.1.0.zip", self.shelf / "greet-0.1.0.zip")
        return lines

    def git(self, *argv):
        # GIT_DIR and its like would send these commands to another repository than the copy.
        env = {name: value for name, value in os.environ.items()
               if name.upper() not in cargo_rattle._GIT_LOCAL_ENV}
        env.update({"GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull,
                    "GIT_ALLOW_PROTOCOL": "file", "GIT_TERMINAL_PROMPT": "0"})
        command = [GIT, "-C", str(self.index), "-c", "user.name=Index round trip",
                   "-c", "user.email=round-trip@localhost", "-c", "commit.gpgSign=false",
                   "-c", "core.autocrlf=false", "-c", f"core.hooksPath={self.tmp / 'hooks'}"]
        done = subprocess.run([*command, *argv], env=env, capture_output=True, text=True, encoding="utf-8")
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        return done.stdout.strip()

    def validator(self, *argv):
        return subprocess.run([sys.executable, "-B", str(VALIDATOR), *argv], capture_output=True,
                              text=True, encoding="utf-8")

    def publish_to_copy(self):
        self.ok(self.tmp, "new", "--lib", "greet")
        package = self.tmp / "greet"
        self.ok(package, "pack")
        archive = self.shelf / "greet-0.1.0.zip"
        shutil.copy(package / archive.name, archive)
        self.git("init", "--quiet", "--initial-branch=main", "--template=")
        self.git("add", "config.json", "hosts.txt", "reserved.txt")
        self.git("commit", "--quiet", "-m", "Index fixture")
        base = self.git("rev-parse", "HEAD")
        gh = FakeGh(login=LOGIN, ident=int(OWNER))

        def local_gh(args, stdin=None):
            response = gh(args, stdin)
            if args[1:2] == [f"repos/{cargo_rattle.INDEX_REPO}/git/ref/heads/main"]:
                return base + "\n"
            return response

        def local_archive(url, _most, missing_ok=False):
            self.assertEqual(url, URL)
            return archive.read_bytes()

        with (
            mock.patch.object(cargo_rattle, "run_gh", local_gh),
            mock.patch.object(cargo_rattle, "fetch", local_archive),
            mock.patch.object(urllib.request, "urlopen", no_network),
            mock.patch.object(urllib.request, "urlretrieve", no_network),
            mock.patch.object(socket, "create_connection", no_network),
            _cwd(self.tmp),
        ):
            code, out, err = run_cargo_rattle(
                "publish", str(archive), "--submit", "--index", str(self.index), "--url", URL,
                "--license", "Apache-2.0", "--description", "Doubles a small number",
            )
        self.assertEqual(code, 0, out + err)
        self.assertIn("pull request: ", out)

        upload, = [index for index, call in enumerate(gh.calls) if call[:3] == ["api", "-X", "PUT"]]
        self.assertEqual(gh.calls[upload][3], f"repos/{LOGIN}/crates-index/contents/{GREET_PATH}")
        payload = json.loads(gh.stdin[upload])
        branch = payload["branch"]
        self.assertEqual(branch, "add-greet-0-1-0")
        request, = gh.refs
        self.assertIn(f"repos/{LOGIN}/crates-index/git/refs", request)
        self.assertEqual(request[-3:], [f"ref=refs/heads/{branch}", "-f", f"sha={base}"])
        opened, = [call for call in gh.calls if call[:2] == ["pr", "create"]]
        self.assertEqual(opened[opened.index("--head") + 1], f"{LOGIN}:{branch}")
        self.assertEqual(opened[opened.index("--base") + 1], "main")

        self.git("switch", "--quiet", "-c", branch, base)
        target = self.index / GREET_PATH
        target.parent.mkdir(parents=True)
        target.write_bytes(base64.b64decode(payload["content"], validate=True))
        self.git("add", GREET_PATH)
        self.git("commit", "--quiet", "-m", payload["message"])
        head = self.git("rev-parse", "HEAD")
        self.assertEqual(self.git("diff", "--name-only", base, head), GREET_PATH)
        proposed = self.tmp / "proposed"
        shutil.copytree(self.index, proposed, ignore=shutil.ignore_patterns(".git"))
        self.git("switch", "--quiet", "main")
        self.assertFalse(target.exists())
        change = self.validator("check", self.index, proposed, "--author", OWNER,
                                "--author-login", LOGIN, "--recent-new-names", "0")
        self.assertEqual(change.returncode, 0, change.stdout + change.stderr)
        owners, version = (proposed / GREET_PATH).read_text(encoding="utf-8").splitlines()
        self.assertEqual(json.loads(owners)["t"], "owners")
        record = write(self.tmp / "submitted.json", version + "\n")
        checked = self.validator("archive", "greet", record, "--file", archive)
        self.assertEqual(checked.returncode, 0, checked.stdout + checked.stderr)
        self.assertEqual(self.git("rev-parse", "HEAD"), base)
        self.git("merge", "--quiet", "--ff-only", head)
        self.assertEqual(self.git("rev-parse", "HEAD"), head)

    def program(self):
        """A program that finds the package, adds it by name and calls it. Returns its folder."""
        out, _ = self.ok(self.tmp, "search", "doubles", "--index", str(self.index))
        self.assertEqual(out, 'greet = "0.1.0"    # Doubles a small number\n')
        self.ok(self.tmp, "new", "app")
        app = self.tmp / "app"
        out, _ = self.ok(app, "add", "greet", "--index", str(self.index))
        self.assertIn("added greet 0.1.0, from the index", out)
        manifest = json.loads((app / "Rattle.json").read_text(encoding="utf-8"))
        record = json.loads((self.index / "packages/gr/greet.json").read_text(encoding="utf-8").splitlines()[1])
        self.assertEqual(manifest["packages"], {"greet": {
            "version": "0.1.0", "url": URL, "sha256": record["sha256"]}})
        self.assertEqual(record["sha256"], cargo_rattle.sha256_file(self.shelf / "greet-0.1.0.zip"))
        manifest["crates"]["app"]["deps"] = ["std", "greet"]
        write(app / "Rattle.json", json.dumps(manifest, indent=2) + "\n")
        write(app / "src/main.rt", MAIN)
        return app


class RoundTrip(Way, unittest.TestCase):
    """With the stand-in compiler, and with every way to open a connection closed."""

    def setUp(self):
        self.start()
        self.compiler = make_compiler(self.tmp / "compiler")
        self.fake = Fake()
        closed = [mock.patch.object(cargo_rattle, "run_compiler", self.fake),
                  mock.patch.object(urllib.request, "urlopen", no_network),
                  mock.patch.object(urllib.request, "urlretrieve", no_network),
                  mock.patch.object(socket, "create_connection", no_network),
                  mock.patch.object(Path, "home", return_value=self.tmp / "home"),
                  mock.patch.dict(os.environ, {"PATH": str(self.tmp / "empty")})]
        for patch in closed:
            patch.start()
            self.addCleanup(patch.stop)
        for name in ("RATTLE_COMPILER", "RATTLE_STD"):
            os.environ.pop(name, None)

    def cargo(self, folder, *argv):
        with _cwd(folder):
            return run_cargo_rattle(*argv)

    @unittest.skipUnless(GIT and VALIDATOR.is_file(), "needs local Git and the index validator")
    def test_a_submitted_package_is_found_added_by_name_and_built_into_a_program(self):
        self.publish_to_copy()
        app = self.program()
        _, err = self.ok(app, "build", "--compiler", str(self.compiler), "--offline",
                         "--archives", str(self.shelf))
        self.assertLess(err.index("Compiling greet v0.1.0"), err.index("Compiling app v0.1.0"))
        command, = self.fake.commands("build")
        self.assertEqual([a for a in command if a.startswith(("greet=", "app="))],
                         ["greet=target/packages/greet-0.1.0/src/lib.rt,core,alloc,std",
                          "app=src/main.rt,core,std,greet"])

    def test_without_the_archive_the_build_stops_and_names_the_url(self):
        self.publish()
        app = self.program()
        code, _, err = self.cargo(app, "build", "--compiler", str(self.compiler), "--offline")
        self.assertEqual(code, 1)
        self.assertIn(URL, err)
        self.assertEqual(self.fake.calls, [])

    @unittest.skipUnless(VALIDATOR.is_file(), "needs .github/scripts/crate_index.py of the repository")
    def test_the_validator_passes_the_change_that_publish_printed(self):
        lines = self.publish()

        change = self.validator("check", self.tmp / "before", self.index, "--author", OWNER,
                                "--author-login", LOGIN, "--recent-new-names", "0")
        self.assertEqual(change.returncode, 0, change.stdout + change.stderr)
        whole = self.validator("lint", self.index)
        self.assertEqual((whole.returncode, whole.stdout), (0, "ok: 1 packages, 1 versions\n"), whole.stderr)
        record = write(self.tmp / "record.json", lines[1] + "\n")
        archive = self.validator("archive", "greet", record, "--file", self.shelf / "greet-0.1.0.zip")
        self.assertEqual(archive.returncode, 0, archive.stdout + archive.stderr)
        # Another author than the first owner is refused.
        other = self.validator("check", self.tmp / "before", self.index, "--author", "1000002",
                               "--author-login", "other", "--recent-new-names", "0")
        self.assertEqual(other.returncode, 1, other.stdout + other.stderr)
        self.assertIn("owner-author", other.stdout)
        # So is a fourth new name of one account in a day.
        many = self.validator("check", self.tmp / "before", self.index, "--author", OWNER,
                              "--author-login", LOGIN, "--recent-new-names", "3")
        self.assertEqual(many.returncode, 1, many.stdout + many.stderr)
        self.assertIn("name-rate", many.stdout + many.stderr)


@unittest.skipUnless(REAL and POSIX, "needs $RATTLE_COMPILER, a compiler package for Linux")
class RealCompiler(Way, unittest.TestCase):
    """The same way, and the program runs."""

    def setUp(self):
        self.start()

    def cargo(self, folder, *argv):
        done = subprocess.run([sys.executable, str(SCRIPT), *argv], cwd=folder, capture_output=True, text=True,
                              encoding="utf-8")
        return done.returncode, done.stdout, done.stderr

    @unittest.skipUnless(GIT and VALIDATOR.is_file(), "needs local Git and the index validator")
    def test_the_program_runs_with_the_package_it_added_by_name(self):
        self.publish_to_copy()
        app = self.program()
        out, err = self.ok(app, "run", "--offline", "--archives", str(self.shelf))
        self.assertEqual(out, "Twice 21 is 42.\n")
        self.assertEqual(err.count("nothing was proved"), 1)


if __name__ == "__main__":
    unittest.main()
