# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Compile Rattle fixtures to PTX and check their launches using ptx-cosim."""

import argparse
from dataclasses import dataclass
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


COSIM = Path(__file__).resolve().parent
MODEL = COSIM.parent
CORE = MODEL.parent / "rattle/library/core/src/lib.rt"
ENTRY = "vector_add"
LEFT = ["3f800000", "40000000", "40400000"]
RIGHT = ["41200000", "41a00000", "41f00000"]
SENTINEL = "bf800000"
EXPECTED = [LEFT, RIGHT, ["41300000", "41b00000", "42040000", SENTINEL]]
RACE = "race at address 768: thread (0,0) write and thread (1,0) write"
MATRIX_ADDRESSES = (256, 512, 768)
STORE_INDEX = "let cell = row.wrapping_mul(columns).wrapping_add(column);"


@dataclass
class MatrixFixture:
    rows: int
    columns: int
    inner: int
    left: list[str]
    right: list[str]
    output: list[str]


def compile_core(rattle, core, work):
    for stage in ("interface", "codegen-interface", "bodies"):
        subprocess.run(
            [rattle, stage, "--library-crates", "core", "--crate-name", "core",
             "--output", f"core.{stage}", core],
            cwd=work, check=True, timeout=300,
        )


def emit(args, work, name, source):
    subprocess.run(
        [args.rattle, "bodies", "--library-crates", "core", "--interface", "core.interface",
         "--codegen-interface", "core.codegen-interface", "--crate-name", name,
         "--output", f"{name}.bodies", source],
        cwd=work, check=True, timeout=300,
    )
    output = f"{name}.ptx"
    subprocess.run(
        [args.emit_ptx, "--crate-name", name, "--output", output, f"{name}.bodies", "core.bodies"],
        cwd=work, check=True, timeout=120,
    )
    return output


def run_model(args, work, ptx, entry, launch, label, *, timeout=120):
    result = subprocess.run(
        [args.model, "--emitted", ptx, entry, *launch],
        cwd=work, capture_output=True, text=True, timeout=timeout,
    )
    print(f"{label}: {result.stdout.strip()}", flush=True)
    if result.stderr:
        print(result.stderr, end="", file=sys.stderr, flush=True)
    return result


def simulate(case, args, work):
    ptx = emit(args, work, case, COSIM / "fresh" / f"{case}.rt")
    launch = ["2", "2", "512", "u64:256,u64:512,u64:768,u32:3",
              "256:" + ",".join(LEFT), "512:" + ",".join(RIGHT), "768:" + ",".join([SENTINEL] * 4)]
    return run_model(args, work, ptx, ENTRY, launch, case, timeout=30)


def expected_result(case, result):
    try:
        response = json.loads(result.stdout)
    except json.JSONDecodeError:
        return False
    if not isinstance(response, dict):
        return False
    if case == "clean":
        return (result.returncode == 0 and response.get("ok") is True
                and response.get("events") == 9 and response.get("buffers") == EXPECTED)
    return result.returncode == 1 and response.get("ok") is False and response.get("error") == RACE


def matrix_fixtures(reference):
    text = subprocess.check_output([reference], text=True, timeout=120)
    fixtures = []
    for line in text.splitlines():
        rows, columns, inner, left, right, output = line.split()
        fixtures.append(MatrixFixture(int(rows), int(columns), int(inner),
                                      left.split(","), right.split(","), output.split(",")))
    if len(fixtures) != 2:
        raise SystemExit("expected two checked reference fixtures")
    return fixtures


def run_matrix(args, work, ptx, fixture, output_cells, label):
    abi = [f"u64:{address}" for address in MATRIX_ADDRESSES]
    abi.extend(f"u32:{extent}" for extent in (fixture.rows, fixture.columns))
    buffers = (fixture.left, fixture.right, [SENTINEL] * output_cells)
    mappings = [f"{address}:{','.join(words)}" for address, words in zip(MATRIX_ADDRESSES, buffers)]
    launch = [str(fixture.rows + 1), str(fixture.columns + 1), "2048", ",".join(abi), *mappings]
    result = run_model(args, work, ptx, "matmul", launch, label)
    if result.stderr:
        raise SystemExit(1)
    try:
        record = json.loads(result.stdout)
    except json.JSONDecodeError as error:
        raise SystemExit(f"{label}: model output is not valid JSON") from error
    if not isinstance(record, dict):
        raise SystemExit(f"{label}: expected a JSON object from the model")
    return result.returncode, record


def expect_product(args, work, ptx, fixture, wanted, label):
    status, record = run_matrix(args, work, ptx, fixture, len(wanted) + 1, label)
    buffers = [fixture.left, fixture.right, [*wanted, SENTINEL]]
    if (status != 0 or record.get("ok") is not True
            or record.get("events") != len(wanted) * (fixture.inner * 2 + 1)
            or record.get("buffers") != buffers):
        raise SystemExit(f"{label}: product, access count or preserved cells differ")


def expect_refusal(args, work, ptx, fixture, count, diagnostic, label):
    status, record = run_matrix(args, work, ptx, fixture, count, label)
    if status != 1 or record != {"ok": False, "error": diagnostic}:
        raise SystemExit(f"{label}: expected {diagnostic}")


def check_matmul(args, work):
    kernel = COSIM / "fresh" / "matmul.rt"
    source = kernel.read_text(encoding="utf-8")
    clean = emit(args, work, "clean", kernel)
    fixtures = matrix_fixtures(args.reference)
    for fixture in fixtures:
        label = f"{fixture.rows}×{fixture.inner} times {fixture.inner}×{fixture.columns}"
        expect_product(args, work, clean, fixture, fixture.output, label)

    if source.count(STORE_INDEX) != 1:
        raise SystemExit("expected one output index to mutate")
    fixture = fixtures[0]
    swapped_source = work / "swapped.rt"
    swapped_source.write_text(source.replace(
        STORE_INDEX, "let cell = column.wrapping_mul(rows).wrapping_add(row);"), encoding="utf-8")
    swapped = emit(args, work, "swapped", swapped_source)
    transposed = [fixture.output[row * fixture.columns + column]
                  for column in range(fixture.columns) for row in range(fixture.rows)]
    if transposed == fixture.output:
        raise SystemExit("the first fixture cannot detect transposed output")
    expect_product(args, work, swapped, fixture, transposed, "swapped indices produce the wrong order")

    output_count = len(fixture.output)
    racy_source = work / "racy.rt"
    racy_source.write_text(source.replace(STORE_INDEX, "let cell = column;"), encoding="utf-8")
    racy = emit(args, work, "racy", racy_source)
    expect_refusal(args, work, racy, fixture, output_count, RACE, "overlapping store")
    unmapped = MATRIX_ADDRESSES[2] + 4 * (output_count - 1)
    expect_refusal(args, work, clean, fixture, output_count - 1,
                   f"unmapped global address {unmapped}", "short output buffer")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("case", choices=("check", "clean", "race", "matmul"), nargs="?", default="check")
    parser.add_argument("--rattle", type=Path, required=True)
    parser.add_argument("--emit-ptx", type=Path, required=True)
    parser.add_argument("--core", type=Path, default=CORE)
    parser.add_argument("--model", type=Path, default=MODEL / ".lake/build/bin/ptx-cosim")
    parser.add_argument("--reference", type=Path, help="built GPU-core host fixture for matmul")
    args = parser.parse_args()
    if args.case == "matmul":
        if args.reference is None:
            parser.error("matmul requires --reference")
        args.reference = args.reference.resolve()
    for name in ("rattle", "emit_ptx", "core", "model"):
        setattr(args, name, getattr(args, name).resolve())

    try:
        with TemporaryDirectory(prefix="rattle-fresh-ptx-") as folder:
            work = Path(folder)
            compile_core(args.rattle, args.core, work)
            if args.case == "matmul":
                check_matmul(args, work)
                return 0
            if args.case != "check":
                return simulate(args.case, args, work).returncode
            for case in ("clean", "race"):
                if not expected_result(case, simulate(case, args, work)):
                    print(f"{case}: unexpected verdict", file=sys.stderr)
                    return 1
    except (OSError, subprocess.SubprocessError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
