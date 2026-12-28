#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Builds an app of `worker` with rustc alone: the folder it writes is a whole Worker.

    python3 build.py APP.rt OUTPUT_DIRECTORY

It needs the target: rustup target add wasm32-unknown-unknown
"""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
LIBRARIES = ["http", "http2", "runtime", "server", "json", "worker"]

ENTRY = """import app from "./app.wasm";
import { host } from "./worker.js";
export default host(app);
"""


def compile_app(app, output, *, native=False):
    """The program `app`, linked to the libraries: a Wasm module, or with `native` a program for this machine."""
    with tempfile.TemporaryDirectory() as work:
        flags = ["rustc", "--edition=2024", "-Dwarnings", "-L", work]
        if not native:
            flags += ["--target=wasm32-unknown-unknown", "-Copt-level=z", "-Cpanic=abort"]
        # Rust embeds source locations in panic messages, even after stripping.
        flags.append(f"--remap-path-prefix={HERE.parent}=stack")
        for name in LIBRARIES:
            library = Path(work) / f"lib{name}.rlib"
            subprocess.run([*flags, "--crate-type=rlib", "--crate-name", name, HERE.parent / name / "src/lib.rt", "-o", library], check=True)
            flags += ["--extern", f"{name}={library}"]
        if not native:
            flags += ["--crate-type=cdylib", "-Clto", "-Cstrip=symbols"]
        subprocess.run([*flags, app, "-o", output], check=True)


def build(app, directory):
    directory.mkdir(parents=True, exist_ok=True)
    compile_app(app, directory / "app.wasm")
    shutil.copyfile(HERE / "src/worker.js", directory / "worker.js")
    (directory / "index.js").write_text(ENTRY)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: python3 build.py APP.rt OUTPUT_DIRECTORY")
    build(Path(sys.argv[1]), Path(sys.argv[2]))
