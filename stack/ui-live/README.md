# ui-live

A server-driven page ([#343](https://github.com/openrattleorg/rattle/issues/343)). The [`ui-state`](../ui-state/README.md) app runs on the server, one session per browser, and drives the page over a WebSocket. The browser gets `live.js`, a small client that applies the server's patches with [`ui-web`](../ui-web/README.md)'s own `apply` and sends events back. It needs no wasm bundle, and the app's code and data never leave the server.

```rust
fn js(source: &'static str) -> Handler {
    Box::new(move |_: &Call| Response::text(200, source).header("Content-Type", "text/javascript").expect("a valid field"))
}

let live = Arc::new(ui_live::Live::<Counter>::new(|| 0));
let router = Router::new()
    .route("GET", "/live", live.handler())
    .route("GET", "/live.js", js(ui_live::CLIENT))
    .route("GET", "/ui.js", js(ui_live::UI));
```

```html
<div id="app"></div>
<script type="module">
  import {connect} from "/live.js";
  connect(document.getElementById("app"), `ws://${location.host}/live`);
</script>
```

| What it keeps | Why |
|---|---|
| After each frame, the browser shows the server's view | Patches are applied only to the tree they were made from |
| A dropped socket reconnects with its session and gets the state it left, and the whole view | Nothing is lost when a phone changes network |
| What the visitor typed while the socket was down, or just before, is put into the same field of the new view and sent. An edit that the app already ran is not sent twice, as long as its session is kept: a new session starts afresh, so there it is sent again. One that is lost on two connections is dropped. So is what was typed in a list if it has more or fewer rows by then, unless the field has an id of its own, or a name of its own in a form that has an id (a `Form` has one). A field that calls another handler now, or is inside an element that does, is another field. **Make the ids, names and handlers of a list from the record, not from its index:** a field that has the same ones as before counts as the same field, also if it shows another record | A form on a bad network keeps what was typed, and it goes into no other row if the rows can be told apart |
| An event sent against an older view gets the whole tree, and does not run | Its path could name another element by now |
| An unknown or expired session gets a new one; ids are 128 random bits | Nobody can guess their way into another browser's session |
| A second connection to a session takes it over; the first is closed | One tab drives a session at a time |
| A handler that panics ends only its own session | Its state may be half changed |
| The app's code (a start, a handler, a view) runs with only its own session locked | A slow event holds up nobody else |
| A page of another site cannot open the socket (`Origin` must match `Host`) | Its page cannot drive a session in a visitor's browser |
| A dropped session is kept for `KEEP` (5 minutes), and at most `MAX_SESSIONS` are kept | Memory stays bounded |
| When `MAX_SESSIONS` are kept, a new one takes the place of the one longest without its connection, and is refused only when all are connected | Connecting and dropping again and again locks nobody out |

The events delivered are those `ui-web` delivers: click, input, submit and keydown. Any other is dropped. Whoever holds a session can send each of these for each element with a listener, whatever the page shows: `disabled`, `hidden` or a `maxlength` is no check. So a handler looks itself whether this visitor may do this now, as it would for a request. An input sends what `ui-web`'s would: a form field's checkbox its checked state, as `"true"` or `"false"`, and any other field its value. After an input's answer the field shows the server's view, so an edit the app refused is undone, unless a newer edit of the same field is still to be sent. That newer edit is dropped if the answer made another field of its field, with another name, id or handler, as for another record of a list. A handled submit never leaves the page, because the server's answer comes too late to cancel it. The socket is plain `ws://` until the server has TLS: put a proxy that ends TLS in front of it.

```sh
stack/test.sh ui-live
node stack/ui-live/test_live.mjs
python3 -B stack/ui-live/test.py
```

The first command builds the crates and runs their tests: a counter over a real socket, dropped and reconnected. The second runs `live.js` under node with a fake connection, fake timers and a fake page: a dropped connection reconnects, `stop()` cancels a retry that waits or that already fired, a refused input restores the server view unless a newer input is waiting, a queued keydown does not hold that restoration back, an answer's patches are applied knowing which fields have a draft still to be sent, and what was typed while the connection was down goes into the same field and is sent once. Both `tools/check.py` and the stack job in CI run this test. The third runs `live.js` in headless Chrome (set `CHROME` if needed) against a real server, [examples/form.rt](examples/form.rt): its checkboxes reach the server as checked or not, a refused edit goes back to the server's view, and drafts typed while an event is in flight or the connection is down are kept. CI does not run the browser test yet.
