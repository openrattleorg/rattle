// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0
//
// The browser side of ui-live: one WebSocket, the server's frames applied
// with ui-web's own `apply`, and events sent back. No wasm, no app code.
// After a dropped connection it opens a new one with its session and gets
// the whole view again. What was typed since, or was on its way and did not
// reach the app, goes into the same fields of the new view and is sent; any
// other event is dropped. One event is in flight at a time: the next one's
// path is found in the tree the answer left, so it names the same element
// on the server. An input sends what ui-web's own would (a Form's checkbox
// its state), and after its answer the field shows the server's view, as
// in ui-web, unless a newer edit of it is still to be sent.
import {apply, build, childSpace, encodeEvent, inputValue, syncField} from "./ui.js";

const KINDS = ["click", "input", "submit", "keydown"];

// A form has its fields under their names, before what every element has: for one called `getAttribute` or
// `parentNode`, `form.parentNode` is that field. So what may be a form is asked by the browser's own functions.
const getter = (kind, name) => Object.getOwnPropertyDescriptor(kind.prototype, name).get;
const parentNode = getter(Node, "parentNode"), childNodes = getter(Node, "childNodes"), nodeType = getter(Node, "nodeType");
const parentElement = getter(Node, "parentElement");
const {getAttribute, hasAttribute, closest} = Element.prototype;

// What tells one field from another.
const formId = field => field.form ? getAttribute.call(field.form, "id") ?? "" : "";
const mark = field => JSON.stringify([field.localName, field.type, field.name, field.id, formId(field),
    field.type === "radio" ? field.value : ""]);
// The names that an edit of `field` has in the app. It bubbles, and an outer one may be the one that tells the row.
function handlers(field) {
    const names = [], by = "[data-on-input]";
    for (let node = field; node; node = parentElement.call(node)) {
        node = closest.call(node, by);
        if (!node) break;
        names.push(getAttribute.call(node, "data-on-input"));
    }
    return JSON.stringify(names);
}

export function connect(host, url, {retry = 1000} = {}) {
    let session = null;
    let seq = 0;
    let socket = null;
    let waiting = false;
    let stopped = false;
    let timer = null;
    let edited = null;
    const queue = [];
    const encoder = new TextEncoder();

    function open() {
        timer = null;
        if (stopped) return;
        // Until the first frame there is no view that an event could be sent against.
        waiting = true;
        socket = new WebSocket(url);
        socket.binaryType = "arraybuffer";
        socket.onopen = () => socket.send(JSON.stringify(session ? {session} : {}));
        socket.onmessage = message => receive(JSON.parse(message.data));
        socket.onclose = event => {
            waiting = false;
            if (event && event.code === 1000 && event.reason === "the session moved") {
                stopped = true;
                clearTimeout(timer);
                timer = null;
                queue.length = 0;
                edited = null;
                for (const type of KINDS) host.removeEventListener(type, handle);
            }
            if (!stopped) timer = setTimeout(open, retry);
        };
    }

    function receive(frame) {
        // The app counts the events it ran, so the count says if the edit in flight was one.
        const ran = frame.seq !== seq && (!frame.session || frame.session === session);
        if (frame.session) session = frame.session;
        seq = frame.seq;
        // One that it didn't run is sent again, but once: if the server closes the connection because of
        // it (it is too long, or its handler panics), a further try would close the next one too, without end.
        if (frame.tree !== undefined && edited && !ran && !edited.again) queue.unshift({...edited, again: true});
        // A field with an edit still to be sent keeps its draft: the answer's view of it is
        // older than what the user has typed since.
        const pending = new Set(queue.filter(queued => queued.type === "input").map(queued => queued.target));
        if (frame.tree !== undefined) replace(frame.tree);
        else for (const change of frame.patches) apply(host, change, pending);
        // A refused edit can leave the model unchanged with no patches, so restore
        // the field unless a newer input for it is still waiting to be sent.
        if (edited && host.contains(edited.target) && !pending.has(edited.target)) syncField(edited.target);
        edited = null;
        waiting = false;
        if (frame.patches) {
            // `apply` took a field out of `pending` if a patch made another field of it, as for another record
            // of a list. The edit was for the old one, so it isn't sent.
            const kept = queue.filter(({type, target}) => type !== "input" || pending.has(target));
            queue.splice(0, queue.length, ...kept);
        }
        next();
    }

    // The fields of the page with the mark `of`.
    function marked(tag, of) {
        return Array.from(host.querySelectorAll(tag)).filter(field => mark(field) === of);
    }

    // Shows `tree`, with the drafts that are still to be sent in the same fields as before: those with the
    // same mark and the same handlers. A field is found wherever it is if it has an id of its own, or a name of
    // its own in a form with an id, and any other by its place. (A name alone doesn't say which record the
    // field is for.) The rows of a list can have one mark, so a draft is dropped if there are more or fewer
    // such fields now: its row may have moved.
    function replace(tree) {
        // Of the edits of one field the last says it all.
        const drafts = new Map();
        for (const queued of queue.splice(0)) {
            const {type, target} = queued;
            const steps = type === "input" && target.type !== "file" && path(target, "input");
            if (!steps) continue;
            // It goes to the end: of the radios of a group, the one chosen last has to be sent last.
            drafts.delete(target);
            const of = mark(target);
            drafts.set(target, {
                queued, steps, of, event: handlers(target), count: marked(target.localName, of).length,
                own: target.id || (target.name && formId(target)),
            });
        }
        const focused = host.getRootNode().activeElement;
        host.replaceChildren(build(host.ownerDocument, tree, childSpace(host)));
        for (const [old, {queued, steps, own, of, event, count}] of drafts) {
            const now = marked(old.localName, of);
            if (now.length !== count) continue;
            const target = own && count === 1 ? now[0]
                : steps.reduce((node, step) => node && childNodes.call(node)[step], host.firstChild);
            if (!now.includes(target) || handlers(target) !== event) continue;
            if (old.type === "checkbox" || old.type === "radio") target.checked = old.checked;
            else target.value = old.value;
            if (old === focused) {
                target.focus();
                if (old.selectionStart != null) target.setSelectionRange(old.selectionStart, old.selectionEnd, old.selectionDirection);
            }
            queue.push({...queued, target});
        }
    }

    // The child indices from the app's root to `target`, or null if it has
    // left the tree or nothing on its way up listens for `type`.
    function path(target, type) {
        const steps = [];
        let handled = false;
        for (let node = target, parent; node !== host; node = parent) {
            // A node that a patch took out of the page has no parent.
            parent = node && parentNode.call(node);
            if (!parent || nodeType.call(node) !== Node.ELEMENT_NODE) return null;
            handled ||= hasAttribute.call(node, "data-on-" + type);
            if (parent !== host) steps.push(Array.prototype.indexOf.call(childNodes.call(parent), node));
        }
        return handled ? steps.reverse() : null;
    }

    function next() {
        if (waiting || !queue.length || socket?.readyState !== WebSocket.OPEN) return;
        const event = queue.shift();
        const {type, target, text, x, y} = event;
        const steps = path(target, type);
        if (!steps) return next();
        // seq followed by the event frame `ui_web::event` reads, all little-endian.
        socket.send(encodeEvent(type, steps, {clientX: x, clientY: y, key: text}, {encoder, draft: text ?? "", seq}));
        edited = type === "input" ? event : null;
        waiting = true;
    }

    function handle(event) {
        if (!path(event.target, event.type)) return;
        // The server's answer comes too late to cancel the event, so a
        // handled submit never leaves the page.
        if (event.type === "submit") event.preventDefault();
        const text = event.type === "input" ? inputValue(event.target) : event.type === "keydown" ? event.key : "";
        queue.push({type: event.type, target: event.target, text, x: event.clientX | 0, y: event.clientY | 0});
        next();
    }

    for (const type of KINDS) host.addEventListener(type, handle);
    open();
    return function stop() {
        stopped = true;
        clearTimeout(timer);
        timer = null;
        for (const type of KINDS) host.removeEventListener(type, handle);
        socket.close();
    };
}
