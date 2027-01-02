#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
"""One-command native ARM64 Linux (`aarch64-linux`) bootstrap and self-host driver for Rattle.

Builds `libantt_facade.so` (via Cargo, offline-capable with `antt/Cargo.lock`) and compiles
all 210 Rattle compiler crates in topological waves into a dynamic-PIE `aarch64-linux`
`rattle` binary (`$ORIGIN/libantt_facade.so`, ARMv8.0-A zero-LSE, `NT_GNU_BUILD_ID`).

Supports:
  - `bootstrap`: single-stage build from an existing `rattle` seed (native ARM64 Linux or macOS cross-link)
  - `self-host`: full 2-stage native ARM64 Linux self-host verifying byte-for-byte fixed point
                 (`stage1/rattle == stage2/rattle` and `stage1/antt.shims == stage2/antt.shims`)

Examples:
  # Native 2-stage fixed-point self-host on ARM64 Linux (or inside linux/arm64 Docker):
  python3 rattle/bootstrap/linux-arm64/build_rattle_linux.py self-host \
      --compiler build/linux-rattle/rattle -j 8

  # Single-stage build reusing an existing libantt_facade.so:
  python3 rattle/bootstrap/linux-arm64/build_rattle_linux.py bootstrap \
      --compiler build/linux-rattle/rattle --so build/linux-rattle/libantt_facade.so \
      --out-dir build/linux-rattle-next -j 8
"""

import argparse
import concurrent.futures
import hashlib
import os
import platform
import shutil
import subprocess
import sys
import time
from pathlib import Path

LINUX_BOOT_DIR = Path(__file__).resolve().parent
RATTLE_DIR = LINUX_BOOT_DIR.parents[1]
REPO_DIR = RATTLE_DIR.parent
MACOS_BOOT_DIR = RATTLE_DIR / "bootstrap" / "macos"

sys.path.insert(0, str(MACOS_BOOT_DIR))
import build_rattle as br  # noqa: E402
import generate_sources as gs  # noqa: E402

LIBRARY_CRATES = "core,os,access,heap,global,alloc,std"


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        while True:
            chunk = f.read(1 << 20)
            if not chunk:
                break
            h.update(chunk)
    return h.hexdigest()


def ensure_generated_sources(antt_bin: Path | None) -> None:
    """Write the 3 computed compiler crates under `rattle/build/`. Old ones may not match the sources."""
    if antt_bin is None:
        default_antt = REPO_DIR / "antt/target/release/antt"
        if not default_antt.exists():
            print("[gen] building standalone `antt` binary via cargo...", flush=True)
            subprocess.run(
                ["cargo", "build", "--release", "--locked", "--manifest-path", str(REPO_DIR / "antt/Cargo.toml")],
                check=True,
            )
        antt_bin = default_antt
    print(f"[gen] generating compiler sources using {antt_bin}...", flush=True)
    gs.generate_table_listings(antt_bin)
    gs.generate_logic_hashes()
    gs.generate_source_hash()


def build_facade_so(shims_file: Path, out_so: Path, offline: bool = False) -> None:
    """Build native `aarch64-linux` `libantt_facade.so` exporting all `rattle_shim_*` symbols."""
    ws = REPO_DIR / "build" / "linux-facade-so"
    facade_pkg = ws / "facade-pkg"
    ws.mkdir(parents=True, exist_ok=True)
    facade_pkg.mkdir(parents=True, exist_ok=True)

    antt_link = ws / "antt"
    if antt_link.is_symlink() or antt_link.exists():
        antt_link.unlink()
    antt_link.symlink_to(REPO_DIR / "antt")

    facade_src_link = facade_pkg / "src"
    if facade_src_link.is_symlink() or facade_src_link.exists():
        facade_src_link.unlink()
    facade_src_link.symlink_to(RATTLE_DIR / "compiler/antt-facade/src")

    shutil.copy2(REPO_DIR / "antt/Cargo.lock", ws / "Cargo.lock")
    shutil.copy2(shims_file, ws / "antt.shims")

    antt_crates = REPO_DIR / "antt/crates"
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

    (ws / "Cargo.toml").write_text(
        """[package]
name = "antt-facade-so"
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
        """//! Native ARM64 Linux shared library exporting `antt-facade` + `rattle_shim_*`.

pub extern crate antt_facade;

#[path = "antt.shims"]
pub mod shims;
""",
        encoding="utf-8",
    )

    target_dir = REPO_DIR / "build" / "cargo-linux-facade"
    print("[facade] building native ARM64 Linux libantt_facade.so...", flush=True)
    cmd = [
        "cargo",
        "build",
        "--release",
        "--manifest-path",
        str(ws / "Cargo.toml"),
        "--target-dir",
        str(target_dir),
    ]
    if offline:
        cmd.append("--offline")
    res = subprocess.run(cmd, cwd=REPO_DIR / "antt", capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(f"libantt_facade.so was not built:\n{res.stdout}\n{res.stderr}")

    built = target_dir / "release/libantt_facade.so"
    out_so.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(built, out_so)

    if shutil.which("nm"):
        nm = subprocess.run(["nm", "-D", "--defined-only", str(out_so)], capture_output=True, text=True, check=True)
        shims = [l for l in nm.stdout.splitlines() if "rattle_shim_" in l]
        print(
            f"[facade] built {out_so} ({out_so.stat().st_size:,} bytes, {len(shims)} exported rattle_shim_* symbols)",
            flush=True,
        )
        if not shims:
            raise RuntimeError("No rattle_shim_* symbols exported from libantt_facade.so!")
    else:
        print(f"[facade] built {out_so} ({out_so.stat().st_size:,} bytes)", flush=True)


def compile_stage(
    compiler: Path,
    stage_dir: Path,
    jobs: int,
    so_path: Path | None,
    dynamic_linker: str | None,
    offline: bool,
    skip_existing: bool,
) -> tuple[Path, Path, Path]:
    """Compile all 210 crates, generate `antt.shims`, ensure `libantt_facade.so`, and link `rattle`."""
    stage_dir.mkdir(parents=True, exist_ok=True)
    compiler = compiler.resolve()
    t0 = time.monotonic()

    crates = br.compile_graph(
        compiler,
        "compiler/cli/rattle",
        stage_dir,
        jobs=jobs,
        skip_existing=skip_existing,
    )

    shims_file = stage_dir / "antt.shims"
    if not (skip_existing and shims_file.exists()):
        antt_deps = gs.deps_of("compiler/antt")
        shims_file = br.run_step(
            compiler,
            stage_dir,
            "compiler/antt",
            "shims",
            [str(gs.crate_root("compiler/antt"))],
            antt_deps,
        )
        print(f"[shims] generated {shims_file} ({shims_file.stat().st_size:,} bytes)", flush=True)

    stage_so = stage_dir / "libantt_facade.so"
    if so_path is not None:
        if so_path.resolve() != stage_so.resolve():
            shutil.copy2(so_path, stage_so)
        print(f"[facade] reused {so_path} -> {stage_so}", flush=True)
    else:
        build_facade_so(shims_file, stage_so, offline=offline)

    out_bin = stage_dir / "rattle"
    mirs = [str(stage_dir / f"{br.crate_name(c)}.mir") for c in crates]
    cmd = [
        str(compiler),
        "arm64-link",
        "--unproved",
        "--target",
        "aarch64-linux",
        "--library-crates",
        LIBRARY_CRATES,
        "--crate-name",
        "rattle",
        "--image",
        "$ORIGIN/libantt_facade.so",
        "--output",
        str(out_bin),
    ]
    if dynamic_linker:
        cmd += ["--dynamic-linker", dynamic_linker]
    cmd += mirs

    t_link = time.monotonic()
    res = subprocess.run(cmd, cwd=RATTLE_DIR, capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(f"arm64-link failed:\n{res.stdout}\n{res.stderr}")
    out_bin.chmod(0o755)
    print(
        f"[link] built {out_bin} ({out_bin.stat().st_size:,} bytes, "
        f"link={time.monotonic() - t_link:.1f}s, total={time.monotonic() - t0:.1f}s, "
        f"sha256={sha256_file(out_bin)})",
        flush=True,
    )
    return out_bin, stage_so, shims_file


def verify_linux_binary(rattle_bin: Path, run_smoke: bool = True) -> None:
    """Verify ELF hygiene (NT_GNU_BUILD_ID, 0-LSE .text) and run a native smoke test on aarch64 Linux."""
    if shutil.which("readelf"):
        notes = subprocess.run(["readelf", "-n", str(rattle_bin)], capture_output=True, text=True, check=True)
        if "NT_GNU_BUILD_ID" not in notes.stdout:
            raise RuntimeError(f"{rattle_bin} is missing NT_GNU_BUILD_ID!")
        print("[verify] NT_GNU_BUILD_ID present", flush=True)

        if shutil.which("objdump"):
            ph = subprocess.run(["readelf", "-lW", str(rattle_bin)], capture_output=True, text=True, check=True)
            off = length = None
            for line in ph.stdout.splitlines():
                if "LOAD" in line and "R E" in line:
                    parts = line.split()
                    off = int(parts[1], 16)
                    length = int(parts[4], 16)
                    break
            if off is not None and length is not None:
                dis = subprocess.run(
                    [
                        "objdump",
                        "-D",
                        "-b",
                        "binary",
                        "-m",
                        "aarch64",
                        f"--start-address={hex(off)}",
                        f"--stop-address={hex(off + length)}",
                        str(rattle_bin),
                    ],
                    capture_output=True,
                    text=True,
                    check=True,
                )
                import re
                lse = len(re.findall(r"\s(?:cas|ldadd|swp|ldset|ldclr|ldeor|stadd|stset|stclr|steor)[abhl]*\s", dis.stdout, re.I))
                llsc = len(re.findall(r"\s(?:ldaxr|stlxr)[bh]?\s", dis.stdout, re.I))
                print(f"[verify] .text ARMv8.0-A ISA audit: LSE={lse} LLSC={llsc}", flush=True)
                if lse != 0 or llsc == 0:
                    raise RuntimeError(f"Expected LSE=0 and LLSC>0, got LSE={lse} LLSC={llsc}")

    if run_smoke and platform.system() == "Linux" and platform.machine() == "aarch64":
        help_res = subprocess.run([str(rattle_bin), "--help"], capture_output=True, text=True)
        if "arm64-link" not in help_res.stdout and "arm64-link" not in help_res.stderr:
            raise RuntimeError(f"{rattle_bin} --help failed (rc={help_res.returncode})")
        smoke_out = rattle_bin.parent / "hello_smoke"
        lib = RATTLE_DIR / "library"
        subprocess.run(
            [
                str(rattle_bin),
                "build",
                "--unproved",
                "--target",
                "aarch64-linux",
                "--crate-name",
                "hello",
                "--output",
                str(smoke_out),
                "--threads",
                str(min(os.cpu_count() or 4, 8)),
                "--library-crates",
                LIBRARY_CRATES,
                f"core={lib / 'core/src/lib.rt'}",
                f"os={lib / 'os/src/lib.rt'},core",
                f"global={lib / 'global/src/lib.rt'},core",
                f"access={lib / 'access/src/lib.rt'},core,os",
                f"alloc={lib / 'alloc/src/lib.rt'},core,global",
                f"heap={lib / 'heap/src/lib.rt'},core,os,access,alloc",
                f"std={lib / 'std/src/lib.rt'},core,os,access,heap,global,alloc",
                f"hello={RATTLE_DIR / 'tests/programs/hello/src/main.rt'},core,os,std",
            ],
            cwd=RATTLE_DIR,
            check=True,
        )
        run_res = subprocess.run([str(smoke_out)], capture_output=True, text=True, check=True)
        if run_res.stdout.strip() != "hello":
            raise RuntimeError(f"hello_smoke output mismatch: {run_res.stdout!r}")
        smoke_out.unlink(missing_ok=True)
        print("[verify] native ARM64 Linux `rattle build hello` + execute PASS", flush=True)


def main() -> None:
    ap = argparse.ArgumentParser(description="Native ARM64 Linux (`aarch64-linux`) Rattle bootstrap & self-host driver")
    sub = ap.add_subparsers(dest="cmd", required=True)

    for name in ("bootstrap", "self-host"):
        p = sub.add_parser(name)
        p.add_argument("--compiler", required=True, type=Path, help="Seed `rattle` binary")
        p.add_argument("--so", type=Path, default=None, help="Prebuilt `libantt_facade.so` to reuse")
        p.add_argument("--antt", type=Path, default=None, help="Path to standalone `antt` binary for source generation")
        p.add_argument("--out-dir", type=Path, default=REPO_DIR / "build/linux-rattle", help="Final install directory")
        p.add_argument("--work-dir", type=Path, default=REPO_DIR / "build/linux-selfhost", help="Staging directory")
        p.add_argument("--dynamic-linker", default=None, help="Optional ELF PT_INTERP path (e.g. /lib/ld-musl-aarch64.so.1)")
        p.add_argument("-j", "--jobs", type=int, default=min(os.cpu_count() or 4, 8), help="Parallel crate workers")
        p.add_argument("--offline", action="store_true", help="Pass --offline to cargo when building libantt_facade.so")
        p.add_argument("--skip-existing", action="store_true", help="Reuse existing stage artifacts")
        p.add_argument("--no-verify", action="store_true", help="Skip ELF/ISA and native hello smoke verification")

    args = ap.parse_args()
    # Resolve all caller-supplied paths relative to the caller's CWD before any
    # subprocess runs with cwd=RATTLE_DIR.
    args.compiler = args.compiler.resolve()
    args.out_dir = args.out_dir.resolve()
    args.work_dir = args.work_dir.resolve()
    if args.so is not None:
        args.so = args.so.resolve()
    if args.antt is not None:
        args.antt = args.antt.resolve()

    ensure_generated_sources(args.antt)

    if args.cmd == "bootstrap":
        bin1, so1, _ = compile_stage(
            args.compiler,
            args.work_dir / "stage1",
            args.jobs,
            args.so,
            args.dynamic_linker,
            args.offline,
            args.skip_existing,
        )
        args.out_dir.mkdir(parents=True, exist_ok=True)
        final_bin = args.out_dir / "rattle"
        final_so = args.out_dir / "libantt_facade.so"
        if bin1.resolve() != final_bin.resolve():
            shutil.copy2(bin1, final_bin)
        if so1.resolve() != final_so.resolve():
            shutil.copy2(so1, final_so)
        if not args.no_verify:
            verify_linux_binary(final_bin)
        print(f"[DONE] installed {final_bin} + {final_so}", flush=True)
        return

    # Full 2-stage native ARM64 Linux self-host fixed-point verification
    bin1, so1, shims1 = compile_stage(
        args.compiler,
        args.work_dir / "stage1",
        args.jobs,
        args.so,
        args.dynamic_linker,
        args.offline,
        args.skip_existing,
    )
    bin2, _, shims2 = compile_stage(
        bin1,
        args.work_dir / "stage2",
        args.jobs,
        so1,
        args.dynamic_linker,
        args.offline,
        False,
    )

    h1, h2 = sha256_file(bin1), sha256_file(bin2)
    s1, s2 = sha256_file(shims1), sha256_file(shims2)
    print(f"[fixed-point] stage1 rattle: {h1}", flush=True)
    print(f"[fixed-point] stage2 rattle: {h2}", flush=True)
    print(f"[fixed-point] stage1 shims : {s1}", flush=True)
    print(f"[fixed-point] stage2 shims : {s2}", flush=True)
    if h1 != h2 or s1 != s2:
        raise RuntimeError("ARM64 Linux self-host fixed-point mismatch between stage1 and stage2!")
    print("[PASS] 210-crate ARM64 Linux Stage 1 == Stage 2 byte-for-byte fixed point!", flush=True)

    args.out_dir.mkdir(parents=True, exist_ok=True)
    final_bin = args.out_dir / "rattle"
    final_so = args.out_dir / "libantt_facade.so"
    shutil.copy2(bin2, final_bin)
    shutil.copy2(so1, final_so)
    if not args.no_verify:
        verify_linux_binary(final_bin)
    print(f"[DONE] installed fixed-point {final_bin} + {final_so} (sha256={h2})", flush=True)


if __name__ == "__main__":
    main()
