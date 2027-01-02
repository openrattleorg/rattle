# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Split an app into two Wasm chunks and load the second only on first use."""

from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import queue
import shutil
import subprocess
import sys
import tempfile
import threading

from build import HERE, build
from test import browser

sys.path.insert(0, str(HERE.parent))
from chrome import stop  # noqa: E402

MARKER = b"Settings chunk 5e1d"

PAGE = """<!doctype html><meta charset="utf-8"><main></main>
<script type="module">
import {mount} from "./ui.js";
import "./lazy.js";
async function requests() {
    return Number(await (await fetch("count?" + Math.random())).text());
}
async function ready(host) {
    const lazy = host.querySelector("ui-lazy");
    if (!lazy) throw new Error("no ui-lazy after navigating");
    if (!lazy.shadowRoot.firstElementChild) {
        await new Promise(done => lazy.addEventListener("ui-ready", done, {once: true}));
    }
    return lazy;
}
try {
    const host = document.querySelector("main");
    const shell = await WebAssembly.instantiateStreaming(fetch("shell.wasm"));
    mount(host, shell.instance.exports);
    await new Promise(done => setTimeout(done, 50));
    if (await requests() !== 0) throw new Error("settings.wasm loaded before the route showed");
    host.querySelector("#settings").click();
    let lazy = await ready(host);
    if (!lazy.shadowRoot.textContent.includes("Settings chunk 5e1d")) throw new Error("chunk did not render");
    // The chunk is a live app: its own handler runs in its shadow root.
    lazy.shadowRoot.querySelector("button").click();
    if (lazy.shadowRoot.querySelector("button").textContent !== "Dark") throw new Error("chunk did not update");
    host.querySelector("#home").click();
    await new Promise(done => setTimeout(done, 0));
    if (host.querySelector("ui-lazy")) throw new Error("route left the chunk behind");
    host.querySelector("#settings").click();
    lazy = await ready(host);
    // A fresh instance: the state starts over, but nothing is fetched again.
    if (lazy.shadowRoot.querySelector("button").textContent !== "Light") throw new Error("chunk kept old state");
    if (await requests() !== 1) throw new Error("settings.wasm fetched " + await requests() + " times");
    // Plain HTML can write any src: all but a relative .wasm path is refused.
    const bad = [location.origin + "/settings.wasm", "//" + location.host + "/settings.wasm",
        "data:application/wasm;base64,AGFzbQEAAAA=", "x/../settings.wasm", "settings.wasm?x", ""];
    const refused = [];
    for (const src of bad) {
        const element = document.createElement("ui-lazy");
        element.setAttribute("src", src);
        // The element catches its own error and tells it with an event.
        const answer = new Promise(done => {
            element.addEventListener("ui-error", event => done(event.detail.message), {once: true});
            element.addEventListener("ui-ready", () => done("loaded " + src), {once: true});
            setTimeout(() => done("no answer for " + src), 5000);
        });
        document.body.append(element);
        refused.push(await answer);
    }
    const kept = refused.filter(message => message.endsWith("not a relative path to a .wasm file"));
    if (kept.length !== bad.length) throw new Error("accepted a source: " + kept.length + " refused, " + refused);
    await fetch("result", {method: "POST", body: "passed"});
} catch (error) {
    await fetch("result", {method: "POST", body: error.stack});
}
</script>"""


class Counting(SimpleHTTPRequestHandler):
    chunks = 0
    results = queue.Queue()

    def do_GET(self):
        if self.path.startswith("/count?"):
            body = str(Counting.chunks).encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/plain")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        if self.path == "/settings.wasm":
            Counting.chunks += 1
        super().do_GET()

    def end_headers(self):
        # Without this, the browser's own cache can answer the second visit, and the count is 1 whatever lazy.js keeps.
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def do_POST(self):
        Counting.results.put(self.rfile.read(int(self.headers["Content-Length"])).decode())
        self.send_response(204)
        self.end_headers()

    def log_message(self, *_):
        pass


def run(directory):
    site = directory / "site"
    site.mkdir()
    build(HERE / "examples/shell.rt", site / "shell.wasm")
    build(HERE / "examples/settings.rt", site / "settings.wasm")
    shell, settings = (site / "shell.wasm").read_bytes(), (site / "settings.wasm").read_bytes()
    if MARKER in shell or MARKER not in settings:
        raise SystemExit("the settings code must be in settings.wasm and not in shell.wasm")
    for wasm in (shell, settings):
        if os.fsencode(HERE.parent) in wasm:
            raise SystemExit("a chunk includes the local checkout path")
    shutil.copyfile(HERE / "src/ui.js", site / "ui.js")
    for name in ("element.js", "lazy.js"):
        shutil.copyfile(HERE / name, site / name)
    (site / "index.html").write_text(PAGE, encoding="utf-8")
    handler = partial(Counting, directory=str(site))
    handler.extensions_map = {**SimpleHTTPRequestHandler.extensions_map, ".wasm": "application/wasm",
                              ".js": "text/javascript"}
    Counting.extensions_map = handler.extensions_map
    with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        url = f"http://127.0.0.1:{server.server_address[1]}/index.html"
        # The page posts its result: --dump-dom with a budget of virtual time
        # now and then printed the page before its fetches were done.
        chrome = subprocess.Popen([browser(), "--headless", "--no-first-run", "--disable-background-networking",
                                   f"--user-data-dir={directory / 'profile'}", url],
                                  stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            result = Counting.results.get(timeout=60)
        except queue.Empty:
            result = "no result within 60 seconds"
        finally:
            stop(chrome)
            server.shutdown()
    if result != "passed":
        raise SystemExit(result)
    print(f"lazy chunk: shell {len(shell)} bytes, settings {len(settings)} bytes, fetched once, on first use")


if __name__ == "__main__":
    # Chrome's children may still write to its profile for a moment after it was killed.
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as work:
        run(Path(work))
