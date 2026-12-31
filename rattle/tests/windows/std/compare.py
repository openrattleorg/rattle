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
fail on Windows and why. Each `KNOWN` entry is either a structured dict with `category`, `why`, and the exact expected difference (`status`,
`output` or `transform`, or `build_failed`), or a legacy `(category, why)` tuple whose exact Windows output has not been recorded yet. A
structured entry accepts only its exact recorded difference; a legacy entry refuses build/link failures, timeouts, unexpected crashes, and
empty output when the test expects output. A program in `KNOWN` that passes is an error, so that the table does not outlive the gap. A
manifest line with `skip` (no meaning on Windows) or `build_failed` has no result to compare: they are counted apart.
"""
import base64, codecs, json, os, sys
from pathlib import Path

NO_INTERFACE = b"failed to lookup address information: the zone names no known interface"
DIFFERENT = {
    "system_dns__messages": (0, lambda text: text.replace(b"[[fe80::1%1]:53, [fe80::2%7]:53]", b"[[fe80::2%7]:53]")),
    "system_dns__zones": (0, lambda text: text.replace(b"[[fe80::1%1]:53]", NO_INTERFACE)),
    "system_signals__signals": (1, lambda text: b""),
}

KNOWN_KEYS = frozenset({"category", "why", "status", "output", "transform", "build_failed"})


def is_crash_status(status):
    """True when `status` represents a crash, signal, or non-numeric failure rather than a normal exit code."""
    try:
        code = int(status)
    except ValueError:
        return True
    return code < 0 or code >= 0x80000000


def parse_known(key, entry):
    """Normalize a `KNOWN` entry (legacy `(category, why)` tuple or structured dict) into a validated spec."""
    if isinstance(entry, tuple) and len(entry) == 2:
        return {"category": entry[0], "why": entry[1], "exact": False, "build_failed": None,
                "status": None, "output": None, "transform": None}
    if isinstance(entry, dict):
        unknown = set(entry) - KNOWN_KEYS
        if unknown:
            raise ValueError(f"KNOWN[{key!r}] has unknown keys: {sorted(unknown)}")
        if "category" not in entry or "why" not in entry:
            raise ValueError(f"KNOWN[{key!r}] must include 'category' and 'why'")
        if "output" in entry and "transform" in entry:
            raise ValueError(f"KNOWN[{key!r}] cannot set both 'output' and 'transform'")
        runtime_keys = ("status", "output", "transform")
        has_runtime = any(k in entry for k in runtime_keys)
        has_build_failed = "build_failed" in entry
        if has_build_failed and has_runtime:
            raise ValueError(f"KNOWN[{key!r}] cannot combine 'build_failed' with runtime expectation keys")
        if not has_build_failed and not has_runtime:
            raise ValueError(f"KNOWN[{key!r}] must specify at least one of 'status', 'output', 'transform', or 'build_failed'")
        if has_build_failed and entry["build_failed"] not in ("build_failed", "link_failed"):
            raise ValueError(f"KNOWN[{key!r}]['build_failed'] must be 'build_failed' or 'link_failed'")
        if "status" in entry and (entry["status"] is not None) and (
            isinstance(entry["status"], bool) or not isinstance(entry["status"], int)
        ):
            raise ValueError(f"KNOWN[{key!r}]['status'] must be an integer exit code")
        if "output" in entry and not isinstance(entry["output"], (bytes, bytearray)):
            raise ValueError(f"KNOWN[{key!r}]['output'] must be bytes")
        if "transform" in entry and not callable(entry["transform"]):
            raise ValueError(f"KNOWN[{key!r}]['transform'] must be callable")
        return {"category": entry["category"], "why": entry["why"], "exact": True,
                "build_failed": entry.get("build_failed"), "status": entry.get("status"),
                "output": bytes(entry["output"]) if "output" in entry else None,
                "transform": entry.get("transform")}
    raise ValueError(f"KNOWN[{key!r}] must be (category, why) or a dict")


def check_known_result(spec, status, out, wanted_status, wanted):
    """Return `(accepted, reason)` for a non-passing `KNOWN` program result."""
    if spec["exact"]:
        if spec["build_failed"] is not None:
            return False, f"KNOWN expects {spec['build_failed']}"
        expected_status = wanted_status if spec["status"] is None else spec["status"]
        if spec["output"] is not None:
            expected_out = spec["output"]
        elif spec["transform"] is not None:
            expected_out = spec["transform"](wanted)
        else:
            expected_out = wanted
        mismatches = []
        if status != str(expected_status):
            mismatches.append(f"exit {status}, KNOWN wanted {expected_status}")
        if out != expected_out:
            mismatches.append(f"output of {len(out)} bytes, KNOWN wanted {len(expected_out)}")
        if mismatches:
            return False, "; ".join(mismatches)
        return True, f"{spec['category']}: {spec['why']}"
    if status == "TIMEOUT":
        return False, "timeout not expected by KNOWN"
    if is_crash_status(status) and status != str(wanted_status):
        return False, f"unexpected crash exit {status} not expected by KNOWN"
    if wanted != b"" and out == b"":
        return False, f"empty output (wanted {len(wanted)} bytes) not expected by KNOWN"
    return True, f"{spec['category']}: {spec['why']} [exact output not yet recorded]"


manifest, results, tests = sys.argv[1:4]
KNOWN, STATUS = {}, {}
if len(sys.argv) > 4:
    with open(sys.argv[4], encoding="utf-8") as handle:
        exec(compile(handle.read(), sys.argv[4], "exec"), globals())
KNOWN = {key: parse_known(key, entry) for key, entry in KNOWN.items()}
seen = {}
# Windows PowerShell 5.1 redirects with > in UTF-16LE with a BOM. PowerShell 7 uses UTF-8.
data = Path(results).read_bytes()
encoding = "utf-16" if data.startswith((codecs.BOM_UTF16_LE, codecs.BOM_UTF16_BE)) else "utf-8-sig"
for line in data.decode(encoding).splitlines():
    part = line.split(" ")
    if part[0] == "RESULT":
        if part[1] in seen:
            sys.exit(f"duplicate result for {part[1]}")
        seen[part[1]] = (part[2], int(part[3]), *(base64.b64decode(it) for it in (part[4:6] + ["", ""])[:2]))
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
        spec = KNOWN.get(p["key"])
        if spec and spec["build_failed"] == p["build_failed"]:
            known += 1
            print("known", p["key"], p["build_failed"], f"({spec['category']}: {spec['why']})")
        elif spec:
            failed += 1
            print("FAIL", p["key"], p["build_failed"], "(not expected by KNOWN)")
        else:
            failed += 1
            print("FAIL", p["key"], p["build_failed"])
        continue
    wanted_status = STATUS.get(wanted_status, wanted_status)
    if p["key"] not in seen:
        failed += 1
        print("FAIL", p["key"], "no result")
        continue
    status, ms, out, err = seen[p["key"]]
    problems = []
    if status != str(wanted_status):
        problems.append(f"exit {status}, wanted {wanted_status}")
    if out != wanted:
        problems.append(f"output of {len(out)} bytes, wanted {len(wanted)}")
    if p.get("error") and p["error"].encode() not in err:
        problems.append(f"its error output lacks {p['error']!r}")
    spec = KNOWN.get(p["key"])
    if problems and spec:
        accepted, reason = check_known_result(spec, status, out, wanted_status, wanted)
        if accepted:
            known += 1
            print("known", p["key"], "; ".join(problems), f"({reason})")
        else:
            failed += 1
            print("FAIL", p["key"], "; ".join(problems), f"({reason})")
    elif problems:
        failed += 1
        print("FAIL", p["key"], "; ".join(problems))
    elif spec:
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
