# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""`app package --msi` read and installed by programs that are not ours.

On macOS or Linux, with msitools and cabextract:

1. package a program with an icon and a resource whose name is not ASCII;
2. `msiinfo` reads the tables and what the package says of itself;
3. `cabextract` checks the cabinet, and `msiextract` unpacks the files whole;
4. the same input gives the same bytes, in another folder and a second later.

Windows Installer itself takes a package in no test yet: that needs a program for Windows, and Rattle does not build one.

Run: python3 -B stack/app/msi.py
"""

import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
from package import png  # noqa: E402
from test import build  # noqa: E402

NAME = "Hello & co"

def say(*command, folder=None):
    done = subprocess.run(command, capture_output=True, cwd=folder)
    assert done.returncode == 0, (command, done.stdout, done.stderr)
    return done.stdout.decode()


def make(command, work, program, version="1.2", greeting="hello from the app", more=()):
    """The app in the new folder `work`, with the files `more` beside its greeting: the package's path."""
    (work / "files/deep").mkdir(parents=True)
    (work / "hello.exe").write_bytes(program)
    (work / "files/deep/gr\u00fc\u00dfe.txt").write_text(greeting)
    for name in more:
        (work / "files" / name).write_text(name)
    (work / "icon.png").write_bytes(png(256))
    (work / "app.json").write_text(json.dumps({
        "name": NAME, "id": "com.example.hello", "version": version, "icon": "icon.png", "resources": "files",
        "copyright": "Copyright 2026 Example", "maintainer": "Example <hello@example.com>", "description": "Says hello"}))
    say(command, "package", work / "hello.exe", "--msi", "--config", work / "app.json", "--out", work / "dist")
    made = work / f"dist/{NAME}-{version}-x64.msi"
    assert [p.name for p in (work / "dist").iterdir()] == [made.name]
    return made


def table(msi, name):
    """The rows of a table, after its three lines of names and kinds. What a stream holds is put beside the package."""
    return [line.split("\t") for line in say("msiinfo", "export", msi, name, folder=msi.parent).replace("\r", "").splitlines()[3:]]


def read():
    with tempfile.TemporaryDirectory() as work:
        work = Path(work).resolve()
        (work / "out").mkdir()
        command = build(work / "out")
        # The start of a program for x86-64, as no Windows linker is needed here.
        program = b"MZ".ljust(60, b"\0") + struct.pack("<I", 64) + b"PE\0\0" + struct.pack("<H", 0x8664) + bytes(range(256)) * 400
        msi = make(command, work / "one", program)

        about = say("msiinfo", "suminfo", msi)
        for line in (f"Subject: {NAME}", "Author: Example", "Template: x64;1033", "Version: 200 (c8)", "Source: 2 (2)"):
            assert line in about, (line, about)
        properties = dict(table(msi, "Property"))
        assert (properties["ProductName"], properties["ProductVersion"], properties["Manufacturer"]) == (NAME, "1.2", "Example")
        assert properties["ProductCode"] in properties["ProductCode"].upper() and properties["ProductCode"] not in about
        tables = say("msiinfo", "tables", msi).split()
        rows = {name: len(table(msi, name)) for name in tables if not name.startswith("_")}
        assert (rows["File"], rows["Component"], rows["Shortcut"], rows["Upgrade"], rows["Icon"]) == (2, 2, 1, 2, 1), rows
        print(f"ok msiinfo reads the {len(rows)} tables, which say what the settings said")

        cabinet = work / "app.cab"
        cabinet.write_bytes(subprocess.run(["msiinfo", "extract", msi, "app.cab"], capture_output=True, check=True).stdout)
        said = say("cabextract", "-t", cabinet)
        assert "All done, no errors" in said, said
        root = work / "root"
        say("msiextract", "-C", root, msi)
        files = {str(p.relative_to(root)): p.read_bytes() for p in root.rglob("*") if p.is_file()}
        home = [name for name in files if name.endswith("bin/hello.exe")][0][:-len("bin/hello.exe")]
        assert files == {
            f"{home}bin/hello.exe": program,
            f"{home}Resources/deep/gr\u00fc\u00dfe.txt": b"hello from the app",
        }, list(files)
        assert home == f"{NAME}/", home
        print("ok cabextract finds no fault in the cabinet, and msiextract unpacks each file whole")

        time.sleep(1.1)
        assert make(command, work / "two", program).read_bytes() == msi.read_bytes()
        print("ok the same input gives the same bytes")


if __name__ == "__main__":
    read()
