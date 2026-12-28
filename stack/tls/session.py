#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Records TLS 1.3 sessions between two OpenSSL programs on this machine, for the tests of `record` and `schedule`.

    session.py sessions > sessions.txt      # the small ones, kept in src/openssl_sessions.rt
    session.py big > big.txt                # one with a 40,000 byte answer (records of full size); not kept

`openssl s_server` and `openssl s_client` (3.x command line, nothing else, no network but 127.0.0.1) talk through a
proxy written below that writes down every byte in each direction. Both run `TLS_CHACHA20_POLY1305_SHA256` with
X25519, and both write their traffic secrets with `-keylogfile` (the NSS key log format that Wireshark reads). A
session is printed as text:

    session NAME
    c2s HEX       all the bytes the client sent, as one line
    s2c HEX       all the bytes the server sent
    key LABEL CLIENT_RANDOM SECRET     one line of the client's key log (the server's lines are the same)

`tls::record`'s tests decrypt each record of both directions with the secret from the key log, and seal the same
plaintext again to get the same bytes. Nothing in this file makes keys: OpenSSL does.
"""
import os, socket, subprocess, sys, tempfile, threading, time

SUITE = ["-tls1_3", "-ciphersuites", "TLS_CHACHA20_POLY1305_SHA256", "-groups", "X25519"]


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class Proxy(threading.Thread):
    """Accepts one connection, connects it to the server, copies both ways and keeps what went through."""

    def __init__(self, port, target):
        super().__init__(daemon=True)
        self.listener = socket.socket()
        self.listener.bind(("127.0.0.1", port))
        self.listener.listen(1)
        self.target = target
        self.data = {"c2s": bytearray(), "s2c": bytearray()}

    def pump(self, name, src, dst):
        while True:
            try:
                chunk = src.recv(65536)
            except OSError:
                chunk = b""
            if not chunk:
                break
            self.data[name] += chunk
            try:
                dst.sendall(chunk)
            except OSError:
                break
        try:
            dst.shutdown(socket.SHUT_WR)
        except OSError:
            pass

    def run(self):
        client, _ = self.listener.accept()
        server = socket.create_connection(("127.0.0.1", self.target))
        a = threading.Thread(target=self.pump, args=("c2s", client, server))
        b = threading.Thread(target=self.pump, args=("s2c", server, client))
        a.start(); b.start(); a.join(); b.join()
        client.close(); server.close(); self.listener.close()


def wait_for(path_or_proc, text, seconds=10):
    end = time.time() + seconds
    while time.time() < end:
        if text in open(path_or_proc, errors="replace").read():
            return
        time.sleep(0.05)
    raise SystemExit("timeout waiting for %r in %s" % (text, path_or_proc))


def session(name, tmp, cert, key, server_args, client_args, lines, files=()):
    """One session. `lines` are sent to s_client one at a time, each after the answer to the one before has come."""
    for fname, content in files:
        with open(os.path.join(tmp, fname), "wb") as f:
            f.write(content)
    sport, pport = free_port(), free_port()
    skeys, ckeys = os.path.join(tmp, name + ".server.keys"), os.path.join(tmp, name + ".client.keys")
    sout, cout = os.path.join(tmp, name + ".server.out"), os.path.join(tmp, name + ".client.out")
    server = subprocess.Popen(
        ["openssl", "s_server", "-accept", "127.0.0.1:%d" % sport, "-cert", cert, "-key", key, *SUITE,
         "-keylogfile", skeys, "-num_tickets", "1", *server_args],
        cwd=tmp, stdin=subprocess.PIPE, stdout=open(sout, "w"), stderr=subprocess.STDOUT)
    wait_for(sout, "ACCEPT")
    proxy = Proxy(pport, sport)
    proxy.start()
    client = subprocess.Popen(
        ["openssl", "s_client", "-connect", "127.0.0.1:%d" % pport, *SUITE, "-keylogfile", ckeys,
         "-servername", "localhost", *client_args],
        cwd=tmp, stdin=subprocess.PIPE, stdout=open(cout, "w"), stderr=subprocess.STDOUT)
    wait_for(cout, "Verify return code")
    for line, answer in lines:
        before = open(cout, errors="replace").read().count(answer) if answer else 0
        client.stdin.write(line)
        client.stdin.flush()
        if answer:
            end = time.time() + 10
            while open(cout, errors="replace").read().count(answer) <= before:
                if time.time() > end:
                    raise SystemExit("no answer %r to %r" % (answer, line))
                time.sleep(0.05)
        else:
            time.sleep(0.5)
    client.stdin.close()
    client.wait(timeout=20)
    proxy.join(timeout=20)
    server.terminate()
    server.wait(timeout=10)
    keys = open(ckeys).read().split("\n")
    skeys_lines = open(skeys).read().split("\n")
    assert sorted(l for l in keys if l) == sorted(l for l in skeys_lines if l), "the two key logs differ"
    keys = [l for l in keys if "TRAFFIC_SECRET" in l]
    out = ["session " + name, "c2s " + proxy.data["c2s"].hex(), "s2c " + proxy.data["s2c"].hex()]
    # Only the traffic secrets are used. (OpenSSL logs the secret of each key update under the label ..._N.)
    out += ["key " + l for l in keys if "TRAFFIC_SECRET" in l]
    return "\n".join(out)


def make(kind):
    tmp = tempfile.mkdtemp()
    cert, key = os.path.join(tmp, "cert.pem"), os.path.join(tmp, "key.pem")
    subprocess.run(["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes",
                    "-keyout", key, "-out", cert, "-subj", "/CN=localhost", "-days", "2"],
                   check=True, capture_output=True)
    out = []
    if kind == "sessions":
        # A: a line each way, then a key update that the client asks the server to answer, then a line each way.
        out.append(session("plain", tmp, cert, key, ["-rev"], [],
                           [(b"hello\n", "olleh"), (b"K\n", None), (b"second line\n", "enil dnoces"),
                            (b"third\n", "driht")]))
        # B: every record padded to a multiple of 256 bytes by both sides.
        out.append(session("padded", tmp, cert, key, ["-rev", "-record_padding", "256"], ["-record_padding", "256"],
                           [(b"short\n", "trohs"), (b"x" * 600 + b"\n", None)]))
    else:
        data = bytes((i * 7 + i // 251) % 256 for i in range(40000))
        out.append(session("big", tmp, cert, key, ["-WWW"], [],
                           [(b"GET /big.bin HTTP/1.0\r\n\r\n", None)], files=[("big.bin", data)]))
    return "\n".join(out) + "\n"


if __name__ == "__main__":
    if sys.argv[1:] not in (["sessions"], ["big"]):
        raise SystemExit(__doc__)
    sys.stdout.write(make(sys.argv[1]))
