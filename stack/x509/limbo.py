#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Turns x509-limbo's `limbo.json` (C2SP, Apache-2.0) into the plain text that the tests read.

    limbo.py LIMBO.JSON [--include REGEX] [--exclude REGEX] > out.txt

Run it with `python3 -I`, the input is somebody else's data. Only the cases that a server
verifier can run are kept: kind SERVER, a name to check, no revocation lists, no key usage
or chain depth that the client asks for. For each case:

    case ID ok|refused dns:NAME|ip:HEX UNIXTIME
    anchor HEX              (one for each trusted certificate)
    cert HEX                (the peer's certificate, then the untrusted intermediates in the order given)

`UNIXTIME` is the validation time (2026-01-01 when the case gives none). `--include` and
`--exclude` pick the cases by id.
"""
import base64
import datetime
import ipaddress
import json
import re
import sys

DEFAULT_TIME = int(datetime.datetime(2026, 1, 1, tzinfo=datetime.timezone.utc).timestamp())


def der(pem):
    m = re.search(r"-----BEGIN CERTIFICATE-----(.*?)-----END CERTIFICATE-----", pem, re.S)
    return base64.b64decode("".join(m.group(1).split())).hex()


def main(argv):
    path = argv[1]
    opts = argv[2:]
    include = re.compile(opts[opts.index("--include") + 1]) if "--include" in opts else None
    exclude = re.compile(opts[opts.index("--exclude") + 1]) if "--exclude" in opts else None
    cases = json.load(open(path, encoding="utf8"))["testcases"]
    out = []
    for t in cases:
        name = t["expected_peer_name"]
        if t["validation_kind"] != "SERVER" or not name or t["crls"] or t["key_usage"] or t["max_chain_depth"] is not None:
            continue
        if include and not include.search(t["id"]) or exclude and exclude.search(t["id"]):
            continue
        if name["kind"] == "DNS":
            who = "dns:" + name["value"]
        else:
            who = "ip:" + ipaddress.ip_address(name["value"]).packed.hex()
        when = t["validation_time"]
        unix = DEFAULT_TIME if when is None else int(datetime.datetime.fromisoformat(when).timestamp())
        out.append("case %s %s %s %d" % (t["id"].replace(" ", "_"), "ok" if t["expected_result"] == "SUCCESS" else "refused", who, unix))
        for pem in t["trusted_certs"]:
            out.append("anchor " + der(pem))
        for pem in [t["peer_certificate"]] + list(t["untrusted_intermediates"]):
            out.append("cert " + der(pem))
    sys.stdout.reconfigure(newline="\n")
    sys.stdout.write("\n".join(out) + "\n")


main(sys.argv)
