# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Check the file explorer's browser roles, tab order and column direction."""

import base64
import json
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from chrome import Chrome
from programs import build

ACTIVE = """(() => {
    const node = document.activeElement;
    if (node.id) return node.id;
    if (node.matches('[role=treegrid]')) return 'grid';
    const row = node.closest('[data-row]')?.dataset.row;
    return row === undefined ? node.tagName : row + ':' + (node.dataset.column ?? 'row');
})()"""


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
    browser = Chrome(directory / "profile")
    try:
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
    finally:
        browser.close()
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
    chrome = Chrome(directory / "profile")
    try:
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
    finally:
        chrome.close()
    print("Feed: browser roles, native Tab order, paging replies, stable focus on append, retry and empty end checked")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as work:
        run(Path(work))
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as work:
        run_feed(Path(work))
