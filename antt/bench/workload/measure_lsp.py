#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

"""Measure the language server analyzing many documents in one session — the one long-lived,
many-file process, where a pool of threads made once serves every analysis (docs/parallelism.md,
stage two). Opens every .core.antt file under the given roots as a
document, one after another, waiting for each one's diagnostics before opening the next (what an
editor session re-checking files looks like from the server's side), and reports the total and
per-document times. The total sums the intervals from opening each file to receiving its
diagnostics, excluding the client's subsequent validation. To compare CPU affinities, use
`taskset -c 0` for a single-threaded server. The pool size follows the parallelism available
to the process.

    python3 bench/workload/measure_lsp.py BIN [ROOT …] [--runs 5]    (default roots: fixtures, bench)
"""

import argparse
import io
import json
import re
import statistics
import subprocess
import sys
import time
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

ROOT = Path(__file__).resolve().parent.parent.parent


def send(p, msg: dict) -> None:
    body = json.dumps(msg).encode()
    p.stdin.write(f"Content-Length: {len(body)}\r\n\r\n".encode() + body)
    p.stdin.flush()


def recv(p) -> dict:
    # Match the server's framing bounds. A missing length would make read(None)
    # wait for EOF while the server waits for the next request.
    left = 16 << 10
    n = None
    while True:
        line = p.stdout.readline(min(left, 8192 + 1))
        if len(line) > 8192:
            sys.exit("oversized LSP header line")
        left -= len(line)
        if not line.endswith(b"\r\n"):
            sys.exit("truncated or oversized LSP header")
        if line == b"\r\n":
            break
        field = re.fullmatch(rb"([!#$%&'*+.^_\x60|~a-zA-Z0-9-]+):([\t -~]*)\r\n", line)
        if not field:
            sys.exit("malformed LSP header")
        if field[1].lower() == b"content-length":
            value = field[2].strip()
            if n is not None or not value.isdigit():
                sys.exit("duplicate or invalid Content-Length")
            value = value.lstrip(b"0") or b"0"
            if len(value) > 9 or int(value) > 256 << 20:
                sys.exit("oversized LSP body")
            n = int(value)
    if n is None:
        sys.exit("missing Content-Length")
    body = bytearray()
    while len(body) < n:
        chunk = p.stdout.read(min(65536, n - len(body)))
        if not chunk:
            sys.exit("truncated LSP body")
        body.extend(chunk)
    message = json.loads(body.decode("utf-8"))
    if not isinstance(message, dict) or message.get("jsonrpc") != "2.0":
        sys.exit("invalid LSP response")
    if "error" in message:
        sys.exit(f"LSP request failed: {message['error']}")
    if message.get("method") == "window/showMessage" and message["params"]["type"] == 1:
        sys.exit(f"LSP server error: {message['params']['message']}")
    return message


def await_response(p, request_id: int) -> object:
    while True:
        message = recv(p)
        if "id" not in message and isinstance(message.get("method"), str) and "result" not in message:
            continue
        if (
            type(message.get("id")) is not int
            or message["id"] != request_id
            or "method" in message
            or "result" not in message
        ):
            sys.exit(f"invalid LSP reply for request {request_id}")
        return message["result"]


def session(bin_: str, files: list[Path]) -> tuple[float, list[float]]:
    with subprocess.Popen(
        [bin_, "lsp"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    ) as p:
        try:
            return measure(p, files)
        finally:
            if p.poll() is None:
                p.kill()


def valid_diagnostic(item, lines: list[bytes]) -> bool:
    if not isinstance(item, dict) or not isinstance(item.get("message"), str):
        return False
    span = item.get("range")
    if not isinstance(span, dict):
        return False
    points = []
    for name in ("start", "end"):
        pos = span.get(name)
        if not isinstance(pos, dict):
            return False
        point = (pos.get("line"), pos.get("character"))
        if not all(type(n) is int and 0 <= n < 1 << 31 for n in point):
            return False
        row, column = point
        if row >= len(lines):
            return False
        line, offset = lines[row], column * 2
        if offset > len(line):
            return False
        # A low surrogate (DC00–DFFF) here would split a UTF-16 pair.
        if offset < len(line) and 0xDC <= line[offset + 1] <= 0xDF:
            return False
        points.append(point)
    return points[0] <= points[1]


def measure(p, files: list[Path]) -> tuple[float, list[float]]:
    send(
        p,
        {
            "jsonrpc": "2.0",
            "id": 0,
            "method": "initialize",
            "params": {"capabilities": {}},
        },
    )
    result = await_response(p, 0)
    caps = result.get("capabilities") if isinstance(result, dict) else None
    if not isinstance(caps, dict) or caps.get("positionEncoding", "utf-16") != "utf-16":
        sys.exit("invalid LSP initialize result or unsupported position encoding")
    send(p, {"jsonrpc": "2.0", "method": "initialized", "params": {}})
    per: list[float] = []
    for f in files:
        t0 = time.perf_counter()
        uri = f.as_uri()
        text = f.read_text(encoding="utf-8")
        send(
            p,
            {
                "jsonrpc": "2.0",
                "method": "textDocument/didOpen",
                "params": {
                    "textDocument": {
                        "uri": uri,
                        "languageId": "antt",
                        "version": 1,
                        "text": text,
                    }
                },
            },
        )
        while True:
            m = recv(p)
            if "id" in m or "result" in m or not isinstance(m.get("method"), str):
                sys.exit("invalid LSP notification")
            if m["method"] != "textDocument/publishDiagnostics":
                continue
            params = m.get("params")
            if not isinstance(params, dict) or not isinstance(params.get("uri"), str):
                sys.exit("invalid LSP diagnostics")
            if params["uri"] != uri:
                continue
            received = time.perf_counter()
            # didOpen above sends version 1. Older servers may omit it.
            version = params.get("version", 1)
            diagnostics = params.get("diagnostics")
            if type(version) is not int or version != 1 or not isinstance(diagnostics, list):
                sys.exit("invalid LSP diagnostics for the open buffer")
            if diagnostics:
                # read_text normalizes newlines. Keep the empty line after a final LF.
                lines = [line.encode("utf-16-le") for line in text.split("\n")]
                for item in diagnostics:
                    if not valid_diagnostic(item, lines):
                        sys.exit("invalid LSP diagnostics for the open buffer")
                    # A recovered panic can arrive as a warning on a valid range.
                    if item.get("source") == "antt" and item.get("code") in ("Internal", "Caught"):
                        sys.exit(f"LSP server failure in {uri}: {item['message']}")
            break
        per.append((received - t0) * 1e3)
    send(p, {"jsonrpc": "2.0", "id": 1, "method": "shutdown", "params": None})
    if await_response(p, 1) is not None:
        sys.exit("invalid LSP shutdown result")
    send(p, {"jsonrpc": "2.0", "method": "exit", "params": None})
    p.stdin.close()
    if p.wait(timeout=30):
        sys.exit(f"LSP server exited with status {p.returncode}")
    return sum(per), per


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("bin")
    ap.add_argument("roots", nargs="*", default=["fixtures", "bench"])
    ap.add_argument("--runs", type=int, default=5)
    a = ap.parse_args()
    # Overlapping roots must not open the same URI twice.
    files = sorted({
        f.resolve()
        for r in a.roots
        for f in (ROOT / r).rglob("*.core.antt")
        if f.is_file()
    })
    if not files or a.runs < 1:
        ap.error("supply at least one .core.antt file under the roots and a positive run count")
    # The server may never send diagnostics for a symlink to a non-source file.
    for f in files:
        if not f.name.endswith(".core.antt"):
            ap.error(f"expected a link to resolve to a .core.antt file, got {f}")
    totals, pers = [], []
    for _ in range(a.runs):
        total, per = session(a.bin, files)
        totals.append(total)
        pers.append(per)
    med_per = [statistics.median(col) for col in zip(*pers, strict=True)]
    print(
        f"{len(files)} documents, {a.runs} sessions: total {statistics.median(totals):.1f} ms "
        f"(min {min(totals):.1f}, max {max(totals):.1f}); per document median "
        f"{statistics.median(med_per):.2f} ms, p90 {sorted(med_per)[int(len(med_per) * 0.9)]:.2f} ms, "
        f"max {max(med_per):.1f} ms ({files[med_per.index(max(med_per))].name})"
    )


class BenchmarkProtocol(unittest.TestCase):
    def test_requires_one_decimal_length(self):
        for field in [b"X: 2", b"Content-Length: 3\r\nContent-Length: 2",
                      b"Content-Length : 2", b"Content-Length: +2", b"Content-Length: -1",
                      b"Content-Length: 268435457", b"Content-Length: 2\n", b"x" * 20000]:
            reader = io.BytesIO(field + b"\r\n\r\n{}")
            with self.assertRaises(SystemExit):
                recv(SimpleNamespace(stdout=reader))
            self.assertLessEqual(reader.tell(), 16 << 10)

    def test_per_line_and_total_limits(self):
        first = b"X: " + b"x" * (8192 - 5) + b"\r\n"
        tail = b'\r\nContent-Length: 17\r\n\r\n'
        second = b"Y: " + b"x" * (8192 - len(tail) - 3)
        body = b'{"jsonrpc":"2.0"}'
        client = SimpleNamespace(stdout=io.BytesIO(first + second + tail + body))
        self.assertEqual(recv(client), {"jsonrpc": "2.0"})
        for prefix in (b"X" + first, first + second + b"x"):
            with self.assertRaisesRegex(SystemExit, "oversized"):
                recv(SimpleNamespace(stdout=io.BytesIO(prefix + tail + body)))

    def test_partial_json_is_never_a_response(self):
        for data in [b"Content-Length: 4\r\n\r\n{}", b"Content-Length: 2\r\n"]:
            with self.assertRaisesRegex(SystemExit, "truncated"):
                recv(SimpleNamespace(stdout=io.BytesIO(data)))

    def test_waits_for_a_real_reply(self):
        # One request is in flight. A notification can arrive first, but
        # only a reply with that exact numeric id finishes the measurement.
        for bad in (
            {"id": False, "result": {}},
            {"id": 0.0, "result": {}},
            {"id": 0},
            {"id": 0, "method": "window/example", "result": {}},
            {"id": 1, "result": {}},
            {"result": {}},
        ):
            with self.subTest(message=bad):
                stream = io.BytesIO()
                client = SimpleNamespace(stdin=stream, stdout=stream)
                send(client, {"jsonrpc": "2.0", **bad})
                send(client, {"jsonrpc": "2.0", "id": 0, "result": None})
                stream.seek(0)
                with self.assertRaisesRegex(SystemExit, "invalid LSP reply"):
                    await_response(client, 0)
        stream = io.BytesIO()
        client = SimpleNamespace(stdin=stream, stdout=stream)
        send(client, {"jsonrpc": "2.0", "id": 1, "result": None})
        stream.seek(0)
        await_response(client, 1)

    uri = "file:///example.core.antt"

    def run_buffer(self, message, *, initialize, shutdown=None):
        document = SimpleNamespace(as_uri=lambda: self.uri, read_text=lambda encoding: "abcd😀\nxy\n")
        stream = io.BytesIO()
        client = SimpleNamespace(stdin=stream, stdout=stream, wait=lambda timeout: 0)
        for item in ({"id": 0, "result": initialize}, message, {"id": 1, "result": shutdown}):
            send(client, {"jsonrpc": "2.0", **item})
        stream.seek(0)
        client.stdin = io.BytesIO()
        return measure(client, [document])

    def test_timing_stops_before_diagnostic_validation(self):
        point = {"line": 0, "character": 0}
        item = {"message": "parse error", "range": {"start": point, "end": point}}
        message = {
            "method": "textDocument/publishDiagnostics",
            "params": {"uri": self.uri, "diagnostics": [item]},
        }
        receive, validate = recv, valid_diagnostic
        with patch.object(time, "perf_counter", return_value=0.0) as clock:
            def reply(client):
                clock.return_value += 0.125
                return receive(client)

            def check(diagnostic, lines):
                clock.return_value += 1.0
                return validate(diagnostic, lines)

            with patch(f"{__name__}.recv", reply), patch(f"{__name__}.valid_diagnostic", check):
                total, per = self.run_buffer(message, initialize={"capabilities": {}})
        self.assertEqual(per, [125.0])
        self.assertEqual(total, 125.0)

    def test_initialize_and_shutdown_results(self):
        message = {
            "method": "textDocument/publishDiagnostics",
            "params": {"uri": self.uri, "diagnostics": []},
        }
        for caps in ({}, {"positionEncoding": "utf-16"}):
            _, times = self.run_buffer(message, initialize={"capabilities": caps})
            self.assertEqual(len(times), 1)
        for result in (None, {}, {"capabilities": []}, {"capabilities": {"positionEncoding": "utf-8"}}):
            with self.subTest(result=result), self.assertRaisesRegex(SystemExit, "initialize"):
                self.run_buffer(message, initialize=result)
        for result in (False, {}, "bad"):
            with self.subTest(result=result), self.assertRaisesRegex(SystemExit, "shutdown"):
                self.run_buffer(message, initialize={"capabilities": {}}, shutdown=result)

    def test_an_internal_failure_is_not_a_timing_sample(self):
        point = {"line": 0, "character": 0}
        diagnostic = {
            "source": "antt", "range": {"start": point, "end": point}, "message": "error",
        }

        def run(code):
            message = {
                "method": "textDocument/publishDiagnostics",
                "params": {"uri": self.uri, "diagnostics": [{**diagnostic, "code": code}]},
            }
            return self.run_buffer(message, initialize={"capabilities": {}})

        self.assertEqual(len(run("Parse")[1]), 1)
        for code in ("Internal", "Caught"):
            with self.subTest(code=code), self.assertRaisesRegex(SystemExit, "server failure"):
                run(code)

    def test_utf16_ranges_in_the_submitted_text(self):
        def run(start, end):
            span = {name: {"line": line, "character": col}
                    for name, (line, col) in (("start", start), ("end", end))}
            item = {"message": "parse error", "range": span}
            message = {
                "method": "textDocument/publishDiagnostics",
                "params": {"uri": self.uri, "diagnostics": [item]},
            }
            return self.run_buffer(message, initialize={"capabilities": {}})

        # The emoji occupies units 4 and 5. The trailing newline starts an empty line.
        for start, end in [((0, 4), (0, 6)), ((0, 6), (1, 2)), ((2, 0), (2, 0))]:
            self.assertEqual(len(run(start, end)[1]), 1)
        for point in [(0, 5), (0, 7), (1, 3), (2, 1), (999, 0)]:
            with self.subTest(end=point), self.assertRaisesRegex(SystemExit, "invalid LSP diagnostics"):
                run((0, 0), point)
        with self.assertRaisesRegex(SystemExit, "invalid LSP diagnostics"):
            run((0, 5), (0, 6))

    def test_diagnostics_must_describe_the_open_buffer(self):
        valid = {"uri": self.uri, "diagnostics": []}
        notification = {"method": "textDocument/publishDiagnostics"}

        def run(message):
            return self.run_buffer(message, initialize={"capabilities": {}})

        point = {"line": 0, "character": 4}
        span = {"start": point, "end": point}
        item = {"message": "parse error", "range": span}
        for extra in ({}, {"version": 1}, {"diagnostics": [item]}):
            _, times = run({**notification, "params": {**valid, **extra}})
            self.assertEqual(len(times), 1)
        for bad in (
            {"params": {"uri": valid["uri"]}},
            {"params": {**valid, "diagnostics": "wrong"}},
            {"params": {**valid, "version": 17}},
            {"params": {**valid, "version": True}},
            {"params": {**valid, "diagnostics": [None]}},
            {"params": {**valid, "diagnostics": [{"message": "missing range"}]}},
            {"params": {**valid, "diagnostics": [{"message": 3, "range": span}]}},
            *({"params": {**valid, "diagnostics": [
                {**item, "range": {**span, "end": {**point, "character": end}}}
            ]}} for end in [True, -1, 3, 1 << 31]),
            {"params": valid, "id": 9},
            {"params": valid, "result": None},
        ):
            with self.subTest(message=bad), self.assertRaisesRegex(SystemExit, "invalid LSP"):
                run({**notification, **bad})

    def test_fragmentation_and_interleaved_notifications(self):
        class Fragments(io.BytesIO):
            def read(self, count):
                return super().read(min(count, 1))

        stream = Fragments(b'X-Note: test\r\ncONTENT-length:\t17\r\n\r\n{"jsonrpc":"2.0"}')
        client = SimpleNamespace(stdin=stream, stdout=stream)
        stream.seek(0, io.SEEK_END)
        send(client, {"jsonrpc": "2.0", "method": "notice"})
        send(client, {"jsonrpc": "2.0", "id": 3, "result": {}})
        send(client, {"jsonrpc": "2.0", "id": 4, "error": {"message": "failed"}})
        stream.seek(0)
        self.assertEqual(recv(client), {"jsonrpc": "2.0"})
        await_response(client, 3)
        with self.assertRaisesRegex(SystemExit, "failed"):
            await_response(client, 4)


if __name__ == "__main__":
    main()
