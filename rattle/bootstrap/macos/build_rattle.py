#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
"""Native Apple Silicon macOS multi-stage builder for Rattle.

Orchestrates:
  - Fast parallel per-crate compilation (`interface`, `codegen-interface`, `mir`, `shims`)
  - Native `aarch64-apple-darwin` `libantt_facade.dylib` build with exported `rattle_shim_*`
  - Direct ARM64 Mach-O linking (`arm64-link`)
  - Full Stage 2 -> Stage 3 -> Stage 4 byte-for-byte fixed-point self-hosting
"""

from __future__ import annotations

import argparse
import concurrent.futures
import hashlib
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

MACOS_DIR = Path(__file__).resolve().parent
RATTLE_DIR = MACOS_DIR.parents[1]
REPO_DIR = RATTLE_DIR.parent
sys.path.insert(0, str(MACOS_DIR))
import generate_sources as gs  # noqa: E402

LIBRARY_CRATES = "core,os,access,heap,global,alloc,std"


def crate_name(crate: str) -> str:
    return re.split(r"[/:]", crate)[-1]


def run_step(
    compiler: Path,
    out_dir: Path,
    crate: str,
    step: str,
    extra_args: list[str],
    deps: list[str] | None = None,
) -> Path:
    cname = crate_name(crate)
    out_file = out_dir / f"{cname}.{step}"
    cmd = [
        str(compiler),
        step,
        "--library-crates",
        LIBRARY_CRATES,
        "--crate-name",
        cname,
        "--output",
        str(out_file),
    ]
    if deps is not None:
        for d in deps:
            dn = crate_name(d)
            cmd += [
                "--interface",
                str(out_dir / f"{dn}.interface"),
                "--codegen-interface",
                str(out_dir / f"{dn}.rtc"),
            ]
    cmd += extra_args
    res = subprocess.run(cmd, cwd=RATTLE_DIR, capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(
            f"{step} failed for {crate} (rc={res.returncode}):\n"
            f"CMD: {' '.join(cmd)}\n"
            f"STDOUT:\n{res.stdout}\nSTDERR:\n{res.stderr}"
        )
    return out_file


def compile_graph(
    compiler: Path,
    target_crate: str,
    out_dir: Path,
    jobs: int = 8,
    skip_existing: bool = False,
) -> list[str]:
    """Compile interface, codegen-interface, and mir for `target_crate` and all its deps."""
    out_dir.mkdir(parents=True, exist_ok=True)
    crates = gs.all_crates(target_crate)
    dep_map = {c: gs.deps_of(c) for c in crates}
    root_map = {c: str(gs.crate_root(c)) for c in crates}

    # Build interfaces in topological waves (so every crate's deps finish before it starts)
    done_iface: set[str] = set()
    remaining = list(crates)
    t0 = time.monotonic()

    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as ex:
        mir_futures: dict[str, concurrent.futures.Future] = {}

        def do_iface(c: str) -> str:
            cname = crate_name(c)
            iface = out_dir / f"{cname}.interface"
            ciface = out_dir / f"{cname}.rtc"
            if skip_existing and iface.exists() and ciface.exists():
                return c
            run_step(
                compiler,
                out_dir,
                c,
                "interface",
                ["--codegen-output", str(ciface), root_map[c]],
                dep_map[c],
            )
            return c

        def do_mir(c: str) -> str:
            cname = crate_name(c)
            mir_file = out_dir / f"{cname}.mir"
            if skip_existing and mir_file.exists():
                return c
            run_step(compiler, out_dir, c, "mir", [root_map[c]], dep_map[c])
            return c

        wave = 0
        while remaining:
            ready = [c for c in remaining if all(d in done_iface for d in dep_map[c])]
            if not ready:
                raise RuntimeError(f"Dependency cycle in remaining crates: {remaining[:5]}")
            wave += 1
            print(
                f"[build] wave {wave}: {len(ready)} crate(s) ({', '.join(crate_name(c) for c in ready[:5])}{'...' if len(ready) > 5 else ''})",
                flush=True,
            )
            iface_futs = {ex.submit(do_iface, c): c for c in ready}
            for fut in concurrent.futures.as_completed(iface_futs):
                c = fut.result()
                done_iface.add(c)
                # As soon as interfaces are ready, kick off MIR generation in background!
                mir_futures[c] = ex.submit(do_mir, c)
            remaining = [c for c in remaining if c not in done_iface]

        # Wait for all MIR jobs
        mir_done = 0
        for fut in concurrent.futures.as_completed(mir_futures.values()):
            fut.result()
            mir_done += 1
            if mir_done % 25 == 0 or mir_done == len(crates):
                dt = time.monotonic() - t0
                print(f"[build] mir: {mir_done}/{len(crates)} ({dt:.1f}s)", flush=True)

    return crates


def build_facade_dylib(shims_file: Path, out_dylib: Path) -> None:
    """Build native Apple Silicon `libantt_facade.dylib` exporting all `rattle_shim_*` symbols."""
    ws = REPO_DIR / "build" / "macos-facade-dylib"
    facade_pkg = ws / "facade-pkg"
    ws.mkdir(parents=True, exist_ok=True)
    facade_pkg.mkdir(parents=True, exist_ok=True)

    # Symlink antt and compiler/antt-facade
    antt_link = ws / "antt"
    if antt_link.is_symlink() or antt_link.exists():
        antt_link.unlink()
    antt_link.symlink_to(REPO_DIR / "antt")

    facade_src_link = facade_pkg / "src"
    if facade_src_link.is_symlink() or facade_src_link.exists():
        facade_src_link.unlink()
    facade_src_link.symlink_to(RATTLE_DIR / "compiler" / "antt-facade" / "src")

    # antt's Cargo.lock pins the outside crates. Cargo adds these two packages to it, so not `--locked`.
    shutil.copy2(REPO_DIR / "antt" / "Cargo.lock", ws / "Cargo.lock")
    shutil.copy2(shims_file, ws / "antt.shims")

    # Inner rlib package: `antt-facade` (exposed as `::antt_facade::*` to `antt.shims`!)
    antt_crates = REPO_DIR / "antt" / "crates"
    (facade_pkg / "Cargo.toml").write_text(
        f"""[package]
name = "antt-facade"
version = "0.1.0"
edition = "2024"

[lib]
path = "src/lib.rs"

[dependencies]
antt-elab = {{ path = "{antt_crates}/antt-elab" }}
antt-meter = {{ path = "{antt_crates}/antt-meter" }}
antt-native = {{ path = "{antt_crates}/antt-native" }}
antt-process-sys = {{ path = "{antt_crates}/antt-process-sys" }}
antt-terms = {{ path = "{antt_crates}/antt-terms" }}
antt-text = {{ path = "{antt_crates}/antt-text" }}
""",
        encoding="utf-8",
    )

    # Outer cdylib package: `antt-facade-dylib` exporting `libantt_facade.dylib`
    (ws / "Cargo.toml").write_text(
        """[package]
name = "antt-facade-dylib"
version = "0.1.0"
edition = "2024"

[lib]
name = "antt_facade"
crate-type = ["cdylib"]
path = "lib.rs"

[dependencies]
antt-facade = { path = "facade-pkg" }

[workspace]
members = [".", "facade-pkg"]

[profile.release]
lto = "thin"
codegen-units = 4
overflow-checks = true
package.antt-appendvec.debug-assertions = true
""",
        encoding="utf-8",
    )

    (ws / "lib.rs").write_text(
        """//! Native macOS Apple Silicon dynamic library exporting `antt-facade` + `rattle_shim_*`.

pub extern crate antt_facade;

#[path = "antt.shims"]
pub mod shims;
""",
        encoding="utf-8",
    )

    target_dir = REPO_DIR / "build" / "cargo-macos-facade"
    print(f"[facade] building native Apple Silicon libantt_facade.dylib...", flush=True)
    cmd = [
        "cargo",
        "build",
        "--release",
        "--manifest-path",
        str(ws / "Cargo.toml"),
        "--target-dir",
        str(target_dir),
    ]
    res = subprocess.run(cmd, cwd=REPO_DIR / "antt", capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(f"libantt_facade.dylib was not built:\n{res.stdout}\n{res.stderr}")

    built = target_dir / "release" / "libantt_facade.dylib"
    out_dylib.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(built, out_dylib)

    # Set install name to @loader_path/libantt_facade.dylib and ad-hoc sign
    subprocess.run(
        ["install_name_tool", "-id", "@loader_path/libantt_facade.dylib", str(out_dylib)],
        check=True,
    )
    subprocess.run(["codesign", "-f", "-s", "-", str(out_dylib)], check=True, capture_output=True)

    # Verify exported rattle_shim_* symbols
    nm = subprocess.run(["nm", "-gU", str(out_dylib)], capture_output=True, text=True, check=True)
    shims = [l for l in nm.stdout.splitlines() if "_rattle_shim_" in l]
    print(
        f"[facade] built {out_dylib} ({out_dylib.stat().st_size:,} bytes, {len(shims)} exported rattle_shim_* symbols)",
        flush=True,
    )
    if not shims:
        raise RuntimeError("No _rattle_shim_* symbols exported from libantt_facade.dylib!")


def link_stage(
    compiler: Path,
    stage_dir: Path,
    crates: list[str],
    main_crate: str,
    out_bin: Path,
    foreign_dylib: str | None = None,
    target: str = "arm64-macos",
) -> Path:
    mir_files = [str(stage_dir / f"{crate_name(c)}.mir") for c in crates]
    cmd = [
        str(compiler),
        "arm64-link",
        "--unproved",
        "--target",
        target,
        "--library-crates",
        LIBRARY_CRATES,
        "--crate-name",
        main_crate,
        "--output",
        str(out_bin),
    ]
    if foreign_dylib is not None:
        cmd += ["--image", foreign_dylib]
    cmd += mir_files
    t0 = time.monotonic()
    res = subprocess.run(cmd, cwd=RATTLE_DIR, capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(
            f"arm64-link failed for {main_crate} (rc={res.returncode}):\n"
            f"STDOUT:\n{res.stdout}\nSTDERR:\n{res.stderr}"
        )
    dt = time.monotonic() - t0
    print(f"[link] built {out_bin} ({out_bin.stat().st_size:,} bytes in {dt:.2f}s)", flush=True)
    return out_bin


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        while chunk := f.read(1 << 20):
            h.update(chunk)
    return h.hexdigest()


def compile_rattle(compiler: Path, stage_dir: Path, jobs: int, skip_existing: bool = False) -> tuple[Path, Path]:
    """Build `rattle` for macOS, and the Rust source of the library that it loads. Any host can do this."""
    crates = compile_graph(compiler, "compiler/cli/rattle", stage_dir, jobs=jobs, skip_existing=skip_existing)

    # Generate antt.shims from compiler/antt
    antt_deps = gs.deps_of("compiler/antt")
    shims_file = run_step(
        compiler,
        stage_dir,
        "compiler/antt",
        "shims",
        [str(gs.crate_root("compiler/antt"))],
        antt_deps,
    )
    print(f"[shims] generated {shims_file} ({shims_file.stat().st_size:,} bytes)", flush=True)

    out_bin = stage_dir / "rattle"
    link_stage(
        compiler,
        stage_dir,
        crates,
        "rattle",
        out_bin,
        foreign_dylib="@loader_path/libantt_facade.dylib",
    )
    return out_bin, shims_file


def build_rattle_stage(
    compiler: Path,
    stage_dir: Path,
    jobs: int,
    dylib_source: Path | None = None,
    skip_existing: bool = False,
) -> tuple[Path, Path]:
    out_bin, shims_file = compile_rattle(compiler, stage_dir, jobs, skip_existing)
    stage_dylib = stage_dir / "libantt_facade.dylib"
    if dylib_source is not None and dylib_source.exists():
        shutil.copy2(dylib_source, stage_dylib)
    else:
        build_facade_dylib(shims_file, stage_dylib)
    return out_bin, stage_dylib


def install_if_same(s3_bin: Path, s4_bin: Path, dylib: Path) -> None:
    h3 = sha256_file(s3_bin)
    h4 = sha256_file(s4_bin)
    print(f"[fixed-point] stage3 sha256 = {h3}", flush=True)
    print(f"[fixed-point] stage4 sha256 = {h4}", flush=True)
    if h3 != h4:
        raise RuntimeError(f"Stage 3 and Stage 4 binaries differ! ({h3} != {h4})")
    print("[fixed-point] SUCCESS: Stage 3 == Stage 4 BYTE-FOR-BYTE IDENTICAL!", flush=True)

    final_bin = REPO_DIR / "build" / "rattle"
    final_dylib = REPO_DIR / "build" / "libantt_facade.dylib"
    shutil.copy2(s4_bin, final_bin)
    shutil.copy2(dylib, final_dylib)
    os.chmod(final_bin, 0o755)
    print(f"[install] installed {final_bin} and {final_dylib}", flush=True)


def main() -> None:
    ap = argparse.ArgumentParser(description="Native macOS ARM64 multi-stage Rattle builder")
    sub = ap.add_subparsers(dest="cmd", required=True)

    p_check = sub.add_parser("check-crate", help="Compile interface + codegen-interface + mir for a crate")
    p_check.add_argument("compiler", type=Path)
    p_check.add_argument("crate")
    p_check.add_argument("out_dir", type=Path)
    p_check.add_argument("-j", "--jobs", type=int, default=8)
    p_check.add_argument("--skip-existing", action="store_true")

    p_stage = sub.add_parser("build-rattle", help="Build full rattle compiler + libantt_facade.dylib")
    p_stage.add_argument("compiler", type=Path)
    p_stage.add_argument("stage_dir", type=Path)
    p_stage.add_argument("-j", "--jobs", type=int, default=8)
    p_stage.add_argument("--dylib", type=Path, default=None)
    p_stage.add_argument("--skip-existing", action="store_true")

    p_self = sub.add_parser("self-host", help="Run Stage 2 -> Stage 3 -> Stage 4 fixed-point self-hosting")
    p_self.add_argument("stage1_bootstrap", type=Path)
    p_self.add_argument("-j", "--jobs", type=int, default=8)

    p_cross = sub.add_parser("cross", help="Build rattle for macOS on any host, without libantt_facade.dylib")
    p_cross.add_argument("compiler", type=Path)
    p_cross.add_argument("stage_dir", type=Path)
    p_cross.add_argument("-j", "--jobs", type=int, default=8)

    p_rep = sub.add_parser("reproduce", help="Let the build/stage3/rattle that `cross` made build itself, and compare")
    p_rep.add_argument("-j", "--jobs", type=int, default=8)

    p_man = sub.add_parser("write-manifest", help="Write a Stage 0 crates.manifest for any crate target")
    p_man.add_argument("crate", help="Target crate (e.g. compiler/cli/bootstrap)")
    p_man.add_argument("output", type=Path, help="Output manifest path")

    args = ap.parse_args()
    if args.cmd == "check-crate":
        compile_graph(
            args.compiler.resolve(),
            args.crate,
            args.out_dir.resolve(),
            jobs=args.jobs,
            skip_existing=args.skip_existing,
        )
    elif args.cmd == "build-rattle":
        build_rattle_stage(
            args.compiler.resolve(),
            args.stage_dir.resolve(),
            jobs=args.jobs,
            dylib_source=args.dylib.resolve() if args.dylib else None,
            skip_existing=args.skip_existing,
        )
    elif args.cmd == "self-host":
        stage1 = args.stage1_bootstrap.resolve()
        s2_dir = REPO_DIR / "build" / "stage2"
        s3_dir = REPO_DIR / "build" / "stage3"
        s4_dir = REPO_DIR / "build" / "stage4"

        print("=== STAGE 2: stage1/bootstrap -> stage2/rattle ===", flush=True)
        s2_bin, s2_dylib = build_rattle_stage(stage1, s2_dir, jobs=args.jobs)

        print("=== STAGE 3: stage2/rattle -> stage3/rattle ===", flush=True)
        s3_bin, s3_dylib = build_rattle_stage(s2_bin, s3_dir, jobs=args.jobs, dylib_source=s2_dylib)

        print("=== STAGE 4: stage3/rattle -> stage4/rattle ===", flush=True)
        s4_bin, s4_dylib = build_rattle_stage(s3_bin, s4_dir, jobs=args.jobs, dylib_source=s2_dylib)

        install_if_same(s3_bin, s4_bin, s4_dylib)
    elif args.cmd == "cross":
        compile_rattle(args.compiler.resolve(), args.stage_dir.resolve(), jobs=args.jobs)
    elif args.cmd == "reproduce":
        s3_dir = REPO_DIR / "build" / "stage3"
        s3_bin, s3_dylib = s3_dir / "rattle", s3_dir / "libantt_facade.dylib"
        if not s3_dylib.exists():
            build_facade_dylib(s3_dir / "antt.shims", s3_dylib)
        s4_bin, s4_dylib = build_rattle_stage(
            s3_bin, REPO_DIR / "build" / "stage4", jobs=args.jobs, dylib_source=s3_dylib
        )
        install_if_same(s3_bin, s4_bin, s4_dylib)
    elif args.cmd == "write-manifest":
        crates = gs.all_crates(args.crate)
        lines = []
        for c in crates:
            deps = " ".join(crate_name(d) for d in gs.deps_of(c))
            line = f"{crate_name(c)} {gs.crate_root(c)}"
            if deps:
                line += f" {deps}"
            lines.append(line)
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"[manifest] wrote {args.output} ({len(lines)} crates)", flush=True)


if __name__ == "__main__":
    main()
