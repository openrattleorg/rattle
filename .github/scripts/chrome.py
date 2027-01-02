# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Headless Chrome for the stack's browser tests, driven over
--remote-debugging-pipe with the standard library alone. Set CHROME to pick
the executable and CHROME_DEBUG=1 to see its own output.

Run as a program, it tests that `stop` lets Chrome end by itself, and kills it
only if it doesn't: python3 -B stack/chrome.py"""

import json
import os
import select
import shutil
import subprocess
import time


def browser():
    if os.environ.get("CHROME"):
        return os.environ["CHROME"]
    mac = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    if os.path.exists(mac):
        return mac
    for name in ["google-chrome", "chromium", "chromium-browser", "chrome"]:
        if path := shutil.which(name):
            return path
    raise SystemExit("Set CHROME to a Chrome or Chromium executable.")


def stop(process, timeout=10):
    """End Chrome so that its profile can be removed. A killed Chrome leaves processes of its own that still write there
    for a moment, so it is asked to close them first, and killed only if it hasn't ended within timeout seconds."""
    process.terminate()
    try:
        process.wait(timeout)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()


class Chrome:
    """One headless Chrome, one page, spoken to over the debugging pipe."""

    def __init__(self, profile):
        to_chrome_r, self.to_chrome = os.pipe()
        self.from_chrome, from_chrome_w = os.pipe()

        def fds():
            os.dup2(to_chrome_r, 3)
            os.dup2(from_chrome_w, 4)

        self.process = subprocess.Popen(
            [browser(), "--headless=new", "--remote-debugging-pipe", "--no-first-run",
             "--no-default-browser-check", f"--user-data-dir={profile}", "about:blank"],
            preexec_fn=fds, pass_fds=(3, 4), stdout=subprocess.DEVNULL, stderr=None if os.environ.get("CHROME_DEBUG") else subprocess.DEVNULL)
        os.close(to_chrome_r)
        os.close(from_chrome_w)
        self.buffer = b""
        self.next_id = 0
        # The first answer waits for the whole browser to start, which a busy CI machine took over 30 s for.
        target = self.send("Target.createTarget", {"url": "about:blank"}, timeout=120)["targetId"]
        self.session = self.send("Target.attachToTarget", {"targetId": target, "flatten": True})["sessionId"]

    def send(self, method, params=None, session=None, timeout=30):
        self.next_id += 1
        message = {"id": self.next_id, "method": method, "params": params or {}}
        if session:
            message["sessionId"] = session
        os.write(self.to_chrome, json.dumps(message).encode() + b"\0")
        deadline = time.monotonic() + timeout
        while True:
            while b"\0" in self.buffer:
                raw, self.buffer = self.buffer.split(b"\0", 1)
                reply = json.loads(raw)
                if reply.get("id") == self.next_id:
                    if "error" in reply:
                        raise RuntimeError(f"{method}: {reply['error']}")
                    return reply["result"]
            left = deadline - time.monotonic()
            if left <= 0 or not select.select([self.from_chrome], [], [], left)[0]:
                raise TimeoutError(method)
            chunk = os.read(self.from_chrome, 1 << 16)
            if not chunk:
                raise RuntimeError("Chrome closed the pipe")
            self.buffer += chunk

    def page(self, method, params=None):
        return self.send(method, params, self.session)

    def evaluate(self, expression):
        """The value of expression in the page, awaited; None while it reloads."""
        try:
            result = self.page("Runtime.evaluate", {
                "expression": expression, "awaitPromise": True, "returnByValue": True})
        except RuntimeError:
            return None
        if "exceptionDetails" in result:
            return None
        return result["result"].get("value")

    def wait(self, expression, want, what, timeout=30):
        deadline = time.monotonic() + timeout
        got = None
        while time.monotonic() < deadline:
            got = self.evaluate(expression)
            if got == want:
                return
            time.sleep(0.1)
        raise SystemExit(f"FAIL {what}: {expression} gave {got!r}, wanted {want!r}")

    def close(self):
        stop(self.process)


def stop_tests():
    """The tests of `stop`. A small program takes the place of Chrome: asked to
    end, it says so in a file, or takes no notice."""
    import signal
    import sys
    import tempfile
    import unittest
    from pathlib import Path

    STAND_IN = """\
import pathlib, signal, sys, time
def end(*_):
    if sys.argv[2] == "ends":
        time.sleep(0.2)
        pathlib.Path(sys.argv[1]).write_text("ended")
        sys.exit(0)
signal.signal(signal.SIGTERM, end)
print("ready", flush=True)
for _ in range(200):
    time.sleep(0.05)
"""

    @unittest.skipIf(sys.platform == "win32", "Windows has no SIGTERM to answer")
    class Stop(unittest.TestCase):
        def stop(self, how, timeout):
            """How the program ended, and what it wrote."""
            with tempfile.TemporaryDirectory() as folder:
                note = Path(folder, "note")
                with subprocess.Popen([sys.executable, "-c", STAND_IN, note, how], stdout=subprocess.PIPE) as process:
                    self.addCleanup(process.kill)
                    self.assertEqual(process.stdout.readline(), b"ready\n")
                    stop(process, timeout)
                    return process.returncode, note.read_text() if note.exists() else None

        def test_it_ends_by_itself(self):
            self.assertEqual(self.stop("ends", 30), (0, "ended"))

        def test_it_is_killed_if_it_does_not(self):
            self.assertEqual(self.stop("stays", 0.5), (-signal.SIGKILL, None))

    return unittest.defaultTestLoader.loadTestsFromTestCase(Stop)


if __name__ == "__main__":
    import unittest

    raise SystemExit(not unittest.TextTestRunner().run(stop_tests()).wasSuccessful())
