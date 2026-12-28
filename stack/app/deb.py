# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""`app package --deb` read by programs that are not ours.

1. package a program with an icon, a resource and a very long path;
2. `ar` lists the three members in order and unpacks them;
3. Python's `tarfile` and each `tar` on this machine list the same files, and
   `tar` unpacks them with their bytes, modes and link;
4. the menu entry and the control file say what the settings said;
5. the same input gives the same bytes, in another folder and a second later.

The program is only the header of one, as no Linux linker is needed here; on
Debian and Ubuntu `stack/test.sh app` packs a real one, and `dpkg-deb` unpacks it.

Run: python3 -B stack/app/deb.py (macOS or Linux). It installs nothing.
"""

import configparser
import gzip
import json
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
from package import png  # noqa: E402
from test import build  # noqa: E402

LONG = "a" * 120 + "/" + "b" * 200 + ".txt"


def say(*command, cwd=None):
    done = subprocess.run(command, capture_output=True, text=True, cwd=cwd)
    assert done.returncode == 0, (command, done.stderr)
    return done.stdout


def make(command, work):
    """The same app, in the folder `work`: the package's path."""
    work.mkdir()
    # 64 bits, little-endian, x86-64.
    (work / "hello").write_bytes(b"\x7fELF\x02\x01\x01".ljust(16, b"\0") + struct.pack("<HH", 3, 62) + bytes(3000))
    (work / "files/deep" / LONG).parent.mkdir(parents=True)
    (work / "files/deep" / LONG).write_text("a long way down")
    (work / "files/greeting.txt").write_text("hello from the app")
    (work / "files/run.sh").write_text("#!/bin/sh\n")
    (work / "files/run.sh").chmod(0o755)
    (work / "icon.png").write_bytes(png(256))
    (work / "app.json").write_text(json.dumps({
        "name": "Hello & co", "id": "com.example.hello", "version": "1.2", "icon": "icon.png", "resources": "files",
        "copyright": "Copyright 2026 Example", "maintainer": "Example <hello@example.com>",
        "description": "Says hello", "depends": "libc6 (>= 2.34)"}))
    say(command, "package", work / "hello", "--deb", "--config", work / "app.json", "--out", work / "dist")
    made = work / "dist/com.example.hello_1.2_amd64.deb"
    assert [p.name for p in (work / "dist").iterdir()] == [made.name]
    return made


def main():
    with tempfile.TemporaryDirectory() as work:
        work = Path(work).resolve()
        (work / "out").mkdir()
        command = build(work / "out")
        deb = make(command, work / "one")

        members = work / "members"
        members.mkdir()
        assert say("ar", "t", deb).split() == ["debian-binary", "control.tar.gz", "data.tar.gz"]
        say("ar", "x", deb, cwd=members)
        assert (members / "debian-binary").read_bytes() == b"2.0\n"
        for name in ("control.tar.gz", "data.tar.gz"):
            gzip.decompress((members / name).read_bytes())
        print("ok ar unpacks the three members")

        with tarfile.open(members / "data.tar.gz") as tar:
            listed = tar.getmembers()
        names = [m.name for m in listed]
        home = "./usr/lib/com.example.hello"
        for name, mode in ((f"{home}/bin/hello", 0o755), (f"{home}/Resources/run.sh", 0o755),
                           (f"{home}/Resources/greeting.txt", 0o644), (f"{home}/Resources/deep/{LONG}", 0o644)):
            assert listed[names.index(name)].mode == mode, name
        assert {(m.uid, m.gid, m.uname, m.gname, m.mtime) for m in listed} == {(0, 0, "root", "root", 946684800)}
        readers = [t for t in ("bsdtar", "gtar", "tar") if shutil.which(t)]
        for at, reader in enumerate(readers):
            said = [line.rstrip("/") for line in say(reader, "-tzf", members / "data.tar.gz").splitlines()]
            assert said == [n.rstrip("/") for n in names], (reader, said)
            root = work / f"root{at}"
            root.mkdir()
            say(reader, "-xzf", members / "data.tar.gz", "-C", root)
            link = root / "usr/bin/hello"
            assert link.is_symlink() and link.read_bytes() == (work / "one/hello").read_bytes(), reader
            inside = root / "usr/lib/com.example.hello/Resources"
            assert (inside / "deep" / LONG).read_text() == "a long way down", reader
            assert (inside / "run.sh").stat().st_mode & 0o777 == 0o755, reader
            icon = root / "usr/share/icons/hicolor/256x256/apps/com.example.hello.png"
            assert icon.read_bytes() == png(256), reader
        assert readers, "no tar here"
        print(f"ok tarfile and {', '.join(readers)} read the same files, whole")

        entry = configparser.ConfigParser(interpolation=None)
        entry.optionxform = str
        entry.read(root / "usr/share/applications/com.example.hello.desktop", encoding="utf-8")
        entry = entry["Desktop Entry"]
        assert (entry["Name"], entry["Exec"], entry["Icon"]) == ("Hello & co", "/usr/bin/hello", "com.example.hello")
        with tarfile.open(members / "control.tar.gz") as tar:
            control = dict(line.split(": ", 1) for line in tar.extractfile("./control").read().decode().splitlines())
        assert (control["Package"], control["Version"], control["Architecture"], control["Maintainer"], control["Depends"]) == (
            "com.example.hello", "1.2", "amd64", "Example <hello@example.com>", "libc6 (>= 2.34)"), control
        print("ok the menu entry and the control file say what the settings said")

        time.sleep(1.1)
        assert make(command, work / "two").read_bytes() == deb.read_bytes()
        print("ok the same input gives the same bytes")


if __name__ == "__main__":
    main()
