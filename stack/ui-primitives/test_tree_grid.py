# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Check the file explorer's browser roles, tab order and column direction."""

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


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as work:
        run(Path(work))
