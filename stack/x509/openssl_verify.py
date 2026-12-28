#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Asks `openssl verify` what it says about each recorded chain, and writes the
answers to `src/testdata/openssl-verify.txt`. The tests of `verify` must give the same
verdicts (ok or refused), so OpenSSL is the oracle and the file is its recorded word.

    openssl_verify.py            # prints the file
    openssl_verify.py --write    # writes src/testdata/openssl-verify.txt

For each chain in `src/testdata/chains.txt`: the last certificate is the trust anchor, the
others are the chain as sent, and the name is the first host name of the first
certificate (a `*` becomes `www`). Scenarios, each a line `HOST SCENARIO ok|refused`:

- `ok`: the time of the recording (2026-12-20 12:00 UTC) and that name.
- `name`: the name `wrong.invalid`.
- `early`: one second before the last `notBefore` of the certificates used.
- `late`: one second after the first `notAfter` of the certificates used.
- `flip0`, `flip1`: the last byte of the signature of the first or the second certificate changed.
- `noroot`: the trust anchor of the first chain (of the second, for the first): not the right one.

It needs OpenSSL 3 and no Python package. Run it with `python3 -I`.
"""
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
CHAINS = os.path.join(HERE, "src", "testdata", "chains.txt")
OUT = os.path.join(HERE, "src", "testdata", "openssl-verify.txt")
RECORDED_AT = 1797768000  # 2026-12-20 12:00 UTC


def read_chains():
    chains = []
    for line in open(CHAINS, encoding="utf8"):
        line = line.rstrip("\n")
        if not line or line.startswith("#"):
            continue
        kind, rest = line.split(" ", 1)
        if kind == "chain":
            chains.append({"host": rest.split(" ")[0], "certs": []})
        elif kind == "cert":
            pending = bytes.fromhex(rest)
        elif kind == "fact":
            facts = dict(kv.split("=", 1) for kv in rest.split(" "))
            chains[-1]["certs"].append((pending, facts))
    return chains


def first_name(facts):
    for entry in facts["san"].split(","):
        if entry.startswith("dns:"):
            return entry[4:].replace("*", "www", 1)
    raise SystemExit("no host name")


def pem(der):
    import base64
    b = base64.b64encode(der).decode()
    return "-----BEGIN CERTIFICATE-----\n" + "\n".join(b[i:i + 64] for i in range(0, len(b), 64)) + "\n-----END CERTIFICATE-----\n"


def verdict(certs, name, at, other=None):
    """certs: the DER of the chain as sent, then the anchor. With `other`, that certificate is the anchor."""
    with tempfile.TemporaryDirectory() as d:
        w = lambda n, data: open(os.path.join(d, n), "w", newline="\n").write(data) and None
        w("leaf.pem", pem(certs[0]))
        w("untrusted.pem", "".join(pem(c) for c in certs[1:-1]) or "")
        w("anchor.pem", pem(other if other else certs[-1]))
        args = ["openssl", "verify", "-attime", str(at), "-partial_chain", "-verify_hostname", name, "-purpose", "sslserver"]
        args += ["-no-CApath", "-CAfile", os.path.join(d, "anchor.pem")]
        if certs[1:-1]:
            args += ["-untrusted", os.path.join(d, "untrusted.pem")]
        args.append(os.path.join(d, "leaf.pem"))
        r = subprocess.run(args, capture_output=True)
        return "ok" if r.returncode == 0 else "refused"


def flip(der):
    return der[:-1] + bytes([der[-1] ^ 1])


def main():
    lines = ["# What `openssl verify` says about each recorded chain. Made by openssl_verify.py (see its doc)."]
    all_chains = read_chains()
    for n, c in enumerate(all_chains):
        certs = [d for d, _ in c["certs"]]
        facts = [f for _, f in c["certs"]]
        sent = certs[:-1]
        name = first_name(facts[0])
        used = list(range(len(certs) - 1))
        early = max(int(facts[i]["nb"]) for i in used) - 1
        late = min(int(facts[i]["na"]) for i in used) + 1
        lines.append("chain %s %s" % (c["host"], name))
        full = sent + [certs[-1]]
        lines.append("%s ok %s" % (c["host"], verdict(full, name, RECORDED_AT)))
        lines.append("%s name %s" % (c["host"], verdict(full, "wrong.invalid", RECORDED_AT)))
        lines.append("%s early %s" % (c["host"], verdict(full, name, early)))
        lines.append("%s late %s" % (c["host"], verdict(full, name, late)))
        for i in (0, 1):
            m = list(full)
            m[i] = flip(m[i])
            lines.append("%s flip%d %s" % (c["host"], i, verdict(m, name, RECORDED_AT)))
        lines.append("%s noroot %s" % (c["host"], verdict(full, name, RECORDED_AT, other=all_chains[0 if n else 1]["certs"][-1][0])))
    text = "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        open(OUT, "w", newline="\n").write(text)
    else:
        sys.stdout.write(text)


main()
