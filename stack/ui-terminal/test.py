#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Uses the task list program in a real pseudo-terminal.

    STACK_OUT=DIR stack/test.sh ui-terminal
    stack/ui-terminal/test.py DIR/ui_terminal

Checks what the unit tests can't: that the program reads and writes a
terminal, follows its size, and leaves its settings as they were.
"""
import fcntl
import os
import pty
import re
import select
import signal
import struct
import subprocess
import sys
import termios
import time


def settings(terminal):
    """Its settings, but for a bit that macOS sets on the way back to reading
    lines: it says that input waits to be shown again."""
    now = termios.tcgetattr(terminal)
    now[3] &= ~getattr(termios, "PENDIN", 0)
    return now


class Program:
    def __init__(self, command, lines=24, columns=60, new_session=True):
        argv = [command] if isinstance(command, str) else command
        self.ours, self.theirs = pty.openpty()
        self.resize(lines, columns)
        self.before = settings(self.theirs)
        self.sent = b""
        env = dict(os.environ, TERM="xterm-256color", NO_COLOR="1")
        popen = dict(start_new_session=True) if new_session else dict(preexec_fn=os.setpgrp)
        self.child = subprocess.Popen(
            argv, stdin=self.theirs, stdout=self.theirs, stderr=self.theirs, env=env, **popen)

    def resize(self, lines, columns):
        fcntl.ioctl(self.theirs, termios.TIOCSWINSZ, struct.pack("HHHH", lines, columns, 0, 0))

    def until(self, wanted, seconds=20):
        """Reads until the output since the last call matches, and forgets it."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if select.select([self.ours], [], [], 0.1)[0]:
                self.sent += os.read(self.ours, 65536)
            if re.search(wanted, self.sent):
                seen, self.sent = self.sent, b""
                return seen
        raise AssertionError("no %r in %r" % (wanted, self.sent))

    def type(self, data):
        os.write(self.ours, data)

    def end(self, code):
        assert self.child.wait(20) == code, self.child.returncode
        assert settings(self.theirs) == self.before, "the terminal's settings were not put back"


def main(path):
    program = Program(path)
    program.until(rb"0 left")
    assert not termios.tcgetattr(program.theirs)[3] & termios.ECHO
    program.type(b"milk")
    program.until(rb"milk")
    program.type(b"\r")
    program.until(rb"1 left")
    # A paste with a line break fills the field and presses nothing.
    program.type(b"\x1b[200~bre\rad\x1b[201~")
    program.until(rb"bread")
    program.type(b"\r")
    program.until(rb"2 left")
    # Tab to the button, then to the first task, and check it.
    program.type(b"\t\t ")
    program.until(rb"1 left")
    program.resize(24, 30)
    seen = program.until("\x1b\\[2J(?s:.*)1 left(?s:.*)\u2518".encode())
    # Two borders, each as wide as the terminal but for its corners.
    assert seen[seen.rindex(b"\x1b[2J"):].count("\u2500".encode()) == 2 * 28, seen
    program.type(b"\x03")
    program.until(rb"\x1b\[\?1049l")
    program.end(0)

    # Ctrl+Z suspends it and gives the terminal back; continuing draws again.
    suspended = Program(path, new_session=False)
    suspended.until(rb"0 left")
    suspended.type(b"\x1a")
    end = time.monotonic() + 10
    pid, status = 0, 0
    while time.monotonic() < end:
        pid, status = os.waitpid(suspended.child.pid, os.WUNTRACED | os.WNOHANG)
        if pid != 0:
            break
        time.sleep(0.05)
    if pid == 0 or not os.WIFSTOPPED(status):
        suspended.child.kill()
        suspended.child.wait(20)
        raise AssertionError("the program did not stop on Ctrl+Z")
    assert settings(suspended.theirs) == suspended.before, "the terminal's settings were not put back on suspend"
    os.killpg(suspended.child.pid, signal.SIGCONT)
    time.sleep(0.1)
    suspended.until(rb"0 left")
    suspended.type(b"\x03")
    suspended.until(rb"\x1b\[\?1049l")
    suspended.end(0)

    # The whole job stops, not only the app.
    wrapped = Program(["sh", "-c", '"$1"; echo WRAPPER_DONE', "sh", path], new_session=False)
    wrapped.until(rb"0 left")
    wrapped.type(b"\x1a")
    end = time.monotonic() + 10
    pid, status = 0, 0
    while time.monotonic() < end:
        pid, status = os.waitpid(wrapped.child.pid, os.WUNTRACED | os.WNOHANG)
        if pid != 0:
            break
        time.sleep(0.05)
    if pid == 0 or not os.WIFSTOPPED(status):
        wrapped.child.kill()
        wrapped.child.wait(20)
        raise AssertionError("the wrapper job did not stop on Ctrl+Z")
    os.killpg(wrapped.child.pid, signal.SIGCONT)
    time.sleep(0.1)
    wrapped.until(rb"0 left")
    wrapped.type(b"\x03")
    wrapped.until(rb"\x1b\[\?1049l")
    wrapped.end(0)

    # Without a terminal it says so and changes nothing.
    alone = subprocess.run([path], stdin=subprocess.DEVNULL, capture_output=True, text=True)
    assert alone.returncode == 1 and "must be a terminal" in alone.stderr and not alone.stdout, alone

    # A terminal that goes away ends it.
    gone = Program(path)
    gone.until(rb"0 left")
    os.close(gone.ours)
    os.close(gone.theirs)
    try:
        gone.child.wait(20)
    except subprocess.TimeoutExpired:
        gone.child.send_signal(signal.SIGKILL)
        raise
    print("ui-terminal: ok")


if __name__ == "__main__":
    main(sys.argv[1])
