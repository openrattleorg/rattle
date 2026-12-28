# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Features of macOS called from a component, in a real app that `app package` made.

1. package examples/native.rt with a reason for the camera and none for the microphone;
2. the property list and the signature say so;
3. in the app, off the screen, a component puts a label on the Dock icon and takes it away, as macOS reads it
   back; the camera is declared and the microphone is not; asking for the microphone does nothing;
4. the same program outside an app has neither.

It never asks for the camera, so it shows no question and changes no setting.

Run: python3 -B stack/ui-desktop/native.py (macOS).
"""

import json
import os
from pathlib import Path
import plistlib
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import test as window  # noqa: E402

# app's test module has the same name.
sys.modules.pop("test")
sys.path.insert(0, str(HERE.parent / "app"))
import test as app  # noqa: E402

WHY = "To scan the code on a box"
# What macOS may have written down for the program that started this one.
ANSWERS = {"NotAsked": "the user has not been asked", "Refused": "the user said no", "Blocked": "not allowed on this computer"}


def run(program, home):
    """What each button said, in the order the page pressed them."""
    env = {**os.environ, "CFFIXED_USER_HOME": str(home)}
    done = subprocess.run([program], capture_output=True, text=True, timeout=60, env=env)
    assert done.returncode == 0, done
    return [tuple(line.split(": ", 1)) for line in done.stdout.strip().split(" | ")]


def main():
    if sys.platform != "darwin":
        raise SystemExit("ui-desktop: macOS only for now")
    with tempfile.TemporaryDirectory() as work:
        work = Path(work).resolve()
        for folder in ("desktop", "app", "home"):
            (work / folder).mkdir()
        window.build(work / "desktop")
        command = app.build(work / "app")
        (work / "app.json").write_text(json.dumps({"name": "Desk", "id": "com.example.desk", "version": "1.0", "camera": WHY}))
        program = work / "desktop/native"
        subprocess.run([command, "package", program, "--config", work / "app.json", "--out", work / "dist"], check=True)
        made = work / "dist/Desk.app"
        plist = plistlib.loads((made / "Contents/Info.plist").read_bytes())
        assert plist["NSCameraUsageDescription"] == WHY and "NSMicrophoneUsageDescription" not in plist, plist
        signed = subprocess.run(["/usr/bin/codesign", "-d", "--entitlements", "-", "--xml", made], capture_output=True, check=True)
        assert plistlib.loads(signed.stdout) == {"com.apple.security.device.camera": True}, signed
        print("ok the app and its signature declare the camera and nothing else")

        badge = [("arrive", 'Ok(Some("1"))'), ("arrive", 'Ok(Some("2"))'), ("read", 'Ok(Some(""))')]
        said = run(made / "Contents/MacOS/native", work / "home")
        assert said[:3] == badge, said
        camera, microphone = said[3][1].split()
        assert camera in {*ANSWERS, "Allowed"} and microphone == "Undeclared", said
        scan = f"camera: {ANSWERS[camera]}" if camera in ANSWERS else "scanning"
        assert said[4][0] == "microphone" and said[5:] == [("access", f"{camera} Undeclared"), ("scan", scan)], said
        print(f"ok a component set the Dock label; camera {camera}, microphone Undeclared and not asked for")

        said = run(program, work / "home")
        assert said[:3] == badge and said[5:] == [("access", "Undeclared Undeclared"),
                                                  ("scan", "camera: app.json does not say why the app wants it")], said
        print("ok outside an app nothing is declared, and the plugin that needs the camera does not run")


if __name__ == "__main__":
    main()
