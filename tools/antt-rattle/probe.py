#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Builds the crates of antt/ with the Rattle compiler, as far as they go.

  probe.py PACKAGE OUT [CRATE...]  each crate of antt/ (or only these and what they need), into the folder OUT
  probe.py list                    the crates in build order: folder, name and what each needs

PACKAGE is what .github/scripts/rattle_compiler.py fetch makes: rattle and std/. Nothing is proved.

known.txt says how far each crate gets that does not build yet, as CRATE|WHY. It has to be true in both
directions: a crate that fails otherwise than its line says is an error, and so is a line whose crate builds.
Whoever makes a crate go further also changes its line. For a crate that waits for another, the output also
names the errors that its macros already show.
"""
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ANTT = HERE.parent.parent / "antt"
KNOWN = HERE / "known.txt"

# The crates that antt/ takes from others. None is built here yet, so a crate that needs one waits for it.
OUTSIDE = {"libc", "mimalloc", "num-bigint", "serde_json"}
LIBRARIES = "core,os,access,heap,global,alloc,std"
# An error is printed as "error: .." or "error[CODE]: ..", with its place on the lines below.
ERROR = re.compile(r"^error(\[\w+\])?: .*", re.M)


class Crate:
    def __init__(self, folder, manifest):
        self.folder = folder
        self.package = manifest["package"]["name"]
        self.name = self.package.replace("-", "_")
        self.root = next((folder / p for p in (manifest.get("lib", {}).get("path", "src/lib.rs"), "src/main.rs")
                          if (folder / p).is_file()), None)
        self.library = self.root is not None and self.root.name != "main.rs"
        self.paths, self.outside = [], []
        # The tables under [target] are for macOS, Windows and builds that test antt, and are left out.
        for package, how in manifest.get("dependencies", {}).items():
            if isinstance(how, dict) and "path" in how:
                self.paths.append((folder / how["path"]).resolve())
            elif package in OUTSIDE:
                self.outside.append(package)
            else:
                raise SystemExit(f"probe.py: {self.package} needs {package}, which is not in OUTSIDE")


def crates(antt=ANTT):
    """Every member of the workspace and each crate below one, those that a crate needs before it."""
    found, order = {}, []

    def visit(folder, above=()):
        if folder in above:
            raise SystemExit(f"probe.py: {folder} needs itself")
        if folder in found:
            return
        manifest = folder / "Cargo.toml"
        if not manifest.is_file():
            raise SystemExit(f"probe.py: no {manifest}")
        crate = Crate(folder, tomllib.loads(manifest.read_text()))
        if crate.root is None:
            raise SystemExit(f"probe.py: {crate.package} has no src/lib.rs and no src/main.rs")
        for below in crate.paths:
            visit(below, (*above, folder))
        crate.deps = [found[p] for p in crate.paths]
        found[folder] = crate
        order.append(crate)

    for pattern in tomllib.loads((antt / "Cargo.toml").read_text())["workspace"]["members"]:
        folders = sorted(p.parent for p in antt.glob(pattern + "/Cargo.toml"))
        if not folders:
            raise SystemExit(f"probe.py: {pattern} in antt/Cargo.toml names no crate")
        for folder in folders:
            visit(folder.resolve())
    return order


def below(crate):
    """All the crates that one needs, each once, in build order."""
    seen = []
    for dep in crate.deps:
        for each in (*below(dep), dep):
            if each not in seen:
                seen.append(each)
    return seen


def first_error(text):
    found = ERROR.search(text)
    return found.group(0) if found else None


def why_it_waits(crate, failed):
    """What this crate cannot be built without, or None."""
    lacking = crate.outside + [d.package for d in crate.deps if d.package in failed]
    return "waits for " + ", ".join(lacking) if lacking else None


def disagreements(failed, known, tried):
    """What known.txt says wrongly about the crates that were tried."""
    wrong = []
    for package in tried:
        now, then = failed.get(package), known.get(package)
        if now and not then:
            wrong.append(f"{package} does not build, and known.txt has no line for it: {now}")
        elif then and not now:
            wrong.append(f"{package} builds now: delete its line in known.txt")
        elif now != then:
            wrong.append(f"{package} stops at something else than known.txt says: {now}")
    return wrong


def read_known(text):
    known = {}
    for line in text.splitlines():
        if line and not line.startswith("#"):
            package, bar, why = line.partition("|")
            if not bar or not why or package in known:
                raise SystemExit(f"probe.py: known.txt has a line that is no CRATE|WHY, or a crate twice: {line}")
            known[package] = why
    return known


class Build:
    def __init__(self, package, out):
        self.rattle, self.std = package / "rattle", package / "std"
        self.lib, self.log = out / "lib", out / "log"
        for folder in (self.lib, self.log):
            folder.mkdir(parents=True, exist_ok=True)

    def step(self, crate, step, *args):
        """One step of the compiler. Its output and what it cost go to the logs. The answer is why it failed, or None."""
        cost, log = self.log / f"{crate.name}.{step}.cost", self.log / f"{crate.name}.{step}"
        with open(log, "wb") as output:
            done = subprocess.run(
                ["/usr/bin/time", "-o", cost, "-f", "%e s %M KiB", self.rattle, step, "--library-crates", LIBRARIES,
                 "--crate-name", crate.name, *args], stdout=output, stderr=subprocess.STDOUT)
        if done.returncode == 0:
            return None
        return first_error(log.read_text(errors="replace")) or f"{step} ended with {done.returncode} and named no error"

    def files(self, crate, kind):
        return self.lib / f"{crate.name}.{kind}"

    def interfaces(self, deps):
        for lib in ("core", "alloc", "std"):
            yield from ("--interface", self.std / f"{lib}.rti", "--codegen-interface", self.std / f"{lib}.rtc")
        for dep in deps:
            yield from ("--interface", self.files(dep, "rti"), "--codegen-interface", self.files(dep, "rtc"))

    def ahead(self, crate, failed):
        """What a crate that waits would stop at next, each error once: its macros are written out, with what there is."""
        there = [d for d in crate.deps if d.package not in failed]
        self.step(crate, "expand", "--output", self.files(crate, "expanded"), *self.interfaces(there), crate.root)
        text = (self.log / f"{crate.name}.expand").read_text(errors="replace")
        errors = dict.fromkeys(found.group(0) for found in ERROR.finditer(text))
        return [e for e in errors if not e.startswith("error: nothing named ")]

    def build(self, crate):
        above = list(self.interfaces(crate.deps))
        exports = [self.std / f"{lib}.rtg" for lib in LIBRARIES.split(",")]
        exports += [self.files(dep, "rtg") for dep in below(crate)]
        return (
            self.step(crate, "interface", "--output", self.files(crate, "rti"),
                      "--codegen-output", self.files(crate, "rtc"), *above, crate.root)
            or self.step(crate, "bodies", "--output", self.files(crate, "rtb"),
                         "--export-output", self.files(crate, "rtg"), *above, crate.root)
            or self.step(crate, "object", "--output", self.files(crate, "rto"), self.files(crate, "rtb"), *exports))


def main(args):
    order = crates()
    if args == ["list"]:
        for crate in order:
            needs = [d.package for d in crate.deps] + crate.outside
            print(f"{os.path.relpath(crate.folder, ANTT)}:{crate.package}:{','.join(needs)}")
        return 0
    if len(args) < 2 or not (Path(args[0]) / "std/std.rti").is_file():
        print(__doc__, file=sys.stderr)
        return 2
    named = set(args[2:])
    if unknown := named - {c.package for c in order}:
        raise SystemExit(f"probe.py: no crate {', '.join(sorted(unknown))}")
    wanted = {c.package for top in order if top.package in named or not named for c in (*below(top), top)}
    build, failed, tried = Build(Path(args[0]).resolve(), Path(args[1]).resolve()), {}, []
    for crate in order:
        if crate.package not in wanted:
            continue
        tried.append(crate.package)
        waits = why_it_waits(crate, failed)
        why = waits or build.build(crate)
        if why:
            failed[crate.package] = why
        print(f"{crate.package}: {why or 'builds'}", flush=True)
        for error in build.ahead(crate, failed) if waits else ():
            print(f"    and then {error}", flush=True)
    wrong = disagreements(failed, read_known(KNOWN.read_text()), tried)
    for line in wrong:
        print(f"ERROR: {line}")
    print(f"probe.py: {len(tried) - len(failed)} of {len(tried)} crates build with Rattle, {len(wrong)} wrong in known.txt")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
