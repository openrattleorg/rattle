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


def compose(chrome, text, replace=None):
    length = len(text.encode("utf-16-le")) // 2
    params = {"text": text, "selectionStart": length, "selectionEnd": length}
    if replace is not None:
        params["replacementStart"], params["replacementEnd"] = replace
    chrome.page("Input.imeSetComposition", params)


def commit(chrome, text):
    chrome.page("Input.insertText", {"text": text})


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

    # Use Chrome's real clipboard for copy, cut and paste.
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
    check(chrome, "[pastes, one.children[3].textContent]", [1, "שלום"])
    check(chrome, "clickId('undo'); one.children[3].textContent", "ום")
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
    print("rich text: trusted editing, undo/redo, clipboard, composition, repair and unmount passed")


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


def transfers(chrome, url):
    chrome.page("Page.navigate", {"url": url})
    chrome.wait("document.querySelector('#second > div')?.textContent", "Other editor", "transfer editor ready")
    chrome.send("Browser.grantPermissions", {
        "origin": url.removesuffix("/"), "permissions": ["clipboardReadWrite", "clipboardSanitizedWrite"]})
    check(chrome, """(async () => {
        window.target = document.querySelector('#second > div');
        target.focus();
        getSelection().collapse(target.firstChild.firstChild, 0);
        const html = new Blob(['<strong>Rich</strong>'], {type:'text/html'});
        const plain = new Blob(['Plain'], {type:'text/plain'});
        await navigator.clipboard.write([new ClipboardItem({'text/html':html, 'text/plain':plain})]);
        return true;
    })()""", True)
    key(chrome, "v", "KeyV", modifiers=2, command="Paste")
    check(chrome, "[target.textContent, target.querySelector('strong')?.textContent]", ["RichOther editor", "Rich"])
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "target.textContent", "Other editor")
    check(chrome, """window.pasteHtml = (html, plain) => {
        const data = new DataTransfer();
        data.setData('text/html', html);
        data.setData('text/plain', plain);
        target.dispatchEvent(new ClipboardEvent('paste', {clipboardData:data, cancelable:true}));
        return target.textContent;
    }; pasteHtml('', 'Fallback')""", "FallbackOther editor")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")

    check(chrome, "pasteHtml('<svg><text>drawing</text></svg>', 'Drawing')", "DrawingOther editor")
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "pasteHtml('<svg><text>drawing</text></svg>', '')", "Other editor")
    check(chrome, """(() => {
        const text = target.firstChild.firstChild;
        getSelection().setBaseAndExtent(text, 0, text, text.length);
        pasteHtml('<ol><li></li></ol>', 'Unused');
        return [target.firstElementChild.localName, target.querySelector('li')?.textContent];
    })()""", ["ol", ""])
    key(chrome, "z", "KeyZ", modifiers=2, command="Undo")
    check(chrome, "getSelection().collapse(target.firstChild.firstChild, 0); target.textContent", "Other editor")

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

    check(chrome, "navigator.clipboard.writeText('First\\nSecond').then(() => true)", True)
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
                transfers(chrome, f"http://127.0.0.1:{server.server_port}/")
                input_methods(chrome, f"http://127.0.0.1:{server.server_port}/")
                model_paint_during_composition(chrome, f"http://127.0.0.1:{server.server_port}/")
                stale_composition_target(chrome, f"http://127.0.0.1:{server.server_port}/")
                composition_beside_other_changes(chrome, f"http://127.0.0.1:{server.server_port}/")
                late_paint_before_composition_preview(chrome, f"http://127.0.0.1:{server.server_port}/")
                deletion_during_composition(chrome, f"http://127.0.0.1:{server.server_port}/")
            finally:
                chrome.close()
