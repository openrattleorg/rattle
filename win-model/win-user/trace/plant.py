# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""plant.py WIN-TRACE FOLDER: changes one thing in the traces that `record.py` wrote, and checks that `win-trace` stops there.

A checker that allows everything would pass every recorded trace too. Each change below is something that Windows must not do,
or that a program must not do. The unchanged trace has to pass first.
"""

import os
import subprocess
import sys
import tempfile


def run(tool, lines):
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "planted.trace")
        with open(path, "w", encoding="ascii", newline="\n") as file:
            file.write("\n".join(lines) + "\n")
        done = subprocess.run([os.path.abspath(tool), path], capture_output=True, text=True)
        return done.returncode, done.stdout.strip()


def calls(lines, name):
    """The start and the finish of each call of a function, as line numbers."""
    for i, line in enumerate(lines):
        words = line.split(" ")
        if words[0] == "start" and words[2] == name:
            for j in range(i + 1, len(lines)):
                if lines[j].split(" ")[:2] == ["finish", words[1]]:
                    yield i, j
                    break


def result(lines, at, new):
    words = lines[at].split(" ")
    words[2] = str(new)
    lines[at] = " ".join(words)


def output(lines, at, index, change):
    words = lines[at].split(" ")
    for k, word in enumerate(words[3:], 3):
        if word.startswith(f"{index}:"):
            words[k] = f"{index}:" + change(bytes.fromhex(word.split(":")[1])).hex()
            lines[at] = " ".join(words)
            return
    raise ValueError(f"line {at + 1} has no output {index}")


def good(lines, name):
    return [(i, j) for i, j in calls(lines, name) if lines[j].split(" ")[2] not in ("0", str(2**64 - 1), str(2**32 - 1))]


def same_handle(lines):
    first, second = good(lines, "CreateFileW")[0][1], good(lines, "ReOpenFile")[0][1]
    result(lines, second, lines[first].split(" ")[2])
    return second


def odd_handle(lines):
    at = good(lines, "CreateFileW")[0][1]
    result(lines, at, int(lines[at].split(" ")[2]) + 1)
    return at


def past_the_end(lines):
    i, at = good(lines, "ReadFile")[0]
    room = int(lines[i].split(" ")[4].split(":")[1])
    output(lines, at, 1, lambda data: data.ljust(room, b"a") + b"a")
    return at


def wrong_count(lines):
    """It says that it read one byte more than it wrote."""
    at = good(lines, "ReadFile")[0][1]
    output(lines, at, 3, lambda data: bytes([data[0] + 1]) + data[1:])
    return at


def changed_input(lines):
    at = good(lines, "WriteFile")[0][1]
    lines[at] += " 1:00"
    return at


def closed_twice(lines):
    i, j = good(lines, "CloseHandle")[0]
    lines[j + 1 : j + 1] = [lines[i], lines[j]]
    return j + 1


def used_after_close(lines):
    i, j = good(lines, "CloseHandle")[0]
    lines[j + 1 : j + 1] = ["start 0 FlushFileBuffers " + lines[i].split(" ")[3], "finish 0 1"]
    return j + 1


def overlap(lines):
    first, second = (j for _, j in good(lines, "VirtualAlloc")[2:4])
    result(lines, second, lines[first].split(" ")[2])
    return second


def freed_twice(lines):
    i, j = good(lines, "VirtualFree")[0]
    lines[j + 1 : j + 1] = [lines[i], lines[j]]
    return j + 1


def clock_back(lines):
    at = list(calls(lines, "QueryPerformanceCounter"))[-1][1]
    output(lines, at, 0, lambda data: bytes(8))
    return at


def new_process(lines):
    at = list(calls(lines, "GetCurrentProcessId"))[1][1]
    result(lines, at, 4)
    return at


def lost_error(lines):
    at = list(calls(lines, "GetLastError"))[-1][1]
    result(lines, at, 5)
    return at


def poll_count(lines):
    at = list(calls(lines, "WSAPoll"))[0][1]
    result(lines, at, 3)
    return at


def socket_closed_as_handle(lines):
    i = list(calls(lines, "closesocket"))[0][0]
    lines[i] = lines[i].replace("closesocket", "CloseHandle")
    return i


def closed_under_a_wait(lines):
    """The main thread closes the handle of a thread that it waits for, before the wait has returned."""
    i, _ = list(calls(lines, "WaitForSingleObject"))[-1]
    lines[i + 1 : i + 1] = ["start 1 CloseHandle " + lines[i].split(" ")[3]]
    lines[:] = [line for line in lines if line != "leave 1"]
    return next(k for k, line in enumerate(lines) if line.startswith("start 1 CloseHandle"))


PLANTS = [
    ("files", same_handle), ("files", odd_handle), ("files", past_the_end), ("files", wrong_count), ("files", changed_input),
    ("files", closed_twice), ("files", used_after_close), ("memory", overlap), ("memory", freed_twice), ("time", clock_back),
    ("process", new_process), ("process", lost_error), ("sockets", poll_count), ("sockets", socket_closed_as_handle),
    ("waits", closed_under_a_wait),
]  # fmt: skip


def main():
    if len(sys.argv) != 3:
        print("usage: plant.py WIN-TRACE FOLDER", file=sys.stderr)
        return 2
    missed = 0
    for case, plant in PLANTS:
        with open(os.path.join(sys.argv[2], case + ".trace"), encoding="ascii") as file:
            lines = file.read().splitlines()
        code, said = run(sys.argv[1], lines)
        if code != 0:
            print(f"{case}: the unchanged trace fails: {said[-300:]}")
            return 1
        at = plant(lines)
        code, said = run(sys.argv[1], lines)
        caught = code == 1 and f"planted.trace:{at + 1}: not " in said
        missed += not caught
        why = said.split(": not ", 1)[-1][:60] if caught else f"MISSED at line {at + 1}: {said[-300:]}"
        print(f"{case}, {plant.__name__}: {why}")
    print(f"{len(PLANTS) - missed} of {len(PLANTS)} changes were caught")
    return 1 if missed else 0


if __name__ == "__main__":
    sys.exit(main())
