#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Runs `worker` in a local Worker runtime, `workerd`, and compares its answers with those of a socket.

    WORKERD=/path/to/workerd python3 test.py

Everything stays on this machine: the Worker's own requests can only reach the server that this test starts.
Without `workerd` nothing is tested, and the exit code is 2.
"""
from contextlib import contextmanager
import http.client
import http.server
import os
from pathlib import Path
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time

from build import HERE, build, compile_app

LIMIT = 1024 * 1024  # server::MAX_BODY

CONFIG = """using Workerd = import "/workerd/workerd.capnp";
const config :Workerd.Config = (
  services = [
    (name = "app", worker = (
      modules = [
        (name = "index.js", esModule = embed "index.js"),
        (name = "worker.js", esModule = embed "worker.js"),
        (name = "app.wasm", wasm = embed "app.wasm"),
      ],
      compatibilityDate = "2026-12-01",
      globalOutbound = "site",
    )),
    (name = "site", external = (address = "127.0.0.1:%d", http = ())),
  ],
  sockets = [(name = "http", address = "127.0.0.1:%d", http = (), service = "app")],
);
"""


def free_port():
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


@contextmanager
def running(command, **options):
    # A group of its own: the workerd of an npm package is a script that starts the real one.
    process = subprocess.Popen(command, start_new_session=True, **options)
    try:
        yield process
    finally:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass  # it has ended
        process.wait()


@contextmanager
def worker(workerd, app, folder, site):
    """The port of `app` in the runtime. `site` is the port of what is behind it."""
    build(HERE / "src/examples" / app, folder)
    port = free_port()
    (folder / "config.capnp").write_text(CONFIG % (site, port))
    with running([workerd, "serve", "config.capnp"], cwd=folder, stderr=subprocess.DEVNULL) as process:
        for _ in range(100):
            assert process.poll() is None, "workerd ended"
            try:
                socket.create_connection(("127.0.0.1", port)).close()
                break
            except ConnectionRefusedError:
                time.sleep(0.1)
        yield port


def ask(port, method, target, headers={}, body=None):
    """(status, headers, body, whether the body was cut). Leaves out what belongs to the one connection."""
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=30)
    try:
        connection.putrequest(method, target)
        for name, value in {**headers, **({} if body is None else {"Content-Length": str(len(body))})}.items():
            connection.putheader(name, value)
        connection.endheaders()
        try:
            connection.send(body or b"")
        except (BrokenPipeError, ConnectionResetError):
            pass  # a body that is too large is refused before it is read
        response = connection.getresponse()
        try:
            text, cut = response.read(), False
        except http.client.IncompleteRead as error:
            text, cut = error.partial, True
        said = sorted((name.lower(), value) for name, value in response.getheaders() if name.lower() not in ("connection", "transfer-encoding"))
        return response.status, said, text, cut
    finally:
        connection.close()


REQUESTS = [
    *[(method, target, {}, None) for method in ("GET", "HEAD") for target in (
        "/", "/notes/a%20b?x=1&y=%C3%BC", "/notes/", "/notes/%ff", "/nothing", "/cookies", "/empty", "/reset", "/same", "/moved",
        "/stream", "/sized", "/fails-at-once", "/fails", "/panics", "/")],
    ("GET", "/cut", {}, None),
    ("GET", "/short", {}, None),
    ("GET", "/long", {}, None),
    ("GET", "/says", {"X-Say": "grün".encode()}, None),
    ("GET", "/says", {"X-Say": "x" * 17 * 1024}, None),
    ("POST", "/echo", {}, bytes(range(256))),
    ("POST", "/echo", {}, b""),
    ("POST", "/echo", {}, b"x" * LIMIT),
    ("POST", "/echo", {}, b"x" * (LIMIT + 1)),
    ("DELETE", "/echo", {}, None),
]


def test_the_answers_are_those_of_a_socket(workerd, work):
    compile_app(HERE / "src/examples/socket.rt", work / "socket", native=True)
    with running([work / "socket"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True) as process:
        there = int(process.stdout.readline().rsplit(":", 1)[1])
        with worker(workerd, "site.rt", work / "site", free_port()) as here:
            different = 0
            for method, target, headers, body in REQUESTS:
                want, got = ask(there, method, target, headers, body), ask(here, method, target, headers, body)
                if want[3] and got[3] and want[2].startswith(got[2]):
                    # The runtime may drop the last piece before a cut. The client sees in both that the body is not whole.
                    want, got = want[:2], got[:2]
                if want != got:
                    different += 1
                    print(f"{method} {target}\n  socket: {str(want)[:300]}\n  worker: {str(got)[:300]}")
            assert not different, f"{different} answers are different"
            assert ask(here, "GET", "/switch")[0] == 501, "only a socket can be handed over"
            print(f"ok: {len(REQUESTS)} answers of the Worker are those of a socket")


class Site(http.server.BaseHTTPRequestHandler):
    """What is behind the Worker. It says what reached it."""
    protocol_version = "HTTP/1.1"
    seen = []

    def answer(self):
        body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        Site.seen.append((self.command, self.path, len(body)))
        text = f"the site: {self.command} {self.path} {len(body)}".encode()
        self.send_response(200)
        self.send_header("Set-Cookie", "site=1")
        self.send_header("X-Frame-Options", "SAMEORIGIN")
        self.send_header("Content-Length", str(len(text)))
        self.end_headers()
        self.wfile.write(text)

    do_GET = do_POST = answer

    def log_message(self, *_):
        pass


def test_a_worker_in_front_of_a_site(workerd, work):
    site = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Site)
    threading.Thread(target=site.serve_forever, daemon=True).start()
    with worker(workerd, "front.rt", work / "front", site.server_port) as port:
        def seen(*request):
            Site.seen.clear()
            status, headers, body, cut = ask(port, *request)
            assert not cut
            return status, [value for name, value in headers if name in ("set-cookie", "x-frame-options")], body, list(Site.seen)

        assert seen("GET", "/hello") == (200, [], b"from the Worker", [])
        assert seen("GET", "/members/a") == (401, [], b"sign in first", [])
        assert seen("GET", "/members/a?p=2", {"Cookie": "id=1"}) == (
            200, ["seen=1", "site=1", "DENY"], b"the site: GET /members/a?p=2 0", [("GET", "/members/a?p=2", 0)])
        assert seen("GET", "/style.css?v=1") == (
            200, ["site=1", "SAMEORIGIN"], b"the site: GET /style.css?v=1 0", [("GET", "/style.css?v=1", 0)])
        # Another spelling of a guarded path never gets there, though the runtime has read the URL first. Another case does.
        for spelling in ("//members/a", "/members//a", "/%6dembers/a", "/members%2Fa", "/x/..%2Fmembers/a", "/members/%ff"):
            assert seen("GET", spelling)[::3] == (404, []), spelling
        assert seen("GET", "/members/a/") == (401, [], b"sign in first", [])
        assert seen("GET", "/x/%2e%2e/members/a") == (401, [], b"sign in first", [])
        assert seen("GET", "/Members/a")[3] == [("GET", "/Members/a", 0)]
        # The app has read this body, and the site gets it whole. One that it refuses never gets there.
        assert seen("POST", "/members/a", {}, b"four")[2:] == (b"the site: POST /members/a 4", [("POST", "/members/a", 4)])
        assert seen("POST", "/members/a", {}, b"spam")[::3] == (403, [])
        # A body on its way to the site has no limit of the app.
        assert seen("POST", "/upload", {}, b"x" * 3 * LIMIT)[2] == b"the site: POST /upload %d" % (3 * LIMIT)
    site.shutdown()
    print("ok: a Worker in front of a site answers its own paths and lets the others go on")


def test_a_worker_in_front_of_a_cache(workerd, work):
    """A minimal HTTP cache stands behind the Worker in front of the origin: proves cache HIT/MISS,
    `no-store`/`private` bypass, Worker-owned paths bypassing the cache, guarded paths never leaking
    a warm cached answer, spelling bypasses blocked before cache, and pass() headers applied on HITs."""
    class Origin(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"
        seen = []

        def answer(self):
            body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
            Origin.seen.append((self.command, self.path, len(body)))
            text = f"origin #{len(Origin.seen)}: {self.command} {self.path} {len(body)}".encode()
            self.send_response(200)
            self.send_header("Set-Cookie", "site=1")
            self.send_header("X-Frame-Options", "SAMEORIGIN")
            if self.path.startswith("/private"):
                self.send_header("Cache-Control", "private, no-store")
            else:
                self.send_header("Cache-Control", "public, max-age=60")
            self.send_header("Content-Length", str(len(text)))
            self.end_headers()
            self.wfile.write(text)

        do_GET = do_POST = answer

        def log_message(self, *_):
            pass

    origin = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Origin)
    threading.Thread(target=origin.serve_forever, daemon=True).start()
    store = {}
    cache_seen = []

    class Cache(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def answer(self):
            body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
            cache_seen.append((self.command, self.path))
            if self.command == "GET" and self.path in store:
                status, hdrs, cached = store[self.path]
                self.send_response(status)
                for k, v in hdrs:
                    self.send_header(k, v)
                self.send_header("X-Cache", "HIT")
                self.send_header("Content-Length", str(len(cached)))
                self.end_headers()
                self.wfile.write(cached)
                return
            conn = http.client.HTTPConnection("127.0.0.1", origin.server_port, timeout=10)
            try:
                fwd = {k: v for k, v in self.headers.items() if k.lower() not in ("host", "connection", "transfer-encoding")}
                conn.request(self.command, self.path, body=body if body else None, headers=fwd)
                resp = conn.getresponse()
                data = resp.read()
                hdrs = [(k, v) for k, v in resp.getheaders() if k.lower() not in ("content-length", "transfer-encoding", "connection", "date", "server")]
                cc = dict((k.lower(), v.lower()) for k, v in hdrs).get("cache-control", "")
                if self.command == "GET" and resp.status == 200 and "public" in cc and "no-store" not in cc and "private" not in cc:
                    store[self.path] = (resp.status, hdrs, data)
                self.send_response(resp.status)
                for k, v in hdrs:
                    self.send_header(k, v)
                self.send_header("X-Cache", "MISS")
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)
            finally:
                conn.close()

        do_GET = do_POST = answer

        def log_message(self, *_):
            pass

    cache = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Cache)
    threading.Thread(target=cache.serve_forever, daemon=True).start()
    try:
        with worker(workerd, "front.rt", work / "front-cache", cache.server_port) as port:
            def call(*request):
                cache_seen.clear()
                before = len(Origin.seen)
                status, headers, body, cut = ask(port, *request)
                assert not cut
                hdr_map = {k: v for k, v in headers}
                cookies = [v for k, v in headers if k == "set-cookie"]
                return status, hdr_map.get("x-cache"), hdr_map.get("x-frame-options"), cookies, body, list(cache_seen), len(Origin.seen) - before

            # Worker-owned path never touches cache or origin.
            assert call("GET", "/hello") == (200, None, None, [], b"from the Worker", [], 0)

            # Unmatched public asset: MISS -> HIT without hitting origin again.
            st, xc, xf, _, body1, cs, hits = call("GET", "/style.css?v=1")
            assert (st, xc, xf, cs, hits) == (200, "MISS", "SAMEORIGIN", [("GET", "/style.css?v=1")], 1)
            st, xc, xf, _, body2, cs, hits = call("GET", "/style.css?v=1")
            assert (st, xc, xf, body2, cs, hits) == (200, "HIT", "SAMEORIGIN", body1, [("GET", "/style.css?v=1")], 0)

            # Private / no-store path is never served from cache.
            assert call("GET", "/private.txt")[1::5] == ("MISS", 1)
            assert call("GET", "/private.txt")[1::5] == ("MISS", 1)

            # Guarded path: authorized warms the cache (even if origin mistakenly marks it public);
            # unauthorized NEVER reads the warm cache entry; authorized HIT still gets Worker headers.
            st, xc, xf, ck, body_m, _, hits = call("GET", "/members/a", {"Cookie": "id=1"})
            assert (st, xc, xf, ck, hits) == (200, "MISS", "DENY", ["seen=1", "site=1"], 1)
            st, xc, xf, ck, body_u, cs, hits = call("GET", "/members/a")
            assert (st, xc, xf, ck, body_u, cs, hits) == (401, None, None, [], b"sign in first", [], 0)
            st, xc, xf, ck, body_m2, cs, hits = call("GET", "/members/a", {"Cookie": "id=1"})
            assert (st, xc, xf, ck, body_m2, cs, hits) == (200, "HIT", "DENY", ["seen=1", "site=1"], body_m, [("GET", "/members/a")], 0)

            # Alternate spellings of a guarded path never reach the warm cache either.
            for spelling in ("//members/a", "/members//a", "/%6dembers/a", "/members%2Fa", "/x/..%2Fmembers/a", "/members/%ff"):
                st, _, _, _, _, cs, hits = call("GET", spelling)
                assert (st, cs, hits) == (404, [], 0), spelling

            # POST is blocked on spam before cache/origin, and clean POST is never cached.
            assert call("POST", "/members/a", {}, b"spam")[0] == 403
            assert call("POST", "/members/a", {}, b"spam")[5:] == ([], 0)
            assert call("POST", "/members/a", {}, b"ok")[1::5] == ("MISS", 1)
            assert call("POST", "/members/a", {}, b"ok")[1::5] == ("MISS", 1)
    finally:
        cache.shutdown()
        origin.shutdown()
    print("ok: a Worker in front of a cache guards warm entries, applies headers on HITs, and lets cacheable paths HIT")


def main():
    workerd = os.environ.get("WORKERD") or shutil.which("workerd")
    if not workerd:
        print("NOT RUN: no workerd. Name one with WORKERD=/path/to/workerd")
        return 2
    with tempfile.TemporaryDirectory() as work:
        for test in (test_the_answers_are_those_of_a_socket, test_a_worker_in_front_of_a_site, test_a_worker_in_front_of_a_cache):
            test(workerd, Path(work))
    return 0


if __name__ == "__main__":
    sys.exit(main())
