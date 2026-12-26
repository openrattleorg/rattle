# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Run the Wasm editor in Chrome with trusted key and clipboard events."""

from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import shutil
import sys
import tempfile
from threading import Thread

from build import HERE, build

sys.path.insert(0, str(HERE.parent))
from chrome import Chrome


def check(chrome, expression, expected):
    reply = chrome.page("Runtime.evaluate", {
        "expression": expression, "awaitPromise": True, "returnByValue": True})
    failure = reply.get("exceptionDetails")
    assert not failure, (expression, failure.get("exception", {}).get("description", failure.get("text")))
    actual = reply["result"].get("value")
    assert actual == expected, (expression, expected, actual)


def key(chrome, name, code, *, text="", modifiers=0, command=None):
    if name == "Enter":
        text = "\r"
    vk = ord(name.upper()) if len(name) == 1 else {"Backspace": 8, "Enter": 13, "Escape": 27, "Delete": 46}[name]
    for kind in ("keyDown", "keyUp"):
        params = dict(type=kind, key=name, code=code, modifiers=modifiers, windowsVirtualKeyCode=vk)
        if kind == "keyDown":
            if text:
                params["text"] = params["unmodifiedText"] = text
            if command:
                params["commands"] = [command]
        chrome.page("Input.dispatchKeyEvent", params)


def run(chrome, url):
    chrome.page("Page.bringToFront")
    chrome.page("Page.navigate", {"url": url})
    chrome.wait("document.querySelector('#first strong')?.textContent", "bold", "editor ready")
    check(chrome, """window.surface = id => document.querySelector('#' + id).firstElementChild;
        window.one = surface('first'); window.two = surface('second');
        window.at = (node, offset, end = node, endOffset = offset) => {
            one.focus(); getSelection().setBaseAndExtent(node, offset, end, endOffset);
        };
        window.clickId = id => document.getElementById(id).click();
        window.notes = []; document.addEventListener('editor-patch', e => notes.push(e.detail));
        window.requests = []; document.addEventListener('rich-text', e => requests.push(e.detail), true);
        window.unaffected = one.querySelectorAll('p')[5];
        window.neighbor = one.children[3];
        at(one.querySelector('strong').firstChild, 2); true""", True)
    key(chrome, "x", "KeyX", text="x")
    check(chrome, "one.querySelector('strong').textContent", "boxld")
    check(chrome, "one.contains(unaffected) && notes.at(-1).blocks.length === 1", True)
    check(chrome, """clickId('patch'); [one.querySelector('strong').textContent, one.getAttribute('aria-label')]""",
          ["boxld", "First document (1)"])
    check(chrome, "one.contains(unaffected) && notes.length === 1", True)
    key(chrome, "y", "KeyY", text="y")
    check(chrome, "one.querySelector('strong').textContent", "boxyld")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "one.querySelector('strong').textContent", "bold")
    check(chrome, "clickId('redo'); one.querySelector('strong').textContent", "boxyld")
    check(chrome, "clickId('undo'); one.querySelector('strong').textContent", "bold")
    key(chrome, "z", "KeyZ", modifiers=10, command="Redo")
    check(chrome, "one.querySelector('strong').textContent", "boxyld")

    # A backward selection starts in RTL text and ends in the bold word.
    check(chrome, """at(one.children[2].firstChild, 2, one.querySelector('strong').firstChild, 2);
        document.getElementById('italic').focus(); clickId('italic'); getSelection().direction""", "backward")
    check(chrome, "Array.from(one.firstChild.querySelectorAll('em'), e => e.textContent).join('')", "xyld😀tail")
    check(chrome, "one.children[3] === neighbor && one.children[5] === unaffected", True)
    check(chrome, """(async () => {
        const {apply} = await import('./ui.js');
        const host = document.querySelector('main');
        apply(host, ['move', [], 1, 2]);
        await Promise.resolve();
        const moved = [host.firstChild.lastChild.id, getSelection().direction, one.isConnected];
        apply(host, ['move', [], 2, 1]);
        await Promise.resolve();
        return [...moved, getSelection().direction];
    })()""", ["first", "backward", True, "backward"])
    check(chrome, """clickId('undo'); [getSelection().direction, getSelection().anchorOffset,
        getSelection().focusOffset]""", ["backward", 2, 2])

    # Emoji is two UTF-16 code units. Both sides of a real break count, the
    # placeholder of the next (empty) paragraph counts for zero.
    check(chrome, """(() => {
        const walker = document.createTreeWalker(one.firstElementChild, NodeFilter.SHOW_TEXT);
        while (walker.nextNode()) {
            const node = walker.currentNode, emoji = node.data.indexOf('😀');
            if (emoji >= 0) { at(node, emoji + 2); return true; }
        }
        return one.firstElementChild?.outerHTML;
    })()""", True)
    key(chrome, "Backspace", "Backspace")
    check(chrome, "one.firstChild.textContent", "boxyldtail")
    check(chrome, "requests.findLast(e => e.startsWith('backspace')).split(' ').slice(-4).map(Number)", [0, 6, 0, 7])
    key(chrome, "Delete", "Delete")
    check(chrome, "one.firstChild.querySelector('br') === null", True)
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "one.firstChild.querySelector('br') !== null", True)
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "one.firstChild.textContent", "boxyld😀tail")
    check(chrome, "at(one.children[1], one.children[1].childNodes.length); true", True)
    key(chrome, "Enter", "Enter")
    check(chrome, """[Array.from(one.children).slice(1, 5).map(p => p.textContent),
        requests.findLast(e => e.startsWith('enter'))]""", [["", "", "שלום", "Another paragraph"], "enter 1 0 1 0 1 0 1 0"])
    key(chrome, "a", "KeyA", text="a")
    check(chrome, "Array.from(one.children).slice(1, 4).map(p => p.textContent)", ["", "a", "שלום"])
    check(chrome, "two.firstChild.textContent", "Other editor")

    # Use Chrome's real clipboard. Paste is suppressed while copy/cut work.
    chrome.send("Browser.grantPermissions", {
        "origin": url.removesuffix("/"), "permissions": ["clipboardReadWrite", "clipboardSanitizedWrite"]})
    check(chrome, "at(one.children[3].firstChild, 2, one.children[3].firstChild, 0); true", True)
    key(chrome, "c", "KeyC", modifiers=2, command="Copy")
    check(chrome, "navigator.clipboard.readText()", "של")
    check(chrome, "navigator.clipboard.writeText('separate from copy').then(() => true)", True)
    key(chrome, "x", "KeyX", modifiers=2, command="Cut")
    check(chrome, "one.children[3].textContent", "ום")
    check(chrome, "navigator.clipboard.readText()", "של")
    check(chrome, """(async () => {
        const [item] = await navigator.clipboard.read();
        return (await (await item.getType('text/html')).text()).includes('<p');
    })()""", True)
    check(chrome, """window.pastes = 0; document.addEventListener('paste', event => {
        if (event.isTrusted) window.pastes++;
    }, true); true""", True)
    key(chrome, "v", "KeyV", modifiers=2, command="Paste")
    check(chrome, "[pastes, one.children[3].textContent]", [1, "ום"])
    chrome.page("Input.imeSetComposition", {"text": "日", "selectionStart": 1, "selectionEnd": 1})
    check(chrome, "one.children[3].textContent.includes('日')", True)
    chrome.page("Input.insertText", {"text": "日本"})
    chrome.wait("one.children[3].textContent", "ום", "composition repaired")

    # With no plain argument, let the browser make its correction. Only
    # a bare text-node correction is accepted. Structure changes are discarded.
    check(chrome, """(() => {
        const node = one.children[3].firstChild;
        at(node, 2);
        const transfer = new DataTransfer();
        transfer.setData('text/html', '<i>replacement</i>');
        const range = new StaticRange({startContainer: node, startOffset: 0, endContainer: node, endOffset: 1});
        const event = new InputEvent('beforeinput', {inputType:'insertReplacementText', cancelable:true,
            dataTransfer: transfer, targetRanges:[range]});
        return [one.dispatchEvent(event), one.children[3].textContent];
    })()""", [True, "ום"])
    check(chrome, """at(one.children[3].firstChild, 2);
        one.children[3].firstChild.data = 'שם';
        one.dispatchEvent(new InputEvent('input', {inputType:'insertReplacementText'}));
        one.children[3].textContent""", "שם")
    check(chrome, """one.children[3].firstChild.replaceWith(document.createTextNode('שם!'));
        one.dispatchEvent(new InputEvent('input', {inputType:'insertReplacementText'}));
        one.children[3].textContent""", "שם!")
    check(chrome, "clickId('undo'); one.children[3].textContent", "שם")
    check(chrome, """one.children[3].append(document.createElement('i'));
        one.dispatchEvent(new InputEvent('input', {inputType:'insertReplacementText'}));
        one.children[3].innerHTML""", "שם")
    check(chrome, "clickId('undo'); one.children[3].textContent", "ום")

    check(chrome, """at(one.children[3].firstChild, 0, one.children[4].firstChild, 2);
        clickId('list'); Array.from(one.querySelectorAll('ol > li'), li => li.textContent)""", ["ום", "Another paragraph"])
    check(chrome, """at(one.firstChild.querySelector('strong').firstChild, 0,
           one.firstChild.querySelector('strong').firstChild, 2);
        document.getElementById('first').command('link', 'https://example.org/');
        one.querySelector('a').getAttribute('href')""", "https://example.org/")
    check(chrome, "clickId('unlink'); one.querySelector('a') === null", True)
    check(chrome, "two.focus(); getSelection().collapse(two.firstChild.firstChild, 0); true", True)
    key(chrome, "b", "KeyB", text="b")
    check(chrome, "[two.firstChild.textContent, one.querySelector('ol > li').textContent]", ["bOther editor", "ום"])
    key(chrome, "Enter", "Enter", modifiers=8)
    check(chrome, "two.firstChild.querySelector('br') !== null && two.childElementCount === 1", True)
    check(chrome, "clickId('unmount'); !one.isConnected && !two.isConnected", True)
    print("rich text: trusted editing, undo/redo, clipboard, composition guard, repair and unmount passed")


def integration(chrome, url):
    chrome.page("Page.navigate", {"url": url})
    chrome.wait("document.querySelector('#first strong')?.textContent", "bold", "integration editor ready")
    check(chrome, """window.interactions = []; window.one = document.querySelector('#first > div');
        document.addEventListener('editor-interaction', e => interactions.push(e.detail));
        one.focus(); getSelection().collapse(one.firstChild.querySelector('strong').firstChild, 2);
        interactions""", ["focusin"])
    key(chrome, "Escape", "Escape")
    key(chrome, "q", "KeyQ", text="q")
    key(chrome, "i", "KeyI", modifiers=2)
    key(chrome, "x", "KeyX", text="x")
    check(chrome, "[interactions, one.firstChild.querySelector('strong').textContent, !!one.querySelector('em')]",
          [["focusin", "Escape", "q", "i", "x"], "boxld", False])
    check(chrome, """one.dispatchEvent(new FocusEvent('focusout', {bubbles:true, relatedTarget:one.firstChild}));
        interactions.length""", 5)
    x, y = chrome.evaluate("""(() => {
        const r = one.firstChild.getBoundingClientRect();
        return [Math.round(r.left + 4), Math.round((r.top + r.bottom) / 2)];
    })()""")
    for kind in ("mousePressed", "mouseReleased"):
        chrome.page("Input.dispatchMouseEvent", {"type": kind, "x": x, "y": y, "button": "left", "clickCount": 1})
    check(chrome, "interactions.slice(-2)", ["pointerdown", "click"])
    check(chrome, """document.getElementById('bold').focus(); interactions.at(-1)""", "focusout")

    # Place the caret offscreen without scrolling, then exercise a patch,
    # an edit at the edge, and a caret below the fold inside a single block.
    check(chrome, """one.focus({preventScroll:true}); getSelection().collapse(one.lastChild.firstChild, 1);
        one.scrollTop = 0; document.getElementById('patch').click(); one.scrollTop""", 0)
    check(chrome, """window.caretVisible = () => {
        const sel = getSelection(), range = document.createRange();
        range.setStart(sel.focusNode, sel.focusOffset);
        range.collapse(true);
        const caret = range.getBoundingClientRect(), box = one.getBoundingClientRect();
        return caret.height > 0 && caret.top >= box.top && caret.bottom <= box.bottom;
    }; true""", True)
    for _ in range(18):
        key(chrome, "Enter", "Enter")
    key(chrome, "x", "KeyX", text="x")
    check(chrome, "caretVisible()", True)
    for _ in range(24):
        key(chrome, "Enter", "Enter", modifiers=8)
    key(chrome, "x", "KeyX", text="x")
    check(chrome, "one.lastChild.getBoundingClientRect().height > one.clientHeight && caretVisible()", True)
    print("rich text: app event forwarding, cancellation and caret scrolling passed")


def shadow(chrome):
    check(chrome, """(async () => {
        const [{define}, {richTextOutput, startRichText}] = await Promise.all([
            import('./element.js'), import('./rich-text.js')
        ]);
        const module = await WebAssembly.compileStreaming(fetch('./rich_text.wasm'));
        define('rich-text-app', () => new WebAssembly.Instance(module).exports);
        const app = document.createElement('rich-text-app');
        app.addEventListener('rich-text-patch', e => richTextOutput(app.shadowRoot, e.type, e.detail));
        window.shadowEvents = [];
        app.addEventListener('editor-interaction', e => shadowEvents.push(e.detail));
        await new Promise(resolve => {
            app.addEventListener('ui-ready', () => { startRichText(app.shadowRoot); resolve(); });
            document.body.append(app);
        });
        window.shadowApp = app;
        window.inside = app.shadowRoot.querySelector('#first > div');
        inside.focus();
        getSelection().setBaseAndExtent(inside.children[2].firstChild, 2, inside.querySelector('strong').firstChild, 2);
        return getSelection().direction;
    })()""", "backward")
    key(chrome, "Escape", "Escape")
    check(chrome, "shadowEvents.filter(e => e === 'Escape').length", 1)
    key(chrome, "x", "KeyX", text="x")
    check(chrome, "inside.firstChild.textContent", "boxום")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, """(() => {
        const [range] = getSelection().getComposedRanges({shadowRoots:[shadowApp.shadowRoot]});
        return [getSelection().direction, range.startOffset, range.endOffset];
    })()""", ["backward", 2, 2])
    chrome.evaluate("shadowApp.remove()")
    chrome.wait("shadowApp.shadowRoot.childElementCount", 0, "shadow app stopped")
    print("rich text: editing and directed undo inside an element.js app passed")


class Site(SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as work:
        folder = Path(work)
        build(HERE / "examples/rich_text.rs", folder / "rich_text.wasm", also=("ui-primitives",),
              options=("--cfg", "rich_text_tests"))
        for source, target in (("examples/rich_text.html", "index.html"), ("src/ui.js", "ui.js"),
                               ("rich-text.js", "rich-text.js"), ("element.js", "element.js")):
            shutil.copyfile(HERE / source, folder / target)
        with ThreadingHTTPServer(("127.0.0.1", 0), partial(Site, directory=work)) as server:
            Thread(target=server.serve_forever, daemon=True).start()
            chrome = Chrome(folder / "profile")
            try:
                print(chrome.send("Browser.getVersion")["product"], flush=True)
                run(chrome, f"http://127.0.0.1:{server.server_port}/")
                shadow(chrome)
                integration(chrome, f"http://127.0.0.1:{server.server_port}/")
            finally:
                chrome.close()
