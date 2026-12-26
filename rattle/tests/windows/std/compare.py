# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""compare.py MANIFEST RESULTS TESTS [DIFFERENCES]: compares what run.ps1 saw (RESULTS, its output saved to a file) with what each program test
of TESTS (library/std/tests) asks of its program: the exit status and the exact standard output (the `output` file, empty if none).
Prints one line for each program, then the number that matched. Exits 1 if any differs in a way that DIFFERENT does not name, or
if a program has no result.

Three programs differ on Windows for a reason of Windows, and each is compared with what it should print there:
  system_dns__messages    a nameserver of /etc/resolv.conf can have a zone that is an interface's name (`fe80::1%lo`). Linux has an
                          interface `lo`, which is number 1; Windows' loopback has another name, so that nameserver is dropped, as for
                          `%no-such`. The test's expected line is that without its first entry.
  system_dns__zones       the same: only the index of an interface is known on Windows, so the two addresses with `%lo` are errors.
  system_signals__signals  `Signals::new` needs `signalfd`; Windows has no signals to take. It reports the error and the program
                          ends with 1, before it prints `ready`.

The programs of ../programs give a fourth argument, a Python file that has the same `DIFFERENT`, a table `STATUS` of the exit statuses
that mean on Windows what they mean on Linux (a program that panics ends with SIGILL, 132, on Linux), and a table `KNOWN` of the programs that
fail on Windows and why (key to category and reason). A program in `KNOWN` that fails is counted as known; one that passes is an
error, so that the table does not outlive the gap. A manifest line with `skip` (no meaning on Windows) or `build_failed` has no
result to compare: they are counted apart.
"""
import base64, codecs, json, os, sys
from pathlib import Path

NO_INTERFACE = b"failed to lookup address information: the zone names no known interface"
DIFFERENT = {
    "system_dns__messages": (0, lambda text: text.replace(b"[[fe80::1%1]:53, [fe80::2%7]:53]", b"[[fe80::2%7]:53]")),
    "system_dns__zones": (0, lambda text: text.replace(b"[[fe80::1%1]:53]", NO_INTERFACE)),
    "system_signals__signals": (1, lambda text: b""),
}

manifest, results, tests = sys.argv[1:4]
KNOWN, STATUS = {}, {}
if len(sys.argv) > 4:
    exec(compile(open(sys.argv[4], encoding="utf-8").read(), sys.argv[4], "exec"), globals())
seen = {}
# Windows PowerShell 5.1 redirects with > in UTF-16LE with a BOM. PowerShell 7 uses UTF-8.
data = Path(results).read_bytes()
encoding = "utf-16" if data.startswith((codecs.BOM_UTF16_LE, codecs.BOM_UTF16_BE)) else "utf-8-sig"
for line in data.decode(encoding).splitlines():
    part = line.split(" ")
    if part[0] == "RESULT":
        if part[1] in seen:
            sys.exit(f"duplicate result for {part[1]}")
        seen[part[1]] = (part[2], int(part[3]), base64.b64decode(part[4] if len(part) > 4 else ""))
good = known = skipped = failed = 0
programs = json.load(open(manifest))
for p in programs:
    if p.get("skip"):
        skipped += 1
        print("skip", p["key"], p["skip"])
        continue
    wanted_status, wanted = p["status"], b""
    if p.get("output_file"):  # copied beside the manifest, as a `genrule` may have written it
        wanted = open(os.path.join(os.path.dirname(manifest), p["output_file"]), "rb").read()
    elif p["output"]:
        wanted = open(os.path.join(tests, p["folder"], p["output"]), "rb").read()
    note = ""
    if p["key"] in DIFFERENT:
        wanted_status, change = DIFFERENT[p["key"]]
        wanted = change(wanted)
        note = " (the Windows difference)"
    if p.get("build_failed"):
        if p["key"] in KNOWN:
            known += 1
            print("known", p["key"], p["build_failed"], "(%s: %s)" % KNOWN[p["key"]])
        else:
            failed += 1
            print("FAIL", p["key"], p["build_failed"])
        continue
    wanted_status = STATUS.get(wanted_status, wanted_status)
    if p["key"] not in seen:
        failed += 1
        print("FAIL", p["key"], "no result")
        continue
    status, ms, out = seen[p["key"]]
    problems = []
    if status != str(wanted_status):
        problems.append(f"exit {status}, wanted {wanted_status}")
    if out != wanted:
        problems.append(f"output of {len(out)} bytes, wanted {len(wanted)}")
    if problems and p["key"] in KNOWN:
        known += 1
        print("known", p["key"], "; ".join(problems), "(%s: %s)" % KNOWN[p["key"]])
    elif problems:
        failed += 1
        print("FAIL", p["key"], "; ".join(problems))
    elif p["key"] in KNOWN:
        failed += 1
        print("FAIL", p["key"], "passes, but KNOWN lists it")
    else:
        good += 1
        print("ok  ", p["key"], f"{ms} ms{note}")
counted = len(programs) - skipped
if len(sys.argv) > 4 or skipped:
    print(f"{good} of {counted} programs as they should be, {known} known to fail, {failed} not as they should be, {skipped} skipped")
else:
    print(f"{good} of {len(programs)} programs as they should be")
sys.exit(0 if good + known == counted else 1)
