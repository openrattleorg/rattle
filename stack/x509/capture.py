#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Records the certificate chains that real servers send, with the facts about
each certificate as OpenSSL reads them, in `src/testdata/chains.txt`. The tests parse
every certificate and compare the result with those facts.

    capture.py HOST[:PORT]...                  # prints the file, writes nothing
    capture.py --write HOST[:PORT]...          # writes src/testdata/chains.txt
    capture.py --from-s-client FILE... --write # reads saved `openssl s_client -showcerts` output
    capture.py --postgres HOST[:PORT]          # one host that speaks the PostgreSQL SSLRequest

It makes one connection per host with `openssl s_client` (3.x) and asks
`openssl x509` about each certificate. It needs nothing else: no Python
package. The file is a recording of what the servers sent on the day it was
made; a later run gives other certificates, so the tests never compare it
with a live server.

Lines of the file: `chain HOST DATE`, then for each certificate `cert HEX` and
`fact key=value ...` (values have no spaces; a list is joined with `,`).
"""
import datetime
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "src", "testdata", "chains.txt")

KU = {"Digital Signature": "digitalSignature", "Non Repudiation": "nonRepudiation",
      "Key Encipherment": "keyEncipherment", "Data Encipherment": "dataEncipherment",
      "Key Agreement": "keyAgreement", "Certificate Sign": "keyCertSign", "CRL Sign": "cRLSign",
      "Encipher Only": "encipherOnly", "Decipher Only": "decipherOnly"}
EKU = {"TLS Web Server Authentication": "serverAuth", "TLS Web Client Authentication": "clientAuth"}


def openssl(args, data=b""):
    return subprocess.run(["openssl"] + args, input=data, capture_output=True, check=True).stdout.decode("utf8", "replace")


def pems(text):
    return re.findall(r"-----BEGIN CERTIFICATE-----.*?-----END CERTIFICATE-----", text, re.S)


def epoch(pem, which):
    out = openssl(["x509", "-noout", "-" + which, "-dateopt", "iso_8601"], pem.encode()).strip()
    when = datetime.datetime.strptime(out.split("=", 1)[1], "%Y-%m-%d %H:%M:%SZ")
    return int(when.replace(tzinfo=datetime.timezone.utc).timestamp())


def facts(pem):
    text = openssl(["x509", "-noout", "-text"], pem.encode())
    def one(rx):
        m = re.search(rx, text, re.S)
        return m.group(1) if m else None
    f = {}
    f["sigalg"] = one(r"Signature Algorithm: (\S+)")
    pk = one(r"Public Key Algorithm: (\S+)")
    if pk == "rsaEncryption":
        f["key"] = "rsa:" + one(r"Public-Key: \((\d+) bit\)")
    elif pk == "id-ecPublicKey":
        f["key"] = "ec:" + {"prime256v1": "P-256", "secp384r1": "P-384", "secp521r1": "P-521"}[one(r"ASN1 OID: (\S+)")]
    else:
        f["key"] = pk
    f["serial"] = openssl(["x509", "-noout", "-serial"], pem.encode()).strip().split("=", 1)[1].lower().lstrip("0")
    f["nb"] = epoch(pem, "startdate")
    f["na"] = epoch(pem, "enddate")
    ca = one(r"CA:(TRUE|FALSE)")
    f["ca"] = ca.lower() if ca else "-"
    f["pathlen"] = one(r"pathlen:(\d+)") or "-"
    ku = one(r"X509v3 Key Usage:[^\n]*\n\s*([^\n]*)")
    f["ku"] = ",".join(sorted(KU[k.strip()] for k in ku.split(","))) if ku else "-"
    eku = one(r"X509v3 Extended Key Usage:[^\n]*\n\s*([^\n]*)")
    f["eku"] = ",".join(sorted(EKU[k.strip()] for k in eku.split(","))) if eku else "-"
    san = one(r"Subject Alternative Name:[^\n]*\n\s*([^\n]*)")
    names = []
    if san:
        for item in san.split(", "):
            kind, _, value = item.partition(":")
            names.append({"DNS": "dns", "IP Address": "ip"}.get(kind.strip(), "other") + ":" + value.strip())
    f["san"] = ",".join(names) if names else "-"
    f["sct"] = "yes" if "CT Precertificate SCTs" in text else "no"
    f["v"] = one(r"Version: (\d+)")
    return f


def der_hex(pem):
    return subprocess.run(["openssl", "x509", "-outform", "DER"], input=pem.encode(), capture_output=True, check=True).stdout.hex()


def chain_lines(host, text, date):
    lines = ["chain %s %s" % (host, date)]
    for pem in pems(text):
        lines.append("cert " + der_hex(pem))
        lines.append("fact " + " ".join("%s=%s" % (k, v) for k, v in facts(pem).items()))
    return lines


def main():
    args = sys.argv[1:]
    write = "--write" in args
    args = [a for a in args if a != "--write"]
    today = datetime.date.today().isoformat()
    out = ["# Certificate chains as real servers sent them, and what OpenSSL says about each certificate.",
           "# Made by capture.py (see its doc). A recording, not something that a later run reproduces."]
    if args[:1] == ["--from-s-client"]:
        for path in args[1:]:
            host = re.sub(r"^(web|pg)-", "", os.path.basename(path)[:-4])
            out += chain_lines(host, open(path, encoding="utf8", errors="replace").read(), today)
    else:
        postgres = args[:1] == ["--postgres"]
        for host in args[1:] if postgres else args:
            target = host if ":" in host else host + (":5432" if postgres else ":443")
            cmd = ["openssl", "s_client", "-connect", target, "-servername", target.rsplit(":", 1)[0], "-showcerts"]
            if postgres:
                cmd += ["-starttls", "postgres"]
            text = subprocess.run(cmd, input=b"", capture_output=True, timeout=30).stdout.decode("utf8", "replace")
            out += chain_lines(host, text, today)
    body = "\n".join(out) + "\n"
    if write:
        os.makedirs(os.path.dirname(OUT), exist_ok=True)
        with open(OUT, "w", newline="\n") as fh:
            fh.write(body)
        print("wrote", OUT)
    else:
        print(body[:4000])


if __name__ == "__main__":
    main()
