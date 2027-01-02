# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Check the rich-text editor in Chrome, Firefox, or WebKitGTK."""

import argparse
from contextlib import contextmanager, suppress
from functools import partial
from http.client import HTTPConnection
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
from queue import Empty, Queue
import secrets
import shutil
import subprocess
import sys
import tempfile
from threading import Thread
import time
import traceback

from build import HERE, build

sys.path.insert(0, str(HERE.parent))
from chrome import Chrome
from programs import build as build_programs


def check(chrome, expression, expected):
    reply = chrome.page("Runtime.evaluate", {
        "expression": expression, "awaitPromise": True, "returnByValue": True})
    failure = reply.get("exceptionDetails")
    assert not failure, (expression, failure.get("exception", {}).get("description", failure.get("text")))
    actual = reply["result"].get("value")
    assert actual == expected, (expression, expected, actual)


def key(chrome, name, code, *, text="", modifiers=0, command=None):
    if getattr(chrome, "native", False):
        chrome.key(name, modifiers)
        return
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


def compose(chrome, text, replace=None):
    length = len(text.encode("utf-16-le")) // 2
    params = {"text": text, "selectionStart": length, "selectionEnd": length}
    if replace is not None:
        params["replacementStart"], params["replacementEnd"] = replace
    chrome.page("Input.imeSetComposition", params)


def commit(chrome, text):
    chrome.page("Input.insertText", {"text": text})


def grant_clipboard(chrome, url):
    if not getattr(chrome, "native", False):
        chrome.send("Browser.grantPermissions", {
            "origin": url.removesuffix("/"), "permissions": ["clipboardReadWrite", "clipboardSanitizedWrite"]})


def clipboard_text(chrome, text=None):
    if getattr(chrome, "native", False):
        return chrome.clipboard("UTF8_STRING", text)
    if text is None:
        return chrome.evaluate("navigator.clipboard.readText()")
    return chrome.evaluate(f"navigator.clipboard.writeText({json.dumps(text)}).then(() => true)")


def clipboard_html(chrome):
    if getattr(chrome, "native", False):
        return chrome.clipboard("text/html")
    return chrome.evaluate("""(async () => {
        const [item] = await navigator.clipboard.read();
        return (await item.getType('text/html')).text();
    })()""")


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

    # Wait for the asynchronous selection notification before moving focus to the toolbar.
    check(chrome, """at(one.children[2].firstChild, 2, one.querySelector('strong').firstChild, 2);
        getSelection().direction""", "backward")
    chrome.wait("requests.includes('select 2 2 0 2')", True, "directed selection sent before toolbar focus")
    check(chrome, """document.getElementById('italic').focus(); clickId('italic');
        [notes.at(-1).selection, getSelection().direction]""", [[2, 2, 0, 2], "backward"])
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

    # Use the system clipboard for copy, cut and paste.
    grant_clipboard(chrome, url)
    check(chrome, "at(one.children[3].firstChild, 2, one.children[3].firstChild, 0); true", True)
    key(chrome, "c", "KeyC", modifiers=2, command="Copy")
    assert clipboard_text(chrome) == "של"
    assert clipboard_text(chrome, "separate from copy")
    key(chrome, "x", "KeyX", modifiers=2, command="Cut")
    check(chrome, "one.children[3].textContent", "ום")
    assert clipboard_text(chrome) == "של"
    assert "<p" in clipboard_html(chrome)
    check(chrome, """window.pastes = 0; document.addEventListener('paste', event => {
        if (event.isTrusted) window.pastes++;
    }, true); true""", True)
    key(chrome, "v", "KeyV", modifiers=2, command="Paste")
    check(chrome, "[pastes, one.children[3].textContent]", [1, "שלום"])
    check(chrome, "clickId('undo'); one.children[3].textContent", "ום")
    # DevTools supplies the native composition only in Chrome.
    if not getattr(chrome, "native", False):
        check(chrome, "window.beforeCompose = notes.length; true", True)
        compose(chrome, "日")
        check(chrome, "one.children[3].textContent.includes('日') && notes.length === beforeCompose", True)
        commit(chrome, "日本")
        chrome.wait("notes.length", chrome.evaluate("beforeCompose + 1"), "composition committed")
        check(chrome, "one.children[3].textContent", "日本ום")
        key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
        check(chrome, "one.children[3].textContent", "ום")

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
    print("rich text: trusted editing, undo/redo, clipboard, repair and unmount passed")


def integration(chrome, url):
    chrome.page("Page.navigate", {"url": url})
    chrome.wait("document.querySelector('#first strong')?.textContent", "bold", "integration editor ready")
    # WebDriver and X11 send separate modifier key events with each shortcut.
    modifiers = ["Alt", "Control", "Meta", "Shift"] if getattr(chrome, "native", False) else []
    check(chrome, f"""window.interactions = []; window.one = document.querySelector('#first > div');
        document.addEventListener('editor-interaction', e => {{
            if (!{json.dumps(modifiers)}.includes(e.detail)) interactions.push(e.detail);
        }});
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


PASTE_HTML = """window.pasteHtml = (html, plain) => {
    const data = new DataTransfer();
    data.setData('text/html', html);
    data.setData('text/plain', plain);
    const event = new ClipboardEvent('paste', {clipboardData:data, cancelable:true});
    // Firefox can drop the entries from a synthetic event's clipboardData.
    if (event.clipboardData?.getData('text/html') !== html || event.clipboardData?.getData('text/plain') !== plain) {
        Object.defineProperty(event, 'clipboardData', {value: data});
    }
    target.dispatchEvent(event);
    return target.textContent;
};
"""


def hostile_paste(chrome, before, paint=lambda: None):
    """No script, handler or address that runs code gets from pasted HTML into the editor, which holds `before`."""
    chrome.evaluate("""window.hostile = [];
        pasteHtml(`<b onclick="hostile.push('click')">Bold</b><script>hostile.push('script')</script>`
            + `<img src="data:image/png,no" onerror="hostile.push('image')">`
            + `<svg onload="hostile.push('svg')"></svg><iframe srcdoc="<script>parent.hostile.push('frame')</script>"></iframe>`
            + `<a href="java&#115;cript:hostile.push('link')">Script</a>`
            + `<a href="https://example.org/" onmouseover="hostile.push('hover')">Web</a>`, 'Fallback')""")
    paint()
    check(chrome, """(async () => {
        // An image that the page makes itself has failed by now, so a pasted one would have too.
        await new Promise(resolve => {
            const image = new Image();
            image.onerror = resolve;
            image.src = 'data:image/png,no';
        });
        target.querySelector('strong').click();
        const all = Array.from(target.querySelectorAll('*'));
        return [target.textContent, target.querySelector('strong').textContent,
            all.filter(node => ['script', 'img', 'svg', 'iframe'].includes(node.localName)).length,
            all.flatMap(node => node.getAttributeNames()).filter(name => name.startsWith('on')),
            Array.from(target.querySelectorAll('a'), link => [link.textContent, link.getAttribute('href')]), hostile];
    })()""", ["BoldScriptWeb" + before, "Bold", 0, [], [["Web", "https://example.org/"]], []])
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    paint()
    check(chrome, "target.textContent", before)


def transfers(chrome, url):
    chrome.page("Page.navigate", {"url": url})
    chrome.wait("document.querySelector('#second > div')?.textContent", "Other editor", "transfer editor ready")
    grant_clipboard(chrome, url)
    check(chrome, """window.target = document.querySelector('#second > div');
        target.focus(); getSelection().collapse(target.firstChild.firstChild, 0); true""", True)
    if getattr(chrome, "native", False):
        assert chrome.clipboard("text/html", "<strong>Rich</strong>")
    else:
        check(chrome, """(async () => {
            const html = new Blob(['<strong>Rich</strong>'], {type:'text/html'});
            const plain = new Blob(['Plain'], {type:'text/plain'});
            await navigator.clipboard.write([new ClipboardItem({'text/html':html, 'text/plain':plain})]);
            return true;
        })()""", True)
    key(chrome, "v", "KeyV", modifiers=2, command="Paste")
    check(chrome, "[target.textContent, target.querySelector('strong')?.textContent]", ["RichOther editor", "Rich"])
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "target.textContent", "Other editor")
    check(chrome, PASTE_HTML + "pasteHtml('', 'Fallback')", "FallbackOther editor")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")

    check(chrome, "pasteHtml('<svg><text>drawing</text></svg>', 'Drawing')", "DrawingOther editor")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "pasteHtml('<svg><text>drawing</text></svg>', '')", "Other editor")
    for item in ("", "<div></div>"):
        check(chrome, f"""(() => {{
            const text = target.firstChild.firstChild;
            getSelection().setBaseAndExtent(text, 0, text, text.length);
            pasteHtml('<ol><li>{item}</li></ol>', 'Unused');
            return [target.firstElementChild.localName, target.querySelector('li')?.textContent, target.textContent];
        }})()""", ["ol", "", ""])
        key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "getSelection().collapse(target.firstChild.firstChild, 0); target.textContent", "Other editor")

    hostile_paste(chrome, "Other editor")

    # Use the actual Rust limit and a multibyte comment to check UTF-8 bytes.
    check(chrome, """(() => {
        const prefix = '<strong>Bound</strong><!--', suffix = '-->';
        const bytes = Number(target.parentElement.dataset.maxHtml) - prefix.length - suffix.length;
        window.boundaryHtml = extra => prefix + 'é'.repeat(Math.floor(bytes / 2))
            + ' '.repeat(bytes % 2 + extra) + suffix;
        return pasteHtml(boundaryHtml(0), 'Fallback');
    })()""", "BoundOther editor")
    check(chrome, "target.querySelector('strong')?.textContent", "Bound")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "pasteHtml(boundaryHtml(1), 'Oversized fallback')", "Oversized fallbackOther editor")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")

    assert clipboard_text(chrome, "First\nSecond")
    key(chrome, "v", "KeyV", modifiers=2, command="Paste")
    check(chrome, "Array.from(target.children, p => p.textContent)", ["First", "SecondOther editor"])
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")

    x, y = chrome.evaluate("""(() => {
        const last = target.firstChild.firstChild, range = document.createRange();
        target.scrollIntoView({block:'center'});
        getSelection().collapse(last, 0);
        range.setStart(last, last.length - 1);
        range.setEnd(last, last.length);
        const rect = range.getBoundingClientRect();
        return [rect.right - 1, (rect.top + rect.bottom) / 2];
    })()""")
    if getattr(chrome, "native", False):
        check(chrome, f"""(() => {{
            const data = new DataTransfer();
            data.setData('text/plain', '!');
            const over = new DragEvent('dragover', {{cancelable:true, clientX:{x}, clientY:{y}}});
            // Observe the adapter's request without depending on the native drag session.
            const acceptance = {{types: data.types, dropEffect: 'none'}};
            Object.defineProperty(over, 'dataTransfer', {{value: acceptance}});
            if (target.dispatchEvent(over) || acceptance.dropEffect !== 'copy') {{
                throw new Error('The editor did not accept copying the dragged text');
            }}
            target.dispatchEvent(new DragEvent('drop', {{dataTransfer:data, cancelable:true, clientX:{x}, clientY:{y}}}));
            return true;
        }})()""", True)
    else:
        data = {"items": [{"mimeType": "text/plain", "data": "!"}], "dragOperationsMask": 1}
        for action in ("dragEnter", "dragOver", "drop"):
            chrome.page("Input.dispatchDragEvent", {"type": action, "x": x, "y": y, "data": data})
    check(chrome, "target.textContent", "Other editor!")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "target.textContent", "Other editor")
    check(chrome, """(() => {
        const data = new DataTransfer();
        data.items.add(new File(['ignored'], 'file.txt'));
        target.dispatchEvent(new DragEvent('drop', {dataTransfer:data, cancelable:true}));
        return target.textContent;
    })()""", "Other editor")
    print("rich text: HTML clipboard, plain clipboard and pointed drop passed")


def input_methods(chrome, url):
    chrome.page("Page.navigate", {"url": url})
    chrome.wait("document.querySelector('#second > div')?.textContent", "Other editor", "IME editor ready")
    check(chrome, """window.ime = document.querySelector('#second > div'); window.imePatches = [];
        document.addEventListener('editor-patch', e => imePatches.push(e.detail));
        ime.focus(); getSelection().collapse(ime.firstChild.firstChild, 0); true""", True)
    # A dead-key-sized draft. Two further letters use a fresh composition
    # for every character, as with an Android keyboard.
    for draft, final in [("´", "é"), ("a", "a"), ("b", "b")]:
        count = chrome.evaluate("imePatches.length")
        compose(chrome, draft)
        check(chrome, "imePatches.length", count)
        commit(chrome, final)
        chrome.wait("imePatches.length", count + 1, "one composition paint")
        check(chrome, "imePatches.at(-1).blocks.length", 1)
    check(chrome, "ime.textContent", "éabOther editor")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "ime.textContent", "éaOther editor")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "ime.textContent", "éOther editor")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "ime.textContent", "Other editor")

    # Chrome selects the replacement word before starting the composition.
    check(chrome, "getSelection().collapse(ime.firstChild.firstChild, 5); true", True)
    count = chrome.evaluate("imePatches.length")
    compose(chrome, "Ót", replace=(0, 5))
    check(chrome, "ime.textContent", "Ót editor")
    commit(chrome, "Óther")
    chrome.wait("imePatches.length", count + 1, "word replacement committed")
    check(chrome, "ime.textContent", "Óther editor")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "[ime.textContent, getSelection().toString()]", ["Other editor", "Other"])

    # The browser reports the current draft when focus leaves.
    check(chrome, "getSelection().collapse(ime.firstChild.firstChild, 5); true", True)
    count = chrome.evaluate("imePatches.length")
    compose(chrome, "字")
    check(chrome, "ime.textContent", "Other字 editor")
    x, y = chrome.evaluate("""(() => {
        const button = document.createElement('button');
        button.id = 'outside';
        button.textContent = 'Outside editor';
        button.style.cssText = 'position:fixed; top:4px; left:4px; z-index:1';
        ime.closest('main').before(button);
        const rect = button.getBoundingClientRect();
        return [rect.left + rect.width / 2, rect.top + rect.height / 2];
    })()""")
    for kind in ("mousePressed", "mouseReleased"):
        chrome.page("Input.dispatchMouseEvent", {"type": kind, "x": x, "y": y, "button": "left", "clickCount": 1})
    chrome.wait("imePatches.length", count + 1, "blur settled composition")
    check(chrome, "[ime.textContent, document.activeElement.id]", ["Other字 editor", "outside"])
    check(chrome, "ime.focus(); document.getElementById('second').command('undo'); ime.textContent", "Other editor")

    # Cancel a backward range crossing blocks. Chrome's draft can remove
    # those blocks from the DOM, so the original selection must be rebuilt.
    check(chrome, """window.front = document.querySelector('#first > div'); front.focus();
        getSelection().setBaseAndExtent(front.children[2].firstChild, 2, front.querySelector('strong').firstChild, 1); true""", True)
    count = chrome.evaluate("imePatches.length")
    compose(chrome, "あ")
    check(chrome, "imePatches.length", count)
    compose(chrome, "")
    chrome.wait(f"imePatches.length > {count}", True, "cancel restored the document")
    check(chrome, """[front.firstChild.textContent, front.children[2].textContent,
        getSelection().direction, getSelection().anchorOffset, getSelection().focusOffset,
        imePatches.at(-1).undo]""", ["bold😀tail", "שלום", "backward", 2, 1, False])

    # Also exercise a native target range that differs from the live selection.
    count = chrome.evaluate("imePatches.length")
    check(chrome, """(() => {
        const text = ime.firstChild.firstChild;
        ime.focus();
        getSelection().collapse(text, 5);
        ime.dispatchEvent(new CompositionEvent('compositionstart'));
        const range = new StaticRange({startContainer:text, startOffset:0, endContainer:text, endOffset:5});
        ime.dispatchEvent(new InputEvent('beforeinput', {
            inputType:'insertCompositionText', data:'Ó', isComposing:true, targetRanges:[range]}));
        ime.dispatchEvent(new CompositionEvent('compositionend', {data:'Óther'}));
        return true;
    })()""", True)
    chrome.wait("imePatches.length", count + 1, "composition applied the input range")
    check(chrome, "ime.textContent", "Óther editor")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "[ime.textContent, getSelection().isCollapsed, getSelection().focusOffset]", ["Other editor", True, 5])
    print("rich text: native composition, per-letter drafts, recomposition, blur and cancellation passed")


def model_paint_during_composition(chrome, url):
    for after_preview in (False, True):
        chrome.page("Page.navigate", {"url": url})
        chrome.wait("document.querySelector('#first strong')?.textContent", "bold", "model edit fixture ready")
        check(chrome, """window.editor = document.getElementById('first');
            window.draft = editor.firstElementChild;
            draft.focus(); getSelection().collapse(draft.querySelector('strong').firstChild, 2);
            window.imeMessages = [];
            editor.addEventListener('rich-text', e => imeMessages.push(e.detail.split(/[ \\n]/)[0]));
            draft.dispatchEvent(new CompositionEvent('compositionstart'));
            window.preview = data => draft.dispatchEvent(new InputEvent('beforeinput',
                {inputType:'insertCompositionText', data, isComposing:true}));
            true""", True)
        if after_preview:
            check(chrome, "preview('x'); imeMessages.at(-1)", "compose-update")
        check(chrome, """editor.dispatchEvent(new CustomEvent('test-edit', {bubbles:true}));
            draft.children[2].textContent""", "שלום")
        check(chrome, """preview('y');
            draft.dispatchEvent(new CompositionEvent('compositionend', {data:'z'})); true""", True)
        expected = "boxld" if after_preview else "bozld"
        chrome.wait("draft.querySelector('strong')?.textContent", expected, "composition settled after model paint")
        check(chrome, "[draft.children[2].textContent, imeMessages.slice(-2)]", ["לום", ["compose-end", "sync"]])
    print("rich text: app paints before and after the first composition preview passed")


def stale_composition_target(chrome, url):
    for action, focus, target, expected in (
        ("test-same", 0, 0, ["old😀tail", "", "שלום", "Another paragraph"]),
        ("test-repaint", 0, 0, ["old😀tail", "", "שלום", "Another paragraph"]),
        ("test-insert", 3, 3, ["bo", "ld😀tail", "", "שלום", "Another paragraph"]),
        # The block that is now in the target's place has the same text.
        ("test-insert-repaint", 5, 5, ["bo", "ld😀tail", "", "שלום", "Another paragraph", "Another paragraph"]),
        ("test-edit", 0, 2, ["bold😀tail", "", "לום", "Another paragraph"]),
    ):
        chrome.page("Page.navigate", {"url": url})
        chrome.wait("document.querySelector('#first strong')?.textContent", "bold", "stale target fixture ready")
        check(chrome, f"""(() => {{
            const slot = document.getElementById('first'), surface = slot.firstElementChild;
            const text = index => surface.children[index].querySelector('strong')?.firstChild ??
                surface.children[index].firstChild;
            surface.focus(); getSelection().collapse(text({focus}), 2);
            window.imeMessages = [];
            slot.addEventListener('rich-text', e => imeMessages.push(e.detail.split(/[ \\n]/)[0]));
            surface.dispatchEvent(new CompositionEvent('compositionstart'));
            slot.dispatchEvent(new CustomEvent('{action}', {{bubbles:true}}));
            const node = text({target});
            const range = new StaticRange({{startContainer:node, startOffset:1, endContainer:node, endOffset:2}});
            surface.dispatchEvent(new InputEvent('beforeinput', {{inputType:'insertCompositionText',
                data:'x', isComposing:true, targetRanges:[range]}}));
            surface.dispatchEvent(new CompositionEvent('compositionend', {{data:'z'}}));
            return true;
        }})()""", True)
        chrome.wait("imeMessages.includes('sync')", True, f"{action} caused a deferred sync")
        check(chrome, "imeMessages.filter(name => name.startsWith('compose-'))", [])
        check(chrome, f"Array.from(document.querySelector('#first > div').children)"
              f".slice(0, {len(expected)}).map(node => node.textContent)", expected)
    print("rich text: changed selection and target blocks discarded stale composition text")


def composition_beside_other_changes(chrome, url):
    # The app changes other blocks and adds one, before the first preview. The composed block stays as and where it was.
    for action, block, first, count in (("test-edit-append", 2, "old😀tail", 100), ("test-append", 98, "bold😀tail", 100)):
        chrome.page("Page.navigate", {"url": url})
        chrome.wait("document.querySelector('#first strong')?.textContent", "bold", "append fixture ready")
        check(chrome, f"""(() => {{
            const slot = document.getElementById('first'), surface = slot.firstElementChild;
            surface.focus(); getSelection().collapse(surface.children[{block}].firstChild, 2);
            window.imeMessages = [];
            slot.addEventListener('rich-text', e => imeMessages.push(e.detail.split(/[ \\n]/)[0]));
            surface.dispatchEvent(new CompositionEvent('compositionstart'));
            slot.dispatchEvent(new CustomEvent('{action}', {{bubbles:true}}));
            surface.dispatchEvent(new InputEvent('beforeinput',
                {{inputType:'insertCompositionText', data:'x', isComposing:true}}));
            surface.dispatchEvent(new CompositionEvent('compositionend', {{data:'z'}}));
            return true;
        }})()""", True)
        text = {2: "שלzום", 98: "Anzother paragraph"}[block]
        chrome.wait(f"document.querySelector('#first > div').children[{block}].textContent", text, f"{action} kept the text")
        check(chrome, "imeMessages.filter(name => name.startsWith('compose-'))",
              ["compose-start", "compose-update", "compose-end"])
        check(chrome, "(all => [all[0].textContent, all.length])(document.querySelector('#first > div').children)",
              [first, count])
    print("rich text: a composition is kept when the app changes and adds other blocks")


def late_paint_before_composition_preview(chrome, url):
    chrome.page("Page.navigate", {"url": url})
    chrome.wait("document.querySelector('#first strong')?.textContent", "bold", "late paint fixture ready")
    check(chrome, """(() => {
        const slot = document.getElementById('first'), surface = slot.firstElementChild;
        const text = surface.querySelector('strong').firstChild;
        surface.focus(); getSelection().collapse(text, 2);
        const write = slot.write.bind(slot);
        window.latePaint = null;
        slot.write = detail => { latePaint = detail; };
        surface.dispatchEvent(new InputEvent('beforeinput', {inputType:'insertText', data:'t'}));
        text.insertData(2, 't'); getSelection().collapse(text, 3);
        surface.dispatchEvent(new InputEvent('input', {inputType:'insertText', data:'t'}));
        slot.write = write;
        window.imeMessages = [];
        slot.addEventListener('rich-text', e => imeMessages.push(e.detail.split(/[ \\n]/)[0]));
        surface.dispatchEvent(new CompositionEvent('compositionstart'));
        write(latePaint);
        surface.dispatchEvent(new InputEvent('beforeinput',
            {inputType:'insertCompositionText', data:'x', isComposing:true}));
        surface.dispatchEvent(new CompositionEvent('compositionend', {data:'z'}));
        return true;
    })()""", True)
    chrome.wait("document.querySelector('#first strong')?.textContent", "botzld", "composition after late typing paint")
    check(chrome, "imeMessages.filter(name => name.startsWith('compose-'))",
          ["compose-start", "compose-update", "compose-end"])
    print("rich text: a late typing paint kept the composition target valid")


def deletion_during_composition(chrome, url):
    chrome.page("Page.navigate", {"url": url})
    chrome.wait("document.querySelector('#second > div')?.textContent", "Other editor", "deletion fixture ready")
    check(chrome, """window.deleteWhileComposing = withInsertion => {
        window.draft = document.querySelector('#second > div');
        draft.focus();
        const text = draft.firstChild.firstChild;
        getSelection().setBaseAndExtent(text, 0, text, 5);
        draft.dispatchEvent(new CompositionEvent('compositionstart'));
        const range = new StaticRange({startContainer:text, startOffset:4, endContainer:text, endOffset:5});
        draft.dispatchEvent(new InputEvent('beforeinput', {
            inputType:'deleteContentBackward', isComposing:true, targetRanges:[range]}));
        text.deleteData(4, 1);
        draft.dispatchEvent(new InputEvent('input', {inputType:'deleteContentBackward', isComposing:true}));
        if (withInsertion) {
            const remaining = new StaticRange({startContainer:text, startOffset:0, endContainer:text, endOffset:4});
            draft.dispatchEvent(new InputEvent('beforeinput', {
                inputType:'insertCompositionText', data:'Othe', isComposing:true, targetRanges:[remaining]}));
        }
        draft.dispatchEvent(new CompositionEvent('compositionupdate', {data:'Othe'}));
        draft.dispatchEvent(new CompositionEvent('compositionend', {data:'Othe'}));
        return true;
    }; true""", True)
    for insertion in ("false", "true"):
        check(chrome, f"deleteWhileComposing({insertion})", True)
        chrome.wait("document.getElementById('undo').disabled", False, "deletion composition settled")
        check(chrome, "draft.textContent", "Othe editor")
        key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
        check(chrome, "[draft.textContent, getSelection().toString()]", ["Other editor", "Other"])
    print("rich text: a composing deletion kept the original replacement range")


def undo_during_composition(chrome, url):
    chrome.page("Page.navigate", {"url": url})
    chrome.wait("document.querySelector('#second > div')?.textContent", "Other editor", "queued Undo fixture ready")
    check(chrome, """(() => {
        window.undoSlot = document.getElementById('second');
        window.undoSurface = undoSlot.firstElementChild;
        undoSurface.focus();
        const text = undoSurface.firstChild.firstChild;
        getSelection().collapse(text, text.length);
        undoSurface.dispatchEvent(new InputEvent('beforeinput',
            {inputType:'insertText', data:'!', cancelable:true}));
        return undoSurface.textContent;
    })()""", "Other editor!")
    check(chrome, """(() => {
        window.undoMessages = [];
        window.undoPaints = [];
        undoSlot.addEventListener('rich-text', event => {
            const name = event.detail.split(/[ \\n]/)[0];
            if (name.startsWith('compose-') || name === 'undo') undoMessages.push(name);
        });
        undoSlot.addEventListener('rich-text-state', () => undoPaints.push(undoSurface.textContent));
        getSelection().collapse(undoSurface.firstChild.firstChild, 2);
        undoSurface.dispatchEvent(new CompositionEvent('compositionstart'));
        undoSurface.dispatchEvent(new InputEvent('beforeinput',
            {inputType:'insertCompositionText', data:'日', isComposing:true}));
        undoSlot.command('undo');
        return [undoSurface.textContent, undoMessages, undoPaints];
    })()""", ["Other editor!", ["compose-start", "compose-update"], []])
    check(chrome, """undoSurface.dispatchEvent(new CompositionEvent('compositionend', {data:'日本'}));
        true""", True)
    chrome.wait("undoMessages.includes('undo')", True, "Undo dispatched after composition")
    check(chrome, "[undoMessages, undoPaints, undoSurface.textContent]",
          [["compose-start", "compose-update", "compose-end", "undo"],
           ["Ot日本her editor!", "Other editor!"], "Other editor!"])
    print("rich text: Undo waited for composition and preserved the earlier edit")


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


def build_fixture(folder):
    build(HERE / "examples/rich_text.rs", folder / "rich_text.wasm", also=("ui-primitives",),
          options=("--cfg", "rich_text_tests"))
    for source, target in (("examples/rich_text.html", "index.html"), ("src/ui.js", "ui.js"),
                           ("rich-text.js", "rich-text.js"), ("element.js", "element.js")):
        shutil.copyfile(HERE / source, folder / target)


@contextmanager
def served_site(folder, handler=Site):
    with ThreadingHTTPServer(("127.0.0.1", 0), partial(handler, directory=folder)) as server:
        Thread(target=server.serve_forever, daemon=True).start()
        try:
            yield server, f"http://127.0.0.1:{server.server_port}/"
        finally:
            server.shutdown()


@contextmanager
def chrome_fixture(folder, profile):
    with served_site(folder) as (_, url):
        chrome = Chrome(profile)
        try:
            print(chrome.send("Browser.getVersion")["product"], flush=True)
            yield chrome, url
        finally:
            chrome.close()


NATIVE_PAGE = """<!doctype html><meta charset="utf-8">
<title>Native editor fixture</title>
<rattle-rich-text id="editor" aria-label="Editor"></rattle-rich-text>
<script type="module">
import {richTextOutput, startRichText} from './rich-text.js';
const slot = document.getElementById('editor');
window.messages = [];
window.stateChanges = 0;
window.pasteTrusted = false;
slot.addEventListener('rich-text', event => messages.push(event.detail));
slot.addEventListener('rich-text-state', () => stateChanges++);
document.addEventListener('paste', event => { pasteTrusted = event.isTrusted; }, true);
window.paint = detail => richTextOutput(document, 'rich-text-patch', detail);
startRichText(document);
</script>"""


def pump_native(chrome, driver, history):
    painted = set()
    for _ in range(32):
        message = chrome.evaluate("messages.shift() ?? null")
        if message is None:
            return painted
        action = message.split(maxsplit=1)[0]
        history.append(message)
        try:
            patch = json.loads(subprocess.check_output([driver, *history], text=True))
        except subprocess.CalledProcessError as error:
            raise AssertionError(f"The native driver rejected {action}") from error
        if patch is not None:
            applied = chrome.evaluate(f"""(() => {{
                const before = stateChanges;
                paint({json.dumps(patch)});
                return stateChanges === before + 1;
            }})()""")
            assert applied, f"The editor did not acknowledge the {action} patch"
            painted.add(action)
    raise AssertionError("The editor kept sending events after its patch")


def check_native(chrome, driver, url):
    grant_clipboard(chrome, url)
    chrome.page("Page.navigate", {"url": url})
    chrome.page("Page.bringToFront")
    chrome.wait("typeof paint", "function", "editor adapter loaded")
    history = []
    assert pump_native(chrome, driver, history), "The editor did not paint its initial document"
    check(chrome, """window.surface = document.getElementById('editor').firstElementChild;
        surface.focus(); getSelection().collapse(surface.firstChild, 0); surface.textContent""", "")

    key(chrome, "x", "KeyX", text="x")
    assert pump_native(chrome, driver, history), "Typing did not paint a native edit"
    check(chrome, "surface.textContent", "x")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    assert pump_native(chrome, driver, history), "Undo did not paint a native edit"
    check(chrome, "surface.textContent", "")

    chrome.evaluate("window.target = surface;" + PASTE_HTML)
    hostile_paste(chrome, "", lambda: pump_native(chrome, driver, history))

    check(chrome, """(async () => {
        const html = new Blob(['<strong>Rich</strong>'], {type: 'text/html'});
        const plain = new Blob(['Fallback'], {type: 'text/plain'});
        await navigator.clipboard.write([new ClipboardItem({'text/html': html, 'text/plain': plain})]);
        return true;
    })()""", True)
    key(chrome, "v", "KeyV", modifiers=2, command="Paste")
    chrome.wait("messages.some(message => message.startsWith('paste-html '))", True, "rich clipboard paste")
    assert pump_native(chrome, driver, history), "Pasting did not paint a native edit"
    check(chrome, "[pasteTrusted, surface.textContent, surface.querySelector('strong').textContent]",
          [True, "Rich", "Rich"])

    compose(chrome, "e")
    pump_native(chrome, driver, history)
    commit(chrome, "é")
    chrome.wait("messages.some(message => message.startsWith('compose-end'))", True, "input method committed")
    assert "compose-end" in pump_native(chrome, driver, history), "Composition did not paint a native edit"
    check(chrome, "surface.textContent", "Riché")
    key(chrome, "x", "KeyX", text="x")
    assert "type" in pump_native(chrome, driver, history), "Typing after composition did not paint a native edit"
    check(chrome, "surface.textContent", "Richéx")
    print("Native rich text in Chrome: typing, undo, hostile and trusted HTML paste and composition passed")


def run_native(work):
    driver = build_programs(work / "out", ["json", "ui", "ui-primitives"], {
        "editor": HERE / "examples/rich_text_native.rt",
    })["editor"]
    page = work / "page"
    page.mkdir()
    (page / "index.html").write_text(NATIVE_PAGE, encoding="utf-8")
    shutil.copyfile(HERE / "rich-text.js", page / "rich-text.js")
    with chrome_fixture(page, work / "profile") as (chrome, url):
        check_native(chrome, driver, url)


TIMEOUT = 30
BRIDGE = """
const endpoint = '/__editor/' + new URL(location.href).searchParams.get('driver');
const lifetime = new AbortController();
const {signal} = lifetime;
addEventListener('pagehide', () => lifetime.abort(), {once: true});
window.testInput = Object.create(null);
for (const type of ['keyup', 'pointerdown', 'pointerup', 'copy', 'cut', 'paste']) {
    addEventListener(type, event => {
        if (!event.isTrusted) return;
        const name = type === 'keyup' ? event.key.toLowerCase() : type;
        testInput[name] = (testInput[name] ?? 0) + 1;
    }, true);
}
try {
    for (;;) {
        const response = await fetch(endpoint, {cache: 'no-store', signal});
        if (response.status === 204) continue;
        if (!response.ok) break;
        const source = await response.json();
        let reply;
        try {
            reply = {result: {value: await (0, eval)(source)}};
        } catch (error) {
            reply = {exceptionDetails: {text: String(error) + '\\n' + error.stack}};
        }
        await fetch(endpoint, {method: 'POST', body: JSON.stringify(reply), signal});
    }
} catch (error) {
    if (!signal.aborted) throw error;
}
"""


class DriverPage(Site):
    def do_GET(self):
        if not self.path.startswith("/__editor/"):
            return super().do_GET()
        endpoint, commands, _ = self.server.driver
        if self.path != endpoint:
            self.send_response(410)
            self.end_headers()
            return
        try:
            payload = json.dumps(commands.get(timeout=10)).encode()
        except Empty:
            self.send_response(204)
            self.end_headers()
        else:
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            with suppress(BrokenPipeError, ConnectionResetError):
                self.wfile.write(payload)

    def do_POST(self):
        endpoint, _, results = self.server.driver
        if self.path != endpoint:
            self.send_response(410)
            self.end_headers()
            return
        results.put(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
        self.send_response(204)
        self.end_headers()


def xdo(*args):
    return subprocess.check_output(["xdotool", *map(str, args)], text=True, timeout=TIMEOUT).strip()


class Browser:
    """Run page commands through the fixture and drive the GTK window through X11."""

    native = True

    def __init__(self, server, folder, executable):
        self.server = server
        self.folder = folder
        self.executable = executable
        self.process = None
        self.window = None

    def close(self):
        self.server.driver = ("", None, None)
        if self.process is not None:
            self.process.terminate()
            try:
                self.process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()
            self.process = None

    def address(self, url):
        token = secrets.token_urlsafe(16)
        self.commands, self.results = Queue(), Queue()
        self.server.driver = ("/__editor/" + token, self.commands, self.results)
        return url + "?driver=" + token

    def navigate(self, url):
        self.close()
        self.process = subprocess.Popen([self.executable, self.address(url)])
        self.window = None
        self.focus_page()

    def focus_page(self):
        for pressed in (True, False):
            self.pointer(10, 10, pressed)
        self.wait("document.hasFocus()", True, "browser page focus")

    def page(self, method, params=None):
        if method == "Page.bringToFront":
            return None
        if method == "Page.navigate":
            return self.navigate(params["url"])
        if method == "Input.dispatchMouseEvent":
            return self.pointer(params["x"], params["y"], params["type"] == "mousePressed")
        if method != "Runtime.evaluate":
            raise ValueError(method)
        self.commands.put(params["expression"])
        try:
            return self.results.get(timeout=TIMEOUT)
        except Empty:
            exit_code = self.process.poll()
            raise TimeoutError(f"browser returned no result (exit {exit_code})") from None

    def evaluate(self, expression):
        reply = self.page("Runtime.evaluate", {"expression": expression})
        if "exceptionDetails" in reply:
            raise AssertionError(reply["exceptionDetails"]["text"])
        return reply["result"].get("value")

    def wait(self, expression, want, what, timeout=TIMEOUT):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            got = self.evaluate(expression)
            if got == want:
                return
            time.sleep(0.05)
        raise AssertionError(f"{what}: {got!r}, expected {want!r}")

    def activate(self):
        if self.window is None:
            self.window = xdo("search", "--sync", "--onlyvisible", "--all", "--pid", self.process.pid,
                              "--name", "^Rich text").splitlines()[0]
        xdo("windowactivate", "--sync", self.window)

    def input_count(self, name):
        return self.evaluate(f"testInput[{json.dumps(name)}] ?? 0")

    def wait_input(self, name, count):
        self.wait(f"(testInput[{json.dumps(name)}] ?? 0) > {count}", True, f"trusted {name} input")

    def pointer(self, x, y, pressed):
        event = "pointerdown" if pressed else "pointerup"
        count = self.input_count(event)
        self.send_pointer(round(x), round(y), pressed)
        self.wait_input(event, count)

    def send_pointer(self, x, y, pressed):
        self.activate()
        xdo("mousemove", "--window", self.window, x, y)
        xdo("mousedown" if pressed else "mouseup", 1)

    def key(self, name, modifiers):
        name = name.lower() if len(name) == 1 else name
        observed = {"c": "copy", "x": "cut", "v": "paste"}.get(name, name.lower()) if modifiers & 2 else name.lower()
        count = self.input_count(observed)
        self.send_key(name, modifiers)
        self.wait_input(observed, count)

    def send_key(self, name, modifiers):
        self.activate()
        prefix = "".join(word for bit, word in [(2, "ctrl+"), (8, "shift+")] if modifiers & bit)
        keysym = {"Enter": "Return", "Backspace": "BackSpace"}.get(name, name)
        xdo("key", "--clearmodifiers", prefix + keysym)

    def clipboard(self, mime, text=None):
        command = ["xclip", "-selection", "clipboard", "-target", mime]
        if text is None:
            return subprocess.check_output([*command, "-out"], timeout=TIMEOUT, text=True)
        subprocess.run(command, input=text, text=True, check=True, timeout=TIMEOUT,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        return True


class Firefox(Browser):
    """Use Firefox's WebDriver input and the same X11 clipboard as WebKitGTK."""

    port = None
    session = None

    def request(self, method, path, body=None):
        connection = HTTPConnection("127.0.0.1", self.port, timeout=TIMEOUT)
        try:
            connection.request(method, path, json.dumps(body) if body is not None else None,
                               {"Content-Type": "application/json"})
            response = connection.getresponse()
            value = json.load(response)["value"]
            if response.status != 200:
                raise AssertionError(f"WebDriver {method} {path}: {value['message']}")
            return value
        finally:
            connection.close()

    def start(self):
        log = self.folder / "geckodriver.log"
        with log.open("w", encoding="utf-8") as output:
            self.process = subprocess.Popen([os.environ.get("GECKODRIVER", "geckodriver"), "--port", "0"],
                                            stdout=output)
        until = time.monotonic() + TIMEOUT
        while self.process.poll() is None and time.monotonic() < until:
            _, listening, address = log.read_text(encoding="utf-8").partition("Listening on 127.0.0.1:")
            if listening and "\n" in address:
                self.port = int(address.splitlines()[0])
                break
            time.sleep(0.05)
        if self.port is None:
            raise AssertionError(f"geckodriver did not start: {log.read_text(encoding='utf-8')}")
        options = {"binary": str(Path(self.executable).resolve())} if self.executable else {}
        session = self.request("POST", "/session", {"capabilities": {"alwaysMatch": {
            "browserName": "firefox", "moz:firefoxOptions": options,
        }}})
        self.session = "/session/" + session["sessionId"]

    def navigate(self, url):
        if self.session is None:
            self.start()
        self.request("POST", self.session + "/url", {"url": self.address(url)})
        self.focus_page()

    def close(self):
        try:
            if self.session is not None:
                self.request("DELETE", self.session)
                self.session = None
        finally:
            super().close()

    def send_pointer(self, x, y, pressed):
        self.request("POST", self.session + "/actions", {"actions": [{
            "type": "pointer", "id": "mouse", "parameters": {"pointerType": "mouse"},
            "actions": [{"type": "pointerMove", "origin": "viewport", "x": x, "y": y},
                        {"type": "pointerDown" if pressed else "pointerUp", "button": 0}],
        }]})

    def send_key(self, name, modifiers):
        # The WebDriver special keys are encoded in the Unicode private-use area.
        held = [key for bit, key in [(2, "\ue009"), (8, "\ue008")] if modifiers & bit]
        key = {"Backspace": "\ue003", "Enter": "\ue007", "Escape": "\ue00c", "Delete": "\ue017"}.get(name, name)
        keys = held + [key]
        self.request("POST", self.session + "/actions", {"actions": [{
            "type": "key", "id": "keyboard",
            "actions": [{"type": "keyDown", "value": value} for value in keys] +
                       [{"type": "keyUp", "value": value} for value in reversed(keys)],
        }]})


@contextmanager
def engine_site(folder):
    file = folder / "index.html"
    with file.open("a", encoding="utf-8") as page:
        page.write('<script type="module" src="/__editor.js"></script>')
    (folder / "__editor.js").write_text(BRIDGE, encoding="utf-8")
    with served_site(folder, DriverPage) as (server, url):
        server.driver = ("", None, None)
        yield server, url


def shadow_fixture(browser, url):
    if getattr(browser, "native", False):
        browser.navigate(url)
        browser.wait("document.querySelector('#first strong')?.textContent", "bold", "shadow editor ready")
    shadow(browser)


def run_mounted(browser, url, engine):
    cases = [run, shadow_fixture, integration, transfers]
    if engine == "chrome":
        cases.append(input_methods)
    cases.extend((model_paint_during_composition, stale_composition_target,
                  composition_beside_other_changes, late_paint_before_composition_preview,
                  deletion_during_composition, undo_during_composition))
    failures = []
    for case in cases:
        try:
            case(browser, url)
        except (AssertionError, OSError, subprocess.SubprocessError, SystemExit):
            if engine == "chrome":
                raise
            traceback.print_exc()
            failures.append(case.__name__)
    if failures:
        raise SystemExit(f"{engine} failures: " + ", ".join(failures))


def run_other_engine(folder, engine, executable):
    if executable is None and engine == "webkit":
        executable = build_programs(folder / "gtk", ["foreign-gtk"], {
            "rich_text_window": HERE / "examples/rich_text_window.rt",
        })["rich_text_window"]
    with engine_site(folder) as (server, url):
        browser = (Firefox(server, folder, executable or os.environ.get("FIREFOX"))
                   if engine == "firefox" else Browser(server, folder, executable.resolve()))
        try:
            browser.navigate(url)
            print(browser.evaluate("navigator.userAgent"), flush=True)
            run_mounted(browser, url, engine)
        finally:
            browser.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("engine", nargs="?", default="chrome", choices=("chrome", "native", "firefox", "webkit"))
    parser.add_argument("--browser", type=Path, help="Firefox executable or a built rich_text_window")
    args = parser.parse_args()
    if args.browser is not None and args.engine not in ("firefox", "webkit"):
        parser.error("--browser requires firefox or webkit")
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as work:
        folder = Path(work)
        if args.engine == "native":
            run_native(folder)
            return
        build_fixture(folder)
        if args.engine == "chrome":
            with chrome_fixture(folder, folder / "profile") as (chrome, url):
                run_mounted(chrome, url, args.engine)
        else:
            run_other_engine(folder, args.engine, args.browser)


if __name__ == "__main__":
    main()
