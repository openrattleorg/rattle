# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Check the tree grid, feed and sortable list examples in Chrome."""

import base64
from contextlib import contextmanager
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from threading import Thread

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from chrome import Chrome
from programs import SYSTEMS, build

ACTIVE = """(() => {
    const node = document.activeElement;
    if (node.id) return node.id;
    if (node.matches('[role=treegrid]')) return 'grid';
    const row = node.closest('[data-row]')?.dataset.row;
    return row === undefined ? node.tagName : row + ':' + (node.dataset.column ?? 'row');
})()"""


@contextmanager
def browser_page(directory):
    chrome = Chrome(directory / "profile")
    try:
        yield chrome
    finally:
        chrome.close()


def tab(chrome, shift=False):
    for kind in ("keyDown", "keyUp"):
        chrome.page("Input.dispatchKeyEvent", {
            "type": kind, "key": "Tab", "code": "Tab",
            "windowsVirtualKeyCode": 9, "modifiers": 8 if shift else 0,
        })


def expect(chrome, expression, wanted, what):
    actual = chrome.evaluate(expression)
    if actual != wanted:
        raise AssertionError(f"{what}: got {actual!r}, wanted {wanted!r}")


def run(directory):
    source = HERE / "examples/tree_grid.rt"
    app = build(directory / "build", ["ui", "ui-primitives"], {"tree_grid": source})["tree_grid"]
    with browser_page(directory) as browser:
        cases = [
            ("closed", "ltr", [0, 4, 5], "0:row"),
            ("row", "ltr", list(range(6)), "5:row"),
            ("row", "rtl", list(range(6)), "5:row"),
            ("cell", "ltr", list(range(6)), "2:1"),
            ("repair", "ltr", [0, 4, 5], "0:row"),
            ("empty", "ltr", [], "grid"),
        ]
        for number, (state, direction, rows, stop) in enumerate(cases):
            output = subprocess.check_output([app, state], text=True)
            page = directory / f"files-{number}.html"
            page.write_text(f"""<!doctype html><meta charset="utf-8"><html dir="{direction}">
                <button id="before">Before</button>{output}<button id="after">After</button>""", encoding="utf-8")
            browser.page("Page.navigate", {"url": page.as_uri()})
            browser.page("Page.bringToFront")
            browser.wait("location.href", page.as_uri(), state)
            browser.wait("!!document.querySelector('#after')", True, state)
            expect(browser, "Array.from(document.querySelectorAll('tbody tr'), row => Number(row.dataset.row))", rows, state)
            browser.evaluate("document.querySelector('#before').focus()")
            for shift, wanted in [(False, stop), (False, "after"), (True, stop), (True, "before")]:
                tab(browser, shift)
                browser.wait(ACTIVE, wanted, f"{state} {direction} Tab")
            positions = browser.evaluate("Array.from(document.querySelectorAll('thead th'), th => th.getBoundingClientRect().x)")
            if len(set(positions)) != 3 or positions != sorted(positions, reverse=direction == "rtl"):
                raise AssertionError(f"{direction} column positions: {positions}")
            nodes = browser.page("Accessibility.getFullAXTree")["nodes"]
            named = [(node.get("role", {}).get("value"), node.get("name", {}).get("value")) for node in nodes]
            for pair in [("treegrid", "Files"), ("columnheader", "Name"), ("columnheader", "Size")]:
                if pair not in named:
                    raise AssertionError(f"{state} missing role and name {pair!r}")
            if (("rowheader", "Letter") in named) != (2 in rows):
                raise AssertionError(f"{state} Letter should be exposed only when visible")
            if state == "cell":
                expect(browser, "document.querySelector('[data-row=\"2\"]').getAttribute('aria-selected')", "true", "chosen Letter")
        page = directory / "implicit-disclosure.html"
        page.write_text("""<!doctype html><button id="before">Before</button>
            <details id="implicit">File details</details><button id="after">After</button>""", encoding="utf-8")
        browser.page("Page.navigate", {"url": page.as_uri()})
        browser.wait("location.href", page.as_uri(), "implicit disclosure")
        browser.wait("!!document.querySelector('#after')", True, "implicit disclosure")
        browser.evaluate("document.querySelector('#before').focus()")
        tab(browser)
        browser.wait(ACTIVE, "implicit", "native disclosure adds its own stop")
        # The README asks for a tabindex on a box that scrolls.
        for name, given, wanted in [("bare", "", "box"), ("marked", ' tabindex="-1"', "after")]:
            page = directory / f"scroller-{name}.html"
            page.write_text(f"""<!doctype html><button id="before">Before</button>
                <div id="box"{given} style="height:20px;overflow:auto"><div style="height:200px">Notes</div></div>
                <button id="after">After</button>""", encoding="utf-8")
            browser.page("Page.navigate", {"url": page.as_uri()})
            browser.wait("location.href", page.as_uri(), f"{name} scroller")
            browser.wait("!!document.querySelector('#after')", True, f"{name} scroller")
            browser.evaluate("document.querySelector('#before').focus()")
            tab(browser)
            browser.wait(ACTIVE, wanted, f"{name} scroller")
    print("Tree grid: six snapshots, one native disclosure page and two boxes that scroll, Tab in both directions, LTR and RTL, and accessibility roles checked")


# The feed example, checked the same way.

FEED_ACTIVE = """(() => {
    const node = document.activeElement;
    if (node.id) return node.id;
    if (node.matches('[role=feed]')) return 'feed';
    if (node.matches('[data-part=retry]')) return 'retry';
    const post = node.closest('[data-post]')?.dataset.post;
    return post === undefined ? node.localName : 'post-' + post + ':' + node.localName;
})()"""


def equal(actual, wanted, what):
    if actual != wanted:
        raise AssertionError(f"{what}: got {actual!r}, wanted {wanted!r}")


class FeedSample:
    def __init__(self, chrome, binary, count, module):
        self.chrome, self.binary, self.count = chrome, binary, count
        self.events = []
        tree = self.frame()["tree"]
        initialized = chrome.evaluate(f"""(async () => {{
            const {{apply, build}} = await import({json.dumps(module)});
            const host = document.querySelector('#mount');
            host.replaceChildren(build(document, {json.dumps(tree)}));
            const status = host.querySelector('[role=status]');
            window.feedFrame = frame => {{
                for (const patch of frame.patches) apply(host, patch);
                if (frame.focus === 'before' || frame.focus === 'after') {{
                    document.getElementById(frame.focus).focus();
                }} else if (frame.focus === 'feed') {{
                    host.querySelector('[role=feed]').focus();
                }} else if (frame.focus !== null) {{
                    host.querySelector('[data-post="' + frame.focus.slice(5) + '"]').focus();
                }}
                return status === host.querySelector('[role=status]');
            }};
            return true;
        }})()""")
        equal(initialized, True, "mount feed and remember its live region")

    def frame(self):
        output = subprocess.check_output([self.binary, str(self.count), *self.events], text=True)
        return json.loads(output.splitlines()[-1])

    def event(self, event, *, request=False, focus=None):
        self.events.append(event)
        frame = self.frame()
        equal(frame["request"], request, f"{event} request")
        equal(frame["focus"], focus, f"{event} focus reply")
        equal(self.chrome.evaluate(f"feedFrame({json.dumps(frame)})"), True, "same live region after patch")

    def from_focus(self, key, *, request=False, focus=None):
        origin = self.chrome.evaluate("document.activeElement.closest('[data-post]')?.dataset.post ?? ''")
        self.event(f"{key}:{origin}", request=request, focus=focus)


def run_feed(directory):
    binary = build(directory / "build", ["ui", "ui-primitives", "ui-web"],
                   {"feed": HERE / "examples/feed.rt"})["feed"]
    ui_js = (HERE.parent / "ui-web/src/ui.js").read_bytes()
    module = "data:text/javascript;base64," + base64.b64encode(ui_js).decode("ascii")
    page = directory / "park.html"
    page.write_text("""<!doctype html><meta charset="utf-8"><title>Park news</title>
        <button id="before">Before</button><div id="mount"></div><button id="after">After</button>""",
        encoding="utf-8")
    with browser_page(directory) as chrome:
        chrome.page("Page.navigate", {"url": page.as_uri()})
        chrome.page("Page.bringToFront")
        chrome.wait("!!document.querySelector('#after')", True, "park page")
        sample = FeedSample(chrome, binary, 3, module)
        named = [(node.get("role", {}).get("value"), node.get("name", {}).get("value"))
                 for node in chrome.page("Accessibility.getFullAXTree")["nodes"]]
        for role_and_name in [
            ("feed", "Park news"), ("article", "Pond"), ("article", "Trail"),
            ("link", "Read the update"), ("button", "Save the post"), ("status", ""),
        ]:
            equal(role_and_name in named, True, "Chrome accessibility tree")
        chrome.evaluate("document.querySelector('#before').focus()")
        for shift, active in [(False, "post-0:article"), (False, "post-0:a"),
                              (False, "post-0:button"), (True, "post-0:a")]:
            tab(chrome, shift)
            chrome.wait(FEED_ACTIVE, active, "native Tab")
        sample.from_focus("next", request=True, focus="post-1")
        chrome.wait(FEED_ACTIVE, "post-1:article", "Page Down from the link")
        chrome.wait("document.querySelector('[role=feed]').getAttribute('aria-busy')", "true", "busy")
        sample.from_focus("next", focus="post-2")
        sample.from_focus("next")
        sample.event("added:2")
        chrome.wait(FEED_ACTIVE, "post-2:article", "appending left the actual DOM focus in place")
        sample.from_focus("after", focus="after")
        chrome.wait(FEED_ACTIVE, "after", "Control+End")
        chrome.evaluate("document.querySelector('[data-post=\"2\"] > div > button').focus()")
        sample.from_focus("previous", focus="post-1")
        chrome.wait(FEED_ACTIVE, "post-1:article", "Page Up from the button")
        sample.from_focus("before", focus="before")
        chrome.wait(FEED_ACTIVE, "before", "Control+Home")
        sample.event("visible:4", request=True)
        chrome.evaluate("""document.querySelector('[data-post="4"] button').focus()""")
        sample.event("added:0")
        sample.event("visible:4")
        chrome.wait("document.querySelector('[role=feed]').getAttribute('aria-busy')", "true", "no new posts")
        sample.event("failed")
        chrome.wait(FEED_ACTIVE, "post-4:button", "a failed load keeps focus on the existing control")
        chrome.wait("document.querySelector('[role=status]').textContent", "Could not load more news", "failed status")
        chrome.evaluate("document.querySelector('[data-part=retry]').focus()")
        sample.event("retry", request=True, focus="post-4")
        chrome.wait(FEED_ACTIVE, "post-4:article", "retry removed the button and restored focus")
        sample.event("ended")
        chrome.wait("document.querySelector('[role=status]').textContent", "End of the news", "end status")
        chrome.wait("Array.from(document.querySelectorAll('article'), a => a.getAttribute('aria-setsize'))",
                    ["5"] * 5, "known size")
        sample = FeedSample(chrome, binary, 0, module)
        sample.event("visible", request=True)
        sample.event("failed")
        chrome.evaluate("document.querySelector('[data-part=retry]').focus()")
        sample.event("retry", request=True, focus="feed")
        chrome.wait(FEED_ACTIVE, "feed", "empty retry focuses the feed")
        sample.event("added:0")
        sample.event("visible")
        sample.event("ended")
        chrome.wait(FEED_ACTIVE, "feed", "empty final page keeps the retry focus target")
        chrome.wait("document.querySelector('[role=status]').textContent", "There are no posts", "empty end")
    print("Feed: browser roles, native Tab order, paging replies, stable focus on append, retry and empty end checked")


# The sortable list example and its browser adapter.

ORDER = "Array.from(document.querySelectorAll('.task-name'), node => node.textContent)"
STATUS = "document.querySelector('[role=status]').textContent"
FOCUS = "document.activeElement.getAttribute('aria-label')"
MOVES = "Number(document.getElementById('moves').textContent)"
LIFTED = "!!document.querySelector('[data-state=lifted]')"
PRESSED = "document.activeElement.getAttribute('aria-pressed')"
VIEWPORT = "document.getElementById('viewport')"
AT_END = f"{VIEWPORT}.scrollTop === {VIEWPORT}.scrollHeight - {VIEWPORT}.clientHeight"
NAMES = ["Draft <notes>", "Review", "Schedule", "Budget", "Supplies", "Travel", "Delivery", "Archive"]
HANDLES = """document.querySelectorAll('[data-part="handle"]')"""

SCRIPTED_APP = """export function mount(host) {
    host.innerHTML = `<div id="viewport"><ol><li data-part="row" data-row="0">
        <button type="button" data-part="handle">Move task</button></li></ol></div>`;
    host.addEventListener("sort", event => {
        if (event.detail[0] === "key") event.preventDefault();
    });
}
"""


class Site(SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


def key(chrome, name, code, repeats=0):
    event = {"key": name, "code": "Space" if name == " " else name, "windowsVirtualKeyCode": code}
    chrome.page("Input.dispatchKeyEvent", {**event, "type": "keyDown"})
    for _ in range(repeats):
        chrome.page("Input.dispatchKeyEvent", {**event, "type": "keyDown", "autoRepeat": True})
    chrome.page("Input.dispatchKeyEvent", {**event, "type": "keyUp"})


def mouse(chrome, kind, x, y):
    chrome.page("Input.dispatchMouseEvent", {
        "type": kind, "x": x, "y": y, "button": "none" if kind == "mouseMoved" else "left",
        "buttons": 0 if kind == "mouseReleased" else 1, "clickCount": 1,
    })


def touch(chrome, kind, x=None, y=None):
    chrome.page("Input.dispatchTouchEvent", {
        "type": kind, "touchPoints": [] if x is None else [{"x": x, "y": y}],
    })


def handle(chrome, index):
    return chrome.evaluate(f"""(() => {{
        const rect = {HANDLES}[{index}].getBoundingClientRect();
        return [rect.x + rect.width / 2, rect.y + rect.height / 2];
    }})()""")


def record_commands(chrome):
    chrome.evaluate(f"""(() => {{
        if (!window.sortCommands) {{
            window.sortCommands = [];
            {VIEWPORT}.addEventListener("sort", event => sortCommands.push(event.detail[0]), {{capture: true}});
        }}
        sortCommands.length = 0;
    }})()""")


def press_then_activate(chrome, index, activate):
    chrome.evaluate(f"{HANDLES}[{index}].focus()")
    record_commands(chrome)
    x, y = handle(chrome, index)
    mouse(chrome, "mousePressed", x, y)
    activate(chrome)
    mouse(chrome, "mouseMoved", x, y - 8)
    mouse(chrome, "mouseReleased", x, y - 8)
    return chrome.evaluate("sortCommands")


def click_without_pointer(chrome):
    chrome.evaluate(f"{HANDLES}[0].click()")


def pointer_tap(chrome):
    chrome.evaluate(f"{HANDLES}[0].focus()")
    x, y = handle(chrome, 0)
    mouse(chrome, "mousePressed", x, y)
    mouse(chrome, "mouseReleased", x, y)


def held_enter(chrome):
    chrome.evaluate(f"{HANDLES}[0].focus()")
    key(chrome, "Enter", 13, repeats=1)


def adapter_controls(chrome, directory, url):
    """Run the example unchanged and with one planted fault at a time."""
    source = (HERE / "examples/sortable_list.html").read_text(encoding="utf-8")
    pending = ["press", "key"]
    stale = [*pending, "drag", "release"]
    cases = [
        ("Escape clears a pending press", lambda c: press_then_activate(c, 0, lambda c: key(c, "Escape", 27)),
         pending, stale, 'activation || event.key === "Escape"', 'activation'),
        ("Enter clears a pending press", lambda c: press_then_activate(c, 0, lambda c: key(c, "Enter", 13)),
         pending, stale, 'activation || event.key === "Escape"', 'event.key === "Escape"'),
        ("click activation clears a pending press", lambda c: press_then_activate(c, 0, click_without_pointer),
         pending, stale, 'if (!send("key", " ", false)) clearPointer();', 'send("key", " ", false);'),
        ("a click without a pointer activates the handle", click_without_pointer,
         ["focus", "key"], [], "event.detail === 0", "event.detail < 0"),
        ("a pointer click does not also activate the handle", pointer_tap,
         ["focus", "press", "release"], ["focus", "press", "release", "key"], "event.detail === 0", "event.detail >= 0"),
        ("held Enter activates only once", held_enter,
         ["focus", "key"], ["focus", "key", "key"], "event.repeat && handleOf(event.target) && activation",
         "event.repeat && handleOf(event.target) && false"),
    ]
    for index, (name, exercise, expected, planted, old, new) in enumerate(cases):
        equal(source.count(old), 1, f"unique control match for {name}")
        for broken, (html, want) in enumerate(((source, expected), (source.replace(old, new), planted))):
            filename = f"/adapter-{index}-{broken}.html"
            (directory / filename[1:]).write_text(html, encoding="utf-8")
            chrome.page("Page.navigate", {"url": url + filename})
            chrome.wait("location.pathname === " + repr(filename) + " && typeof window.handleClicks === 'number'",
                        True, "adapter ready")
            record_commands(chrome)
            observed = exercise(chrome)
            if observed is None:
                observed = chrome.evaluate("sortCommands")
            equal(observed, want, f"{name} (planted={bool(broken)})")
        print(f"adapter control caught: {name}", flush=True)


def picked_up(name, place):
    return f"Picked up {name}, place {place} of 8. Use Up and Down to move, Space to drop, or Escape to cancel."


def canceled(name, place):
    return f"Canceled move for {name}, originally at place {place} of 8"


def activation_without_pointer(chrome):
    chrome.evaluate("""document.documentElement.dir = 'rtl';
        document.querySelector('[data-part="handle"]').click()""")
    chrome.wait(FOCUS, "Move Draft <notes>", "a click without a pointer focuses the handle")
    chrome.wait(PRESSED, "true", "a click without a pointer picks up the row")
    key(chrome, "ArrowDown", 40)
    chrome.wait(ORDER, [NAMES[1], NAMES[0], *NAMES[2:]], "Down previews the next row in RTL")
    key(chrome, "Escape", 27)
    chrome.wait(ORDER, NAMES, "Escape restores RTL order")
    key(chrome, "Enter", 13, repeats=1)
    chrome.wait(PRESSED, "true", "Enter activates a resting handle once")
    chrome.evaluate("document.activeElement.click()")
    chrome.wait(PRESSED, "false", "a click without a pointer drops the row")
    chrome.wait(MOVES, 0, "dropping at the source makes no app move")
    chrome.evaluate("document.documentElement.removeAttribute('dir')")


def keyboard(chrome):
    chrome.evaluate("document.getElementById('outside').focus()")
    tab(chrome)
    chrome.wait(FOCUS, "Move Draft <notes>", "Tab reaches the first handle")
    key(chrome, "ArrowDown", 40)
    chrome.wait(FOCUS, "Move Review", "Down focuses the next handle")
    key(chrome, " ", 32, repeats=1)
    chrome.wait(STATUS, picked_up("Review", 2), "holding Space leaves the row lifted")
    key(chrome, "ArrowDown", 40, repeats=1)
    chrome.wait(STATUS, "Moved Review, place 4 of 8", "a repeating arrow moves twice")
    key(chrome, "End", 35)
    chrome.wait(ORDER, [NAMES[0], *NAMES[2:], NAMES[1]], "End previews the final position")
    chrome.wait(STATUS, "Moved Review, place 8 of 8", "a move is announced")
    chrome.wait(FOCUS, "Move Review", "the lifted handle keeps focus")
    key(chrome, "Escape", 27)
    chrome.wait(ORDER, NAMES, "Escape restores the order")
    chrome.wait(MOVES, 0, "Escape does not tell the app to reorder")
    chrome.wait(STATUS, canceled("Review", 2), "cancellation is announced")

    key(chrome, " ", 32)
    key(chrome, "Home", 36)
    chrome.evaluate(f"""window.enterRequests = 0;
        {VIEWPORT}.addEventListener('sort', event => {{
            if (event.detail[0] === 'key' && event.detail[1] === 'Enter') window.enterRequests++;
        }});""")
    key(chrome, "Enter", 13, repeats=1)
    chrome.wait("window.enterRequests", 1, "a repeated Enter never reaches the list")
    chrome.wait(ORDER, [NAMES[1], NAMES[0], *NAMES[2:]], "Enter applies the preview")
    chrome.wait(MOVES, 1, "one drag produces one app move")
    chrome.wait(STATUS, "Dropped Review, place 1 of 8", "drop is announced")
    chrome.wait(FOCUS, "Move Review", "focus follows the row into its committed position")
    chrome.wait(PRESSED, "false", "the committed handle is no longer pressed")
    key(chrome, " ", 32)
    key(chrome, "ArrowDown", 40)
    chrome.wait(ORDER, NAMES, "the second lift previews a move")
    chrome.evaluate("document.getElementById('outside').focus()")
    chrome.wait(ORDER, [NAMES[1], NAMES[0], *NAMES[2:]], "leaving focus restores the last app order")
    chrome.wait(STATUS, canceled("Review", 1), "focus loss is announced")
    chrome.wait(MOVES, 1, "focus loss does not emit a move")


def mouse_drag(chrome):
    chrome.evaluate(f"{VIEWPORT}.scrollTop = 0")
    commands = press_then_activate(chrome, 1, lambda c: key(c, "Escape", 27))
    equal(commands, ["press", "key"], "Escape cancels the pending press")
    chrome.wait(LIFTED, False, "Escape cancels a press before the drag threshold")
    chrome.wait(MOVES, 1, "releasing a canceled press leaves the order alone")

    clicks = chrome.evaluate("window.handleClicks")
    x, y = handle(chrome, 1)
    mouse(chrome, "mousePressed", x, y)
    mouse(chrome, "mouseMoved", x + 2, y)
    mouse(chrome, "mouseReleased", x + 2, y)
    chrome.wait("window.handleClicks", clicks + 1, "a small move still clicks the handle")
    chrome.wait(MOVES, 1, "a click does not reorder")

    x, y = handle(chrome, 1)
    mouse(chrome, "mousePressed", x, y)
    mouse(chrome, "mouseMoved", x, y - 8)
    chrome.wait(STATUS, picked_up("Draft <notes>", 2), "the mouse lifts after the threshold")
    _, target = handle(chrome, 0)
    mouse(chrome, "mouseMoved", x, target - 8)
    chrome.wait(ORDER, NAMES, "the mouse previews the first place")
    mouse(chrome, "mouseReleased", x, target - 8)
    chrome.wait(MOVES, 2, "releasing the mouse applies one move")
    chrome.wait(STATUS, "Dropped Draft <notes>, place 1 of 8", "mouse drop is announced")

    x, y = handle(chrome, 0)
    _, target = handle(chrome, 2)
    mouse(chrome, "mousePressed", x, y)
    mouse(chrome, "mouseMoved", x, target + 6)
    chrome.wait(ORDER, [*NAMES[1:3], NAMES[0], *NAMES[3:]], "one mouse movement previews two places")
    chrome.wait(STATUS, picked_up("Draft <notes>", 3), "pickup announces the previewed place")
    key(chrome, "Escape", 27)
    mouse(chrome, "mouseReleased", x, target + 6)
    chrome.wait(ORDER, NAMES, "Escape restores the order after one mouse movement")
    chrome.wait(MOVES, 2, "the preview did not change the app's order")


def touch_drag(chrome):
    chrome.page("Emulation.setTouchEmulationEnabled", {"enabled": True})
    chrome.evaluate(f"{VIEWPORT}.scrollTop = 0")
    x, y = handle(chrome, 0)
    touch(chrome, "touchStart", x, y)
    touch(chrome, "touchMove", x, y + 8)
    chrome.wait(LIFTED, True, "touch lifts the row")
    bottom = chrome.evaluate(f"{VIEWPORT}.getBoundingClientRect().bottom - 2")
    assert bottom is not None, "the scroll viewport has a bottom edge"
    touch(chrome, "touchMove", x, bottom)
    chrome.wait(AT_END, True, "holding the finger near the edge scrolls to the end")
    chrome.wait(ORDER, [*NAMES[1:], NAMES[0]], "scroll ticks continue to move the preview")
    chrome.wait(MOVES, 2, "scroll ticks do not emit a drop")
    touch(chrome, "touchEnd")
    chrome.wait(MOVES, 3, "lifting the finger applies one move")
    chrome.wait(STATUS, "Dropped Draft <notes>, place 8 of 8", "touch drop is announced")

    chrome.evaluate(f"{VIEWPORT}.scrollTop = 0")
    x, y = handle(chrome, 0)
    touch(chrome, "touchStart", x, y)
    touch(chrome, "touchMove", x, y + 8)
    chrome.wait(LIFTED, True, "another touch can lift a row")
    touch(chrome, "touchCancel")
    chrome.wait(ORDER, [*NAMES[1:], NAMES[0]], "cancel restores the app's order")
    chrome.wait(STATUS, canceled("Review", 1), "cancel is announced")
    chrome.wait(MOVES, 3, "cancel emits no move")


def run_sortable(directory, *, adapter=False):
    if adapter:
        (directory / "sortable_list.wasm").write_bytes(b"\x00asm\x01\x00\x00\x00")
        (directory / "ui.js").write_text(SCRIPTED_APP, encoding="utf-8")
    elif "the browser" in SYSTEMS:
        binary = build(directory / "build", ["ui-web", "ui", "ui-state", "ui-primitives", "json"],
                       {"sortable_list": HERE / "examples/sortable_list.rt"}, system="the browser")["sortable_list"]
        shutil.copyfile(binary, directory / "sortable_list.wasm")
        shutil.copyfile(HERE / "examples/sortable_list.html", directory / "index.html")
        shutil.copyfile(HERE.parent / "ui-web/src/ui.js", directory / "ui.js")
    else:
        print("Sortable list: compiled example awaits the Rattle browser target")
        return

    with ThreadingHTTPServer(("127.0.0.1", 0), partial(Site, directory=directory)) as server:
        Thread(target=server.serve_forever, daemon=True).start()
        try:
            with browser_page(directory) as chrome:
                print(chrome.send("Browser.getVersion")["product"], flush=True)
                url = f"http://127.0.0.1:{server.server_port}"
                if adapter:
                    adapter_controls(chrome, directory, url)
                    return
                chrome.page("Page.navigate", {"url": url + "/"})
                chrome.page("Page.bringToFront")
                chrome.wait(ORDER, NAMES, "the named tasks are visible as text")
                activation_without_pointer(chrome)
                keyboard(chrome)
                mouse_drag(chrome)
                touch_drag(chrome)
                print("Sortable list: keyboard, mouse, touch, edge scrolling and cancellation passed")
        finally:
            server.shutdown()


if __name__ == "__main__":
    if sys.argv[1:] == ["--adapter"]:
        checks = (partial(run_sortable, adapter=True),)
    elif not sys.argv[1:]:
        checks = (run, run_feed, partial(run_sortable, adapter=True), run_sortable)
    else:
        sys.exit(f"usage: python3 {Path(__file__).name} [--adapter]")
    for check in checks:
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as work:
            check(Path(work))
