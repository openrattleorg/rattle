# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""`app package --rpm` read by programs that are not ours.

1. package a program with an icon, a resource and a very long path;
2. `file` knows it for an RPM package;
3. this script reads both headers and checks every size and digest;
4. `bsdtar` unpacks the files, with their bytes, modes and link;
5. the same input gives the same bytes, in another folder and a second later.

The program is only the header of one, as no Linux linker is needed here. Where
Linux has `rpm`, `stack/test.sh app` packs a real one and asks it.

Run: python3 -B stack/app/rpm.py (macOS, or Linux with bsdtar). It installs nothing.
"""

import gzip
import hashlib
import json
from pathlib import Path
import struct
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
from deb import LONG, make as make_deb, say  # noqa: E402
from package import png  # noqa: E402
from test import build  # noqa: E402

KINDS = {3: "H", 4: "I"}


def make(command, work):
    """The app of `deb.py` as a .rpm, in the folder `work`: the package's path."""
    make_deb(command, work)
    settings = json.loads((work / "app.json").read_text())
    (work / "app.json").write_text(json.dumps(settings | {"license": "Apache-2.0", "requires": "glibc >= 2.34"}))
    say(command, "package", work / "hello", "--rpm", "--config", work / "app.json", "--out", work / "rpm")
    made = work / "rpm/com.example.hello-1.2-1.x86_64.rpm"
    assert [p.name for p in (work / "rpm").iterdir()] == [made.name]
    return made


def header(data, at):
    """The tags of the header at `at`, and where it ends."""
    magic, count, size = struct.unpack_from(">8sII", data, at)
    assert magic == bytes.fromhex("8eade80100000000")
    store = at + 16 + count * 16
    tags = {}
    for one in range(count):
        tag, kind, start, many = struct.unpack_from(">IIII", data, at + 16 + one * 16)
        start += store
        if kind in KINDS:
            tags[tag] = list(struct.unpack_from(f">{many}{KINDS[kind]}", data, start))
        elif kind == 7:
            tags[tag] = data[start:start + many]
        else:
            tags[tag] = [t.decode() for t in data[start:store + size].split(b"\0")[:many]]
    return tags, store + size


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def main():
    with tempfile.TemporaryDirectory() as work:
        work = Path(work).resolve()
        (work / "out").mkdir()
        command = build(work / "out")
        rpm = make(command, work / "one")
        said = say("file", "-b", rpm)
        assert said.startswith("RPM v3.0 bin"), said
        print(f"ok file says: {said.strip()}")

        data = rpm.read_bytes()
        signature, end = header(data, 96)
        start = (end + 7) // 8 * 8
        tags, end = header(data, start)
        archive = gzip.decompress(data[end:])
        assert signature[273] == [sha256(data[start:end])]
        assert (signature[1000], signature[1007]) == ([len(data) - start], [len(archive)])
        assert tags[5092] == [sha256(data[end:])]
        assert [tags[t][0] for t in (1000, 1001, 1002, 1014, 1021, 1022)] == ["com.example.hello", "1.2", "1", "Apache-2.0", "linux", "x86_64"]
        needs = dict(zip(tags[1049], zip(tags[1048], tags[1050])))
        assert needs["glibc"] == (12, "2.34"), needs
        print("ok its digests and sizes are right, and it says what the settings said")

        root = work / "root"
        root.mkdir()
        say("bsdtar", "-xpf", rpm, "-C", root)
        paths = [tags[1118][at] + name for at, name in zip(tags[1116], tags[1117])]
        assert paths == sorted(paths, key=str.encode)
        assert f"/usr/lib/com.example.hello/Resources/deep/{LONG}" in paths
        assert not {"/usr", "/usr/bin", "/usr/lib", "/usr/share", "/usr/share/doc", "/usr/share/applications"} & set(paths)
        for at, path in enumerate(paths):
            there = root / path[1:]
            about = there.lstat()
            if there.is_symlink():
                assert str(there.readlink()) == tags[1036][at], path
            elif there.is_dir():
                assert about.st_mode == tags[1030][at], path
            else:
                assert (about.st_mode, sha256(there.read_bytes())) == (tags[1030][at], tags[1035][at]), path
        assert {str(p.relative_to(root)) for p in root.rglob("*") if not p.is_dir()} <= {p[1:] for p in paths}
        assert (root / "usr/bin/hello").read_bytes() == (work / "one/hello").read_bytes()
        assert (root / "usr/lib/com.example.hello/Resources/deep" / LONG).read_text() == "a long way down"
        assert (root / "usr/share/icons/hicolor/256x256/apps/com.example.hello.png").read_bytes() == png(256)
        print(f"ok bsdtar unpacks the {len(paths)} files, each as the package lists it")

        time.sleep(1.1)
        assert make(command, work / "two").read_bytes() == data
        print("ok the same input gives the same bytes")


if __name__ == "__main__":
    main()
