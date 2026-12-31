# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Run AnTT on one project, and pass only what it accepted in full.

    python3 strict.py --antt /path/to/antt [--timeout SECONDS] [--save DIR] PROJECT

This runs `antt report --no-cache -j 1 .` in PROJECT and judges the document
of that very run. It takes no saved report, since one can be fabricated, and
passes no other option on to AnTT. The exit status is 0 for a strict pass, 1
where the project does not pass, and 2 where there is no result to judge.

Standard output holds fixed words and numbers only: no name, message or path
from the project or its report, so nothing in them can pose as a command to a
CI service that reads the log.

It is no sandbox. AnTT runs with the rights of whoever starts this, so check
only projects that you would open yourself.
"""

import argparse
import json
import os
import re
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import reader

ARGUMENTS = ("report", "--no-cache", "-j", "1", ".")
PROJECT_FILE = "antt-project.json"
DEFAULT_TIMEOUT = 600
STDERR_BUDGET = 1024 * 1024
POLL_SECONDS = 0.05
_BUILD = re.compile(r"[A-Za-z0-9._-]{1,200}")

PASS, FAIL, NO_RESULT = range(3)


class NoResult(Exception):
    """There is no report to judge; the message is made of fixed words."""


def _stop(process: subprocess.Popen) -> None:
    """Kill the run, and on POSIX whatever it started."""
    if os.name == "posix":
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except (ProcessLookupError, PermissionError):
            pass
    process.kill()
    process.wait()


def run(antt: Path, project: Path, timeout: float, folder: Path) -> tuple[bytes, int]:
    """What one run of antt wrote on standard output, and its exit status.

    Both streams go to files in `folder`, so a child that keeps one open cannot hold this up."""
    antt, project = antt.resolve(), project.resolve()
    if not (project / PROJECT_FILE).is_file():
        raise NoResult(f"the project folder has no {PROJECT_FILE}")
    if not antt.is_file():
        raise NoResult("there is no antt at the path given")
    if antt.is_relative_to(project):
        raise NoResult("the antt given lies inside the project, which must not choose its checker")

    out, err = folder / "report.json", folder / "stderr.txt"
    # (Windows starts no program without SYSTEMROOT)
    environment = {k: v for k, v in os.environ.items() if k.upper() == "SYSTEMROOT"}
    try:
        with open(out, "xb") as stdout, open(err, "xb") as stderr:
            process = subprocess.Popen(
                [str(antt), *ARGUMENTS],
                cwd=project,
                env=environment,
                stdin=subprocess.DEVNULL,
                stdout=stdout,
                stderr=stderr,
                start_new_session=True,
            )
    except FileExistsError:
        raise NoResult("the folder for the result already holds one") from None
    except OSError:
        raise NoResult("antt could not be started, or its output could not be kept") from None

    deadline = time.monotonic() + timeout
    try:
        while True:
            try:
                status = process.wait(POLL_SECONDS)
            except subprocess.TimeoutExpired:
                status = None
            if out.stat().st_size > reader.INPUT_BUDGET:
                raise NoResult(f"the report is over {reader.INPUT_BUDGET} bytes")
            if err.stat().st_size > STDERR_BUDGET:
                raise NoResult(f"antt wrote over {STDERR_BUDGET} bytes on standard error")
            if status is not None:
                break
            if time.monotonic() >= deadline:
                raise NoResult("antt did not end in the time allowed")
    finally:
        _stop(process)
    if status < 0:
        raise NoResult(f"antt was ended by signal {-status}")
    return out.read_bytes(), status


def _count(value: object) -> int:
    """A count from the report; what is no count of at least 0 leaves nothing to judge."""
    if type(value) is not int or value < 0:
        raise NoResult("the report lacks a count that the check needs, or gives it another type")
    return value


def _items(holder: dict, key: str, absent_is_empty: bool = False) -> list:
    value = holder.get(key, [] if absent_is_empty else None)
    if not isinstance(value, list):
        raise NoResult("the report lacks a list that the check needs, or gives it another type")
    return value


def judge(data: bytes, status: int) -> tuple[list[str], list[str], dict]:
    """What stands against a strict pass: ordinary failures, and trust that is not allowed. Then
    the numbers for the summary. Both lists are empty for a pass, and only then.

    Raises NoResult where the bytes are not a whole project report that agrees with `status`."""
    try:
        reader.load(data, status)
    except reader.Refused:
        # (its message can quote the document)
        raise NoResult(
            "antt wrote no report, or one that is malformed or contradicts its exit status"
        ) from None
    report = json.loads(data)
    trust, sums = report["trust"], report.get("sums")
    if not isinstance(sums, dict):
        raise NoResult("the report has no sums")

    failures: dict[str, int] = {}
    distrust: dict[str, int] = {}

    def against(where: dict[str, int], label: str, count: int) -> None:
        if count:
            where[label] = where.get(label, 0) + count

    libraries, modules = report["libraries"], report["modules"]
    against(failures, "faults of AnTT's own", len(report["caught"]))
    against(failures, "projects with no library", int(not libraries))
    against(failures, "projects with no module", int(not modules))
    # (null for a whole project: its key must be there, so that a report without it is no pass)
    if "only" not in report:
        raise NoResult("the report does not say which libraries it covers")
    against(failures, "checks of a part of the project", int(report["only"] is not None))
    against(failures, "checks of a part of the project", int("folder" in report))
    for library in libraries:
        if not isinstance(library, dict) or "not_checked" not in library:
            raise NoResult("the report does not say whether each library was checked")
        against(failures, "libraries not checked", int(library["not_checked"] is not None))
        files = _items(library, "files_that_are_no_modules")
        against(failures, "files that are no modules", len(files))

    refused = 0
    for module in modules:
        holes, counts = module.get("holes"), module.get("counts")
        if "stopped" not in module or not isinstance(holes, dict) or not isinstance(counts, dict):
            raise NoResult("the report does not say how each module came out")
        verdict = module.get("verdict")
        # A module over an accepted axiom is judged with the trust.
        refused += verdict not in ("accepted", "accepted:with-axioms")
        against(failures, "modules stopped early", int(module["stopped"] is not None))
        against(failures, "open goals", _count(holes.get("goals")))
        bad = ("rejected", "with_holes", "undetermined", "errors_outside")
        unfinished = sum(_count(counts.get(key)) for key in bad)
        against(failures, "declarations refused or not finished", unfinished)
        by_signature = _count(counts.get("admitted_by_signature"))
        against(distrust, "declarations admitted by their signature", by_signature)
        against(distrust, "axioms declared", _count(counts.get("axioms")))
        # (a module that stopped was not elaborated either, and that is counted above)
        if module["stopped"] is None and module.get("elaborated_this_run") is not True:
            against(distrust, "modules not checked in this run", 1)
        reused = _count(module.get("reused_declarations"))
        against(distrust, "declarations not checked in this run", reused)
    against(failures, "modules not accepted", refused)

    against(distrust, "names assumed", len(_items(trust, "assumed")))
    against(distrust, "native extensions", len(_items(trust, "native_extensions")))
    against(distrust, "modules with items taken on trust", len(_items(trust, "on_trust_by_module")))
    against(distrust, "axioms used", len(_items(report, "axioms", absent_is_empty=True)))
    against(
        distrust,
        "axioms used by dependencies",
        len(_items(report, "axioms_only_in_dependencies", absent_is_empty=True)),
    )

    # AnTT's own word comes last and decides alone: whatever it holds against the project is a
    # failure here too, also where none of the counts above knows a name for it.
    if not trust["clean"] and not distrust:
        distrust["other trust"] = 1
    if (status != 0 or report["verdict"] != "accepted") and not failures and not distrust:
        failures["other refusals"] = 1

    antt = report.get("antt")
    build = antt.get("kernel_build") if isinstance(antt, dict) else None
    numbers = {
        "build": build if isinstance(build, str) and _BUILD.fullmatch(build) else "not told",
        "libraries": len(libraries),
        "modules": len(modules),
        "admitted": _count(sums.get("admitted")),
    }
    return (
        [f"{label}: {count}" for label, count in failures.items()],
        [f"{label}: {count}" for label, count in distrust.items()],
        numbers,
    )


def check(antt: Path, project: Path, timeout: float, folder: Path) -> tuple[int, list[str]]:
    """The exit status and the summary's lines for one run."""
    try:
        failures, distrust, numbers = judge(*run(antt, project, timeout, folder))
    except NoResult as reason:
        return NO_RESULT, ["strict check: NO RESULT", f"  {reason}"]
    lines = [f"  {name}: {value}" for name, value in numbers.items()]
    if not failures and not distrust:
        return PASS, ["strict check: PASS", *lines]
    if failures:
        lines += ["not accepted:", *(f"  {line}" for line in failures)]
    if distrust:
        lines += ["trust that a strict check does not allow:", *(f"  {line}" for line in distrust)]
    return FAIL, ["strict check: DOES NOT PASS", *lines]


def _seconds(text: str) -> float:
    value = float(text)
    if not 0 < value <= 24 * 60 * 60:
        raise ValueError
    return value


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="strict.py",
        description="Pass a project only if AnTT accepts it in full, here and now.",
    )
    parser.add_argument("--antt", type=Path, required=True, help="the antt program, by its path")
    parser.add_argument(
        "--timeout",
        type=_seconds,
        default=DEFAULT_TIMEOUT,
        help="the most seconds the run may take (default: %(default)s)",
    )
    parser.add_argument(
        "--save",
        type=Path,
        metavar="DIR",
        help="an existing folder outside the project, to keep report.json and stderr.txt in",
    )
    parser.add_argument("project", type=Path, help="the folder that holds antt-project.json")
    args = parser.parse_args(argv)

    if args.save is None:
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
            status, lines = check(args.antt, args.project, args.timeout, Path(folder))
    elif not args.save.is_dir() or args.save.resolve().is_relative_to(args.project.resolve()):
        parser.error("--save takes an existing folder outside the project")
    else:
        status, lines = check(args.antt, args.project, args.timeout, args.save)
    print("\n".join(lines))
    return status


if __name__ == "__main__":
    sys.exit(main())
