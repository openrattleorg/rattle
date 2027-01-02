# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Open a real window with examples/check.rt on macOS, off the screen, and let its page check itself. Then ask
for files with examples/dialog.rt: a stand-in for the user answers and cancels, and real panels are made, never seen,
and cancelled. Then take pictures with examples/picture.rt and read them with Python's zlib and macOS's own image
reader. Then let the host program examples/offscreen.rt draw an app into its own memory, and click and type in it.
Last, run examples/server.rs as a server and as an app that calls it.

    python3 -B stack/ui-desktop/test.py          # nothing appears
    python3 -B stack/ui-desktop/test.py --show   # the window comes up for a second

On Linux, use examples/check_linux.rt in a real X11 window, with a mouse and a keyboard. This needs WebKitGTK 4.1,
Openbox, Xvfb, xauth, xdotool, xprop, xwininfo, D-Bus, the Rattle compiler package and cc:

    dbus-run-session -- xvfb-run -a python3 -B stack/ui-desktop/test.py

There, --wayland starts it under a Wayland compositor, with WAYLAND_DISPLAY set, and --counter PATH clicks the Quit
button of a build of examples/counter.rt. Use --report for the Markdown feature table. On a multi-monitor X11
display, --primary-origin X Y runs the two-window case with the primary monitor's origin in root coordinates.
"""

from contextlib import contextmanager, redirect_stdout
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from io import StringIO
from pathlib import Path
import argparse
import atexit
import os
import re
import select
import shutil
import struct
import subprocess
import sys
import tempfile
import threading
import time
import traceback
import zlib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import programs  # noqa: E402

# (folder, crate name), each built on the ones before it.
CRATES = [("foreign", "foreign"), ("ui", "ui"), ("ui-state", "ui_state"), ("json", "json"), ("ui-web", "ui_web"),
          ("compress", "compress"), ("ui-desktop", "ui_desktop")]
# What examples/server.rs needs besides, for `rpc`.
SERVER_CRATES = [("no-panic", "no_panic"), ("http", "http"), ("http2", "http2"), ("crypto", "crypto"), ("ws", "ws"),
                 ("runtime", "runtime"), ("server", "server"), ("tls", "tls"), ("x509", "x509"), ("client", "client"),
                 ("session", "session"), ("rpc", "rpc")]


def build(directory):
    crates = [folder for folder, _ in CRATES]
    examples = ("counter", "check", "native", "dialog", "picture", "offscreen", "window", "ticks")
    built = programs.build(directory / "built", crates, {name: HERE / f"examples/{name}.rt" for name in examples}, system="macOS")
    source = HERE / "examples/server.rs"
    built |= programs.build(directory / "server", [*crates, *(folder for folder, _ in SERVER_CRATES)],
                            {"shop": source, "shop_server": (source, "--cfg", "rpc_server")}, system="macOS")
    for name, program in built.items():
        shutil.copy(program, directory / name.replace("_", "-"))
    return directory


def window(directory, home):
    """The app hears its window's size and dark or light, on its first page and after each change."""
    done = subprocess.run([directory / "window", "--check"], capture_output=True, text=True, timeout=60, env=home)
    lines = [line.rsplit(", ", 2) for line in done.stdout.splitlines()]
    sizes = ["640 by 480, wide, turned 0", "560 by 400, wide, turned 0", "320 by 400, narrow, turned 1",
             "320 by 400, narrow, turned 1"]
    # This computer says whether it starts dark and whether motion is reduced. The last line has the other scheme.
    schemes, motions = [line[1] for line in lines], {line[2] for line in lines}
    if (done.returncode or [line[0] for line in lines] != sizes or len(set(schemes[:3])) != 1
            or set(schemes) != {"dark", "light"} or len(motions) != 1):
        raise SystemExit(f"window: exit {done.returncode}\n{done.stdout}{done.stderr}")
    print("desktop window: its size and dark or light reach the app")


def timers(directory, home):
    """The app's timers run by themselves, stop with their component and start again."""
    done = subprocess.run([directory / "ticks"], capture_output=True, text=True, timeout=60, env=home)
    if done.returncode or done.stdout != "passed\n":
        raise SystemExit(f"timers: exit {done.returncode}\n{done.stdout}{done.stderr}")
    print("desktop timers: they tick, stop and start again")


def dialogs(work, home):
    chosen = r'Some(["/tmp/a \"b\" \\ é\u{2028}.png", "/tmp/日本.jpg"])'
    for user, opened in (("double", chosen), ("panel", "Some([])")):
        done = subprocess.run([work / "dialog", user], capture_output=True, text=True, timeout=60, env=home)
        shown = f"Ok(Ok(())), then opened {opened}"
        # The stand-in is done with the first of two before the app asks for the second.
        twice = f"Ok(Ok(())) Ok(Ok(())), then opened {opened}, then opened {opened}" if user == "double" else \
            f"Ok(Ok(())) Ok(Err(AlreadyOpen)), then opened {opened}"
        expected = [f"open: {shown}", f"folder: {shown}", "save: Ok(Ok(())), then saved Some([])", f"twice: {twice}",
                    "misnamed: Ok(Err(BadEvent))", "window: true, then closed", f"open: {shown}"]
        # The second window hears of its own panel, the first does not, and one that closes takes its panel with it.
        if done.returncode or done.stdout.splitlines() != [f"second: {shown}", " | ".join(expected)]:
            raise SystemExit(f"{user}: exit {done.returncode}\n{done.stdout}{done.stderr}")
    print("desktop panels: a stand-in for the user chose and cancelled, real panels of two windows were made and cancelled")


def pixels(file):
    """The size and rows of a PNG file as Picture.png writes it, with every check sum looked at."""
    data = file.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", file
    at, chunks = 8, {}
    while at < len(data):
        length, kind = struct.unpack(">I4s", data[at:at + 8])
        body = data[at + 8:at + 8 + length]
        assert struct.unpack(">I", data[at + 8 + length:at + 12 + length])[0] == zlib.crc32(kind + body), kind
        chunks[kind] = body
        at += 12 + length
    width, height, *form = struct.unpack(">IIBBBBB", chunks[b"IHDR"])
    assert form == [8, 6, 0, 0, 0], form
    raw = zlib.decompress(chunks[b"IDAT"])  # checks its Adler-32
    step = 1 + width * 4
    assert len(raw) == step * height and not any(raw[::step]), "one unfiltered row after another"
    return width, height, [raw[y * step + 1:(y + 1) * step] for y in range(height)]


def near(rows, x, y, colour):
    got = tuple(rows[y][x * 4:x * 4 + 4])
    if any(abs(a - b) > 3 for a, b in zip(got, (*colour, 255))):
        raise SystemExit(f"pixel {x},{y} of {len(rows[0]) // 4}x{len(rows)} is {got}, not {colour}")


def offscreen(work, home):
    done = subprocess.run([work / "offscreen"], capture_output=True, text=True, timeout=60, env=home)
    refused = ('ShortcutRefused { name: "go", why: Failed }' if sys.platform == "darwin"
               else "global shortcut unsupported")
    wanted = [
        "drawn", "moving", "hover", *([] if sys.platform == "darwin" else ["pointer down", "pointer up at the last position"]),
        refused, "initial text", "backspace", "delete at start", "typed", "forward delete", "clicked 3 times",
        "dropped", "dropped", "closed its window", "closed",
    ]
    if done.returncode or done.stdout.splitlines() != wanted:
        raise SystemExit(f"offscreen: exit {done.returncode}\n{done.stdout}{done.stderr}")
    print("off-screen app: drawn into the host's memory, clicked and typed in")


def calls(work, home):
    """An app calls functions of its server on another thread, and its page goes on meanwhile."""
    app, server = work / "shop", work / "shop-server"
    body = b"the shop has no such thing"
    if body not in server.read_bytes() or body in app.read_bytes():
        raise SystemExit("the body of a server function belongs in the server and not in the app")
    with subprocess.Popen([server], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True) as running:
        late = threading.Timer(60, running.kill)
        late.start()
        try:
            base = running.stdout.readline().strip()
            done = subprocess.run([app, base, "--check"], capture_output=True, text=True, timeout=50, env=home)
        finally:
            late.cancel()
            running.kill()
    lines = done.stdout.splitlines()
    # The shop opens at the same time as the first answer comes, so its line may be before or after that one.
    opened = [line for line in lines if line.startswith("opened")]
    rest = [line for line in lines if not line.startswith("opened")]
    wanted = ["ready", "the page goes on", "tea: 3 coins", "no gold here", "no server", "the work panicked",
              "tea: 3 coins"]
    if done.returncode or opened != ["opened: Some(Ok(true))"] or rest != wanted:
        raise SystemExit(f"server: exit {done.returncode}\n{done.stdout}{done.stderr}")
    print("desktop app and its server: answers, errors, no server and a panic, and the page never waited")


def pictures(work, home):
    red, blue, white = (200, 40, 0), (0, 0, 255), (255, 255, 255)
    folder = work / "pictures"
    folder.mkdir()
    # The setting for a Mac that always shows scrollbars: the page is a little taller than the picture, and still as wide.
    command = [work / "picture", folder]
    if sys.platform == "darwin":
        command.extend(["-AppleShowScrollBars", "Always"])
    done = subprocess.run(command, capture_output=True, text=True, timeout=60, env=home)
    if done.returncode or done.stdout.splitlines()[-1:] != ["no picture of an app that stopped"]:
        raise SystemExit(f"exit {done.returncode}\n{done.stdout}{done.stderr}")
    for name, size, edge in (("quarter", (200, 100), 50), ("most", (200, 100), 150), ("large", (3000, 2000), 1500)):
        file = folder / f"{name}.png"
        width, height, rows = pixels(file)
        assert (width, height) == size, (name, width, height)
        near(rows, 0, 0, red)
        near(rows, edge - 2, 18, red)
        near(rows, edge + 2, 18, white)
        near(rows, 2, 22, blue)
        near(rows, 38, 58, blue)
        near(rows, 42, 40, white)
        near(rows, width - 1, height - 1, white)
        if not any(min(row[:400]) < 128 for row in rows[62:100]):
            raise SystemExit(f"{name}: no text under the square")
        if sys.platform == "darwin":
            # macOS reads the file too, and finds the same pixels.
            other = folder / f"{name}.bmp"
            subprocess.run(["sips", "-s", "format", "bmp", file, "--out", other], check=True, capture_output=True)
            bmp = other.read_bytes()
            start, (w, h), bits = *struct.unpack("<I", bmp[10:14]), struct.unpack("<ii", bmp[18:26]), bmp[28]
            assert (w, abs(h)) == size and bits in (24, 32), (w, h, bits)
            line = (w * bits // 8 + 3) // 4 * 4
            first = start if h < 0 else start + (abs(h) - 1) * line
            b, g, r = bmp[first:first + 3]
            near([bytes((r, g, b, 255))], 0, 0, red)
    if (folder / "quarter.png").read_bytes() != (folder / "again.png").read_bytes():
        raise SystemExit("two pictures of the same state differ")
    readers = "zlib and sips" if sys.platform == "darwin" else "zlib"
    print(f"desktop pictures: four taken with no window, read back by {readers}")


# The window on Linux: WebKitGTK with a real X11 window, Openbox and XTEST, or a Wayland compositor.
TIMEOUT = 30

HIDE_WEBKIT = """
#define _GNU_SOURCE
#include <dlfcn.h>
#include <string.h>

void *dlopen(const char *name, int flags) {
    if (name && !strcmp(name, "libwebkit2gtk-4.1.so.0"))
        return NULL;
    void *(*next)(const char *, int) = dlsym(RTLD_NEXT, "dlopen");
    return next(name, flags);
}
"""


# This fixture uses the exact runtime libraries, so it can run without GTK development headers.
MOCK_MEDIA_DEVICES = """
#include <assert.h>
#include <stddef.h>

typedef struct GValue GValue;
typedef int (*EmissionHook)(void *, unsigned, const GValue *, void *);

extern unsigned long webkit_web_view_get_type(void);
extern void *webkit_web_view_get_settings(void *view);
extern void webkit_settings_set_enable_mock_capture_devices(void *settings, int enabled);
extern void *g_type_class_ref(unsigned long type);
extern void g_type_class_unref(void *type_class);
extern unsigned g_signal_lookup(const char *name, unsigned long type);
extern unsigned long g_signal_add_emission_hook(unsigned signal, unsigned detail, EmissionHook hook,
                                                void *data, void (*destroy)(void *));
extern void *g_value_get_object(const GValue *value);

static int loaded(void *hint, unsigned count, const GValue *arguments, void *data) {
    (void)hint;
    (void)data;
    assert(count == 2);
    void *view = g_value_get_object(arguments);
    webkit_settings_set_enable_mock_capture_devices(webkit_web_view_get_settings(view), 1);
    return 1;
}

__attribute__((constructor)) static void install(void) {
    unsigned long view = webkit_web_view_get_type();
    void *type_class = g_type_class_ref(view);
    unsigned signal = g_signal_lookup("load-changed", view);
    assert(signal != 0);
    assert(g_signal_add_emission_hook(signal, 0, loaded, NULL, NULL) != 0);
    g_type_class_unref(type_class);
}
"""


def build_linux(work):
    examples = {
        "counter": HERE / "examples/counter.rt",
        "check_linux": HERE / "examples/check_linux.rt",
        "dialog": HERE / "examples/dialog.rt",
        "picture": HERE / "examples/picture.rt",
        "offscreen": HERE / "examples/offscreen.rt",
    }
    built = programs.build(work / "built", ["foreign", "foreign-gtk", "ui", "ui-state", "ui-desktop"], examples)
    for name, program in built.items():
        shutil.copy(program, work / name)
    subprocess.run(["cc", "-x", "c", "-shared", "-fPIC", "-o", work / "hide-webkit.so", "-", "-ldl"],
                   input=HIDE_WEBKIT, text=True, check=True)


def xdo(*words, env=None):
    return subprocess.check_output(["xdotool", *map(str, words)], env=env, text=True, timeout=TIMEOUT).strip()


def geometry(wid):
    return dict(line.split("=", 1) for line in xdo("getwindowgeometry", "--shell", wid).splitlines())


def x11_window(title):
    # A closing native popup can disappear during XQueryTree. Repeat the lookup until the owner is named.
    deadline = time.monotonic() + TIMEOUT
    while time.monotonic() < deadline:
        result = subprocess.run(["xdotool", "search", "--onlyvisible", "--name", "^" + re.escape(title) + "$"],
                                capture_output=True, text=True, timeout=TIMEOUT)
        if result.returncode == 0 and result.stdout:
            return result.stdout.splitlines()[0]
        if result.returncode not in (0, 1):
            result.check_returncode()
        time.sleep(0.05)
    raise AssertionError(f"no visible window titled {title!r}: {result.stderr.strip()}")


def x11_click(wid, x, y, bar):
    xdo("mousemove", "--window", wid, x, y + bar, "click", 1)


def screen_without_manager():
    """Refuse a screen that has a window manager, and return a client of this screen. Xvfb starts anew when its last
    client leaves, and a program that connects just then fails. So this client stays until the test ends."""
    def manager(answer):
        # A window manager names a window of its own on the root and on that window, which is gone when it has ended.
        return answer.rpartition("# ")[2].strip() if "window id # " in answer else None
    client = subprocess.Popen(["xprop", "-root", "-spy", "_NET_SUPPORTING_WM_CHECK"], stdout=subprocess.PIPE, text=True)
    atexit.register(client.terminate)
    window = manager(client.stdout.readline())
    if window is not None:
        own = subprocess.run(["xprop", "-id", window, "_NET_SUPPORTING_WM_CHECK"], capture_output=True, text=True,
                             timeout=TIMEOUT)
        assert manager(own.stdout) != window, "the screen has a window manager already, run this in xvfb-run"
    return client


SCREEN = None


@contextmanager
def openbox():
    global SCREEN
    # Only one of ours may be replaced: it can hold the screen for a moment after it ended.
    replace = ["--replace"] if SCREEN else []
    SCREEN = SCREEN or screen_without_manager()
    with subprocess.Popen(["openbox", *replace], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                          text=True) as manager:
        try:
            # A window that opens before Openbox manages the screen may stay unmapped, and xdotool waits for it in vain.
            deadline = time.monotonic() + TIMEOUT
            while True:
                hints = subprocess.check_output(["xprop", "-root", "_NET_CLIENT_LIST", "_NET_SUPPORTED"],
                                                text=True, timeout=TIMEOUT)
                if "_NET_CLIENT_LIST(WINDOW)" in hints and "_NET_ACTIVE_WINDOW" in hints:
                    break
                assert manager.poll() is None, "Openbox ended early: " + manager.stderr.read()
                assert time.monotonic() < deadline, "Openbox doesn't manage the screen"
                time.sleep(0.02)
            yield
        finally:
            manager.terminate()
            manager.communicate(timeout=TIMEOUT)


@contextmanager
def linux_app(args, env, folder=None):
    with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          env=env, cwd=folder, text=True) as process:
        try:
            yield process
        finally:
            if process.poll() is None:
                process.kill()
            if not process.stdout.closed:
                stdout, stderr = process.communicate(timeout=TIMEOUT)
                if stdout or stderr:
                    print(stdout + stderr, end="")


def finished(process, expected, timeout=TIMEOUT):
    stdout, stderr = process.communicate(timeout=timeout)
    assert process.returncode == 0 and stdout.splitlines() == expected, (process.returncode, stdout, stderr)


@contextmanager
def listen():
    requests = []

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            requests.append(self.path)
            self.send_response(200)
            self.end_headers()
            self.wfile.write(b"outside the app")

        def log_message(self, *_):
            pass

    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
        running = threading.Thread(target=server.serve_forever)
        running.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}", requests
        finally:
            server.shutdown()
            running.join(timeout=TIMEOUT)
            if requests:
                print(f"Unexpected requests at the loopback server: {requests}", file=sys.stderr)


def opener(work, env):
    """Give GIO a test-only HTTP handler that records an address without requesting it."""
    config, applications = work / "config", work / "data/applications"
    config.mkdir()
    applications.mkdir(parents=True)
    launch = work / "launch"
    launch.write_text('#!/bin/sh\nprintf "%s\\n" "$1" > "$LINUX_DESKTOP_LAUNCHED"\n')
    launch.chmod(0o755)
    (applications / "desktop-test.desktop").write_text(
        "[Desktop Entry]\nType=Application\nName=Desktop test\n"
        f"Exec={launch} %u\nMimeType=x-scheme-handler/http;\n")
    (config / "mimeapps.list").write_text("[Default Applications]\nx-scheme-handler/http=desktop-test.desktop;\n")
    logfile = work / "opened-url"
    env.update(XDG_CONFIG_HOME=str(config), XDG_DATA_HOME=str(applications.parent), LINUX_DESKTOP_LAUNCHED=str(logfile))
    return logfile


def eventually(check, message):
    deadline = time.monotonic() + TIMEOUT
    while time.monotonic() < deadline:
        if check():
            return
        time.sleep(0.05)
    raise AssertionError(message)


def window_is_active(wid):
    active = subprocess.check_output(["xprop", "-root", "_NET_ACTIVE_WINDOW"], text=True, timeout=TIMEOUT)
    _, marker, ids = active.partition("window id # ")
    return bool(marker) and ids.strip() == hex(int(wid))


def activate_window(wid):
    def focused():
        if not window_is_active(wid):
            return False
        focus = subprocess.run(["xdotool", "getwindowfocus"], text=True, capture_output=True, timeout=TIMEOUT)
        return focus.returncode == 0 and focus.stdout.strip() == wid

    xdo("windowactivate", wid)
    eventually(focused, f"Openbox did not focus window {wid}")


def window_bar(wid, page_height):
    """Wait for the X11 client to fit the menu bar above the expected page height."""
    bar = 0

    def allocated():
        nonlocal bar
        bar = int(geometry(wid)["HEIGHT"]) - page_height
        return bar > 0

    eventually(allocated, f"client {wid} did not fit its menu bar")
    return bar


def x11(work, env):
    logfile = opener(work, env)
    with openbox(), listen() as (origin, requests):
        with linux_app([work / "check_linux", origin], env) as process:
            wid = x11_window("Linux desktop ready")
            xdo("windowactivate", "--sync", wid)
            bar = window_bar(wid, 240)
            x11_click(wid, 70, 22, bar)
            assert x11_window("Linux desktop counted") == wid
            x11_click(wid, 70, 57, bar)
            assert x11_window("Linux desktop canceled") == wid
            x11_click(wid, 70, 92, bar)
            xdo("type", "hello")
            assert x11_window("Linux desktop typed") == wid
            x11_click(wid, 70, 127, bar)
            assert x11_window("Linux desktop checked navigation") == wid
            x11_click(wid, 70, 162, bar)
            url = origin + "/clicked"
            eventually(lambda: logfile.exists() and logfile.read_text() == url + "\n",
                       f"the system opener did not receive {url}")
            xdo("key", "Alt+F4")
            finished(process, ["ready", "count 1", "canceled", "typed hello", "window manager close", "dropped", "returned"])
        assert requests == [], requests
        with linux_app([work / "check_linux", origin], env) as process:
            wid = x11_window("Linux desktop ready")
            xdo("windowactivate", "--sync", wid)
            bar = window_bar(wid, 240)
            x11_click(wid, 70, 197, bar)
            finished(process, ["ready", "quit", "dropped", "returned"])
    print("X11 click, rendered count, canceled form, typing, denied navigation, external link, WM close and quit")


def check_x11_position(wid, origin, position):
    expected = tuple(offset + coordinate for offset, coordinate in zip(origin, position))
    actual = None

    def positioned():
        nonlocal actual
        client = geometry(wid)
        actual = (int(client["X"]), int(client["Y"]))
        # Openbox decorates the client. Allow space for the frame and title bar in xdotool's result.
        return all(abs(got - wanted) <= 64 for got, wanted in zip(actual, expected))

    try:
        eventually(positioned, f"window {wid} did not reach root position {expected}")
    except AssertionError as error:
        raise AssertionError(f"{error}, last position was {actual}") from error


def windows(work, env, primary_origin=None):
    env = {**env, "GTK_THEME": "Adwaita"}
    with openbox(), linux_app([work / "check_linux", "--windows"], env) as process:
        parent = x11_window("Linux parent ready 1")
        parent_bar = window_bar(parent, 240)
        xdo("windowactivate", "--sync", parent)
        x11_click(parent, 70, 22, parent_bar)
        child = x11_window("Linux child ready 1")
        child_bar = window_bar(child, 220)
        assert parent != child
        origin = primary_origin if primary_origin is not None else (0, 0)
        check_x11_position(child, origin, (510, 70))
        xdo("windowmove", "--sync", child, 540, 80)
        xdo("windowactivate", "--sync", child)

        def focus_entry():
            if xdo("getwindowname", child) == "Linux child entry focused":
                return True
            x11_click(child, 70, 22, child_bar)
            return False

        eventually(focus_entry, "the child input did not receive focus")
        xdo("type", "cat")
        assert x11_window("Linux child typed") == child
        x11_click(child, 70, 57, child_bar)
        assert x11_window("Linux child ready 2") == child
        x11_click(child, 70, 92, child_bar)
        assert x11_window("Linux child ready 3") == child
        x11_click(child, 70, 127, child_bar)
        eventually(lambda: xdo("getactivewindow") == parent, "the parent did not regain focus")
        assert x11_window("Linux child blurred") == child
        x11_click(parent, 70, 57, parent_bar)
        assert x11_window("Linux parent waiting for worker") == parent
        process.stdin.write("finish\n")
        process.stdin.flush()
        assert x11_window("Linux parent work") == parent
        x11_click(parent, 70, 92, parent_bar)
        assert x11_window("Linux parent geometry") == parent
        if primary_origin is not None:
            check_x11_position(parent, primary_origin, (75, 80))
        x11_click(parent, 70, 162, parent_bar)
        assert x11_window("Linux parent Dark") == parent
        x11_click(parent, 70, 162, parent_bar)
        assert x11_window("Linux parent Light") == parent
        xdo("windowactivate", "--sync", child)
        xdo("key", "Alt+F4")
        assert x11_window("Linux parent heard closed") == parent
        x11_click(parent, 70, 22, parent_bar)
        assert x11_window("Linux child ready 1") != parent
        xdo("windowactivate", "--sync", parent)
        xdo("key", "Alt+F4")
        finished(process, [
            "parent 1 ready Light", "child 1 ready Dark", "child typed cat", "child submitted",
            "child 1 dropped", "child 2 ready Dark", "child 2 dropped", "child 3 ready Dark",
            "parent work 42", "parent geometry 420 300 at 75 80",
            "parent changed to Dark", "parent changed to Light", "child 3 dropped",
            "parent heard closed", "child 1 ready Dark", "parent 1 dropped", "child 1 dropped", "windows returned",
        ])
    print("X11 two windows, separate assets and appearance, form navigation, reload, focus, worker wake and geometry")


def wayland(work, env):
    with linux_app([work / "check_linux", "", "--auto-quit"], env) as process:
        finished(process, ["ready", "dropped", "returned"])
    with linux_app([work / "check_linux", "--wayland-windows"], {**env, "GTK_THEME": "Adwaita"}) as process:
        stdout, stderr = process.communicate(timeout=TIMEOUT)
        lines = stdout.splitlines()
        assert process.returncode == 0, (process.returncode, stdout, stderr)
        assert lines[:3] == ["parent 1 ready Light", "Wayland global shortcut unsupported",
                             "child 1 ready Dark"], (stdout, stderr)
        assert sorted(lines[3:-1]) == ["child 1 dropped", "parent 1 dropped"], (stdout, stderr)
        assert lines[-1] == "windows returned", (stdout, stderr)
    with linux_app([work / "check_linux", "--wayland-replaced-window"], {**env, "GTK_THEME": "Adwaita"}) as process:
        finished(process, ["parent 1 ready Light", "Wayland global shortcut unsupported", "parent 1 dropped",
                           "child 1 ready Dark", "child 1 dropped", "windows returned"])
    print("Wayland windows used separate appearances and refused global shortcuts. The last window made way for another.")


@contextmanager
def pixel_reader():
    import ctypes as c

    # Xvfb uses an X11 drawable for the client area. Read the center without moving the pointer.
    x11 = c.CDLL("libX11.so.6")
    x11.XOpenDisplay.argtypes = [c.c_char_p]
    x11.XOpenDisplay.restype = c.c_void_p
    x11.XCloseDisplay.argtypes = [c.c_void_p]
    x11.XGetImage.argtypes = [c.c_void_p, c.c_ulong, c.c_int, c.c_int, c.c_uint, c.c_uint, c.c_ulong, c.c_int]
    x11.XGetImage.restype = c.c_void_p
    x11.XGetPixel.argtypes = [c.c_void_p, c.c_int, c.c_int]
    x11.XGetPixel.restype = c.c_ulong
    x11.XDestroyImage.argtypes = [c.c_void_p]
    display = x11.XOpenDisplay(None)
    assert display
    try:
        def get(wid):
            image = x11.XGetImage(display, int(wid), 170, 120, 1, 1, c.c_ulong(-1).value, 2)
            assert image
            try:
                return x11.XGetPixel(image, 0, 0)
            finally:
                x11.XDestroyImage(image)
        yield get
    finally:
        x11.XCloseDisplay(display)


def script_alert(work, env):
    with openbox(), pixel_reader() as pixel, linux_app([work / "check_linux", "--alert"], env) as process:
        wid = x11_window("Linux script alert")
        xdo("windowactivate", "--sync", wid)
        for cover in (False, True):
            deadline = time.monotonic() + TIMEOUT
            while (pixel(wid) != 0xC50010) != cover and time.monotonic() < deadline:
                time.sleep(0.05)
            assert (pixel(wid) != 0xC50010) == cover, "expected the alert to cover the red page" if cover else "page did not paint"
            if not cover:
                xdo("mousemove", "--window", wid, 24, 18, "click", 1)
        xdo("key", "Alt+F4")
        finished(process, ["alert app requested quit", "alert app dropped", "alert run returned"])
    print("app quit while a WebKit script alert covered the page")


def type_name(name, title):
    # A chooser that is still reading its folder can lose the letters. Without an answer, type the whole name again in
    # place of what is there. Each answer gives the window another title than the one before.
    deadline = time.monotonic() + TIMEOUT
    while time.monotonic() < deadline:
        time.sleep(0.5)
        xdo("key", "ctrl+a")
        xdo("type", "--delay", "40", name)
        time.sleep(0.3)
        xdo("key", "Return")
        for _ in range(60):
            found = subprocess.run(["xdotool", "search", "--onlyvisible", "--name", "^" + re.escape(title) + "$"],
                                   capture_output=True, text=True, timeout=TIMEOUT)
            if found.returncode == 0:
                return
            time.sleep(0.05)
    raise AssertionError(f"typing {name} gave no window titled {title!r}")


def native_panels(work, env):
    dialogs(work, env)
    # The save panel starts here, so no file of an earlier run can bring up the question about overwriting.
    saves = work / "saves"
    saves.mkdir()
    with openbox(), linux_app([work / "check_linux", "--panels"], {**env, "HOME": str(saves)}, saves) as process:
        owner = x11_window("Linux panels ready")
        bar = window_bar(owner, 210)
        for title, y in (("Open review file", 22), ("Save review file", 57), ("Choose review folder", 92)):
            xdo("windowactivate", "--sync", owner)
            x11_click(owner, 60, y, bar)
            chooser = x11_window(title)
            xdo("windowactivate", "--sync", chooser)
            xdo("key", "Escape")
            assert x11_window(f"Canceled {title}") == owner
        # GTK's own chooser takes each of these names. Only the second is a file that the program asked for.
        for name in ("note.txt", "note.png"):
            (work / name).touch()
        for name, title in (("missing.txt", "Canceled Open review file"), ("note.txt", "Linux panels opened"),
                            ("note.png", "Canceled Open review file")):
            xdo("windowactivate", "--sync", owner)
            x11_click(owner, 60, 22, bar)
            chooser = x11_window("Open review file")
            xdo("windowactivate", "--sync", chooser)
            type_name(str(work / name), title)
            assert x11_window(title) == owner
        x11_click(owner, 60, 57, bar)
        chooser = x11_window("Save review file")
        xdo("windowactivate", "--sync", chooser)
        xdo("key", "Return")
        assert x11_window("Linux panels saved") == owner
        xdo("windowactivate", "--sync", owner)
        xdo("key", "Alt+F4")
        finished(process, ["picked canceled", "saved canceled", "folder canceled", "picked canceled", "opened note.txt",
                           "picked canceled", "saved report.csv.txt", "panel run returned"])
    print("GTK native file panels reported Escape, opened only an existing file with the allowed ending, and accepted the save suggestion")


def mapped_x11_menu():
    # GTK's popup windows are root children outside Openbox's managed client list.
    env = {**os.environ, "LC_ALL": "C"}
    tree = subprocess.check_output(["xwininfo", "-root", "-children"], env=env, text=True, timeout=TIMEOUT)
    for wid in re.findall(r"^\s+(0x[0-9a-f]+)\s", tree, re.MULTILINE):
        kind = subprocess.run(["xprop", "-id", wid, "_NET_WM_WINDOW_TYPE"], capture_output=True, text=True, timeout=TIMEOUT)
        if not re.search(r"_NET_WM_WINDOW_TYPE_(DROPDOWN|POPUP)_MENU\b", kind.stdout):
            continue
        # GTK may retain the window after dismissing its menu.
        stats = subprocess.run(["xwininfo", "-id", wid, "-stats"], env=env, capture_output=True, text=True, timeout=TIMEOUT)
        if stats.returncode == 0 and "Map State: IsViewable" in stats.stdout:
            return str(int(wid, 16))
    return None


def wait_x11_menu(name):
    menu = None

    def mapped():
        nonlocal menu
        menu = mapped_x11_menu()
        return menu is not None

    eventually(mapped, f"GTK did not map the {name}")
    return menu


def native_menus(work, env):
    def bar_offset(wid, page_height):
        return int(geometry(wid)["HEIGHT"]) - page_height

    with openbox(), linux_app([work / "check_linux", "--menus"], {**env, "GTK_THEME": "Adwaita"}) as process:
        owner = x11_window("Linux menus ready")
        xdo("windowactivate", "--sync", owner)
        eventually(lambda: bar_offset(owner, 240) > 0, "the primary client did not fit its menu bar")
        xdo("mousemove", 0, 0)
        process.stdin.write("popup\n")
        process.stdin.flush()
        popup = wait_x11_menu("task popup")
        client, menu = geometry(owner), geometry(popup)
        assert all(abs(int(menu[axis]) - int(client[axis])) <= 64 for axis in ("X", "Y")), (menu, client)
        xdo("key", "Down", "Return")
        assert x11_window("Linux menus startup-popup") == owner
        eventually(lambda: mapped_x11_menu() is None, "the task popup did not close")
        xdo("key", "ctrl+k")
        assert x11_window("Linux menus shortcut") == owner
        xdo("mousemove", "--window", owner, 18, 12, "click", 1)
        wait_x11_menu("menu bar dropdown")
        xdo("key", "Down", "Return")
        assert x11_window("Linux menus bar") == owner
        eventually(lambda: mapped_x11_menu() is None, "the menu bar dropdown did not close")
        xdo("mousemove", "--window", owner, 120, 22 + bar_offset(owner, 240), "click", 3)
        wait_x11_menu("pointer popup")
        xdo("key", "Down", "Return")
        assert x11_window("Linux menus popup") == owner
        eventually(lambda: mapped_x11_menu() is None, "the pointer popup did not close")
        x11_click(owner, 70, 57, bar_offset(owner, 240))
        assert x11_window("Linux menus choose") == owner
        x11_click(owner, 70, 127, bar_offset(owner, 240))
        second = x11_window("Linux menus second ready")
        sizes = [(owner, "primary", 360, 240), (second, "second", 280, 190)]

        def measure(round_number, with_bar):
            for wid, role, width, height in sizes:
                def has_expected_height():
                    offset = bar_offset(wid, height)
                    return offset > 0 if with_bar else offset == 0

                eventually(has_expected_height, f"{role} client failed to {'fit' if with_bar else 'remove'} its menu bar")
                x11_click(wid, 215, 20, bar_offset(wid, height))
                assert x11_window(f"Linux menus {role} {round_number} {width}x{height}") == wid

        measure(1, True)
        x11_click(second, 70, 162, bar_offset(second, 190))
        assert x11_window("Linux menus cleared") == second
        measure(2, False)
        x11_click(second, 70, 162, 0)
        assert x11_window("Linux menus restored") == second
        measure(3, True)
        x11_click(owner, 70, 92, bar_offset(owner, 240))
        finished(process, ["startup-popup", "shortcut", "bar", "popup", "choose", "menu run returned"])
    print("GTK menu bar, accelerator, task and pointer popups, programmatic activation and unchanged viewports in two windows")


def window_controls(work, env):
    def wm_state(wid, property_name):
        result = subprocess.check_output(["xprop", "-id", wid, "_NET_WM_STATE"], text=True, timeout=TIMEOUT)
        return "_NET_WM_STATE_" + property_name in result

    with openbox(), linux_app([work / "check_linux", "--controls"], env) as process:
        wid = x11_window("Linux controls ready")
        activate_window(wid)
        xdo("key", "a")
        eventually(lambda: wm_state(wid, "ABOVE"), "Openbox did not put the window above others")
        xdo("key", "f")
        eventually(lambda: wm_state(wid, "FULLSCREEN"), "Openbox did not enter fullscreen")
        xdo("key", "w")
        eventually(lambda: not wm_state(wid, "FULLSCREEN"), "Openbox did not leave fullscreen")
        xdo("key", "m")
        eventually(lambda: wm_state(wid, "HIDDEN"), "Openbox did not minimize the window")
        activate_window(wid)
        eventually(lambda: not wm_state(wid, "HIDDEN"), "Openbox did not restore the window")
        xdo("key", "z")
        assert x11_window("Linux controls zoomed") == wid
        xdo("key", "q")
        finished(process, ["app asked the window to close", "control run returned"])


def global_shortcuts(work, env):
    def send(wid, key):
        activate_window(wid)
        xdo("key", key)

    command = [work / "check_linux", "--shortcuts"]
    with openbox(), linux_app(command, env) as owner:
        first = x11_window("X11 shortcut bound")
        with linux_app([*command, "--observer"], env) as other:
            target = x11_window("X11 shortcut observer")
            send(target, "ctrl+shift+F9")
            assert x11_window("X11 shortcut heard 1") == first
            assert window_is_active(target), "the observer lost focus"
            xdo("key", "Caps_Lock", "ctrl+shift+F9", "Caps_Lock")
            assert x11_window("X11 shortcut heard 2") == first

            with linux_app(command, env) as contender:
                second = x11_window("X11 shortcut taken")
                send(first, "u")
                assert x11_window("X11 shortcut released") == first
                send(second, "r")
                assert x11_window("X11 shortcut bound") == second
                send(target, "ctrl+shift+alt+F9")
                xdo("key", "ctrl+shift+F9")
                assert x11_window("X11 shortcut heard 1") == second
                send(second, "p")
                assert x11_window("X11 shortcut heard 2") == second
                send(second, "q")
                finished(contender, ["shortcut taken", "shortcut 1", "shortcut 2", "shortcut run returned"])

            send(first, "r")
            assert x11_window("X11 shortcut bound") == first
            send(target, "ctrl+shift+F9")
            assert x11_window("X11 shortcut heard 3") == first
            send(first, "n")
            replacement = x11_window("X11 shortcut bound")
            send(target, "ctrl+shift+F9")
            assert x11_window("X11 shortcut heard 1") == replacement
            send(replacement, "q")
            finished(owner, ["shortcut 1", "shortcut 2", "shortcut 3", "shortcut 1", "shortcut run returned"])
            send(target, "q")
            finished(other, ["shortcut run returned"])
    with openbox(), linux_app([*command, "--queue"], env) as owner:
        def says(line, late=None):
            # Two lines can come at once. Take no more than one from the pipe, so that select still sees the other.
            # Any number of `late` lines may come first.
            while True:
                said = b""
                while not said.endswith(b"\n"):
                    readable, _, _ = select.select([owner.stdout], [], [], TIMEOUT)
                    assert readable, f"the shortcut queue fixture did not say {line!r}"
                    byte = os.read(owner.stdout.fileno(), 1)
                    assert byte, f"the shortcut queue fixture ended before {line!r}"
                    said += byte
                if said.decode() != f"{late}\n":
                    break
            assert said.decode() == line + "\n", (said, line)

        def repeats():
            # Takes the repeats of F9 that are on their way.
            until = time.monotonic() + 0.5
            while time.monotonic() < until:
                if select.select([owner.stdout], [], [], 0.1)[0]:
                    says("shortcut 4 delivered")

        def answer(line):
            owner.stdin.write(line + "\n")
            owner.stdin.flush()

        says("shortcut grabs installed")
        xdo("key", "ctrl+shift+F9", "ctrl+shift+F10", "ctrl+shift+F10")
        answer("replace")
        says("shortcut 2 delivered")
        says("press and hold")
        locked = False
        try:
            xdo("keydown", "ctrl", "keydown", "shift", "keydown", "F9")
            answer("held")
            says("shortcut reassigned")
            # The key repeats well within this time, and none of that is for the shortcut that has the chord now.
            readable, _, _ = select.select([owner.stdout], [], [], 2)
            assert not readable, owner.stdout.readline()
            # A new press repeats, also after a tap of Caps Lock with the key still down.
            xdo("keyup", "F9", "keydown", "F9")
            says("shortcut 4 delivered")
            xdo("key", "Caps_Lock")
            locked = True
            repeats()
            says("shortcut 4 delivered")
            xdo("keyup", "F9", "key", "F10")
            says("shortcut 5 delivered", late="shortcut 4 delivered")
            says("press once more")
            xdo("key", "F10")
        finally:
            # The checks after this one use the same keyboard.
            xdo("keyup", "F9", "keyup", "shift", "keyup", "ctrl", *(["key", "Caps_Lock"] if locked else []))
        answer("pressed")
        finished(owner, ["shortcut queue run returned"])
    print("X11 global shortcuts, Caps Lock, conflict, a held key, programmatic press, unregister, last-window replacement and release on quit")


def media_capture(work, env, cases=("camera", "microphone", "both", "refuse", "no-answer", "no-handler", "close", "quit")):
    library = work / "mock-media.so"
    subprocess.run(["cc", "-x", "c", "-shared", "-fPIC", "-o", library, "-",
                    "-l:libwebkit2gtk-4.1.so.0", "-l:libgobject-2.0.so.0"],
                   input=MOCK_MEDIA_DEVICES, text=True, check=True)
    with openbox():
        for case in cases:
            camera = "false" if case in ("microphone", "refuse") else "true"
            microphone = "true" if case in ("microphone", "both", "refuse", "no-handler") else "false"
            verdict = "allowed" if case in ("camera", "microphone", "both") else "refused"
            with linux_app([work / "check_linux", "--media", case, library], env) as process:
                owner = x11_window("Linux media ready")
                activate_window(owner)
                xdo("key", "g")
                expected = [] if case == "no-handler" else [f"asked camera={camera} microphone={microphone}"]
                if case == "close":
                    replacement = x11_window("Linux media replacement ready")
                    assert replacement != owner
                    activate_window(replacement)
                    xdo("key", "g")
                    expected.extend(["media closed with request pending", "asked camera=true microphone=false"])
                    verdict = "allowed"
                elif case == "quit":
                    verdict = "quit with request pending"
                expected.extend([f"media {verdict}", "media run returned"])
                # The expiry case waits for the backend's 30-second permission deadline.
                finished(process, expected, timeout=TIMEOUT + 10 if case == "timeout" else TIMEOUT)
    print("GTK mock capture passed", ", ".join(cases))


def startup_errors(work, env):
    without_library = {**env, "LD_PRELOAD": str(work / "hide-webkit.so")}
    without_display = {key: value for key, value in env.items() if key not in ("DISPLAY", "WAYLAND_DISPLAY")}
    sandbox_opt_out = {**env, "WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS": "1"}
    for case, wanted in [
        (without_library, "libwebkit2gtk-4.1-0"),
        (without_display, "GTK could not open an X11 or Wayland display"),
        (sandbox_opt_out, "WebKitGTK startup requires sandboxing to be enabled"),
    ]:
        done = subprocess.run([work / "counter"], env=case, capture_output=True, text=True, timeout=TIMEOUT)
        assert done.returncode == 1 and wanted in done.stderr, (done.returncode, done.stdout, done.stderr)
    print("missing WebKitGTK, missing display and explicit sandbox opt-out produce separate errors")


def feature_report(work, env):
    """Write one Markdown row per check. A failed group earns no success rows."""
    groups = [
        (x11, [
            "Window and in-memory page", "Click, repaint and typing", "Cancel a form",
            "Block page and frame navigation", "Open a clicked link via the system", "Window-manager close", "App quit",
        ]),
        (script_alert, ["Quit with a WebKit alert visible"]),
        (windows, [
            "Secondary window with independent state and assets", "Transient child closes with opener",
            "Submit a same-origin form", "Reload the child", "Focus the opener", "Worker completion during animation",
            "X11 window size and position", "Light and dark appearance",
        ]),
        (window_controls, [
            "Keep above", "Enter and leave fullscreen", "Minimize", "Page zoom", "App-requested window close",
            ("Dock badge", "not on this system"),
        ]),
        (global_shortcuts, ["Global shortcuts"]),
        (media_capture, ["Camera access", "Microphone access"]),
        (native_panels, [
            "Open file panel", "Save file panel", "Choose folder panel", "Cancel the native chooser",
            "Accept the corrected save suggestion", "Deliver panel paths from the stand-in", "Release a hidden owner's chooser",
        ]),
        (native_menus, [
            "Menu bar", "Menu accelerator", "Popup menu opens and delivers an item", "Programmatic menu choice",
            "Preserve two viewports when the menu bar changes",
        ]),
        (pictures, ["Unshown picture with loaded images and text"]),
        (offscreen, [
            "Offscreen pixels and animation", "Offscreen click, drag, hover and typing",
            "Offscreen release after unusable coordinates", "Offscreen quit and restart",
        ]),
        (startup_errors, [
            ("Startup without WebKitGTK", "refused"), ("Startup without a display", "refused"),
            ("Startup with an explicit WebKit sandbox opt-out", "refused"),
        ]),
    ]
    print("| Feature | X11 result |\n| --- | --- |", flush=True)
    failures = []
    for check, features in groups:
        messages = StringIO()
        try:
            with redirect_stdout(messages):
                check(work, env)
            status = "works"
        except (Exception, SystemExit):
            # Whatever a check raises, its rows say so and the other checks still run.
            print(messages.getvalue(), end="", file=sys.stderr)
            traceback.print_exc(file=sys.stderr)
            failures.append(check.__name__)
            status = "check failed"
        for feature in features:
            name, result = feature if isinstance(feature, tuple) else (feature, "works")
            print(f"| {name} | {result if status == 'works' else status} |", flush=True)
    print("| Tray icon | not on this system |")
    if failures:
        raise SystemExit("failed feature checks: " + ", ".join(failures))


def linux():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--wayland", action="store_true")
    mode.add_argument("--report", action="store_true", help="write the X11 feature table")
    mode.add_argument("--shortcuts", action="store_true", help="run the X11 global shortcut fixture")
    mode.add_argument("--media", nargs="?", const="all",
                      choices=("all", "camera", "microphone", "both", "refuse", "no-answer", "no-handler",
                               "timeout", "close", "quit"), help="run the X11 mock capture fixture or one case")
    mode.add_argument("--counter", type=Path)
    mode.add_argument("--primary-origin", type=int, nargs=2, metavar=("X", "Y"))
    args = parser.parse_args()
    env = {**os.environ, "GDK_BACKEND": "wayland" if args.wayland else "x11"}
    if args.counter:
        with openbox(), linux_app([args.counter.resolve()], env) as process:
            wid = x11_window("Counter")
            xdo("windowactivate", "--sync", wid)
            xdo("mousemove", "--window", wid, 170, 50 + window_bar(wid, 240))
            # The native window maps before WebKit finishes mounting. Keep clicking the Quit button
            # until the running app receives it and exits.
            deadline = time.monotonic() + TIMEOUT
            while process.poll() is None and time.monotonic() < deadline:
                xdo("click", 1)
                time.sleep(0.05)
            finished(process, [])
        print("counter mounted under X11 and its Quit button worked")
        return
    with tempfile.TemporaryDirectory(prefix="desktop-linux-") as directory:
        work = Path(directory)
        build_linux(work)
        if args.wayland or args.primary_origin is not None or args.shortcuts or args.media:
            # Standalone modes skip opener(), which supplies an isolated config for the suites.
            config = work / "config"
            config.mkdir()
            env["XDG_CONFIG_HOME"] = str(config)
        if args.wayland:
            wayland(work, env)
            pictures(work, env)
        elif args.report:
            feature_report(work, env)
        elif args.shortcuts:
            global_shortcuts(work, env)
        elif args.media:
            if args.media == "all":
                media_capture(work, env)
            else:
                media_capture(work, env, (args.media,))
        elif args.primary_origin is not None:
            windows(work, env, args.primary_origin)
        else:
            x11(work, env)
            script_alert(work, env)
            windows(work, env)
            window_controls(work, env)
            global_shortcuts(work, env)
            media_capture(work, env)
            native_panels(work, env)
            native_menus(work, env)
            pictures(work, env)
            offscreen(work, env)
            startup_errors(work, env)


def main():
    if sys.platform == "linux":
        return linux()
    if sys.platform != "darwin":
        raise SystemExit("ui-desktop: this test runs on macOS and Linux; click.py is the one for Windows")
    with tempfile.TemporaryDirectory() as work:
        try:
            # The web view keeps its caches under the home folder; this one goes with the test.
            home = {**os.environ, "CFFIXED_USER_HOME": work}
            directory = build(Path(work))
            check = directory / "check"
            # Another program, which holds a shortcut that the first one asks for.
            with subprocess.Popen([check, "--hold"], stdout=subprocess.PIPE, text=True, env=home) as other:
                late = threading.Timer(60, other.kill)
                late.start()
                try:
                    held = other.stdout.readline().strip()
                    if held != 'Shortcut { name: "held" }':
                        raise SystemExit(f"the other program holds no shortcut: {held}")
                    done = subprocess.run([check, *sys.argv[1:]], capture_output=True, text=True, timeout=60, env=home)
                finally:
                    late.cancel()
                    other.kill()
            window(directory, home)
            timers(directory, home)
            dialogs(Path(work), home)
            pictures(Path(work), home)
            offscreen(Path(work), home)
            calls(Path(work), home)
        except subprocess.TimeoutExpired as late:
            raise SystemExit(f"no result within 60 seconds: {late.stdout} {late.stderr}")
    lines = done.stdout.splitlines()
    # The first page opens a second window and closes it. The first window shows three pages, and each starts the app again and drops the state before it.
    passed = [line for line in lines if line.startswith("passed")]
    if done.returncode or len(passed) != 1 or lines != ["panel dropped", "dropped", "dropped", passed[0], "dropped", "closed 1"]:
        raise SystemExit(f"exit {done.returncode}\n{done.stdout}{done.stderr}")
    print(f"desktop window: {passed[0]}")


if __name__ == "__main__":
    main()
