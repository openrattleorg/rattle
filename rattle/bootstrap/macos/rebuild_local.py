#!/usr/bin/env python3
"""Rebuild the local Apple Silicon compiler from the installed one. No downloads."""
from pathlib import Path
from tempfile import TemporaryDirectory
import argparse
import filecmp
import os
import platform
import subprocess as sp
import sys

import build_rattle
import prepare_std

HERE = Path(__file__).resolve().parent
BUILD = HERE.parents[2] / "build"


def run(script, *args):
    sp.run([sys.executable, "-B", HERE / script, *args], check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("-j", "--jobs", type=int, default=os.cpu_count() or 1)
    jobs = parser.parse_args().jobs
    if jobs <= 0 or platform.system() != "Darwin" or platform.machine() != "arm64":
        sys.exit("Use a positive job count and a native Apple Silicon shell.")
    compiler = BUILD / "rattle"
    library = BUILD / "libantt_facade.dylib"
    if not compiler.exists() or not library.exists():
        sys.exit("Put rattle and libantt_facade.dylib in build/ first (from a release or self-host).")
    if not (HERE.parents[2] / "antt/target/release/antt").exists():
        sys.exit("Build antt first: cargo build --release --manifest-path antt/Cargo.toml")
    run("generate_mounts.py")
    run("generate_sources.py")
    with TemporaryDirectory(dir=BUILD, prefix="bootstrap-") as tmp:
        for stage in (1, 2, 3):
            print(f"Building stage {stage} with {compiler}", flush=True)
            prev = compiler
            compiler, _ = build_rattle.build_rattle_stage(
                prev, Path(tmp) / str(stage), jobs=jobs, dylib_source=library)
            sp.run(["codesign", "--verify", compiler], check=True)
            run("check_native.py", compiler)
        if not filecmp.cmp(prev, compiler, shallow=False):
            sys.exit("The two self-hosted builds differ. Keeping the current compiler.")
        print("Self-hosted builds match", build_rattle.sha256_file(compiler), flush=True)
        prepare_std.prepare(compiler, BUILD / "arm64-library")
        os.replace(compiler, BUILD / "rattle")
    print(BUILD / "rattle")


if __name__ == "__main__":
    main()
