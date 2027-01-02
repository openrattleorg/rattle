#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
"""Automated correctness, error-recovery, and non-regression suite for ARM64 `--incremental`.

Verifies across 11 consecutive rounds in a single `--incremental` session:
  0. Cold initial build
  1. Edit 1: Function body edit (changed arithmetic + return/exit code)
  2. Edit 2: New concrete + generic helper functions added & called
  3. Edit 3: String literal edit (`.rodata` change)
  4. Edit 4: Struct field added & modified (layout change -> automatic invalidation)
  5. Edit 5: Revert back to original
  6. Error 1: Syntax error -> `failed`, diagnostics on stderr, NO stale output binary
  7. Error 2: Type error -> `failed`, diagnostics on stderr, NO stale output binary
  8. Recovery: Valid edit -> `ok`, runnable binary matching fresh full build 100%
  9. Error 3: A system call that ARM64 programs can't make -> `failed` with the call's name, NO stale output binary
  10. Recovery: The call is gone -> `ok`, runnable binary matching fresh full build 100%

After every good round, the executable has the same bytes as a clean build's.

Exercises BOTH:
  - Native Apple Silicon (`arm64-macos` with `build/rattle` + `codesign -v -v`)
  - Native Arch ARM64 Linux (`aarch64-linux` inside `omarchy-mobile-build:latest` with
    `build/linux-rattle/rattle`, verifying `LSE=0`, `LLSC>0`, and `--image libsqlite3.so.0`)
  - `x86_64-linux` `--incremental` non-regression (ELF64 x86-64 output intact)
"""

from __future__ import annotations

import argparse
import os
import select
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

TEST_DIR = Path(__file__).resolve().parent
MACOS_DIR = TEST_DIR.parents[1]
RATTLE_DIR = MACOS_DIR.parents[1]
REPO_DIR = RATTLE_DIR.parent

STD_CRATES = [
    ("core", ()),
    ("os", ("core",)),
    ("global", ("core",)),
    ("access", ("core", "os")),
    ("alloc", ("core", "global")),
    ("heap", ("core", "os", "access", "alloc")),
    ("std", ("core", "os", "access", "heap", "global", "alloc")),
]
LIBRARY_CRATES = "core,os,access,heap,global,alloc,std"

# ---- 5-edit + error-recovery test corpus ----

SRC_V0_ORIGINAL = """#![targets("x86_64-linux")]

use std::process::ExitCode;

#[derive(Drop)]
struct Record {
    id: u64,
    label: String,
}

fn banner() -> &'static str {
    "v0-initial"
}

fn compute(x: u64) -> u64 {
    x * 3 + 1
}

fn main() -> ExitCode {
    let rec = Record {
        id: 7,
        label: String::from("alpha"),
    };
    let val = compute(rec.id);
    println!("banner={} id={} label={} val={}", banner(), rec.id, rec.label, val);
    ExitCode::from(10)
}
"""

SRC_V1_FN_BODY = """#![targets("x86_64-linux")]

use std::process::ExitCode;

#[derive(Drop)]
struct Record {
    id: u64,
    label: String,
}

fn banner() -> &'static str {
    "v0-initial"
}

fn compute(x: u64) -> u64 {
    x * 5 + 9
}

fn main() -> ExitCode {
    let rec = Record {
        id: 7,
        label: String::from("alpha"),
    };
    let val = compute(rec.id);
    println!("banner={} id={} label={} val={}", banner(), rec.id, rec.label, val);
    ExitCode::from(11)
}
"""

SRC_V2_NEW_HELPER = """#![targets("x86_64-linux")]

use std::process::ExitCode;

#[derive(Drop)]
struct Record {
    id: u64,
    label: String,
}

fn banner() -> &'static str {
    "v0-initial"
}

fn compute(x: u64) -> u64 {
    x * 5 + 9
}

fn bonus(n: u64) -> u64 {
    let mut acc: u64 = 0;
    let mut i: u64 = 1;
    while i <= n {
        acc += i * 2;
        i += 1;
    }
    acc
}

fn pick_second<T: Copy>(a: T, b: T) -> T {
    let _ = a;
    b
}

fn main() -> ExitCode {
    let rec = Record {
        id: 7,
        label: String::from("alpha"),
    };
    let val = compute(rec.id) + bonus(4);
    let picked = pick_second::<u64>(100, val);
    println!("banner={} id={} label={} val={}", banner(), rec.id, rec.label, picked);
    ExitCode::from(12)
}
"""

SRC_V3_STR_LITERAL = """#![targets("x86_64-linux")]

use std::process::ExitCode;

#[derive(Drop)]
struct Record {
    id: u64,
    label: String,
}

fn banner() -> &'static str {
    "v3-rodata-updated-banner-string"
}

fn compute(x: u64) -> u64 {
    x * 5 + 9
}

fn bonus(n: u64) -> u64 {
    let mut acc: u64 = 0;
    let mut i: u64 = 1;
    while i <= n {
        acc += i * 2;
        i += 1;
    }
    acc
}

fn pick_second<T: Copy>(a: T, b: T) -> T {
    let _ = a;
    b
}

fn main() -> ExitCode {
    let rec = Record {
        id: 7,
        label: String::from("omega-rodata-edited"),
    };
    let val = compute(rec.id) + bonus(4);
    let picked = pick_second::<u64>(100, val);
    println!("banner={} id={} label={} val={}", banner(), rec.id, rec.label, picked);
    ExitCode::from(13)
}
"""

SRC_V4_STRUCT_LAYOUT = """#![targets("x86_64-linux")]

use std::process::ExitCode;

#[derive(Drop)]
struct Record {
    tag: u8,
    id: u64,
    score: u64,
    label: String,
    extra: String,
}

fn banner() -> &'static str {
    "v4-struct-layout-changed"
}

fn compute(x: u64) -> u64 {
    x * 5 + 9
}

fn bonus(n: u64) -> u64 {
    let mut acc: u64 = 0;
    let mut i: u64 = 1;
    while i <= n {
        acc += i * 2;
        i += 1;
    }
    acc
}

fn pick_second<T: Copy>(a: T, b: T) -> T {
    let _ = a;
    b
}

fn describe(r: &Record) -> u64 {
    (r.tag as u64) * 1000 + r.id + r.score + (r.extra.len() as u64)
}

fn main() -> ExitCode {
    let rec = Record {
        tag: 42,
        id: 7,
        score: 99,
        label: String::from("omega-rodata-edited"),
        extra: String::from("layout-ok"),
    };
    let val = compute(rec.id) + bonus(4) + describe(&rec);
    let picked = pick_second::<u64>(100, val);
    println!(
        "banner={} tag={} id={} score={} label={} extra={} val={}",
        banner(), rec.tag, rec.id, rec.score, rec.label, rec.extra, picked
    );
    ExitCode::from(14)
}
"""

SRC_ERR_SYNTAX = """#![targets("x86_64-linux")]

fn main() {
    let broken = ;
}
"""

SRC_ERR_TYPE = """#![targets("x86_64-linux")]

use std::process::ExitCode;

fn main() -> ExitCode {
    let wrong: u64 = "not_a_number";
    println!("{}", wrong);
    ExitCode::from(0)
}
"""

SRC_V8_RECOVERED = """#![targets("x86_64-linux")]

use std::process::ExitCode;

#[derive(Drop)]
struct Record {
    id: u64,
    label: String,
}

fn banner() -> &'static str {
    "v8-recovered-cleanly"
}

fn compute(x: u64) -> u64 {
    x * 11 + 3
}

fn main() -> ExitCode {
    let rec = Record {
        id: 5,
        label: String::from("phoenix"),
    };
    let val = compute(rec.id);
    println!("banner={} id={} label={} val={}", banner(), rec.id, rec.label, val);
    ExitCode::from(18)
}
"""

SRC_ERR_REFUSED_CALL = SRC_V8_RECOVERED.replace("fn main()", "#[unconfined]\nfn main()").replace(
    "    let val =", "    std::os::linux::getrusage(0, &mut [0u8; 144]);\n    let val =")

SQLITE_V0 = """#![targets("x86_64-linux")]

use std::ffi::{c_char, c_int, c_void};
use std::process::ExitCode;

unsafe extern "C" {
    fn sqlite3_open(filename: *const c_char, pp_db: *mut *mut c_void) -> c_int;
    fn sqlite3_close(db: *mut c_void) -> c_int;
    fn sqlite3_libversion() -> *const u8;
    fn strlen(s: *const c_char) -> usize;
}

fn tag() -> &'static str { "sqlite-v0" }

fn main() -> ExitCode {
    unsafe {
        let ver = sqlite3_libversion();
        let n = strlen(ver as *const c_char);
        let mut db: *mut c_void = core::ptr::null_mut();
        let mem = b":memory:\\0";
        let rc = sqlite3_open(mem.as_ptr() as *const c_char, &mut db);
        let close_rc = if !db.is_null() { sqlite3_close(db) } else { -1 };
        println!("tag={} ver_len={} open_rc={} close_rc={}", tag(), n, rc, close_rc);
    }
    ExitCode::from(0)
}
"""

SQLITE_V1 = SQLITE_V0.replace('fn tag() -> &\'static str { "sqlite-v0" }', 'fn tag() -> &\'static str { "sqlite-v1-edited" }')


def prepare_prebuilt_std(rattle: Path, lib_dir: Path, out_dir: Path, jobs: int) -> None:
    if all((out_dir / f"{n}.{ext}").is_file() for n, _ in STD_CRATES for ext in ("rti", "rtc", "rtb")):
        return
    out_dir.mkdir(parents=True, exist_ok=True)
    for name, deps in STD_CRATES:
        flags = ["--crate-name", name, "--threads", str(jobs), "--library-crates", LIBRARY_CRATES]
        for d in deps:
            flags += ["--interface", str(out_dir / f"{d}.rti"), "--codegen-interface", str(out_dir / f"{d}.rtc")]
        src = str(lib_dir / f"{name}/src/lib.rt")
        subprocess.run(
            [str(rattle), "interface", *flags, "--codegen-output", str(out_dir / f"{name}.rtc"), "--output", str(out_dir / f"{name}.rti"), src],
            check=True,
        )
        subprocess.run(
            [str(rattle), "bodies", *flags, "--output", str(out_dir / f"{name}.rtb"), src],
            check=True,
        )


def std_specs(std_dir: Path | None, lib_dir: Path) -> list[str]:
    if std_dir is not None:
        return [
            f"{name}={std_dir / f'{name}.rti'}" + ("," + ",".join(deps) if deps else "")
            for name, deps in STD_CRATES
        ]
    return [
        f"{name}={lib_dir / f'{name}/src/lib.rt'}" + ("," + ",".join(deps) if deps else "")
        for name, deps in STD_CRATES
    ]


def drain_stderr(fd: int, timeout: float = 0.05) -> str:
    chunks = []
    while True:
        r, _, _ = select.select([fd], [], [], timeout)
        if not r:
            break
        data = os.read(fd, 65536)
        if not data:
            break
        chunks.append(data)
        timeout = 0.01
    return b"".join(chunks).decode("utf-8", errors="replace")


def check_lse_zero(binary: Path) -> tuple[int, int]:
    script = (
        f'TEXT_RANGE=$(readelf -lW "{binary}" | awk \'/LOAD.*R E/ {{print $2, $5}}\')\n'
        'set -- $TEXT_RANGE\n'
        'OFF=$1; LEN=$2\n'
        'STOP=$(printf 0x%x $((OFF + LEN)))\n'
        f'LSE=$(objdump -D -b binary -m aarch64 --start-address="$OFF" --stop-address="$STOP" "{binary}" '
        '| grep -Eic "[[:space:]](cas|ldadd|swp|ldset|ldclr|ldeor|stadd|stset|stclr|steor)[abhl]*[[:space:]]" || true)\n'
        f'LLSC=$(objdump -D -b binary -m aarch64 --start-address="$OFF" --stop-address="$STOP" "{binary}" '
        '| grep -Eic "[[:space:]](ldaxr|stlxr)[bh]?[[:space:]]" || true)\n'
        'echo "$LSE $LLSC"\n'
    )
    res = subprocess.run(["sh", "-eu", "-c", script], capture_output=True, text=True, check=True)
    lse, llsc = [int(x) for x in res.stdout.strip().split()]
    return lse, llsc


def run_fresh_and_exec(
    rattle: Path,
    target: str,
    specs: list[str],
    src_text: str,
    tmp_dir: Path,
    tag: str,
    jobs: int,
    image: str | None = None,
) -> tuple[int, str, bytes]:
    # The file has the session's name, as a program may have it in its messages.
    src = tmp_dir / f"fresh_{tag}" / "main.rt"
    out = src.with_name("inc_app")
    src.parent.mkdir()
    src.write_text(src_text, encoding="utf-8")
    cmd = [
        str(rattle), "build", "--unproved", "--target", target,
        "--crate-name", "inc_app", "--output", str(out), "--threads", str(jobs),
        "--library-crates", LIBRARY_CRATES,
    ]
    if image:
        cmd += ["--image", image]
    cmd += [*specs, f"inc_app={src},core,os,std"]
    subprocess.run(cmd, check=True, capture_output=True, text=True)
    res = subprocess.run([str(out)], capture_output=True, text=True)
    return res.returncode, res.stdout, out.read_bytes()


def run_suite_local(rattle: Path, lib_dir: Path, target: str, std_cache: Path | None, jobs: int) -> None:
    print(f"=== Running 11-round incremental correctness + error-recovery suite ({target}) ===", flush=True)
    with tempfile.TemporaryDirectory(prefix=f"rattle-arm64-inc-{target}-") as tmp:
        tmp_dir = Path(tmp)
        if std_cache is not None:
            prepare_prebuilt_std(rattle, lib_dir, std_cache, jobs)
            specs = std_specs(std_cache, lib_dir)
        else:
            pre_dir = tmp_dir / "std_pre"
            prepare_prebuilt_std(rattle, lib_dir, pre_dir, jobs)
            specs = std_specs(pre_dir, lib_dir)

        src = tmp_dir / "main.rt"
        out = tmp_dir / "inc_app"
        src.write_text(SRC_V0_ORIGINAL, encoding="utf-8")

        cmd = [
            str(rattle), "build", "--unproved", "--incremental", "--target", target,
            "--crate-name", "inc_app", "--output", str(out), "--threads", str(jobs),
            "--library-crates", LIBRARY_CRATES,
            *specs,
            f"inc_app={src},core,os,std",
        ]
        proc = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        assert proc.stdin and proc.stdout and proc.stderr

        rounds = [
            ("R0-cold", SRC_V0_ORIGINAL, True, 10, "banner=v0-initial id=7 label=alpha val=22\n"),
            ("R1-fn-body-edit", SRC_V1_FN_BODY, True, 11, "banner=v0-initial id=7 label=alpha val=44\n"),
            ("R2-new-helper-fn", SRC_V2_NEW_HELPER, True, 12, "banner=v0-initial id=7 label=alpha val=64\n"),
            ("R3-string-literal-rodata", SRC_V3_STR_LITERAL, True, 13, "banner=v3-rodata-updated-banner-string id=7 label=omega-rodata-edited val=64\n"),
            ("R4-struct-layout-change", SRC_V4_STRUCT_LAYOUT, True, 14, "banner=v4-struct-layout-changed tag=42 id=7 score=99 label=omega-rodata-edited extra=layout-ok val=42179\n"),
            ("R5-revert-original", SRC_V0_ORIGINAL, True, 10, "banner=v0-initial id=7 label=alpha val=22\n"),
            ("R6-syntax-error", SRC_ERR_SYNTAX, False, None, "error:"),
            ("R7-type-error", SRC_ERR_TYPE, False, None, "error:"),
            ("R8-recover-valid", SRC_V8_RECOVERED, True, 18, "banner=v8-recovered-cleanly id=5 label=phoenix val=58\n"),
            ("R9-refused-call", SRC_ERR_REFUSED_CALL, False, None, "`getrusage`: "),
            ("R10-recover-valid", SRC_V8_RECOVERED, True, 18, "banner=v8-recovered-cleanly id=5 label=phoenix val=58\n"),
        ]

        for idx, (label, text, expect_ok, expect_rc, expect_out) in enumerate(rounds):
            if idx > 0:
                src.write_text(text, encoding="utf-8")
                t0 = time.perf_counter()
                proc.stdin.write(b"\n")
                proc.stdin.flush()
            else:
                t0 = time.perf_counter()

            status_line = proc.stdout.readline().decode("utf-8").strip()
            dt_ms = (time.perf_counter() - t0) * 1000.0
            err_text = drain_stderr(proc.stderr.fileno())

            if expect_ok:
                assert status_line == "ok", f"{label}: expected 'ok', got {status_line!r}\nstderr:\n{err_text}"
                assert out.is_file(), f"{label}: output binary missing at {out}"
                if target == "arm64-macos":
                    subprocess.run(["codesign", "-v", "-v", str(out)], check=True, capture_output=True)
                elif target == "aarch64-linux":
                    lse, llsc = check_lse_zero(out)
                    assert lse == 0 and llsc > 0, f"{label}: bad LSE/LLSC counts: LSE={lse}, LLSC={llsc}"
                run_res = subprocess.run([str(out)], capture_output=True, text=True)
                assert run_res.returncode == expect_rc, (
                    f"{label}: unexpected exit code: got {run_res.returncode}, expected {expect_rc}\nstderr:\n{run_res.stderr}"
                )
                assert run_res.stdout == expect_out, (
                    f"{label}: unexpected stdout:\n  got:      {run_res.stdout!r}\n  expected: {expect_out!r}"
                )
                fresh_rc, fresh_out, fresh_bytes = run_fresh_and_exec(rattle, target, specs, text, tmp_dir, label, jobs)
                assert run_res.returncode == fresh_rc, (
                    f"{label}: exit code mismatch: inc={run_res.returncode} vs fresh={fresh_rc}"
                )
                assert run_res.stdout == fresh_out, (
                    f"{label}: stdout mismatch:\n  inc:   {run_res.stdout!r}\n  fresh: {fresh_out!r}"
                )
                assert out.read_bytes() == fresh_bytes, f"{label}: the executable's bytes aren't a clean build's"
                extra = f"LSE=0 LLSC={llsc}" if target == "aarch64-linux" else "codesign=OK"
                print(
                    f"  [PASS] {label}: ok in {dt_ms:.1f}ms ({out.stat().st_size:,} B, {extra}, rc={run_res.returncode}, stdout matches fresh 100%)",
                    flush=True,
                )
            else:
                assert status_line == "failed", f"{label}: expected 'failed', got {status_line!r}"
                assert not out.exists(), f"{label}: stale/broken executable left at {out} after failure!"
                assert expect_out in err_text, f"{label}: expected {expect_out!r} on stderr, got {err_text!r}"
                print(
                    f"  [PASS] {label}: failed cleanly in {dt_ms:.1f}ms (output absent, error reported)",
                    flush=True,
                )

        proc.stdin.close()
        rc = proc.wait()
        assert rc == 0, f"incremental session exited with {rc}"

        # On aarch64-linux, also test dynamic `--image libsqlite3.so.0` incremental session!
        if target == "aarch64-linux":
            print("=== Running aarch64-linux dynamic `--image libsqlite3.so.0` incremental test ===", flush=True)
            sql_src = tmp_dir / "sqlite_main.rt"
            sql_out = tmp_dir / "sqlite_app"
            sql_src.write_text(SQLITE_V0, encoding="utf-8")
            scmd = [
                str(rattle), "build", "--unproved", "--incremental", "--target", "aarch64-linux",
                "--image", "libsqlite3.so.0",
                "--crate-name", "inc_app", "--output", str(sql_out), "--threads", str(jobs),
                "--library-crates", LIBRARY_CRATES,
                *specs,
                f"inc_app={sql_src},core,os,std",
            ]
            sproc = subprocess.Popen(scmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            assert sproc.stdin and sproc.stdout and sproc.stderr
            for idx, (slabel, stext, stag) in enumerate([
                ("SQL-R0-cold", SQLITE_V0, "sqlite-v0"),
                ("SQL-R1-str-edit", SQLITE_V1, "sqlite-v1-edited"),
            ]):
                if idx > 0:
                    sql_src.write_text(stext, encoding="utf-8")
                    t0 = time.perf_counter()
                    sproc.stdin.write(b"\n")
                    sproc.stdin.flush()
                else:
                    t0 = time.perf_counter()
                sline = sproc.stdout.readline().decode("utf-8").strip()
                sdt = (time.perf_counter() - t0) * 1000.0
                serr = drain_stderr(sproc.stderr.fileno())
                assert sline == "ok", f"{slabel}: expected ok, got {sline!r}\n{serr}"
                lse, llsc = check_lse_zero(sql_out)
                assert lse == 0 and llsc > 0, f"{slabel}: LSE={lse} LLSC={llsc}"
                sres = subprocess.run([str(sql_out)], capture_output=True, text=True, check=True)
                assert sres.returncode == 0, f"{slabel}: expected rc=0, got {sres.returncode}"
                assert sres.stdout.startswith(f"tag={stag} ver_len=") and sres.stdout.endswith(" open_rc=0 close_rc=0\n"), (
                    f"{slabel}: unexpected sqlite stdout: {sres.stdout!r}"
                )
                frc, fout, _ = run_fresh_and_exec(
                    rattle, "aarch64-linux", specs, stext, tmp_dir, slabel, jobs, image="libsqlite3.so.0"
                )
                assert sres.returncode == frc and sres.stdout == fout, (
                    f"{slabel}: mismatch inc={sres.stdout!r} vs fresh={fout!r}"
                )
                print(
                    f"  [PASS] {slabel}: ok in {sdt:.1f}ms (LSE=0 LLSC={llsc}, out={sres.stdout.strip()!r})",
                    flush=True,
                )
            sproc.stdin.close()
            assert sproc.wait() == 0

    print(f"ALL {target} ARM64 INCREMENTAL TESTS PASSED!", flush=True)


def run_x86_non_regression(rattle: Path, lib_dir: Path, jobs: int) -> None:
    print("=== Running x86_64-linux `--incremental` non-regression check ===", flush=True)
    with tempfile.TemporaryDirectory(prefix="rattle-x86-inc-check-") as tmp:
        tmp_dir = Path(tmp)
        src = tmp_dir / "main.rt"
        out = tmp_dir / "ops_x86"
        src.write_text("#![targets(\"x86_64-linux\")]\nfn main() -> u8 { 7 }\n", encoding="utf-8")
        cmd = [
            str(rattle), "build", "--unproved", "--incremental", "--target", "x86_64-linux",
            "--crate-name", "ops_x86", "--output", str(out), "--threads", str(jobs),
            "--library-crates", "core",
            f"core={lib_dir / 'core/src/lib.rt'}",
            f"ops_x86={src},core",
        ]
        proc = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        assert proc.stdin and proc.stdout and proc.stderr
        line0 = proc.stdout.readline().decode("utf-8").strip()
        assert line0 == "ok", f"x86 cold failed: {line0!r} {drain_stderr(proc.stderr.fileno())}"
        hdr = out.read_bytes()[:20]
        assert hdr[:4] == b"\x7fELF" and int.from_bytes(hdr[18:20], "little") == 62, f"not x86-64 ELF: {hdr!r}"
        src.write_text("#![targets(\"x86_64-linux\")]\nfn main() -> u8 { 9 }\n", encoding="utf-8")
        proc.stdin.write(b"\n")
        proc.stdin.flush()
        line1 = proc.stdout.readline().decode("utf-8").strip()
        assert line1 == "ok", f"x86 edit failed: {line1!r} {drain_stderr(proc.stderr.fileno())}"
        hdr1 = out.read_bytes()[:20]
        assert hdr1[:4] == b"\x7fELF" and int.from_bytes(hdr1[18:20], "little") == 62
        proc.stdin.close()
        assert proc.wait() == 0
    print("  [PASS] x86_64-linux --incremental emits valid EM_X86_64 ELF64 across edits!", flush=True)


def run_linux_in_docker(docker_image: str, jobs: int) -> None:
    print(f"=== Launching native aarch64-linux suite inside Docker ({docker_image}) ===", flush=True)
    inner = (
        "set -eu\n"
        "WORK=/tmp/rattle-inc-docker-suite\n"
        "rm -rf \"$WORK\" && mkdir -p \"$WORK\"\n"
        "cp -a /repo/build/linux-rattle \"$WORK/bin\"\n"
        "cp -a /repo/rattle/library \"$WORK/library\"\n"
        f"python3 /repo/rattle/bootstrap/macos/tests/arm64_incremental/run_tests.py "
        f"--target aarch64-linux --rattle \"$WORK/bin/rattle\" --lib \"$WORK/library\" "
        f"--std-cache \"$WORK/std-pre\" -j {jobs}\n"
    )
    subprocess.run(
        [
            "docker", "run", "--rm", "--platform", "linux/arm64",
            "-v", f"{REPO_DIR}:/repo:ro",
            docker_image,
            "sh", "-eu", "-c", inner,
        ],
        check=True,
    )


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--target", choices=["arm64-macos", "aarch64-linux", "all"], default="all")
    ap.add_argument("--rattle", type=Path, default=REPO_DIR / "build/rattle")
    ap.add_argument("--lib", type=Path, default=RATTLE_DIR / "library")
    ap.add_argument("--std-cache", type=Path, default=None)
    ap.add_argument("--docker-image", default="omarchy-mobile-build:latest")
    ap.add_argument("-j", "--jobs", type=int, default=8)
    args = ap.parse_args()

    if args.target == "arm64-macos":
        run_suite_local(args.rattle.resolve(), args.lib.resolve(), "arm64-macos", args.std_cache, args.jobs)
    elif args.target == "aarch64-linux":
        if sys.platform == "linux":
            run_suite_local(args.rattle.resolve(), args.lib.resolve(), "aarch64-linux", args.std_cache, args.jobs)
        else:
            run_linux_in_docker(args.docker_image, args.jobs)
    else:
        cache = args.std_cache or (REPO_DIR / "build/std-cache-macos")
        run_suite_local(args.rattle.resolve(), args.lib.resolve(), "arm64-macos", cache, args.jobs)
        run_x86_non_regression(args.rattle.resolve(), args.lib.resolve(), args.jobs)
        run_linux_in_docker(args.docker_image, args.jobs)


if __name__ == "__main__":
    main()
