// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0
//
// live.js with no browser and no server: a fake WebSocket, fake timers and a
// fake page, so that "a retry is waiting", a restored input and a queued event
// are facts the test can see and run, not seconds of real waiting.
//
// Run: node stack/ui-live/test_live.mjs
import assert from "node:assert/strict";
import {copyFileSync, mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import test, {after} from "node:test";
import {fileURLToPath, pathToFileURL} from "node:url";

// live.js imports ui.js beside it, as the page serves it. Here the two are
// copied into a scratch folder, with a ui.js that records syncField and
// builds the view a test names: the tests of events send empty frames.
const folder = mkdtempSync(join(tmpdir(), "ui-live-client-"));
const here = fileURLToPath(new URL(".", import.meta.url));
const realUiUrl = pathToFileURL(join(here, "../ui-web/src/ui.js")).href;
copyFileSync(join(here, "src/live.js"), join(folder, "live.js"));
writeFileSync(join(folder, "ui.js"),
    `export {encodeEvent} from ${JSON.stringify(realUiUrl)};\n` +
    "export const apply = (host, change, pending) => { (globalThis.__applied ??= []).push(pending); };\n" +
    "export const build = () => globalThis.__built;\n" +
    "export const childSpace = () => {};\n" +
    "export const inputValue = (field) => field?.value ?? \"\";\n" +
    "export const syncField = (field) => { (globalThis.__synced ??= []).push(field); };\n");
const {encodeEvent} = await import(realUiUrl);
const realTimers = {set: globalThis.setTimeout, clear: globalThis.clearTimeout};
const realNode = globalThis.Node, realElement = globalThis.Element;
// The browser's own functions, which a fake node answers itself, or its `real` if it has fields called like them.
const own = (node) => node.real ?? node;
globalThis.Node = {ELEMENT_NODE: 1, prototype: Object.defineProperties({}, Object.fromEntries(
    ["parentNode", "parentElement", "childNodes", "nodeType"].map((name) => [name, {get() { return own(this)[name]; }}])))};
globalThis.Element = {prototype: Object.fromEntries(["getAttribute", "hasAttribute", "closest"].map((name) =>
    [name, function (...of) { return own(this)[name](...of); }]))};
after(() => {
    globalThis.setTimeout = realTimers.set;
    globalThis.clearTimeout = realTimers.clear;
    if (realNode === undefined) delete globalThis.Node;
    else globalThis.Node = realNode;
    if (realElement === undefined) delete globalThis.Element;
    else globalThis.Element = realElement;
    rmSync(folder, {recursive: true, force: true});
});

class FakeSocket {
    static instances = [];
    static OPEN = 1;
    constructor(url) {
        this.url = url;
        this.readyState = FakeSocket.OPEN;
        this.sent = [];
        FakeSocket.instances.push(this);
    }
    send(data) { this.sent.push(data); }
    close() {
        this.readyState = 3;
        this.onclose?.();
    }
}
globalThis.WebSocket = FakeSocket;

let timers;
function reset() {
    FakeSocket.instances = [];
    timers = new Map();
    globalThis.__synced = [];
    globalThis.__applied = [];
    let next = 1;
    globalThis.setTimeout = (fn, ms) => { const id = next++; timers.set(id, {fn, ms}); return id; };
    globalThis.clearTimeout = (id) => { timers.delete(id); };
}
function runTimers() {
    const pending = [...timers.values()];
    timers.clear();
    for (const {fn} of pending) fn();
}
// The reconnect tests below only listen on the host: they send no event.
const host = {addEventListener() {}, removeEventListener() {}};

const {connect} = await import(pathToFileURL(join(folder, "live.js")).href);
const url = "ws://example.org/live";

test("a dropped connection opens another one", () => {
    reset();
    connect(host, url, {retry: 250});
    assert.equal(FakeSocket.instances.length, 1);
    FakeSocket.instances[0].onclose();
    assert.equal(timers.size, 1, "the retry is waiting");
    assert.equal([...timers.values()][0].ms, 250, "the retry waits the delay that was asked for");
    runTimers();
    assert.equal(FakeSocket.instances.length, 2, "the retry opened a connection");
});

test("stop() before the retry runs cancels it", () => {
    reset();
    const stop = connect(host, url, {retry: 1000});
    FakeSocket.instances[0].onclose();
    stop();
    assert.equal(timers.size, 0, "stop() left a retry waiting");
    runTimers();
    assert.equal(FakeSocket.instances.length, 1, "a stopped connection opened another one");
});

test("a retry whose timer already fired opens nothing after stop()", () => {
    reset();
    const stop = connect(host, url, {retry: 1000});
    FakeSocket.instances[0].onclose();
    const queued = [...timers.values()][0].fn;
    stop();
    queued();  // the timer fired just before stop() ran, and clearTimeout cannot take it back
    assert.equal(FakeSocket.instances.length, 1, "a stopped connection opened another one");
});

test("stop() twice is fine, and the closed socket schedules nothing", () => {
    reset();
    const stop = connect(host, url, {retry: 1000});
    stop();
    stop();
    assert.equal(timers.size, 0);
});

test("a connection made after stop() reconnects on its own", () => {
    reset();
    connect(host, url, {retry: 1000})();
    connect(host, url, {retry: 1000});
    assert.equal(FakeSocket.instances.length, 2);
    FakeSocket.instances[1].onclose();
    runTimers();
    assert.equal(FakeSocket.instances.length, 3, "the second connection stopped reconnecting");
});

// The first connection, once the server's first frame came: no event is sent before it.
function greeted() {
    const socket = FakeSocket.instances[0];
    socket.onmessage({data: JSON.stringify({seq: 0, patches: []})});
    return socket;
}

function eventHost() {
    const attrs = new Set(["data-on-input", "data-on-keydown"]);
    const listeners = new Map();
    const field = {
        nodeType: 1,
        parentNode: null,
        hasAttribute: (name) => attrs.has(name),
    };
    const host = {
        nodeType: 1,
        childNodes: [field],
        ownerDocument: {},
        addEventListener(type, fn) { listeners.set(type, fn); },
        removeEventListener(type, fn) { if (listeners.get(type) === fn) listeners.delete(type); },
        contains: (node) => node === field,
        send(event) {
            const listener = listeners.get(event.type);
            assert.ok(listener, `no listener for ${event.type}`);
            listener({target: field, ...event});
        },
    };
    field.parentNode = host;
    return {host, field};
}

test("a queued keydown on the edited field does not defer restoring its refused value", () => {
    reset();
    const {host, field} = eventHost();
    const stop = connect(host, url, {retry: 1000});
    const socket = greeted();
    host.send({type: "input"});
    host.send({type: "keydown", key: "Enter"});
    assert.equal(socket.sent.length, 1, "only the input is in flight");
    socket.onmessage({data: JSON.stringify({seq: 0, patches: []})});
    assert.deepEqual(globalThis.__synced, [field], "a keydown is not a newer edit of the field");
    socket.onmessage({data: JSON.stringify({seq: 0, patches: []})});
    assert.deepEqual(globalThis.__synced, [field], "the keydown answer restores nothing twice");
    stop();
});

test("a newer queued input on the same field still defers restoring it", () => {
    reset();
    const {host, field} = eventHost();
    const stop = connect(host, url, {retry: 1000});
    const socket = greeted();
    host.send({type: "input"});
    host.send({type: "input"});
    assert.equal(socket.sent.length, 1, "the next input waits for the answer");
    socket.onmessage({data: JSON.stringify({seq: 0, patches: []})});
    assert.deepEqual(globalThis.__synced, [], "the newer input keeps its draft");
    socket.onmessage({data: JSON.stringify({seq: 0, patches: []})});
    assert.deepEqual(globalThis.__synced, [field], "the last input's answer restores the server's view");
    stop();
});

test("a draft isn't sent if a patch made another field of its field", () => {
    for (const rebound of [true, false]) {
        reset();
        const {host, field} = eventHost();
        const stop = connect(host, url, {retry: 1000});
        const socket = FakeSocket.instances[0];
        socket.onmessage({data: JSON.stringify({seq: 0, patches: []})});  // the first frame
        host.send({type: "input"});
        host.send({type: "input"});  // waits for the answer, and so does the key
        host.send({type: "keydown", key: "Enter"});
        // What `apply` does with the draft of a field that is another record's now.
        if (rebound) globalThis.__applied = {push: pending => pending.delete(field)};
        const answer = {data: JSON.stringify({seq: 0, patches: [["attrs", [], {}]]})};
        socket.onmessage(answer);
        socket.onmessage(answer);
        const kinds = socket.sent.slice(1).map(bytes => new DataView(bytes.buffer).getUint32(4, true));
        assert.deepEqual(kinds, rebound ? [3] : [1, 3], "the kinds of the events sent after the first");
        stop();
    }
});

test("closing because the session moved stops reconnecting and cleans up", () => {
    reset();
    const {host: h} = eventHost();
    connect(h, url, {retry: 250});
    assert.equal(FakeSocket.instances.length, 1);
    const socket = FakeSocket.instances[0];
    socket.onmessage({data: JSON.stringify({seq: 0, patches: []})});  // the first frame
    // Queue a pending event while one is in flight, then take over the session.
    h.send({type: "input"});
    h.send({type: "input"});
    assert.equal(socket.sent.length, 1);
    socket.onclose({code: 1000, reason: "the session moved"});
    assert.equal(timers.size, 0, "a moved session scheduled a retry");
    runTimers();
    assert.equal(FakeSocket.instances.length, 1, "a moved session opened another socket");
    assert.throws(() => h.send({type: "input"}), /no listener/, "a moved session left listeners attached");

    // Ordinary closes and panic closes still reconnect.
    for (const event of [{code: 1000, reason: "bye"}, {code: 1006, reason: "the session moved"}, {code: 1011, reason: "the session ended"}]) {
        reset();
        connect(host, url, {retry: 250});
        FakeSocket.instances[0].onclose(event);
        assert.equal(timers.size, 1, `close ${JSON.stringify(event)} stopped reconnecting`);
    }
});

test("the patches of an answer leave a draft that is still queued alone", () => {
    reset();
    const {host, field} = eventHost();
    const stop = connect(host, url, {retry: 1000});
    const socket = greeted();
    host.send({type: "input"});
    host.send({type: "input"});  // a newer draft of the same field, still waiting to be sent
    socket.onmessage({data: JSON.stringify({seq: 0, patches: [["attrs", [], {}]]})});
    const [pending] = globalThis.__applied;
    assert.ok(pending instanceof Set && pending.has(field),
        "the answer's patches were applied as if no draft was waiting");
    stop();
});

// An element whose handler is `on`.
const within = on => ({closest: () => ({getAttribute: () => on})});

// A page of one form with one field, `name`, and what a new view of it is. An edit of the field is `on` in the app,
// and the id of its form is `formId`.
function form(name, value = "", type = "text") {
    const field = {nodeType: 1, localName: "input", type, id: "", name, value, checked: false, childNodes: [],
        parentElement: within("page"),
        on: name, formId: "", form: {getAttribute: () => field.formId},
        closest: () => field.hasAttribute("data-on-input") ? field : null, getAttribute: () => field.on,
        hasAttribute: (attribute) => ["data-on-input", "data-on-click"].includes(attribute)};
    const root = {nodeType: 1, childNodes: [field], hasAttribute: () => false};
    field.parentNode = root;
    return {root, field};
}

// A page that shows `form("name")`, connected, with an edit of its field in flight.
function editing(kind) {
    reset();
    const listeners = new Map();
    const page = {
        nodeType: 1,
        // The page is in a shadow tree: for the document, the element that holds the tree has the focus.
        ownerDocument: {activeElement: {}},
        getRootNode: () => ({activeElement: globalThis.__active ?? null}),
        addEventListener: (type, listener) => listeners.set(type, listener),
        removeEventListener() {},
        contains: (node) => node?.parentNode?.parentNode === page,
        get firstChild() { return page.childNodes[0]; },
        querySelectorAll: () => page.childNodes[0].childNodes,
        replaceChildren(root) {
            for (const old of page.childNodes ?? []) old.parentNode = null;
            page.childNodes = [root];
            root.parentNode = page;
        },
    };
    const show = (view, frame) => {
        globalThis.__built = view.root;
        FakeSocket.instances.at(-1).onmessage({data: JSON.stringify({tree: {}, ...frame})});
        return view.field;
    };
    const stop = connect(page, url);
    const field = show(form("name", "", kind), {session: "a", seq: 4});
    const input = (target) => listeners.get("input")({type: "input", target});
    const type = (text) => {
        field.value = text;
        input(field);
    };
    const click = () => listeners.get("click")({type: "click", target: field});
    type("A");
    assert.deepEqual(typed(), ["A"], "the edit is in flight");
    return {show, type, input, click, stop, field};
}
// The texts that went over the newest connection (after the hello, and 12 bytes and one step of path).
const typed = () => FakeSocket.instances.at(-1).sent.filter((it) => typeof it !== "string")
    .map((bytes) => new TextDecoder().decode(bytes.subarray(16)));
function drop() {
    FakeSocket.instances.at(-1).close();
    runTimers();
}

test("what was typed while the connection was down is in the new view, and sent", () => {
    const {show, type, click, stop} = editing();
    drop();
    type("Ada");
    click();
    const field = show(form("name", "A"), {session: "a", seq: 5});
    assert.equal(field.value, "Ada");
    assert.deepEqual(typed(), ["Ada"], "the app ran the first edit, so only the second one is sent");
    FakeSocket.instances.at(-1).onmessage({data: JSON.stringify({seq: 6, patches: []})});
    assert.deepEqual(typed(), ["Ada"], "a click on the old view is not sent");
    stop();
});

test("an edit in flight when the connection dropped is sent again only if the app did not run it", () => {
    for (const [frame, sent] of [
        [{session: "a", seq: 4}, ["A"]],
        [{session: "a", seq: 5}, []],
        [{session: "b", seq: 0}, ["A"]],  // the old session is gone, and what it was told
        [{session: "b", seq: 5}, ["A"]],
    ]) {
        const {show, stop} = editing();
        drop();
        const field = show(form("name"), frame);
        assert.deepEqual(typed(), sent, JSON.stringify(frame));
        assert.equal(field.value, sent[0] ?? "", JSON.stringify(frame));
        globalThis.__synced = [];
        FakeSocket.instances.at(-1).onmessage({data: JSON.stringify({seq: 6, patches: []})});
        assert.deepEqual(globalThis.__synced, sent.map(() => field), "if it is refused then, the field shows it");
        stop();
    }
});

test("an edit that ends each connection is sent again once, and the next edit goes on", () => {
    for (const next of ["a", "b"]) {  // the session is kept, or its handler panicked
        const {show, input, stop} = editing();
        drop();
        show(form("name"), {session: next, seq: next === "a" ? 4 : 0});
        assert.deepEqual(typed(), ["A"]);
        drop();
        const field = show(form("name"), {session: next === "a" ? "a" : "c", seq: next === "a" ? 4 : 0});
        assert.deepEqual(typed(), [], "the edit closed two connections, and goes over no third");
        assert.equal(field.value, "");
        field.value = "Ada";
        input(field);
        assert.deepEqual(typed(), ["Ada"]);
        stop();
    }
});

test("of the edits of a field that is typed on while the connection is down, the last is sent", () => {
    const {show, type, stop} = editing();
    type("Ad");
    drop();
    type("Ada");
    show(form("name"), {session: "a", seq: 4});  // the app did not run the first edit
    assert.deepEqual(typed(), ["Ada"]);
    FakeSocket.instances.at(-1).onmessage({data: JSON.stringify({seq: 5, patches: []})});
    assert.deepEqual(typed(), ["Ada"], "nothing is left to send");
    stop();
});

test("of two fields that are edited in turn, the one edited last is sent last", () => {
    // As with the radios of a group: the app keeps the one it hears of last.
    const two = () => {
        const {root, field} = form("color", "red", "radio");
        const other = form("color", "green", "radio").field;
        other.parentNode = root;
        root.childNodes.push(other);
        return {root, field};
    };
    const {show, input, stop} = editing();
    drop();
    const red = show(two(), {session: "a", seq: 5}), green = red.parentNode.childNodes[1];
    drop();
    for (const chosen of [red, green, red]) input(chosen);
    show(two(), {session: "a", seq: 5});
    const last = () => new TextDecoder().decode(FakeSocket.instances.at(-1).sent.at(-1).subarray(16));
    assert.equal(last(), "green");
    FakeSocket.instances.at(-1).onmessage({data: JSON.stringify({seq: 6, patches: []})});
    assert.equal(last(), "red");
    stop();
});

test("a draft goes into no other row of a list", () => {
    // Rows that differ in their place alone: the second one is edited, and the list has another length then.
    const rows = (...values) => {
        const {root, field} = form("row", values[0]);
        for (const value of values.slice(1)) {
            const next = form("row", value).field;
            next.parentNode = root;
            root.childNodes.push(next);
        }
        for (const row of root.childNodes) row.formId = "f";
        return {root, field: root.childNodes[1] ?? field};
    };
    for (const [now, kept] of [[["one", "two", "three"], true], [["two", "three"], false], [["new", "one", "two", "three"], false]]) {
        const {show, input, stop} = editing();
        drop();
        const old = show(rows("one", "two", "three"), {session: "a", seq: 5});
        drop();
        old.value = "two, edited";
        input(old);
        const field = show(rows(...now), {session: "a", seq: 6});
        assert.equal(field.value, kept ? "two, edited" : now[1], now.join());
        assert.deepEqual(typed(), kept ? ["two, edited"] : [], now.join());
        stop();
    }
});

test("a form with fields called like the browser's own names holds up nothing", () => {
    // `form.getAttribute` is then the field of that name, which can't be called.
    const shadowed = (value) => {
        const view = form("name", value), {root, field} = view, names = ["getAttribute", "hasAttribute", "nodeType", "closest"];
        field.formId = "f";
        root.real = {nodeType: 1, hasAttribute: () => false, childNodes: root.childNodes, get parentNode() { return root.parentNode; }};
        field.form = {real: {getAttribute: () => "f"}};
        for (const name of names) root[name] = field.form[name] = {localName: "input", name};
        return view;
    };
    const {show, input, stop} = editing();
    drop();
    const old = show(shadowed("A"), {session: "a", seq: 5});
    drop();
    old.value = "Ada";
    input(old);
    const field = show(shadowed("A"), {session: "a", seq: 5});
    assert.equal(field.value, "Ada");
    assert.deepEqual(typed(), ["Ada"]);
    FakeSocket.instances.at(-1).onmessage({data: JSON.stringify({seq: 6, patches: []})});
    field.value = "Ada L";
    input(field);
    assert.deepEqual(typed(), ["Ada", "Ada L"], "the next edit is sent as well");
    stop();
});

test("a draft goes into no other field", () => {
    // What is at its place now has another tag, type, name, id or form, or is another one's in the app
    // (also by the name of what is around it), or no one's.
    for (const other of [{localName: "textarea"}, {type: "email"}, {name: "card"}, {id: "b"}, {formId: "b"}, {on: "b"},
        {parentElement: within("row:2")}, {hasAttribute: () => false}]) {
        const {show, type, stop} = editing();
        drop();
        type("Ada");
        const view = form("name", "1");
        Object.assign(view.field, other);
        show(view, {session: "a", seq: 5});
        assert.equal(view.field.value, "1", JSON.stringify(other));
        assert.deepEqual(typed(), [], JSON.stringify(other));
        stop();
    }
});

// A view with a field "A", marked with `mark`, and before it a field "1" for each of `before`.
function afterOthers(mark, ...before) {
    const {root, field} = form("title", "A");
    Object.assign(field, mark);
    for (const other of before) {
        const one = form("title", "1").field;
        Object.assign(one, other);
        one.parentNode = root;
        root.childNodes.unshift(one);
    }
    return {root, field};
}

test("a draft follows a field that can be told from others", () => {
    const card = {name: "card"};
    for (const [mark, before, then, kept] of [
        [{id: "a"}, [card], {id: "a"}, true],
        [{name: "", id: "a"}, [card], {name: "", id: "a"}, true],
        [{formId: "f"}, [card], {formId: "f"}, true],
        [{formId: "f"}, [{formId: "g"}], {formId: "f"}, true],  // two forms with a `title`
        [{}, [card], {}, false],  // a name alone: this can be the title of another row, which is open now
        [{name: ""}, [card], {name: ""}, false],
        [{name: "", formId: "f"}, [card], {name: "", formId: "f"}, false],
        [{formId: "f"}, [card], {formId: "f", on: "title:2"}, false],
        [{formId: "f"}, [{formId: "f"}], {formId: "f"}, false],  // there are two of them now
    ]) {
        const {show, input, stop} = editing();
        const what = JSON.stringify([mark, before, then]);
        drop();
        const old = show(afterOthers(mark), {session: "a", seq: 5});
        drop();
        old.value = "Ada";
        input(old);
        const field = show(afterOthers(then, ...before), {session: "a", seq: 5});
        assert.deepEqual(field.parentNode.childNodes.map(it => it.value), ["1", kept ? "Ada" : "A"], what);
        assert.deepEqual(typed(), kept ? ["Ada"] : [], what);
        stop();
    }
});

test("the radio that was chosen is chosen, also if the group has another order then", () => {
    const group = (...values) => {
        const {root, field} = form("color", values[0], "radio");
        const other = form("color", values[1], "radio").field;
        field.formId = other.formId = "f";
        other.parentNode = root;
        root.childNodes.push(other);
        return {root, field};
    };
    const {show, input, stop} = editing();
    drop();
    const red = show(group("red", "green"), {session: "a", seq: 5});
    drop();
    red.checked = true;
    input(red);
    const green = show(group("green", "red"), {session: "a", seq: 5});
    assert.deepEqual(green.parentNode.childNodes.map(it => it.checked), [false, true]);
    assert.deepEqual(typed(), ["red"]);
    stop();
});

test("an edit that the app ran and answered with the whole view is not sent again", () => {
    const {show, stop} = editing();
    const field = show(form("name", "a"), {seq: 5});  // no session: the connection is the same
    assert.equal(field.value, "a");
    assert.deepEqual(typed(), ["A"], "only the first time");
    stop();
});

test("the answer to an edit that is sent again can take the field of the next one", () => {
    const rows = () => {
        const {root, field} = form("a", "1"), next = form("b", "2").field;
        next.parentNode = root;
        root.childNodes.push(next);
        return {root, field};
    };
    // What the patches do with the field "b": nothing, make another record's of it, or build another node.
    for (const [patch, sent] of [[() => {}, ["one", "two", "end"]], [(pending, b) => pending.delete(b), ["one", "end"]],
        [(_, b) => { b.parentNode = null; }, ["one", "end"]]]) {
        const {show, input, stop} = editing();
        drop();
        const edit = (field, value) => {
            field.value = value;
            input(field);
        };
        const a = show(rows(), {session: "a", seq: 5});
        edit(a, "one");  // in flight
        edit(a.parentNode.childNodes[1], "two");
        drop();
        const again = show(rows(), {session: "a", seq: 5}), b = again.parentNode.childNodes[1];
        assert.deepEqual(typed(), ["one"], "the first is sent again, and the second waits");
        edit(again, "end");
        globalThis.__applied = {push: pending => patch(pending, b)};
        globalThis.__synced = [];
        const answer = seq => FakeSocket.instances.at(-1).onmessage({data: JSON.stringify({seq, patches: [[]]})});
        for (const i of sent.keys()) {
            assert.deepEqual(typed(), sent.slice(0, i + 1), "each answer lets the next one go");
            answer(6 + i);
        }
        assert.deepEqual(typed(), sent);
        assert.ok(globalThis.__synced.includes(again), "after the last answer the field shows what the app has");
        // All was answered: a further connection has nothing to send again.
        drop();
        show(rows(), {session: "a", seq: 8});
        assert.deepEqual(typed(), []);
        stop();
    }
});

test("edits of a field that a patch took out of the page hold up nothing", () => {
    const {show, type, input, stop, field: gone} = editing();
    type("Ad");
    type("Ada");
    globalThis.__applied = {push: () => { gone.parentNode = null; }};
    FakeSocket.instances.at(-1).onmessage({data: JSON.stringify({seq: 5, patches: [[]]})});
    drop();
    const field = show(form("name"), {session: "a", seq: 5});
    field.value = "Eve";
    input(field);
    assert.deepEqual(typed(), ["Eve"]);
    stop();
});

test("a draft in a field that has no caret keeps the focus", () => {
    // A number field has no selection, and a browser throws if one is set.
    const {show, type, stop, field: old} = editing("number");
    old.selectionStart = null;
    drop();
    type("12");
    let focused = 0;
    const view = form("name", "1", "number");
    view.field.focus = () => { focused += 1; };
    view.field.setSelectionRange = () => { throw new Error("no selection"); };
    globalThis.__active = old;
    show(view, {session: "a", seq: 5});
    globalThis.__active = null;
    assert.equal(focused, 1);
    assert.deepEqual(typed(), ["12"]);
    stop();
});

test("a draft keeps its selection, and the end that the next key moves", () => {
    const {show, type, stop, field: old} = editing();
    Object.assign(old, {selectionStart: 1, selectionEnd: 3, selectionDirection: "backward"});
    drop();
    type("Ada");
    const view = form("name"), selected = [];
    view.field.focus = () => {};
    view.field.setSelectionRange = (...range) => { selected.push(range); };
    globalThis.__active = old;
    show(view, {session: "a", seq: 5});
    globalThis.__active = null;
    assert.deepEqual(selected, [[1, 3, "backward"]]);
    stop();
});

test("a box keeps its state, and the name of a file is not put into its field", () => {
    for (const [kind, checked, value, sent] of [["checkbox", true, "", ["A"]], ["file", false, "", []]]) {
        const {show, stop, field: old} = editing(kind);
        old.checked = checked;
        drop();
        const field = show(form("name", "", kind), {session: "a", seq: 4});
        assert.equal(field.checked, checked, kind);
        assert.equal(field.value, value, kind);
        assert.deepEqual(typed(), sent, kind);
        stop();
    }
});

// Mirrors `ui_web::event` / `ui_web::read` / `typed.rt` decoding rules so every
// encoded frame kind is checked byte-for-byte against the Rust wire format.
function decodeHeader(bytes, hasSeq = false) {
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    let at = 0;
    const seq = hasSeq ? view.getUint32(at, true) : undefined;
    if (hasSeq) at += 4;
    const kind = view.getUint32(at, true);
    const second = view.getUint32(at + 4, true);
    at += 8;
    if (kind === 255) {
        return {seq, kind, call: second, payload: bytes.subarray(at)};
    }
    const path = [];
    for (let i = 0; i < second; i++, at += 4) path.push(view.getUint32(at, true));
    return {seq, kind, path, payload: bytes.subarray(at)};
}

function decodeTyped(payload) {
    const view = new DataView(payload.buffer, payload.byteOffset, payload.byteLength);
    const numCount = view.getUint32(0, true);
    const textCount = view.getUint32(4, true);
    const numbers = [];
    let at = 8;
    for (let i = 0; i < numCount; i++, at += 8) numbers.push(view.getFloat64(at, true));
    const decoder = new TextDecoder("utf-8", {fatal: true});
    const texts = [];
    for (let i = 0; i < textCount; i++) {
        const len = view.getUint32(at, true);
        at += 4;
        texts.push(decoder.decode(payload.subarray(at, at + len)));
        at += len;
    }
    assert.equal(at, payload.length, "typed payload had trailing bytes");
    return {numbers, texts};
}

test("live.js packs click, input, submit and keydown through ui.js encodeEvent", () => {
    reset();
    const attrs = new Set(["data-on-click", "data-on-input", "data-on-submit", "data-on-keydown"]);
    const listeners = new Map();
    const child = {nodeType: 1, parentNode: null, value: "one\n東京🦊", hasAttribute: (n) => attrs.has(n)};
    const root = {nodeType: 1, parentNode: null, childNodes: [child], hasAttribute: () => false};
    const host = {
        nodeType: 1,
        childNodes: [root],
        ownerDocument: {},
        addEventListener(type, fn) { listeners.set(type, fn); },
        removeEventListener(type, fn) { if (listeners.get(type) === fn) listeners.delete(type); },
        contains: () => false,
    };
    child.parentNode = root;
    root.parentNode = host;
    const stop = connect(host, url, {retry: 1000});
    const socket = FakeSocket.instances[0];
    socket.onmessage({data: JSON.stringify({seq: 0, patches: []})});  // the first frame
    const decoder = new TextDecoder("utf-8", {fatal: true});

    const cases = [
        {event: {type: "click", target: child, clientX: -1, clientY: 42}, seq: 0, kind: 0},
        {event: {type: "input", target: child}, seq: 1, kind: 1},
        {event: {type: "submit", target: child, preventDefault() { this.prevented = true; }}, seq: 2, kind: 2},
        {event: {type: "keydown", target: child, key: "Enter"}, seq: 3, kind: 3},
        {event: {type: "input", target: {nodeType: 1, parentNode: root, hasAttribute: (name) => name === "data-on-input"}}, seq: 4, kind: 1, emptyInput: true},
    ];
    for (const {event, seq, kind, emptyInput} of cases) {
        if (emptyInput) root.childNodes = [child, event.target];
        listeners.get(event.type)(event);
        const frame = socket.sent.at(-1);
        const decoded = decodeHeader(frame, true);
        assert.equal(decoded.seq, seq);
        assert.equal(decoded.kind, kind);
        assert.deepEqual(decoded.path, [emptyInput ? 1 : 0]);
        const view = new DataView(decoded.payload.buffer, decoded.payload.byteOffset, decoded.payload.byteLength);
        if (kind === 0) {
            assert.equal(decoded.payload.length, 8);
            assert.equal(view.getInt32(0, true), -1);
            assert.equal(view.getInt32(4, true), 42);
        } else if (kind === 1) {
            assert.equal(decoder.decode(decoded.payload), emptyInput ? "" : "one\n東京🦊");
        } else if (kind === 2) {
            assert.equal(decoded.payload.length, 0);
            assert.equal(event.prevented, true);
        } else {
            assert.equal(decoder.decode(decoded.payload), "Enter");
        }
        socket.onmessage({data: JSON.stringify({seq: seq + 1, patches: []})});
    }
    stop();
});

test("encodeEvent packs every frame kind matching the Rust reader format", () => {
    const decoder = new TextDecoder("utf-8", {fatal: true});
    const path = [2, 1];
    const originalPath = [...path];

    // DELIVERED names stay kind 0..3 even when made as CustomEvent.
    const spoofClick = decodeHeader(encodeEvent("click", path, new CustomEvent("click", {detail: {spoof: true}})));
    assert.equal(spoofClick.kind, 0);
    assert.deepEqual(spoofClick.path, [2, 1]);
    assert.equal(spoofClick.payload.length, 8);
    assert.deepEqual(path, originalPath, "encodeEvent does not mutate caller path");

    // CUSTOM (kind 4): name length + UTF-8 name + JSON detail.
    const custom = decodeHeader(encodeEvent("dial-change", [7, 1], new CustomEvent("dial-change", {detail: {value: 9}})));
    assert.equal(custom.kind, 4);
    assert.deepEqual(custom.path, [7, 1]);
    const nameLen = new DataView(custom.payload.buffer, custom.payload.byteOffset, 4).getUint32(0, true);
    assert.equal(decoder.decode(custom.payload.subarray(4, 4 + nameLen)), "dial-change");
    assert.equal(decoder.decode(custom.payload.subarray(4 + nameLen)), '{"value":9}');

    // ANSWER (kind 255): call number replaces path length.
    const answer = decodeHeader(encodeEvent("answer", [], {detail: {result: 42}}, {call: 17}));
    assert.equal(answer.kind, 255);
    assert.equal(answer.call, 17);
    assert.equal(decoder.decode(answer.payload), '{"result":42}');

    // Typed events (kind >= 5), in the exact order of `ui_state::events::names()`
    // and matching `typed.rt` (`at = kind - 5`, then `at - 3` skips click/input/submit).
    const file = {size: 7, lastModified: 5, name: "a.txt", type: "text/csv"};
    const finger = {identifier: 4, clientX: 1, clientY: 2, radiusX: 3, radiusY: 5, force: 0.5};
    const transfer = {effectAllowed: "copyLink", files: [file], types: ["Files", "text/plain"], getData: (k) => k === "text/plain" ? "hi" : ""};
    const typedCases = [
        ["pointerdown", 5 + 3, {shiftKey: true, pointerId: 9, isPrimary: true, clientX: 1, clientY: 2, buttons: 1, pressure: 0.5, width: 3, height: 4, pointerType: "pen"}, {},
            [1, 9, 1, 1, 2, 1, 0.5, 3, 4], ["pen"]],
        ["dblclick", 5 + 13, {clientX: 1, clientY: 2, button: 2, buttons: 2}, {},
            [0, 1, 2, 2, 2], []],
        ["touchstart", 5 + 23, {ctrlKey: true, touches: [], changedTouches: [finger]}, {},
            [2, 0, 4, 1, 2, 3, 5, 0.5], []],
        ["wheel", 5 + 27, {ctrlKey: true, deltaX: 1, deltaY: -2.5, deltaZ: 0, deltaMode: 1, clientX: 3, clientY: 4}, {},
            [2, 1, -2.5, 0, 1, 3, 4], []],
        ["keyup", 5 + 29, {altKey: true, repeat: true, isComposing: false, key: "É", code: "KeyE"}, {},
            [4, 1, 0], ["É", "KeyE"]],
        ["focus", 5 + 30, {}, {}, [], []],
        ["paste", 5 + 36, {clipboardData: {types: ["text/plain"], getData: () => "hi"}}, {}, [], ["hi"]],
        ["drop", 5 + 43, {clientX: 1, clientY: 2, dataTransfer: transfer}, {},
            [0, 1, 2, 5, 1, 7, 5], ["a.txt", "text/csv", "text/plain", "hi"]],
        ["play", 5 + 44, {}, {currentTime: 1.5, duration: Infinity, volume: 0.5, playbackRate: 2, muted: true, paused: false, ended: false},
            [1.5, Infinity, 0.5, 2, 1, 0, 0], []],
        ["animationstart", 5 + 66, {elapsedTime: 0.5, animationName: "spin", pseudoElement: "::before"}, {},
            [0.5], ["spin", "::before"]],
        ["transitionrun", 5 + 70, {elapsedTime: 0.25, propertyName: "opacity", pseudoElement: ""}, {},
            [0.25], ["opacity", ""]],
        ["scroll", 5 + 74, {}, {scrollTop: 12, scrollLeft: 3}, [12, 3], []],
        ["selectstart", 5 + 76, {}, {selectionStart: 1, selectionEnd: 4, value: "hé🦊llo"}, [1, 3], ["é🦊"]],
        ["change", 5 + 79, {}, {value: "ok", files: [file], hasAttribute: () => false}, [1, 7, 5], ["ok", "a.txt", "text/csv"]],
        ["#contact", 1 << 16, {numbers: [2, -3, 9, 1.5, -2.5, 0.75]}, {}, [2, -3, 9, 1.5, -2.5, 0.75], []],
        ["#tick", 1 << 17, {}, {}, [], []],
    ];
    for (const [type, expectedKind, event, target, numbers, texts] of typedCases) {
        const frame = decodeHeader(encodeEvent(type, type === "#tick" ? [] : [0], {type, ...event}, {target}));
        assert.equal(frame.kind, expectedKind, `kind mismatch for ${type}`);
        const decoded = decodeTyped(frame.payload);
        assert.deepEqual(decoded.numbers, numbers, `numbers mismatch for ${type}`);
        assert.deepEqual(decoded.texts, texts, `texts mismatch for ${type}`);
    }
});
