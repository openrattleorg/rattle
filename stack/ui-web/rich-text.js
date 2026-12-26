// Optional editing surface. The app owns the empty <rattle-rich-text> slot.
// This module owns its children and talks to rich_text::browser through
// CustomEvent("rich-text") and the app's emit callback.

const blockTag = "p,h1,h2,h3,h4,h5,h6,li";
const isText = node => node.nodeType === Node.TEXT_NODE;
const scalars = text => Array.from(text).length;
const input = new Map([
    ["insertText", "type"], ["insertReplacementText", "replace"],
    ["insertParagraph", "enter"], ["insertLineBreak", "soft"],
    ["historyUndo", "undo"], ["historyRedo", "redo"],
    ["formatBold", "bold"], ["formatItalic", "italic"],
]);

const forwarded = [
    "keydown", "keyup", "click", "dblclick", "auxclick", "contextmenu",
    "pointerdown", "pointerup", "pointermove", "pointerover", "pointerout",
    "pointercancel", "gotpointercapture", "lostpointercapture",
    "mousedown", "mouseup", "mousemove", "mouseover", "mouseout",
    "focus", "blur", "focusin", "focusout",
];
const crossings = new Set(["focus", "blur", "focusin", "focusout",
    "pointerover", "pointerout", "mouseover", "mouseout"]);

function nearest(start, end, low, high) {
    return start < low ? start - low : end > high ? end - high : 0;
}

function reveal(surface, point) {
    const doc = surface.ownerDocument, view = doc.defaultView;
    const [node, offset] = point;
    const range = doc.createRange();
    range.setStart(node, offset);
    range.collapse(true);
    const marker = node.childNodes[offset] ?? node.lastChild;
    for (let element = surface; element; element = element.parentElement ?? element.getRootNode().host) {
        const page = element === doc.scrollingElement;
        const style = view.getComputedStyle(element);
        const scrollX = page || /auto|scroll|overlay/.test(style.overflowX);
        const scrollY = page || /auto|scroll|overlay/.test(style.overflowY);
        if (!scrollX && !scrollY) continue;
        const box = element.getBoundingClientRect();
        let caret = range.getBoundingClientRect();
        // An empty line has a placeholder break and no text rectangle.
        if (!caret.height) caret = marker?.getBoundingClientRect?.() ?? caret;
        if (!caret.height) return;
        const left = page ? 0 : box.left + element.clientLeft;
        const top = page ? 0 : box.top + element.clientTop;
        const dx = scrollX ? nearest(caret.left, caret.right, left, left + element.clientWidth) : 0;
        const dy = scrollY ? nearest(caret.top, caret.bottom, top, top + element.clientHeight) : 0;
        if (dx || dy) element.scrollBy({left: dx, top: dy, behavior: "instant"});
    }
}

function size(node) {
    if (isText(node)) return scalars(node.data);
    if (node.localName === "br") return node.hasAttribute("data-rich-placeholder") ? 0 : 1;
    return Array.from(node.childNodes).reduce((sum, child) => sum + size(child), 0);
}

function boundary(block, offset) {
    for (const [index, child] of Array.from(block.childNodes).entries()) {
        const length = size(child);
        if (isText(child) && offset <= length) return [child, Array.from(child.data).slice(0, offset).join("").length];
        if (child.localName === "br") {
            if (offset === 0) return [block, index];
            if (offset === length) return [block, index + 1];
        } else if (!isText(child) && offset <= length) {
            return boundary(child, offset);
        }
        offset -= length;
    }
    return [block, block.childNodes.length];
}

const list = block => block?.dataset.richList;
function group(doc, blocks) {
    const fragment = doc.createDocumentFragment();
    for (const block of blocks) {
        const name = list(block);
        if (!name) {
            fragment.append(block);
        } else {
            if (fragment.lastChild?.localName !== name) fragment.append(doc.createElement(name));
            fragment.lastChild.append(block);
        }
    }
    return fragment;
}

// Only a text-node replacement in the existing block structure is read back.
function replacement(records) {
    if (records.length !== 1) return null;
    const record = records[0];
    let target = record.target, oldValue = record.oldValue;
    if (record.type !== "characterData") {
        const {addedNodes, removedNodes} = record;
        if (record.type !== "childList" || addedNodes.length !== 1 || removedNodes.length !== 1 ||
            !isText(addedNodes[0]) || !isText(removedNodes[0])) return null;
        target = addedNodes[0];
        oldValue = removedNodes[0].data;
    }
    const before = Array.from(oldValue), after = Array.from(target.data);
    let from = 0, end = before.length, to = after.length;
    while (from < end && from < to && before[from] === after[from]) from++;
    while (from < end && from < to && before[end - 1] === after[to - 1]) { end--; to--; }
    return {target, from, end, text: after.slice(from, to).join("")};
}

class RichText extends HTMLElement {
    static observedAttributes = ["aria-label"];
    #surface;
    #blocks = [];
    #last;
    #before;
    #composing = false;
    #observer;
    #life;

    connectedCallback() {
        queueMicrotask(() => {
            if (!this.isConnected) return;
            if (this.#surface) this.#restore(this.#last);
            else this.start();
        });
    }

    connectedMoveCallback() {
        this.connectedCallback();
    }

    disconnectedCallback() {
        queueMicrotask(() => {
            if (this.isConnected || !this.#surface) return;
            this.#life.abort();
            this.#observer.disconnect();
            this.#surface.remove();
            this.#surface = this.#last = this.#before = undefined;
            this.#composing = false;
            this.#blocks = [];
        });
    }

    attributeChangedCallback() {
        this.#surface?.setAttribute("aria-label", this.getAttribute("aria-label") ?? "");
    }

    start() {
        if (this.isConnected && !this.#surface) this.#send("sync");
    }

    // Commands can also be invoked from app-owned buttons and menus.
    command(action, argument = "") {
        if (!this.#surface || this.#composing) return;
        const selection = this.#selection() ?? this.#last;
        this.#surface.focus({preventScroll: true});
        this.#send(action, action === "undo" || action === "redo" ? null : selection, null, argument);
    }

    #send(action, selection, target, argument = "") {
        const header = [action, ...(selection ?? []), ...(target ?? [])].join(" ");
        const detail = argument ? header + "\n" + argument : header;
        this.dispatchEvent(new CustomEvent("rich-text", {detail}));
    }

    #point(node, offset) {
        const surface = this.#surface;
        if (!node || !surface.contains(node)) return null;
        const element = isText(node) ? node.parentElement : node;
        let block = element.closest(blockTag);
        if (!block || !surface.contains(block)) {
            // Chrome may give a boundary on the surface or on a list wrapper.
            const following = node.childNodes[offset];
            const neighbor = following ?? node.lastChild;
            if (!neighbor) return null;
            block = neighbor.matches?.(blockTag) ? neighbor :
                following ? neighbor.firstElementChild : neighbor.lastElementChild;
            const index = this.#blocks.indexOf(block);
            return index < 0 ? null : [index, following ? 0 : size(block)];
        }
        const index = this.#blocks.indexOf(block);
        if (index < 0) return null;
        const prefix = this.ownerDocument.createRange();
        prefix.selectNodeContents(block);
        prefix.setEnd(node, offset);
        return [index, size(prefix.cloneContents())];
    }

    #points(anchor, a, focus, f) {
        const start = this.#point(anchor, a), end = this.#point(focus, f);
        return start && end ? [...start, ...end] : null;
    }

    #selection(focused = true) {
        const root = this.getRootNode(), selection = this.ownerDocument.getSelection();
        if (!selection || (focused && root.activeElement !== this.#surface)) return null;
        const from = this.#points(selection.anchorNode, selection.anchorOffset, selection.focusNode, selection.focusOffset);
        if (from || root === this.ownerDocument) return from;
        // element.js puts the whole app in an open shadow root.
        const range = selection.getComposedRanges?.({shadowRoots: [root]})[0];
        if (!range) return null;
        const {startContainer, startOffset, endContainer, endOffset} = range;
        return selection.direction === "backward" ? this.#points(endContainer, endOffset, startContainer, startOffset) :
            this.#points(startContainer, startOffset, endContainer, endOffset);
    }

    #restore([a, x, f, y]) {
        if (this.getRootNode().activeElement !== this.#surface || this.#selection()?.join() === this.#last.join()) return;
        this.ownerDocument.getSelection().setBaseAndExtent(...boundary(this.#blocks[a], x), ...boundary(this.#blocks[f], y));
    }

    #forward(event) {
        event.stopPropagation();
        if (crossings.has(event.type) && event.relatedTarget instanceof Node && this.contains(event.relatedTarget)) return;
        // The app's indexed tree ends at the slot. Dispatch from there so
        // the host can resolve the path, including any ancestor handlers.
        if (!this.dispatchEvent(new event.constructor(event.type, event))) {
            event.preventDefault();
            return;
        }
        if (!this.isConnected || event.defaultPrevented) {
            event.preventDefault();
            return;
        }
        if (event.type === "keydown") this.#key(event);
        if (event.type === "click" && event.target.closest?.("a")) event.preventDefault();
        if (event.type === "focusout") {
            if (this.#composing) {
                this.#composing = false;
                this.#before = undefined;
                this.#send("sync");
            } else {
                this.#select(this.#selection(false));
            }
            this.#send("close");
        }
    }

    #begin() {
        const doc = this.ownerDocument, surface = doc.createElement("div");
        this.#surface = surface;
        surface.contentEditable = "true";
        surface.setAttribute("role", "textbox");
        surface.setAttribute("aria-multiline", "true");
        this.attributeChangedCallback();
        this.#life = new AbortController();
        const options = {signal: this.#life.signal};
        const stop = event => event.stopPropagation();
        const block = event => { stop(event); event.preventDefault(); };
        const finish = () => {
            this.#composing = false;
            this.#before = undefined;
            this.#send("sync");
        };
        surface.addEventListener("beforeinput", event => this.#beforeInput(event), options);
        surface.addEventListener("input", event => this.#afterInput(event), options);
        surface.addEventListener("cut", event => this.#cut(event), options);
        const capture = {...options, capture: true};
        for (const type of forwarded) surface.addEventListener(type, event => this.#forward(event), capture);
        for (const type of ["paste", "dragstart", "drop"]) surface.addEventListener(type, block, options);
        // Enter and leave already fire for the slot itself.
        for (const type of ["pointerenter", "pointerleave", "mouseenter", "mouseleave", "copy", "selectstart", "compositionupdate"]) {
            surface.addEventListener(type, stop, capture);
        }
        surface.addEventListener("compositionstart", event => {
            stop(event);
            const selection = this.#selection();
            if (selection) this.#send("select", selection);
            this.#composing = true;
        }, options);
        surface.addEventListener("compositionend", event => {
            stop(event);
            setTimeout(() => { if (!options.signal.aborted && this.#composing) finish(); }, 0);
        }, options);
        doc.addEventListener("selectionchange", () => {
            if (!this.#composing) this.#select(this.#selection());
        }, options);
        this.append(surface);
        this.#observer = new MutationObserver(records => {
            if (!this.#composing && records.some(record => this.#edited(record))) this.#send("sync");
        });
        this.#observer.observe(surface, {subtree: true, childList: true, characterDataOldValue: true, attributes: true});
    }

    #edited(record) {
        return record.target !== this.#surface || record.type !== "attributes" || record.attributeName !== "aria-label";
    }

    #select(selection) {
        if (selection && selection.join() !== this.#last.join()) {
            this.#last = selection;
            this.#send("select", selection);
        }
    }

    #beforeInput(event) {
        event.stopPropagation();
        const type = event.inputType;
        this.#before = undefined;
        if (this.#composing || event.isComposing || type.includes("Composition")) {
            event.preventDefault();
            return;
        }
        const selection = this.#selection(), transfer = event.dataTransfer;
        const argument = event.data ?? (transfer?.types.includes("text/plain") ? transfer.getData("text/plain") : null);
        const ranges = event.getTargetRanges?.() ?? [];
        if (!event.cancelable || (type === "insertReplacementText" && (argument == null || !ranges.length))) {
            this.#before = selection;
            return;
        }
        event.preventDefault();
        let action = input.get(type);
        if (/^delete(Content|Word|SoftLine|HardLine)/.test(type)) {
            action = type.endsWith("Backward") ? "backspace" : "delete";
        }
        if (!action || !selection) return;
        if (action === "undo" || action === "redo") return this.#send(action);
        if (action === "bold" || action === "italic") return this.#send(action, selection);
        const range = ranges[0];
        const target = range ? this.#points(range.startContainer, range.startOffset, range.endContainer, range.endOffset) : null;
        if (ranges.length > 1 || (range && !target)) return;
        this.#send(action, selection, target, argument ?? "");
    }

    #afterInput(event) {
        event.stopPropagation();
        const records = this.#observer.takeRecords().filter(record => this.#edited(record));
        const selection = this.#before ?? this.#last;
        this.#before = undefined;
        if (this.#composing) return;
        if (!event.isComposing && ["insertText", "insertReplacementText"].includes(event.inputType)) {
            const change = replacement(records);
            const point = change && this.#point(change.target, 0);
            if (point) {
                const [block, offset] = point;
                return this.#send("replace", selection, [block, offset + change.from, block, offset + change.end], change.text);
            }
        }
        this.#send("sync");
    }

    #key(event) {
        if (!(event.ctrlKey || event.metaKey) || event.altKey || event.isComposing || this.#composing) return;
        const key = event.key.toLowerCase();
        const action = key === "z" ? (event.shiftKey ? "redo" : "undo") :
            key === "y" ? "redo" : key === "b" ? "bold" : key === "i" ? "italic" : null;
        if (action) {
            event.preventDefault();
            this.command(action);
        }
    }

    #cut(event) {
        event.stopPropagation();
        event.preventDefault();
        const selection = this.#selection();
        const native = this.ownerDocument.getSelection();
        if (!selection || native.isCollapsed || !event.clipboardData) return;
        const [a, x, f, y] = selection;
        if (a === f && x === y) return;
        const anchor = boundary(this.#blocks[a], x), focus = boundary(this.#blocks[f], y);
        const backward = a > f || (a === f && x > y);
        const range = this.ownerDocument.createRange();
        range.setStart(...(backward ? focus : anchor));
        range.setEnd(...(backward ? anchor : focus));
        const contents = this.ownerDocument.createElement("div");
        contents.append(range.cloneContents());
        let common = range.commonAncestorContainer;
        if (isText(common)) common = common.parentElement;
        for (let node = common; node !== this.#surface; node = node.parentElement) {
            const wrapper = node.cloneNode(false);
            wrapper.append(...contents.childNodes);
            contents.append(wrapper);
        }
        for (const placeholder of contents.querySelectorAll("[data-rich-placeholder]")) placeholder.remove();
        event.clipboardData.setData("text/plain", native.toString());
        event.clipboardData.setData("text/html", contents.innerHTML);
        this.#send("cut", selection);
    }

    #splice(first, removed, next) {
        const surface = this.#surface, blocks = this.#blocks;
        const only = blocks[first];
        if (removed === 1 && next.length === 1 && list(only) === list(next[0])) {
            if (!only.isEqualNode(next[0])) {
                only.replaceWith(next[0]);
                blocks[first] = next[0];
            }
            return;
        }
        // Keep adjacent list items in one semantic list. Only regroup the
        // changed blocks and the two neighboring groups that might join them.
        const top = node => list(node) ? node.parentNode : node;
        let start = Math.max(0, first - 1), end = Math.min(blocks.length, first + removed + 1);
        while (start > 0 && top(blocks[start - 1]) === top(blocks[start])) start--;
        while (end < blocks.length && top(blocks[end - 1]) === top(blocks[end])) end++;
        const before = top(blocks[end - 1]).nextSibling;
        const old = new Set(blocks.slice(start, end).map(top));
        blocks.splice(first, removed, ...next);
        for (const node of old) node.remove();
        const fragment = group(this.ownerDocument, blocks.slice(start, end - removed + next.length));
        surface.insertBefore(fragment, before);
    }

    write({first, removed, blocks, selection, undo, redo}) {
        if (!this.#surface) this.#begin();
        const template = this.ownerDocument.createElement("template");
        // These blocks are rendered and escaped by rich_text::browser.
        template.innerHTML = blocks.join("");
        const next = Array.from(template.content.children);
        if (removed == null) {
            this.#blocks = next;
            this.#surface.replaceChildren(group(this.ownerDocument, next));
        } else if (removed) {
            this.#splice(first, removed, next);
        }
        this.#observer.takeRecords();
        this.#last = selection;
        this.#restore(selection);
        if (removed && this.getRootNode().activeElement === this.#surface) {
            const [, , focus, offset] = selection;
            reveal(this.#surface, boundary(this.#blocks[focus], offset));
        }
        this.dispatchEvent(new CustomEvent("rich-text-state", {detail: {undo, redo}}));
    }
}

customElements.define("rattle-rich-text", RichText);

// Call after mount/hydration for slots upgraded before the app could listen.
export function startRichText(root) {
    for (const editor of root.querySelectorAll("rattle-rich-text")) editor.start();
}

// Use as the app's emit callback (or with ui-ready/onReady for isolated apps).
export function richTextOutput(root, name, detail) {
    if (name === "rich-text-patch") {
        root.querySelector("#" + CSS.escape(detail.id))?.write(detail);
    }
}
