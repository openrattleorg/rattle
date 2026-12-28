# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""`app package` on a real Mac: what macOS's own tools say of the app and its disk image.

1. package a small program with an icon, a resource and `--dmg`;
2. codesign and plutil accept the app, and macOS reads its icon;
3. the disk image mounts and holds the app and the link to Applications;
4. the app on it runs, finds its resource and still has a whole signature;
5. an identity the keychain does not have stops it, and the first app stays.

Run: python3 -B stack/app/package.py (macOS). It installs nothing and opens no window.
"""

import json
from pathlib import Path
import plistlib
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib

sys.path[:0] = [str(Path(__file__).resolve().parent), str(Path(__file__).resolve().parent.parent)]
import programs  # noqa: E402
from test import build  # noqa: E402

PROGRAM = """fn main() {
    let me = std::env::current_exe().unwrap();
    print!("{}", std::fs::read_to_string(me.parent().unwrap().join("../Resources/greeting.txt")).unwrap());
}
"""


def png(side):
    """A square of one color."""
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    rows = (b"\0" + b"\x20\x60\xa0" * side) * side
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", side, side, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def say(*command):
    done = subprocess.run(command, capture_output=True, text=True)
    assert done.returncode == 0, (command, done.stderr)
    return done.stdout


def check(app):
    say("/usr/bin/codesign", "--verify", "--deep", "--strict", app)
    said = say(app / "Contents/MacOS/hello")
    assert said == "hello from the app", said


def main():
    if sys.platform != "darwin":
        raise SystemExit("package.py: macOS only")
    programs.needs("macOS")
    # The disk image is mounted under /private/tmp: macOS refuses a mount point on some other volumes.
    with tempfile.TemporaryDirectory() as work, tempfile.TemporaryDirectory(dir="/private/tmp") as place:
        work = Path(work).resolve()
        (work / "out").mkdir()
        command = build(work / "out")
        (work / "hello.rs").write_text(PROGRAM)
        built = programs.build(work / "built", ["no-panic"], {"hello": work / "hello.rs"}, system="macOS")["hello"]
        shutil.copy(built, work / "hello")
        (work / "files").mkdir()
        (work / "files/greeting.txt").write_text("hello from the app")
        (work / "icon.png").write_bytes(png(512))
        (work / "app.json").write_text(json.dumps({
            "name": "Hello & co", "id": "com.example.hello", "version": "1.2", "icon": "icon.png", "resources": "files"}))
        package = [command, "package", work / "hello", "--config", work / "app.json", "--out", work / "dist"]
        print(say(*package, "--dmg"), end="")

        app = work / "dist/Hello & co.app"
        check(app)
        say("/usr/bin/plutil", "-lint", app / "Contents/Info.plist")
        plist = plistlib.loads((app / "Contents/Info.plist").read_bytes())
        assert (plist["CFBundleName"], plist["CFBundleExecutable"]) == ("Hello & co", "hello"), plist
        size = say("/usr/bin/sips", "-g", "pixelWidth", app / "Contents/Resources" / plist["CFBundleIconFile"])
        assert "pixelWidth: 512" in size, size
        print("ok macOS accepts the app, its property list and its icon")

        mount = Path(place) / "mount"
        say("/usr/bin/hdiutil", "attach", "-readonly", "-nobrowse", "-mountpoint", mount, work / "dist/Hello & co-1.2.dmg")
        try:
            check(mount / app.name)
            assert (mount / "Applications").readlink() == Path("/Applications")
        finally:
            say("/usr/bin/hdiutil", "detach", "-force", mount)
        print("ok the app runs from the disk image, its signature whole")

        refused = subprocess.run([*package, "--sign", "No Such Identity 7f3a"], capture_output=True, text=True)
        assert refused.returncode == 1 and "codesign" in refused.stderr, refused
        check(app)
        assert sorted(p.name for p in (work / "dist").iterdir()) == ["Hello & co-1.2.dmg", "Hello & co.app"]
        print("ok a failed signature leaves the app that was there")


if __name__ == "__main__":
    main()
