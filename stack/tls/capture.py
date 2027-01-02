#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Records the first TLS records of real programs, and writes them as
`src/real_hellos.rt`, the file that `tests.rt` reads them from.

    capture.py            # prints what it records, writes nothing
    capture.py --write    # writes src/real_hellos.rt

It needs the `openssl` and `curl` command lines and Python 3, and talks only
to its own sockets on 127.0.0.1. Other users of the machine can reach those sockets
too, so it keeps a connection only when the program it started holds the other end
(read from /proc: it records on Linux alone), and each capture has a deadline. For each client it starts a listener, lets the
program connect, and keeps the first record that the program sends: its
ClientHello. For two sessions (OpenSSL against `openssl s_server`, with and
without a HelloRetryRequest) a small relay sits in between and keeps every
record of type handshake or change_cipher_spec before the first encrypted one,
in both directions, so the ServerHello, the HelloRetryRequest and the second
ClientHello are there too. The bytes depend on the random numbers of the run:
the file is a recording, not something that a later run reproduces byte for byte.
"""
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "src", "real_hellos.rt")


def run_text(args):
    return subprocess.run(args, capture_output=True, text=True, check=True).stdout.splitlines()[0]


def listener():
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    s.listen(1)
    s.settimeout(15)
    return s, s.getsockname()[1]


def held_by(process, conn):
    """Whether `process` holds the other end of the loopback connection `conn`."""
    def port(entry):
        return int(entry.split(":")[1], 16)

    theirs, ours = conn.getpeername()[1], conn.getsockname()[1]
    inodes = set()
    with open("/proc/net/tcp") as table:
        for line in table.readlines()[1:]:
            fields = line.split()
            if port(fields[1]) == theirs and port(fields[2]) == ours:
                inodes.add("socket:[%s]" % fields[9])
    folder = "/proc/%d/fd" % process.pid
    for name in os.listdir(folder):
        try:
            if os.readlink(os.path.join(folder, name)) in inodes:
                return True
        except OSError:
            pass
    return False


def require_peer(process, conn):
    if not held_by(process, conn):
        conn.close()
        raise RuntimeError("the other end of the connection is not the program that was started")


def read_exactly(conn, n, deadline, what):
    data = b""
    while len(data) < n:
        left = deadline - time.monotonic()
        if left <= 0:
            raise RuntimeError("no whole record in time")
        conn.settimeout(left)
        chunk = conn.recv(n - len(data))
        if not chunk:
            raise RuntimeError(what)
        data += chunk
    return data


def read_record(conn, deadline):
    """One TLS record. `deadline` (of `time.monotonic`) bounds the whole of it, not each read."""
    head = read_exactly(conn, 5, deadline, "closed before a record header")
    return head + read_exactly(conn, int.from_bytes(head[3:5], "big"), deadline, "closed inside a record")


def first_record(make_command):
    """Runs the client and returns the first record it sends."""
    s, port = listener()
    client = subprocess.Popen(make_command(port), stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        conn, _ = s.accept()
        require_peer(client, conn)
        record = read_record(conn, time.monotonic() + 15)
        conn.close()
        return record
    finally:
        client.kill()
        client.wait()
        s.close()


def accept_port(server):
    """The port from the `ACCEPT` line of s_server; the rest of its output is read and dropped."""
    found = []
    seen = threading.Event()

    def read():
        for line in server.stdout:
            match = re.match(rb"ACCEPT .*:(\d+)\s*$", line)
            if match and not found:
                found.append(int(match.group(1)))
                seen.set()
        seen.set()

    threading.Thread(target=read, daemon=True).start()
    seen.wait(15)
    if not found:
        server.kill()
        server.wait()
        raise RuntimeError("s_server never said which port it listens on")
    return found[0]


def relay_session(server_args, client_args):
    """OpenSSL's s_server and a client with a relay between them; returns
    [(direction, record)] for the records before each side's first encrypted one."""
    tmp = tempfile.mkdtemp()
    key, cert = os.path.join(tmp, "k.pem"), os.path.join(tmp, "c.pem")
    subprocess.run(["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes",
                    "-keyout", key, "-out", cert, "-subj", "/CN=localhost", "-days", "2"],
                   check=True, capture_output=True)
    # s_server takes a free port itself and prints `ACCEPT 127.0.0.1:PORT` once it listens (not with
    # `-quiet`). A port picked here and handed over could be taken by someone else in between.
    server = subprocess.Popen(["openssl", "s_server", "-accept", "127.0.0.1:0", "-cert", cert, "-key", key,
                               "-tls1_3", "-no_ticket"] + server_args,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    server_port = accept_port(server)
    front, front_port = listener()
    log = []
    lock = threading.Lock()
    conns, threads = [], []

    def pump(src, dst, name):
        encrypted = False
        try:
            while True:
                record = read_record(src, deadline)
                if not encrypted:
                    if record[0] in (20, 22):
                        with lock:
                            log.append((name, record))
                    else:
                        encrypted = True
                dst.sendall(record)
        except Exception:
            pass
        finally:
            for c in (src, dst):
                try:
                    c.shutdown(socket.SHUT_RDWR)
                except OSError:
                    pass

    client = subprocess.Popen(client_args(front_port), stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        a, _ = front.accept()
        conns.append(a)
        require_peer(client, a)
        b = socket.create_connection(("127.0.0.1", server_port), timeout=15)
        conns.append(b)
        if server.poll() is not None:
            raise RuntimeError("s_server ended before the session")
        deadline = time.monotonic() + 15
        threads = [threading.Thread(target=pump, args=(a, b, "client"), daemon=True),
                   threading.Thread(target=pump, args=(b, a, "server"), daemon=True)]
        for t in threads:
            t.start()
        time.sleep(2.0)
        try:
            client.stdin.close()
        except OSError:
            pass
        for t in threads:
            t.join(10)
        if server.poll() is not None or not log:
            raise RuntimeError("s_server ended, or no record came through")
        with lock:
            return list(log)
    finally:
        # Wakes a pump that still waits, before the sockets go.
        for c in conns:
            try:
                c.shutdown(socket.SHUT_RDWR)
            except OSError:
                pass
        for t in threads:
            t.join(5)
        for c in conns:
            c.close()
        client.kill()
        client.wait()
        server.kill()
        server.wait()
        front.close()
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    if not os.path.exists("/proc/net/tcp"):
        print("capture.py records on Linux alone: it checks in /proc who is at the other end", file=sys.stderr)
        return 1
    openssl = run_text(["openssl", "version"])
    curl = run_text(["curl", "--version"])
    cases = []  # (name, direction, record)

    def hello(name, make):
        cases.append((name, "client", first_record(make)))

    def s_client(*extra):
        return lambda port: ["openssl", "s_client", "-connect", "127.0.0.1:%d" % port, "-tls1_3"] + list(extra)

    def curl_cmd(*extra):
        return lambda port: ["curl", "-sk", "--max-time", "10", "--tlsv1.3", "--resolve", "example.com:%d:127.0.0.1" % port] + list(extra) + ["https://example.com:%d/" % port]

    hello("openssl-default", s_client())
    hello("openssl-sni-alpn", s_client("-servername", "example.com", "-alpn", "h2,http/1.1"))
    hello("openssl-x25519-only", s_client("-groups", "X25519"))
    hello("openssl-p256-then-x25519", s_client("-groups", "P-256:X25519"))
    hello("openssl-chacha-only", s_client("-ciphersuites", "TLS_CHACHA20_POLY1305_SHA256"))
    hello("openssl-one-sigalg", s_client("-sigalgs", "ecdsa_secp256r1_sha256", "-no_ticket"))
    hello("curl-default", curl_cmd())
    hello("curl-http1.1", curl_cmd("--http1.1"))
    hello("curl-x25519", curl_cmd("--curves", "X25519"))

    session = relay_session([], lambda port: ["openssl", "s_client", "-connect", "127.0.0.1:%d" % port, "-tls1_3", "-servername", "localhost"])
    for i, (who, record) in enumerate(session):
        cases.append(("openssl-session-%d" % (i + 1), who, record))
    retry = relay_session(["-groups", "P-256"],
                          lambda port: ["openssl", "s_client", "-connect", "127.0.0.1:%d" % port, "-tls1_3", "-groups", "X25519:P-256"])
    for i, (who, record) in enumerate(retry):
        cases.append(("openssl-retry-%d" % (i + 1), who, record))

    for name, who, record in cases:
        print("%-28s %-6s %5d bytes" % (name, who, len(record)))
    if "--write" not in sys.argv:
        return 0
    out = [
        "// Generated by `capture.py`: records of real programs, recorded on 127.0.0.1. Do not edit.",
        "// Copyright 2026 Open Rattle contributors",
        "// SPDX-License-Identifier: Apache-2.0",
        "//",
        "// openssl: %s" % openssl,
        "// curl:    %s" % re.sub(r"\s+", " ", curl),
        "",
        "/// (name, sender, the complete first record or later plaintext record, in hex)",
        "pub const RECORDS: &[(&str, &str, &str)] = &[",
    ]
    for name, who, record in cases:
        h = record.hex()
        chunks = [h[p:p + 100] for p in range(0, len(h), 100)]
        out.append('    ("%s", "%s", concat!(' % (name, who))
        for c in chunks:
            out.append('        "%s",' % c)
        out.append("    )),")
    out.append("];")
    out.append("")
    with open(OUT, "w", newline="\n") as f:
        f.write("\n".join(out))
    print("wrote", OUT)
    return 0


if __name__ == "__main__":
    sys.exit(main())
