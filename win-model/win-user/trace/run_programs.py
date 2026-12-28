# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""run_programs.py WIN-TRACE PROGRAMS FOLDER [ROUNDS]: on Windows, records the programs of `programs/` into FOLDER with
`record_program.py` and follows each recording in the model.

PROGRAMS is the folder of the executables (`files.exe` and so on). `programs/README.md` says how to build them. Each program also
runs without the recorder first, and has to print and return the same with it. `files`, `network`, `process` and `threads` have to
be allowed. Each case of `wrong` has to stop at the call that is wrong, since a check that never fails shows nothing.
"""

import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
STATUS = {"files": 0, "network": 0, "process": 3, "threads": 0}
WRONG = {
    "closed-twice": "arguments): start 0 CloseHandle",
    "used-after-close": "arguments): start 0 FlushFileBuffers",
    "bad-method": "arguments): start 0 SetFilePointerEx",
    "overlapped": "arguments): start 0 CreateFileW",
    "closed-under-a-wait": "handleInUse): start 0 CloseHandle",
}


def run(command):
    """Runs it in a new empty folder, with an empty input and few variables. Gives its status and what it printed."""
    few = {key: os.environ[key] for key in ("SystemRoot", "TEMP", "TMP") if key in os.environ}
    with tempfile.TemporaryDirectory(prefix="win-user-") as folder:
        done = subprocess.run(command, cwd=folder, env=few, input=b"", capture_output=True, timeout=120)
        return done.returncode, done.stdout, done.stderr


def record(tool, program, trace, *arguments):
    """The reasons why the recording is not one of the program as it is, and what `win-trace` says of it."""
    plain = run([program, *arguments])
    watched = run([sys.executable, "-B", os.path.join(HERE, "record_program.py"), tool, trace, program, *arguments])
    followed = subprocess.run([tool, trace], capture_output=True, text=True)
    said = (followed.stdout + followed.stderr).strip()
    if watched != plain:
        return [f"it did {plain} alone and {watched} with the recorder"], followed.returncode, said
    return [], followed.returncode, said


def main():
    if len(sys.argv) not in (4, 5):
        print("usage: run_programs.py WIN-TRACE PROGRAMS FOLDER [ROUNDS]", file=sys.stderr)
        return 2
    tool, programs, folder = map(os.path.abspath, sys.argv[1:4])
    os.makedirs(folder, exist_ok=True)
    failed = 0
    called = set()
    for _ in range(int(sys.argv[4]) if len(sys.argv) == 5 else 1):
        if failed:
            break  # The trace stays, for a look.
        for name, status in STATUS.items():
            program, trace = os.path.join(programs, name + ".exe"), os.path.join(folder, name + ".trace")
            problems, answer, said = record(tool, program, trace)
            if run([program])[0] != status:
                problems.append(f"it does not end with {status}")
            if answer != 0:
                problems.append(said)
            with open(trace, encoding="ascii") as file:
                called |= {line.split(" ")[2].strip() for line in file if line.startswith("start ")}
            failed += bool(problems)
            print(f"{name}: {'; '.join(problems) or 'allowed'}")
    with tempfile.TemporaryDirectory(prefix="win-user-") as other:
        program = os.path.join(programs, "wrong.exe")
        for case, wanted in [("none", None), *WRONG.items()]:
            problems, answer, said = record(tool, program, os.path.join(other, case + ".trace"), case)
            if wanted is None and answer != 0:
                problems.append(said)
            if wanted is not None and (answer != 1 or wanted not in said):
                problems.append(f"not stopped: {said}")
            failed += bool(problems)
            print(f"wrong {case}: {'; '.join(problems) or ('allowed' if wanted is None else 'stopped')}")
    print(f"{len(called)} functions called by the four programs, {failed} failures")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
