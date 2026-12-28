# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Rebuild the Rattle half of the Windows compiler twice with the same host DLL."""
import argparse
import filecmp
from pathlib import Path
import shutil
import subprocess

LIBRARIES = "core,os,access,heap,global,alloc,std"
TARGET = ["--target", "x86_64-windows", "--library-crates", LIBRARIES]


def compare(first, second):
    if not filecmp.cmp(first, second, shallow=False):
        raise SystemExit(f"different bytes: {first} and {second}")


def build(seed, sources, out, whole=False, check=False):
    out.mkdir()
    compiler = seed / "rattle.exe"
    dll = out / "rattle_host.dll"
    shutil.copyfile(seed / dll.name, dll)
    inputs = []
    code = "bodies" if whole else "object"
    for row in (sources / "plan").read_text(encoding="utf-8").splitlines():
        crate, root, *deps = row.split()
        print(out.name, crate, flush=True)
        args = []
        for dep in deps:
            args.extend(["--interface", dep + ".interface", "--codegen-interface", dep + ".codegen-interface"])
        for step in ("interface", "codegen-interface", code):
            filename = f"{crate}.{step}"
            flags = ["--baseline"] if step == "object" else []
            subprocess.run([compiler, step, *TARGET, "--crate-name", crate, "--output", filename,
                            *args, *flags, sources / root], cwd=out, check=True)
            if check:
                compare(seed / filename, out / filename)
        inputs.append(f"{crate}.{code}")

    # Match bootstrap/windows.sh: the entry crate first, then the other objects in C locale order.
    inputs.remove(f"rattle.{code}")
    objects = sorted(inputs)
    if whole:
        subprocess.run([compiler, "object", *TARGET, "--crate-name", "rattle", "--output", "rattle.object",
                        "-O3", "--whole-program", "--no-fallback", "rattle.bodies", *objects], cwd=out, check=True)
        if check:
            compare(seed / "rattle.object", out / "rattle.object")
        objects = []
    subprocess.run([compiler, "link", "--unproved", *TARGET, "--crate-name", "rattle",
                    "--image", dll.name, "--output", "rattle.exe", "rattle.object", *objects],
                   cwd=out, check=True)
    subprocess.run([out / "rattle.exe", "--help"], cwd=out, check=True, stdout=subprocess.DEVNULL)
    if check:
        compare(seed / "rattle.exe", out / "rattle.exe")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("seed", "sources", "work"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--whole-program", action="store_true", help="use strict whole-program -O3 for both builds")
    args = parser.parse_args()
    work = args.work.resolve()
    work.mkdir()
    first = work / "first"
    build(args.seed.resolve(), args.sources.resolve(), first, whole=args.whole_program)
    build(first, args.sources.resolve(), work / "second", whole=args.whole_program, check=True)
    print("Both Windows builds wrote identical interfaces, objects and rattle.exe")


if __name__ == "__main__":
    main()
