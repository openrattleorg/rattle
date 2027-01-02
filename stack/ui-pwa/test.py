# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Install a ui-pwa app in headless Chrome, use it offline, then update it.

Drives Chrome over --remote-debugging-pipe with the standard library alone:
1. serve a site whose worker the ui_pwa program wrote, and wait until the
   worker controls the page, which also opens by its folder, `/`;
2. stop the server: a reload still shows the app, and a navigation to a page
   that was never cached gets the shell;
3. change the page and app.js, write the worker again and serve it: `/` still
   shows the page and the script of the first version, the update is offered
   without reloading, and only applying it shows the new text and leaves one
   cache;
4. publish once more on a host that sends `/index.html` on to `/`: the site
   still opens by both, and once the server stops, a page that was never cached
   gets the shell.
"""

from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import functools
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import threading

HERE = Path(__file__).resolve().parent
STACK = HERE.parent
sys.path.insert(0, str(STACK))
from chrome import Chrome  # noqa: E402

INDEX = """<!doctype html>
<link rel="manifest" href="manifest.webmanifest">
<main id="out">loading</main>
<script type="module">
import { register } from "./pwa.js";
import { text } from "./app.js";
document.getElementById("out").textContent = text;
register("./sw.js", (apply) => { window.apply = apply; });
</script>
"""


class Site:
    """A folder served on one port, which can be stopped and served again."""

    def __init__(self, folder):
        self.folder = folder
        self.port = 0
        self.start()

    def start(self):
        handler = functools.partial(Quiet, directory=str(self.folder))
        self.server = ThreadingHTTPServer(("127.0.0.1", self.port), handler)
        self.port = self.server.server_address[1]
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def stop(self):
        self.server.shutdown()
        self.server.server_close()


class Quiet(SimpleHTTPRequestHandler):
    moves = False  # whether `/index.html` is sent on to `/`

    def do_GET(self):
        # Chrome can have a connection accepted before Site.stop(), but no request on it yet.
        if self.server.fileno() == -1:
            self.close_connection = True
            return
        if not (Quiet.moves and self.path == "/index.html"):
            return super().do_GET()
        self.send_response(308)
        self.send_header("Location", "/")
        self.send_header("Content-Length", "0")
        self.end_headers()

    def end_headers(self):
        # As a host with CORS does: the worker, the page and its script send different headers.
        self.send_header("Vary", "Origin")
        super().end_headers()

    def log_message(self, *args):
        pass


def write_worker(program, site):
    subprocess.run([program, "--scheme", "web+notes", str(site), "Open Rattle PWA test", "index.html",
                    "index.html", "app.js", "pwa.js"], check=True, stdout=subprocess.DEVNULL)


LEGACY_CACHE = "ui-pwa-0123456789abcdef"
LEGACY_WORKER = f"""const PREFIX = "ui-pwa-";
const CACHE = "{LEGACY_CACHE}";
const FILES = ["./index.html", "./app.js", "./pwa.js"];
const SHELL = "./index.html";
self.addEventListener("install", (event) => {{
  event.waitUntil(caches.open(CACHE).then((cache) =>
    cache.addAll(FILES.map((file) => new Request(file, {{ cache: "reload" }})))));
}});
self.addEventListener("activate", (event) => {{
  event.waitUntil(caches.keys().then((keys) => Promise.all(keys
    .filter((key) => key !== CACHE && key.startsWith(PREFIX))
    .map((key) => caches.delete(key)))).then(() => self.clients.claim()));
}});
self.addEventListener("fetch", (event) => {{
  const request = event.request;
  if (request.method !== "GET" || new URL(request.url).origin !== self.location.origin) return;
  event.respondWith(caches.open(CACHE).then(async (cache) => {{
    const kept = await cache.match(request);
    if (kept) return kept;
    try {{
      return await fetch(request);
    }} catch (error) {{
      const shell = request.mode === "navigate" && await cache.match(SHELL);
      if (shell) return shell;
      throw error;
    }}
  }}));
}});
"""


def check_mixed_version(program, tmp):
    """A new scoped worker under /a/ must preserve a legacy unscoped cache used by /b/."""
    mixed = tmp / "mixed"
    app_a = mixed / "a"
    app_b = mixed / "b"
    app_a.mkdir(parents=True)
    app_b.mkdir(parents=True)

    for folder, label in ((app_a, "a-v1"), (app_b, "b-v1")):
        (folder / "index.html").write_text(INDEX)
        (folder / "app.js").write_text(f'export const text = "{label}";\n')
        shutil.copy(HERE / "pwa.js", folder / "pwa.js")

    write_worker(program, app_a)
    (app_b / "manifest.webmanifest").write_text(
        '{"name":"Legacy App B","start_url":"./","scope":"./","display":"standalone"}'
    )
    (app_b / "sw.js").write_text(LEGACY_WORKER)

    server = Site(mixed)
    chrome = Chrome(tmp / "profile-mixed")
    try:
        origin = f"http://127.0.0.1:{server.port}"
        chrome.page("Runtime.enable")
        chrome.page("Page.navigate", {"url": f"{origin}/b/index.html"})
        chrome.wait("document.getElementById('out')?.textContent", "b-v1", "legacy /b/ load")
        chrome.wait("navigator.serviceWorker.ready.then(() => !!navigator.serviceWorker.controller)",
                    True, "legacy /b/ worker controls page")

        server.stop()
        chrome.page("Page.reload")
        chrome.wait("document.getElementById('out')?.textContent", "b-v1", "legacy /b/ offline reload")

        server.start()
        chrome.page("Page.navigate", {"url": f"{origin}/a/index.html"})
        chrome.wait("document.getElementById('out')?.textContent", "a-v1", "scoped /a/ load")
        chrome.wait("navigator.serviceWorker.ready.then(() => !!navigator.serviceWorker.controller)",
                    True, "scoped /a/ worker controls page")
        chrome.wait(f'caches.keys().then((k) => k.includes("{LEGACY_CACHE}"))',
                    True, "legacy /b/ cache kept after /a/ activates")
        chrome.wait("caches.keys().then((k) => k.length)", 2, "both scoped /a/ and legacy /b/ caches kept")

        server.stop()
        chrome.page("Page.navigate", {"url": f"{origin}/b/index.html"})
        chrome.wait("document.getElementById('out')?.textContent", "b-v1", "legacy /b/ offline after /a/ upgrade")
        chrome.page("Page.navigate", {"url": f"{origin}/b/never-cached"})
        chrome.wait("document.getElementById('out')?.textContent", "b-v1", "legacy /b/ offline shell after /a/ upgrade")
        chrome.page("Page.navigate", {"url": f"{origin}/a/index.html"})
        chrome.wait("document.getElementById('out')?.textContent", "a-v1", "scoped /a/ offline")
        print("ok mixed-version /a/ upgrade preserves legacy /b/ offline cache")
    finally:
        chrome.close()
        server.stop()


def check_legacy_after_scoped(program, tmp):
    """A legacy worker activating under /b/ after /a/ upgraded must preserve /a/'s cache."""
    mixed = tmp / "reverse-mixed"
    app_a = mixed / "a"
    app_b = mixed / "b"
    app_a.mkdir(parents=True)
    app_b.mkdir(parents=True)

    for folder, label in ((app_a, "a-v1"), (app_b, "b-v1")):
        (folder / "index.html").write_text(INDEX)
        (folder / "app.js").write_text(f'export const text = "{label}";\n')
        shutil.copy(HERE / "pwa.js", folder / "pwa.js")

    write_worker(program, app_a)
    (app_b / "manifest.webmanifest").write_text(
        '{"name":"Legacy App B","start_url":"./","scope":"./","display":"standalone"}'
    )
    (app_b / "sw.js").write_text(LEGACY_WORKER)

    server = Site(mixed)
    chrome = Chrome(tmp / "profile-reverse-mixed")
    try:
        origin = f"http://127.0.0.1:{server.port}"
        chrome.page("Runtime.enable")
        chrome.page("Page.navigate", {"url": f"{origin}/a/index.html"})
        chrome.wait("document.getElementById('out')?.textContent", "a-v1", "scoped /a/ load")
        chrome.wait("navigator.serviceWorker.ready.then(() => !!navigator.serviceWorker.controller)",
                    True, "scoped /a/ worker controls page")

        chrome.page("Page.navigate", {"url": f"{origin}/b/index.html"})
        chrome.wait("document.getElementById('out')?.textContent", "b-v1", "legacy /b/ load")
        chrome.wait("navigator.serviceWorker.ready.then(() => !!navigator.serviceWorker.controller)",
                    True, "legacy /b/ worker controls page")
        chrome.wait("caches.keys().then((k) => k.length)", 2, "both scoped /a/ and legacy /b/ caches kept")

        server.stop()
        chrome.page("Page.navigate", {"url": f"{origin}/a/index.html"})
        chrome.wait("document.getElementById('out')?.textContent", "a-v1", "scoped /a/ offline after legacy /b/ activation")
        chrome.page("Page.navigate", {"url": f"{origin}/a/never-cached"})
        chrome.wait("document.getElementById('out')?.textContent", "a-v1", "scoped /a/ offline shell after legacy /b/ activation")
        print("ok legacy /b/ activation preserves upgraded /a/ offline cache")
    finally:
        chrome.close()
        server.stop()


def main():
    # Chrome's children may still write to its profile for a moment after it was killed.
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        tmp = Path(tmp)
        out = tmp / "out"
        subprocess.run([str(STACK / "test.sh"), "ui-pwa"], check=True, stdout=subprocess.DEVNULL,
                       env={**os.environ, "STACK_OUT": str(out)})
        program = out / "ui_pwa"
        site = tmp / "site"
        site.mkdir()
        (site / "index.html").write_text(INDEX)
        (site / "app.js").write_text('export const text = "v1";\n')
        shutil.copy(HERE / "pwa.js", site / "pwa.js")
        write_worker(program, site)

        server = Site(site)
        chrome = Chrome(tmp / "profile")
        try:
            origin = f"http://127.0.0.1:{server.port}"
            chrome.page("Runtime.enable")
            chrome.page("Page.navigate", {"url": f"{origin}/index.html"})
            chrome.wait("document.getElementById('out')?.textContent", "v1", "first load")
            chrome.evaluate("window.stay = true")
            chrome.wait("navigator.serviceWorker.ready.then(() => !!navigator.serviceWorker.controller)",
                        True, "worker controls the page")
            chrome.wait("window.stay === true", True, "no reload on the first install")
            print("ok installed and controlling")

            read = chrome.page("Page.getAppManifest")
            assert not read["errors"], read["errors"]
            assert read["manifest"]["protocolHandlers"] == [
                {"protocol": "web+notes", "url": f"{origin}/open?link=%s"}], read["manifest"]
            print("ok the browser takes the app's scheme")

            server.stop()
            chrome.page("Page.reload")
            chrome.wait("document.getElementById('out')?.textContent", "v1", "offline reload")
            chrome.page("Page.navigate", {"url": f"{origin}/?from=mail"})
            chrome.wait("document.getElementById('out')?.textContent", "v1", "offline page by its folder")
            chrome.page("Page.navigate", {"url": f"{origin}/never-cached"})
            chrome.wait("document.getElementById('out')?.textContent", "v1", "offline shell fallback")
            print("ok offline reload and shell fallback")

            (site / "index.html").write_text(INDEX.replace("<main ", '<main class="v2" '))
            (site / "app.js").write_text('export const text = "v2";\n')
            write_worker(program, site)
            server.start()
            chrome.page("Page.navigate", {"url": f"{origin}/"})
            chrome.wait("document.getElementById('out')?.textContent", "v1", "cached until applied")
            chrome.wait("document.getElementById('out').className", "", "the page of the same version as its script")
            chrome.evaluate("window.stay = true")
            chrome.evaluate("navigator.serviceWorker.getRegistration().then((r) => r.update()).then(() => true)")
            chrome.wait("typeof window.apply", "function", "update offered")
            chrome.wait("window.stay === true", True, "no reload before apply")
            chrome.evaluate("window.apply(), true")
            chrome.wait("document.getElementById('out')?.textContent", "v2", "applied update")
            chrome.wait("document.getElementById('out').className", "v2", "the new page with it")
            chrome.wait("caches.keys().then((k) => k.length)", 1, "old cache deleted")
            print("ok update offered, applied, old cache deleted")

            Quiet.moves = True
            (site / "app.js").write_text('export const text = "v3";\n')
            write_worker(program, site)
            chrome.evaluate("navigator.serviceWorker.getRegistration().then((r) => r.update()).then(() => true)")
            chrome.wait("typeof window.apply", "function", "the next update offered")
            chrome.evaluate("window.apply(), true")
            chrome.wait("document.getElementById('out')?.textContent", "v3", "the next update applied")
            for address in ("/", "/index.html"):
                chrome.page("Page.navigate", {"url": "about:blank"})
                chrome.page("Page.navigate", {"url": origin + address})
                chrome.wait("document.getElementById('out')?.textContent", "v3", f"{address} of a host that redirects")
            print("ok a host that redirects the page")

            server.stop()
            chrome.page("Page.navigate", {"url": "about:blank"})
            nav = chrome.page("Page.navigate", {"url": f"{origin}/offline-after-redirect"})
            if "errorText" in nav:
                raise SystemExit(f"FAIL redirected shell offline: {nav['errorText']}")
            chrome.wait("document.getElementById('out')?.textContent", "v3", "redirected shell offline")
            print("ok offline fallback to a redirected shell")
        finally:
            chrome.close()
            server.stop()

        check_mixed_version(program, tmp)
        check_legacy_after_scoped(program, tmp)
    return 0


if __name__ == "__main__":
    sys.exit(main())
