#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Writes random kernels, runs them on an NVIDIA GPU and on the CPU, and compares the results bit for bit.

    random_kernels.py RATTLE EMIT_PTX LIBRARY WORK [--seed N] [--crates N] [--controls]

LIBRARY is the folder where gpu_check.sh compiled the standard library, and WORK is a folder for what this writes. A
seed gives the same kernels each time, and each crate has a seed of its own, from N on. When a kernel's results differ,
the program looks for a smaller one that still differs, and prints it.

The CPU's code comes from `object --baseline`, which skips the MIR optimizer that `emit_ptx` runs. So a fault of that
optimizer shows too. The driver has an optimizer of its own, so a kernel that differs runs once more without that one.
If it is right then, the driver is the likely culprit: see driver_faults.py.

`--controls` plants faults in what the GPU runs instead, one in each kernel, and fails unless some of each kind show.
The faults are in the kernels' source, never in their PTX: a fault there can make a loop endless or an address wild, and
some of those in a row can freeze the whole machine, whose screen the same GPU may draw.
"""

from __future__ import annotations

import argparse
import ctypes as C
import multiprocessing
import os
import random
import re
import struct
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, replace
from functools import cached_property
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from run import THREADS, Gpu, integers  # noqa: E402

KERNELS = 40
RESULTS = 20
# How many crates to compile at a time, and how many processes may use the GPU.
WORKERS = min(8, os.cpu_count() or 1)
GPU_PROCESSES = 4
# For how many seconds to look for a smaller kernel, for the first that differs of each kind.
SHRINKING = 60
# For how many seconds to wait for the kernels of a crate, which take a few.
PATIENCE = 120
# A launch takes less than a hundredth of a second, and the screen may stand still during one.
LONGEST_LAUNCH = 1
# With more refusals than this, the test says too little of what `emit_ptx` compiles.
MOST_REFUSED = 0.1
BY_DRIVER = ", but right without the driver's optimizer"
CRATES = ["core", "os", "access", "heap", "global", "alloc", "std"]

UNSIGNED = ["u8", "u16", "u32", "u64"]
SIGNED = ["i8", "i16", "i32", "i64"]
INTEGERS = UNSIGNED + SIGNED
FLOATS = ["f32", "f64"]
NUMBERS = INTEGERS + FLOATS

HEADER = """//! Written by random_kernels.py.

#![targets("x86_64-linux", "x86_64-windows")]

"""

# Divisions that are always defined, and the bits of a float with one NaN for all.
SUPPORT = (
    """#[derive(Clone, Copy)]
pub struct Pair {
    small: u8,
    large: i64,
    real: f32,
}

fn bits_f32(x: f32) -> u32 {
    if x.is_nan() { 0x7FC0_0000 } else { x.to_bits() }
}

fn bits_f64(x: f64) -> u64 {
    if x.is_nan() { 0x7FF8_0000_0000_0000 } else { x.to_bits() }
}
"""
    + "".join(
        f"""
fn fused_{ty}(x: {ty}, y: {ty}, z: {ty}) -> {ty} {{
    x.mul_add(y, z)
}}

/// What `--controls` puts in its place.
fn rounded_{ty}(x: {ty}, y: {ty}, z: {ty}) -> {ty} {{
    x * y + z
}}
"""
        for ty in FLOATS
    )
    + "".join(
        f"""
fn div_{ty}(x: {ty}, y: {ty}) -> {ty} {{
    if y == 0 || !y == 0 {{ x }} else {{ x / y }}
}}

fn rem_{ty}(x: {ty}, y: {ty}) -> {ty} {{
    if y == 0 || !y == 0 {{ x }} else {{ x % y }}
}}

fn cmp_{ty}(x: {ty}, y: {ty}) -> i8 {{
    x.cmp(&y) as i8
}}
"""
        for ty in INTEGERS
    )
)


@dataclass(frozen=True)
class Expression:
    """`form` with a `{}` for each of `parts`."""

    ty: str
    form: str
    parts: tuple = ()

    @cached_property
    def text(self) -> str:
        return self.form.format(*self.parts)

    def __str__(self) -> str:
        return self.text

    def smaller(self):
        """Expressions of the same type with less in them."""
        if self.parts and self.ty != "bool":
            yield Expression(self.ty, f"(1 as {self.ty})")
        for part in self.parts:
            if part.ty == self.ty:
                yield part
        for at, part in enumerate(self.parts):
            for less in part.smaller():
                yield replace(self, parts=self.parts[:at] + (less,) + self.parts[at + 1 :])


@dataclass(frozen=True)
class Statement:
    """`form` with a `{}` for each of `parts`, and then for each of `blocks`, which are lists of statements."""

    form: str
    parts: tuple = ()
    blocks: tuple = ()

    def lines(self, indent: str) -> str:
        blocks = ["".join(statement.lines(indent + "    ") for statement in block) for block in self.blocks]
        text = self.form.format(*self.parts, *("{\n" + block + indent + "}" for block in blocks))
        return f"{indent}{text}\n"

    def smaller(self):
        for at, part in enumerate(self.parts):
            for less in part.smaller():
                yield replace(self, parts=self.parts[:at] + (less,) + self.parts[at + 1 :])
        for at, block in enumerate(self.blocks):
            for less in smaller_block(block):
                yield replace(self, blocks=self.blocks[:at] + (less,) + self.blocks[at + 1 :])


def smaller_block(block: tuple):
    half = len(block) // 2
    if half > 1:
        yield block[:half]
        yield block[half:]
    for at, statement in enumerate(block):
        yield block[:at] + block[at + 1 :]
        for less in statement.smaller():
            yield block[:at] + (less,) + block[at + 1 :]


@dataclass(frozen=True)
class Kernel:
    """A function of two numbers that writes RESULTS of them. Every variable has a value from the start, so that the
    function stays valid without any of its statements."""

    variables: tuple
    table: str
    helpers: tuple
    body: tuple

    def text(self, name: str) -> str:
        out = []
        for at, (parameters, result, inline, value) in enumerate(self.helpers):
            given = ", ".join(f"p{i}: {ty}" for i, ty in enumerate(parameters))
            out.append(f"{inline}fn {name}_{at}({given}) -> {result} {{\n    {value}\n}}\n\n")
        out.append(f"pub unsafe fn {name}(a: u64, b: u64, out: *mut u64) {{\n")
        for at, (ty, start) in enumerate(self.variables):
            out.append(f"    let mut v{at}: {ty} = {start};\n")
        table = ", ".join(f"(a >> {8 * i}) as {self.table}" for i in range(8))
        out.append(f"    let mut table: [{self.table}; 8] = [{table}];\n")
        pairs = ", ".join(f"Pair {{ small: {i}, large: (b >> {i}) as i64, real: {i}.5 }}" for i in range(4))
        out.append(f"    let mut pairs: [Pair; 4] = [{pairs}];\n")
        # The helpers of a function have its name, whatever that is.
        out.append("".join(statement.lines("    ") for statement in self.body).replace("NAME_", f"{name}_"))
        results = [as_bits(ty, f"v{at}") for at, (ty, _) in enumerate(self.variables)]
        results += [as_bits(self.table, f"table[{i}]") for i in range(8)]
        results += [f"pairs[{i}].{field}" for i in (0, 3) for field in ("small as u64", "large as u64")]
        assert len(results) == RESULTS
        out += [f"    unsafe {{ *out.add({at}) = {result} }};\n" for at, result in enumerate(results)]
        return "".join(out) + "}\n\n"

    def smaller(self):
        for body in smaller_block(self.body):
            yield replace(self, body=body)
        for at, (parameters, result, inline, value) in enumerate(self.helpers):
            for less in value.smaller():
                helper = (parameters, result, inline, less)
                yield replace(self, helpers=self.helpers[:at] + (helper,) + self.helpers[at + 1 :])


def as_bits(ty: str, value: str) -> str:
    return f"bits_{ty}({value}) as u64" if ty in FLOATS else f"{value} as u64"


class Writer:
    """Writes one random kernel, all of whose operations are defined for every input."""

    def __init__(self, random_numbers: random.Random):
        self.random = random_numbers
        pick = random_numbers.choice
        # Integers of every size, a float of each, and a bool.
        types = [pick(UNSIGNED), pick(SIGNED), "u32", pick(INTEGERS), "f32", "f64", "bool", pick(NUMBERS)]
        self.names = [(ty, f"v{at}") for at, ty in enumerate(types)]
        self.table = pick(NUMBERS)
        self.helpers: list = []
        self.loops = 0
        self.in_helper = False
        variables = tuple((ty, self.start(ty)) for ty in types)
        for _ in range(2):
            self.helpers.append(self.helper())
        body = self.block(random_numbers.randrange(5, 10), 0)
        self.kernel = Kernel(variables, self.table, tuple(self.helpers), body)

    def start(self, ty: str) -> str:
        source = self.random.choice("ab")
        if ty == "bool":
            return f"{source} & 1 == 1"
        if ty in FLOATS and self.random.random() < 0.5:
            return f"{ty}::from_bits({source} as u{ty[1:]})"
        if ty in FLOATS:
            return f"({source} as i16) as {ty} * 0.125"
        return f"({source} >> {self.random.choice([0, 0, 0, 7, 32])}) as {ty}"

    def helper(self) -> tuple:
        """A function of its own, whose value depends on nothing but its parameters."""
        parameters = [self.random.choice(NUMBERS) for _ in range(self.random.randrange(1, 4))]
        result = self.random.choice(NUMBERS)
        names, helpers = self.names, self.helpers
        self.names, self.helpers = [(ty, f"p{at}") for at, ty in enumerate(parameters)], []
        self.in_helper = True
        value = self.value(result, 3)
        self.names, self.helpers, self.in_helper = names, helpers, False
        return tuple(parameters), result, self.random.choice(["", "#[inline(never)]\n"]), value

    def literal(self, ty: str) -> Expression:
        pick = self.random.choice
        if ty == "bool":
            return Expression(ty, pick(["true", "false"]))
        if ty in FLOATS:
            text = pick(["0.0", "1.0", "0.5", "3.0", "1e-3", "255.5", "4294967296.0", "1e30"])
            return Expression(ty, pick(["{0}{1}", "(-{0}{1})"]).format(text, ty))
        bits = int(ty[1:])
        if ty[0] == "u":
            number = pick([0, 1, 2, 3, 7, 10, 2 ** (bits - 1), 2**bits - 1, self.random.getrandbits(bits)])
            return Expression(ty, f"{number}{ty}")
        number = pick([0, 1, 2, 7, 10, 2 ** (bits - 1) - 1, self.random.getrandbits(bits - 1)])
        return Expression(ty, f"(-{number}{ty})" if number and pick([0, 1]) else f"{number}{ty}")

    def value(self, ty: str, depth: int) -> Expression:
        same = [name for other, name in self.names if other == ty]
        if depth == 0 or self.random.random() < 0.15:
            if same and self.random.random() < 0.8:
                return Expression(ty, self.random.choice(same))
            others = [(other, name) for other, name in self.names if other != "bool" or ty in INTEGERS]
            if ty != "bool" and others and self.random.random() < 0.6:
                return Expression(ty, "({} as " + ty + ")", (Expression(*self.random.choice(others)),))
            return self.literal(ty)

        def of(form: str, *types: str) -> Expression:
            return Expression(ty, form, tuple(self.value(other, depth - 1) for other in types))

        other = self.random.choice(NUMBERS)
        integer = self.random.choice(INTEGERS)
        forms = [("(if {} {{ {} }} else {{ {} }})", "bool", ty, ty)]
        if ty == "bool":
            forms += [(f"({{}} {sign} {{}})", other, other) for sign in ("<", "<=", ">", ">=", "==", "!=")] * 2
            forms += [(f"({{}} {sign} {{}})", ty, ty) for sign in ("&&", "||", "^", "&", "|", "!=")]
            forms += [("(!{})", ty), ("{}.is_nan()", self.random.choice(FLOATS))]
        elif ty in FLOATS:
            forms += [(f"({{}} {sign} {{}})", ty, ty) for sign in "+-*/"] * 3
            forms += [(f"fused_{ty}({{}}, {{}}, {{}})", ty, ty, ty)] * 2
            forms += [(f"{{}}.{name}()", ty) for name in ("abs", "sqrt", "floor", "ceil", "trunc", "round_ties_even")]
            forms += [("(-{})", ty), ("{}.min({})", ty, ty), ("{}.max({})", ty, ty)]
            forms += [("({} as " + ty + ")", other)] * 3
            # Only the sign of a number is the same everywhere, and not that of a NaN.
            forms += [("{}.copysign({} as " + ty + ")", ty, integer)]
            forms += [(ty + "::from_bits({})", "u" + ty[1:])]
        else:
            mask = int(ty[1:]) - 1
            forms += [(f"{{}}.wrapping_{name}({{}})", ty, ty) for name in ("add", "sub", "mul")] * 3
            forms += [(f"({{}} {sign} {{}})", ty, ty) for sign in "&|^"] * 2
            forms += [(f"{{}}.wrapping_{name}({{}})", ty, "u32") for name in ("shl", "shr")]
            forms += [(f"({{}} {sign} ({{}} & {mask}))", ty, "u32") for sign in ("<<", ">>")] * 2
            forms += [(f"{{}}.rotate_{side}({{}} & {mask})", ty, "u32") for side in ("left", "right")]
            forms += [(f"{name}_{ty}({{}}, {{}})", ty, ty) for name in ("div", "rem")] * 2
            forms += [("{}.min({})", ty, ty), ("{}.max({})", ty, ty), ("(!{})", ty), ("{}.wrapping_neg()", ty)]
            forms += [("{}.reverse_bits()", ty)]
            counts = ("count_ones", "leading_zeros", "trailing_zeros")
            forms += [(f"({{}}.{name}() as {ty})", integer) for name in counts]
            forms += [("({} as " + ty + ")", other)] * 5 + [("({} as " + ty + ")", "bool")]
            forms += [(f"(cmp_{integer}({{}}, {{}}) as {ty})", integer, integer)]
            for name in ("add", "sub"):
                forms += [("(match {}.checked_" + name + "({}) {{ Some(it) => it, None => {} }})", ty, ty, ty)]
            if ty in ("u32", "u64"):
                forms += [("bits_f" + ty[1:] + "({})", "f" + ty[1:])]
        for at, (parameters, result, _, _) in enumerate(self.helpers):
            if result == ty:
                forms += [(f"NAME_{at}({', '.join('{}' for _ in parameters)})", *parameters)] * 6
        if not self.in_helper:
            if ty == self.table:
                forms += [("table[({} % 8) as usize]", "u32")] * 4
                forms += [("(unsafe {{ *table.as_ptr().add(({} % 8) as usize) }})", "u32")]
            field = {"u8": "small", "i64": "large", "f32": "real"}.get(ty)
            if field:
                forms += [("pairs[({} % 4) as usize]." + field, "u32")] * 3
        return of(*self.random.choice(forms))

    def block(self, count: int, depth: int, loop: str = "") -> tuple:
        return tuple(self.statement(depth, loop) for _ in range(count))

    def statement(self, depth: int, loop: str) -> Statement:
        """`loop` is the label of the loop around it, if there is one."""
        kind = self.random.random()
        few = lambda: self.random.randrange(1, 4)
        if depth < 3 and kind < 0.15:
            blocks = (self.block(few(), depth + 1, loop), self.block(few(), depth + 1, loop))
            return Statement("if {} {} else {}", (self.value("bool", 2),), blocks)
        if depth < 2 and kind < 0.27:
            # It counts in its condition, so that neither `continue` nor a smaller body makes it endless.
            at = self.loops
            self.loops += 1
            self.names.append(("u32", f"i{at}"))
            body = self.block(few() + 1, depth + 1, f"'l{at}")
            self.names.pop()
            start = f"let (mut i{at}, end{at}) = (0u32, {{}} % 9);"
            start += f" 'l{at}: while {{{{ i{at} = i{at}.wrapping_add(1); i{at} <= end{at} }}}} {{}}"
            return Statement(start, (self.value("u32", 1),), (body,))
        if depth < 3 and kind < 0.35:
            blocks = tuple(self.block(few(), depth + 1, loop) for _ in range(4))
            form = "match {} % 7 {{ 0 => {}, 1 | 4 => {}, 2 => {}, _ => {} }}"
            return Statement(form, (self.value("u32", 2),), blocks)
        if loop and kind < 0.42:
            jump = self.random.choice(["break", "continue"])
            return Statement(f"if {{}} {{{{ {jump} {loop}; }}}}", (self.value("bool", 2),))
        if kind < 0.55:
            return Statement("table[({} % 8) as usize] = {};", (self.value("u32", 1), self.value(self.table, 3)))
        if kind < 0.62:
            field, ty = self.random.choice([("small", "u8"), ("large", "i64"), ("real", "f32")])
            parts = (self.value("u32", 1), self.value(ty, 2))
            return Statement(f"pairs[({{}} % 4) as usize].{field} = {{}};", parts)
        if kind < 0.65:
            places = (self.value("u32", 1), self.value("u32", 1))
            return Statement("pairs[({} % 4) as usize] = pairs[({} % 4) as usize];", places)
        ty, name = self.random.choice([it for it in self.names if it[1][0] == "v"])
        return Statement(name + " = {};", (self.value(ty, 3),))


class Builder:
    def __init__(self, rattle: str, emit_ptx: str, library: Path, work: Path):
        self.rattle, self.emit_ptx, self.library, self.work = rattle, emit_ptx, library, work

    def step(self, step: str, krate: str, output: Path, source: Path, below: list, *more: str) -> None:
        command = [self.rattle, step, *more, "--library-crates", ",".join(CRATES), "--lossy-casts", krate]
        for path in below:
            command += ["--interface", f"{path}.interface", "--codegen-interface", f"{path}.codegen-interface"]
        command += ["--crate-name", krate, "--output", str(output), str(source)]
        run(command)

    def build(self, name: str, kernels: list, fault: tuple = ()) -> tuple:
        """Compiles them for both. Gives the PTX, the CPU's program and why `emit_ptx` refused some, by their place.
        A fault is planted in what the GPU gets."""
        folder = self.work / name
        folder.mkdir(parents=True, exist_ok=True)
        functions, launches, program = (folder / file for file in ("functions.rt", "kernels.rt", "cpu.rt"))
        texts = [it.text(f"of_{at}") for at, it in enumerate(kernels)]
        functions.write_text(HEADER + SUPPORT + "\n" + "".join(texts), "utf-8")
        program.write_text(HEADER + cpu_program(len(kernels)), "utf-8")

        core, library = [self.library / "core"], [self.library / krate for krate in CRATES]
        made = folder / "functions"
        for step in ("interface", "codegen-interface", "bodies"):
            self.step(step, "functions", made.with_suffix(f".{step}"), functions, core)
        self.step("object", "functions", made.with_suffix(".object"), functions, core, "--baseline")
        self.step("object", "cpu", folder / "cpu.object", program, [*library, made], "--baseline")
        for_gpu = made
        if fault:
            for_gpu = folder / "planted" / "functions"
            for_gpu.parent.mkdir(exist_ok=True)
            planted = [plant(text, *fault) for text in texts]
            for_gpu.with_suffix(".rt").write_text(HEADER + SUPPORT + "\n" + "".join(planted), "utf-8")
            for step in ("interface", "codegen-interface", "bodies"):
                self.step(step, "functions", for_gpu.with_suffix(f".{step}"), for_gpu.with_suffix(".rt"), core)

        objects = [str(folder / "cpu.object"), f"{made}.object", *(f"{path}.object" for path in library)]
        run([self.rattle, "link", "--unproved", "--library-crates", ",".join(CRATES), "--crate-name", "cpu",
             "--output", str(folder / "cpu"), *objects])  # fmt: skip
        (folder / "cpu").chmod(0o755)

        refused: dict = {}
        while len(refused) < len(kernels):
            launches.write_text(HEADER + gpu_kernels([at for at in range(len(kernels)) if at not in refused]), "utf-8")
            self.step("bodies", "kernels", folder / "kernels.bodies", launches, [*core, for_gpu])
            bodies = [str(folder / "kernels.bodies"), f"{for_gpu}.bodies", str(self.library / "core.bodies")]
            command = [self.emit_ptx, "--crate-name", "kernels", "--output", str(folder / "kernels.ptx"), *bodies]
            done = subprocess.run(command, capture_output=True, text=True)
            if done.returncode == 0:
                break
            reason = re.search(r"the kernel `kernel_(\d+)` can't be compiled to PTX: (.*)", done.stderr)
            if not reason:
                raise RuntimeError(f"emit_ptx failed on {folder}: {done.stderr}")
            refused[int(reason[1])] = re.sub(r"^in `.*?`, which it calls: ", "", reason[2])
        else:
            return b"", folder / "cpu", refused
        return (folder / "kernels.ptx").read_bytes(), folder / "cpu", refused


def plant(text: str, fault: str, instead: str) -> str:
    """The text of a kernel with one fault, if there is a place for it."""
    # A loop's count, which is on the line of its `while`, stays as it is.
    lines = {it: text[text.rfind("\n", 0, it.start()) + 1 : it.start()] for it in re.finditer(fault, text)}
    places = [it for it, before in lines.items() if "while" not in before]
    if not places:
        return text
    place = random.Random(text).choice(places)
    return text[: place.start()] + place.expand(instead) + text[place.end() :]


def run(command: list) -> None:
    done = subprocess.run(command, capture_output=True, text=True)
    if done.returncode:
        raise RuntimeError(f"{' '.join(command)}\n{done.stdout}{done.stderr}")


def gpu_kernels(places: list) -> str:
    text = """unsafe extern "C" {
    safe fn rattle_gpu_thread_index_x() -> u32;
    safe fn rattle_gpu_block_index_x() -> u32;
    safe fn rattle_gpu_block_dim_x() -> u32;
}

"""
    for at in places:
        text += f"""#[kernel]
pub unsafe fn kernel_{at}(pairs: *const u64, out: *mut u64, n: u32) {{
    let first = rattle_gpu_block_index_x().wrapping_mul(rattle_gpu_block_dim_x());
    let index = first.wrapping_add(rattle_gpu_thread_index_x());
    if index < n {{
        let at = index as usize;
        unsafe {{ functions::of_{at}(*pairs.add(at * 2), *pairs.add(at * 2 + 1), out.add(at * {RESULTS})) }};
    }}
}}

"""
    return text


def cpu_program(count: int) -> str:
    calls = "".join(f"                {at} => functions::of_{at}(a, b, to),\n" for at in range(count))
    return f"""use std::process::ExitCode;

/// `cpu PAIRS RESULTS`: what each function writes for each pair of numbers, one function after another.
#[unconfined]
fn main() -> ExitCode {{
    let words: Vec<String> = std::env::args().collect();
    let Ok(bytes) = std::fs::read(&words[1]) else {{
        return ExitCode::from(3);
    }};
    let mut numbers = Vec::new();
    for chunk in bytes.chunks_exact(8) {{
        let mut number = 0u64;
        for byte in chunk.iter().rev() {{
            number = number << 8 | *byte as u64;
        }}
        numbers.push(number);
    }}
    let mut text = Vec::with_capacity(numbers.len() / 2 * {8 * RESULTS * count});
    for function in 0..{count}u32 {{
        for pair in numbers.chunks_exact(2) {{
            let mut out = [0u64; {RESULTS}];
            let (a, b, to) = (pair[0], pair[1], out.as_mut_ptr());
            unsafe {{
                match function {{
{calls}                _ => return ExitCode::from(4),
                }}
            }}
            for number in out {{
                text.extend_from_slice(&number.to_le_bytes());
            }}
        }}
    }}
    match std::fs::write(&words[2], &text) {{
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(5),
    }}
}}
"""


def results_of_cpu(cpu: Path, pairs: list, kernels: int) -> list:
    given, written = cpu.with_name("pairs"), cpu.with_name("results")
    given.write_bytes(b"".join(struct.pack("<QQ", a, b) for a, b in pairs))
    subprocess.run([cpu, given, written], check=True, timeout=PATIENCE)
    data, size = written.read_bytes(), 8 * RESULTS * len(pairs)
    return [data[at * size : (at + 1) * size] for at in range(kernels)]


def launch(gpu: Gpu, kernel: str, arguments: list, blocks: int) -> None:
    """As `Gpu.launch`, but gives up on a kernel that doesn't end."""
    function = C.c_void_p()
    gpu.call("cuModuleGetFunction", C.byref(function), gpu.module, kernel.encode())
    pointers = (C.c_void_p * len(arguments))(*[C.addressof(argument) for argument in arguments])
    gpu.call("cuLaunchKernel", function, blocks, 1, 1, THREADS, 1, 1, 0, None, pointers, None)
    end = time.monotonic() + LONGEST_LAUNCH
    # CUDA_ERROR_NOT_READY.
    while gpu.driver.cuStreamQuery(None) == 600:
        if time.monotonic() > end:
            # The driver would wait for the kernel when this process ends, unless it ends at once.
            threading.Timer(0.2, os._exit, [1]).start()
            raise RuntimeError(f"the launch hasn't ended after {LONGEST_LAUNCH} s")
    gpu.call("cuCtxSynchronize")


def load_unoptimized(gpu: Gpu, ptx: bytes) -> None:
    # CU_JIT_OPTIMIZATION_LEVEL.
    options, values = (C.c_int * 1)(7), (C.c_void_p * 1)(0)
    gpu.call("cuModuleLoadDataEx", C.byref(gpu.module), ptx, 1, options, values)


# A multiprocessing Event can be shared at spawn time, but not sent through the pool's task queue.
_worker_cancelled = None


def _init_worker(cancelled) -> None:
    global _worker_cancelled
    _worker_cancelled = cancelled


def differences(ptx: bytes, expected: list, pairs: list, skipped) -> tuple:
    """Launches every kernel. Gives the GPU's name, and by a kernel's place what is wrong with its results."""
    cancelled = _worker_cancelled
    if cancelled is not None and cancelled.is_set():
        return "", {}
    ptx += b"\0"
    gpu = Gpu(ptx)
    given = gpu.buffer(16 * len(pairs), b"".join(struct.pack("<QQ", a, b) for a, b in pairs))
    out = gpu.buffer(8 * RESULTS * len(pairs))

    def results(at: int) -> bytes:
        launch(gpu, f"kernel_{at}", [given, out, C.c_uint32(len(pairs))], (len(pairs) + THREADS - 1) // THREADS)
        return gpu.read(out, len(expected[at]))

    found: dict = {}
    at = 0
    try:
        for at, want in enumerate(expected):
            if cancelled is not None and cancelled.is_set():
                break
            if at in skipped:
                continue
            have = results(at)
            if have == want:
                continue
            place = next(i for i in range(0, len(want), 8) if want[i : i + 8] != have[i : i + 8])
            pair, result = divmod(place // 8, RESULTS)
            (cpu,), (got,) = (struct.unpack("<Q", it[place : place + 8]) for it in (want, have))
            a, b = pairs[pair]
            found[at] = f"result {result} for {a:#x} and {b:#x}: CPU {cpu:#x}, GPU {got:#x}"
        if found and not (cancelled is not None and cancelled.is_set()):
            load_unoptimized(gpu, ptx)
        for at in list(found):
            if cancelled is not None and cancelled.is_set():
                break
            if results(at) == expected[at]:
                found[at] += BY_DRIVER
    except RuntimeError as error:
        # The driver is of no use to this process after it, so the kernels after this one are not compared.
        found[at] = str(error)
    return gpu.name, found


class Processes:
    """Runs `differences` in processes, each of them once: a kernel that fails spoils the driver for its process, and
    the driver compiles one module at a time for each.

    A cancelled task must reach a spawned worker and return before it opens the driver.
    This runs without a GPU with `python3 -m doctest random_kernels.py`.

    >>> with Processes() as pool:
    ...     pool.cancelled.set()
    ...     pool.differences(b"", [], [], [])
    ('', {})
    """

    def __init__(self):
        context = multiprocessing.get_context("spawn")
        self.cancelled = context.Event()
        self.pool = context.Pool(
            GPU_PROCESSES, initializer=_init_worker, initargs=(self.cancelled,), maxtasksperchild=1
        )
        self.stopped = False

    def __enter__(self):
        return self

    def __exit__(self, *_) -> None:
        self.pool.terminate()

    def differences(self, *arguments) -> tuple:
        """Launches nothing more after a launch that failed, since the next ones may fail too: see `--controls`."""
        if self.stopped:
            return "", {}
        try:
            name, found = self.pool.apply_async(differences, arguments).get(PATIENCE)
        except multiprocessing.TimeoutError:
            # The process has died, or waits for the driver.
            name, found = "", {0: "no result from the process that launches it"}
        if any(not reason.startswith("result ") for reason in found.values()):
            self.stopped = True
            self.cancelled.set()
        return name, found


def shrink(builder: Builder, pool: Processes, name: str, kernel: Kernel, reason: str, pairs: list) -> tuple:
    """Looks for a smaller kernel that still differs: tries many at once, and goes on from the shortest."""

    def differ(batch: tuple) -> list:
        at, some = batch
        ptx, cpu, refused = builder.build(f"{name}-smaller-{at}", some)
        if not ptx:
            return []
        _, found = pool.differences(ptx, results_of_cpu(cpu, pairs, len(some)), pairs, refused)
        same = [at for at, why in found.items() if why.startswith("result ") and by_driver == why.endswith(BY_DRIVER)]
        return [(some[at], found[at]) for at in same]

    by_driver = reason.endswith(BY_DRIVER)
    end = time.monotonic() + SHRINKING
    with ThreadPoolExecutor(WORKERS) as threads:
        while True:
            # By their text, so that no two are the same.
            texts = {it.text("of"): it for it in kernel.smaller()}
            tried = [texts[text] for text in sorted(texts, key=len) if len(text) < len(kernel.text("of"))]
            for at in range(0, len(tried), 20 * WORKERS):
                if time.monotonic() > end or pool.stopped:
                    return kernel, reason
                batches = [(i, tried[at + 20 * i : at + 20 * i + 20]) for i in range(WORKERS)]
                found = [it for some in threads.map(differ, (it for it in batches if it[1])) for it in some]
                if found:
                    kernel, reason = min(found, key=lambda it: len(it[0].text("of")))
                    break
            else:
                return kernel, reason


# What to look for in a kernel's source, and what to put in its place. None of them makes an operation undefined, a loop
# endless or an index too large.
FAULTS = [
    (r"\.wrapping_add\(", ".wrapping_sub("),
    (r"\.wrapping_sub\(", ".wrapping_add("),
    (r"\.wrapping_mul\(", ".wrapping_add("),
    (r"\.wrapping_shr\(", ".wrapping_shl("),
    (r"\.rotate_left\(", ".rotate_right("),
    (r"\bdiv_([iu])", r"rem_\1"),
    # Not the mask of a shift.
    (r" & (?!\d+\))", " | "),
    (r" \^ ", " | "),
    (r" < ", " <= "),
    (r" == ", " != "),
    (r"\.min\(", ".max("),
    (r"\bfused_", "rounded_"),
    (r"\.floor\(\)", ".ceil()"),
    (r"\.trunc\(\)", ".round_ties_even()"),
    (r" / ", " * "),
    (r"\bcontinue '", "break '"),
]


def controls(builder: Builder, pool: Processes, kernels: list, pairs: list) -> int:
    def shown(numbered: tuple) -> tuple:
        number, fault = numbered
        if pool.stopped:
            return 0, 0
        ptx, cpu, refused = builder.build(f"fault-{number}", kernels, fault)
        if pool.stopped or not ptx:
            planted = sum(plant(it.text("of"), *fault) != it.text("of") for it in kernels)
            return 0, planted
        expected = results_of_cpu(cpu, pairs, len(kernels))
        if pool.stopped:
            planted = sum(plant(it.text("of"), *fault) != it.text("of") for it in kernels)
            return 0, planted
        found = pool.differences(ptx, expected, pairs, refused)[1]
        planted = sum(plant(it.text("of"), *fault) != it.text("of") for it in kernels)
        return sum(why.startswith("result ") and not why.endswith(BY_DRIVER) for why in found.values()), planted

    missed = 0
    with ThreadPoolExecutor(WORKERS) as threads:
        for (fault, instead), (found, planted) in zip(FAULTS, threads.map(shown, enumerate(FAULTS))):
            missed += not found
            print(f"{'found ' if found else 'MISSED'} {found:2} of {planted:2}: {fault} -> {instead}")
    print(f"{len(FAULTS)} kinds of planted faults, {missed} missed")
    return 1 if missed or pool.stopped else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("rattle")
    parser.add_argument("emit_ptx")
    parser.add_argument("library", type=Path)
    parser.add_argument("work", type=Path)
    parser.add_argument("--seed", type=int, default=2026)
    parser.add_argument("--crates", type=int, default=8)
    parser.add_argument("--controls", action="store_true")
    arguments = parser.parse_args()
    builder = Builder(arguments.rattle, arguments.emit_ptx, arguments.library, arguments.work)
    pairs = integers(random.Random(2026))[::4]

    def compare(seed: int) -> tuple:
        random_numbers = random.Random(seed)
        kernels = [Writer(random_numbers).kernel for _ in range(KERNELS)]
        if pool.stopped:
            return seed, kernels, {}, ("", {})
        ptx, cpu, refused = builder.build(f"random-{seed}", kernels)
        if pool.stopped or not ptx:
            return seed, kernels, refused, ("", {})
        expected = results_of_cpu(cpu, pairs, KERNELS)
        if pool.stopped:
            return seed, kernels, refused, ("", {})
        return seed, kernels, refused, pool.differences(ptx, expected, pairs, refused)

    if arguments.controls:
        random_numbers = random.Random(arguments.seed)
        with Processes() as pool:
            return controls(builder, pool, [Writer(random_numbers).kernel for _ in range(KERNELS)], pairs)

    seeds = range(arguments.seed, arguments.seed + arguments.crates)
    reasons: dict = {}
    # How many kernels differ, by whether the driver's optimizer is the likely culprit.
    failed, name = {False: 0, True: 0}, ""
    with Processes() as pool, ThreadPoolExecutor(WORKERS) as threads:
        for seed, kernels, refused, (gpu, found) in threads.map(compare, seeds):
            name = name or gpu
            for reason in refused.values():
                reasons[reason] = reasons.get(reason, 0) + 1
            for at, reason in sorted(found.items()):
                by_driver = reason.endswith(BY_DRIVER)
                failed[by_driver] += 1
                print(f"seed {seed}, kernel {at}: {reason}", flush=True)
                if failed[by_driver] == 1 and reason.startswith("result "):
                    least, reason = shrink(builder, pool, f"random-{seed}", kernels[at], reason, pairs)
                    print(f"A smaller one, {reason}\n\n{least.text('of')}", flush=True)

    total, count = KERNELS * arguments.crates, sum(reasons.values())
    for reason, times in sorted(reasons.items(), key=lambda it: -it[1]):
        print(f"{times} refused: {reason}")
    compared = (total - count) * len(pairs) * RESULTS
    differ = f"{sum(failed.values())} kernels differ, {failed[True]} of them only with the driver's optimizer"
    print(f"{name}: {total - count} random kernels, {compared} results, {differ}, {count} refused")
    if pool.stopped:
        print("A launch failed, so the crates after it were not compared, and the count above is too high")
    if count > MOST_REFUSED * total:
        print(f"emit_ptx refused more than {MOST_REFUSED:.0%} of the kernels")
        return 1
    return 1 if any(failed.values()) else 0


if __name__ == "__main__":
    sys.exit(main())
