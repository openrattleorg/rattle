#!/usr/bin/env python3
"""Cache the Rattle library's checked interfaces and O3 bodies, never user code."""
from pathlib import Path
from tempfile import TemporaryDirectory
import argparse
import hashlib
import os
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[3]
LIB = ROOT / "rattle/library"
CRATES = {
    "core": (),
    "os": ("core",),
    "global": ("core",),
    "access": ("core", "os"),
    "alloc": ("core", "global"),
    "heap": ("core", "os", "access", "alloc"),
    "std": ("core", "os", "access", "heap", "global", "alloc"),
}


def key_for(compiler):
    # The files are compiled together. A change anywhere in this small set
    # invalidates all of them, including interfaces of dependent crates.
    digest = hashlib.sha256(Path(__file__).read_bytes())
    digest.update(hashlib.sha256(compiler.read_bytes()).digest())
    for name in CRATES:
        for source in sorted((LIB / name / "src").rglob("*")):
            if source.is_file():
                digest.update(os.fsencode(source.relative_to(LIB)) + b"\0")
                digest.update(hashlib.sha256(source.read_bytes()).digest())
    return digest.hexdigest()


def compile_library(compiler, directory):
    for name, deps in CRATES.items():
        flags = ["--crate-name", name, "--library-crates", ",".join(CRATES)]
        for dep in deps:
            flags += ["--interface", directory / f"{dep}.rti",
                      "--codegen-interface", directory / f"{dep}.rtc"]
        for step, suffix in (("interface", "rti"), ("bodies", "rtb")):
            args = [compiler, step, *flags, "--output", directory / f"{name}.{suffix}"]
            if step == "interface":
                args += ["--codegen-output", directory / f"{name}.rtc"]
            subprocess.run([*args, LIB / name / "src/lib.rt"], check=True,
                           cwd=ROOT / "rattle", stdout=sys.stderr)


def complete(path):
    return all((path / f"{name}.{suffix}").is_file()
               for name in CRATES for suffix in ("rti", "rtc", "rtb"))


def prepare(compiler, cache):
    ident = key_for(compiler)
    target = cache / ident
    if not complete(target):
        cache.mkdir(exist_ok=True, parents=True)
        with TemporaryDirectory(dir=cache) as tmp:
            work = Path(tmp) / "library"
            work.mkdir()
            compile_library(compiler, work)
            if not complete(work) or key_for(compiler) != ident:
                raise RuntimeError("Rattle or its library changed during compilation")
            try:
                work.rename(target)
            except OSError:
                if not complete(target):
                    raise
    return target


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("compiler", nargs="?", type=Path, default=ROOT / "build/rattle")
    args = parser.parse_args()
    print(prepare(args.compiler.resolve(), ROOT / "build/arm64-library"))
