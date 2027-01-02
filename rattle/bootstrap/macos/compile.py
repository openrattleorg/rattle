#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
"""Native macOS (arm64) Rattle Stage 0+1 compiler driver.

Runs `RattleReference` via our native macOS `antt` to lower `.rt` crates to Rattle MIR (`Whole`),
then compiles `Whole` directly to a native arm64 Mach-O executable via `RattleMacOS` (zero C compiler)
and ad-hoc signs it with `codesign`.
"""

import argparse
import concurrent.futures
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

MACOS_DIR = Path(__file__).resolve().parent
RATTLE_DIR = MACOS_DIR.parents[1]
REPO_DIR = RATTLE_DIR.parent
DEFAULT_ANTT = REPO_DIR / "antt" / "target" / "release" / "antt"
DEFAULT_CACHE = REPO_DIR / "build" / "antt-cache"
STEP_LIMIT = "400000000000"
MEMORY_LIMIT = "256GiB"
PAGE_SIZE = 16384  # Apple Silicon 16 KiB pages


def antt_list(items: list[str]) -> str:
    return "".join(f"{x} ∷ " for x in items) + "[]"


def antt_texts(words: list[str]) -> str:
    return "".join(f'text "{w}" ∷ ' for w in words) + "[]"


def antt_bytes(data: bytes) -> str:
    # Emit as `joined [ [ b0, b1, ... ], ... ]` in chunks of 64 bytes (AnTT requires spaces inside `[ ... ]`).
    if not data:
        return "joined []"
    chunks = []
    for i in range(0, len(data), 64):
        chunk = data[i : i + 64]
        chunks.append("[ " + ", ".join(str(b) for b in chunk) + " ]")
    return "joined [ " + ", ".join(chunks) + " ]"


def with_strings(raw: str) -> str:
    """Compact sequences of printable ASCII `104 ∷ 105 ∷` into `text "hi" ++` just like stage0.sh."""
    spelled: dict[str, str] = {str(c): chr(c) for c in range(32, 127)}
    spelled["10"] = "\\n"
    spelled["34"] = '\\"'
    spelled["92"] = "\\\\"

    out: list[str] = []
    run: list[str] = []
    held = ""
    last = ""

    def flush() -> None:
        if run:
            out.append(f'text "{"".join(run)}" ++ ')
            run.clear()

    for tok in raw.split(" "):
        if held and tok == "∷":
            run.append(spelled[held])
            held = ""
            last = tok
            continue
        if held:
            flush()
            out.append(held + " ")
            held = ""
        m = re.match(r"^(\(+)(.*)$", tok)
        if m:
            starts, word = m.group(1), m.group(2)
        else:
            starts, word = "", tok
        if word in spelled and (starts or last in ("∷", "=")):
            if starts:
                flush()
                out.append(starts)
            held = word
        else:
            flush()
            out.append(tok + " ")
        last = tok
    if held:
        flush()
        out.append(held + " ")
    flush()
    return "".join(out)


class BuildWork:
    def __init__(self, work_dir: Path, antt_bin: Path, cache_dir: Path, jobs: int):
        self.work_dir = work_dir
        self.src_dir = work_dir / "src"
        self.antt_bin = antt_bin
        self.cache_dir = cache_dir
        self.jobs = jobs
        self.lib_lock = threading.Lock()
        self.lib_lock_modules: set[str] = set()
        self.imports_text = ""

    def env(self) -> dict[str, str]:
        e = os.environ.copy()
        e["LC_ALL"] = "C"
        e["ANTT_CACHE_DIR"] = str(self.cache_dir)
        return e

    def init_project(self) -> None:
        self.src_dir.mkdir(parents=True, exist_ok=True)
        self.cache_dir.mkdir(parents=True, exist_ok=True)
        ref_dir = RATTLE_DIR / "reference"
        proj = json.loads((ref_dir / "antt-project.json").read_text(encoding="utf-8"))
        proj["name"] = "Build"
        new_mounts: dict[str, str] = {}
        for k, v in proj["mounts"].items():
            if v.startswith(".") or v.startswith("m"):
                new_mounts[k] = str((ref_dir / v).resolve())
            else:
                new_mounts[k] = v
        new_mounts["RattleReference"] = str(ref_dir.resolve())
        new_mounts["RattleStage0"] = str((ref_dir / "stage0").resolve())
        new_mounts["RattleMini"] = str((RATTLE_DIR / "bootstrap/backend").resolve())
        new_mounts["RattleMacOS"] = str(MACOS_DIR.resolve())
        for m in ("link", "linux", "object"):
            new_mounts[f"Rattle.{m}"] = str((RATTLE_DIR / "build/mounts" / m).resolve())
        proj["mounts"] = new_mounts
        (self.work_dir / "antt-project.json").write_text(
            json.dumps(proj, indent=2) + "\n", encoding="utf-8"
        )
        lib_file = self.src_dir / "Lib.antt"
        if lib_file.exists():
            for line in lib_file.read_text(encoding="utf-8").splitlines():
                m = re.match(r"^pub mod (\S+)$", line.strip())
                if m:
                    self.lib_lock_modules.add(m.group(1))
        else:
            lib_file.write_text("", encoding="utf-8")

    def ensure_lib_mod(self, name: str) -> None:
        with self.lib_lock:
            if name not in self.lib_lock_modules:
                self.lib_lock_modules.add(name)
                with open(self.src_dir / "Lib.antt", "a", encoding="utf-8") as f:
                    f.write(f"pub mod {name}\n")

    def define(self, name: str, typ: str, body: str, deps: list[str]) -> None:
        lines = [self.imports_text.rstrip("\n")]
        for mod in deps:
            lines.append(f"from Build.{mod} use value as {mod}")
        flat_body = body.replace("\n", " ")
        lines.append(f"abbrev pub value : {typ}")
        lines.append(f"value = {flat_body}")
        tmp = self.work_dir / f"{name}.new"
        tmp.write_text("\n".join(lines) + "\n", encoding="utf-8")
        tmp.replace(self.src_dir / f"{name}.antt")
        self.ensure_lib_mod(name)

    def evaluate(self, name: str, typ: str, expr: str, deps: list[str]) -> str:
        out_file = self.work_dir / name
        if out_file.exists():
            return out_file.read_text(encoding="utf-8")
        step_name = f"Step{name}"
        self.define(step_name, typ, expr, deps)
        cmd = [
            str(self.antt_bin),
            "nf",
            "--whole",
            "--step-limit",
            STEP_LIMIT,
            "--memory-limit",
            MEMORY_LIMIT,
            f"src/{step_name}.antt",
            "value",
        ]
        res = subprocess.run(
            cmd, cwd=self.work_dir, env=self.env(), capture_output=True, text=True
        )
        log_file = self.work_dir / f"{name}.log"
        log_file.write_text(res.stderr, encoding="utf-8")
        if res.returncode != 0:
            sys.stderr.write(f"--- antt nf failed for {name} ---\n{res.stderr}\n")
            raise RuntimeError(f"antt nf failed for {name}")
        m = re.search(r"^record \{failures = [^[][^;]*", res.stdout, re.MULTILINE)
        if m:
            sys.stderr.write(f"--- stage0 failure in {name}: {m.group(0)} ---\n")
            raise RuntimeError(f"stage0 failure in {name}")
        tmp = self.work_dir / f"{name}.out"
        tmp.write_text(res.stdout, encoding="utf-8")
        tmp.replace(out_file)
        return res.stdout

    def step(self, name: str, typ: str, expr: str, deps: list[str]) -> str:
        val = self.evaluate(name, typ, expr, deps)
        mod_file = self.src_dir / f"{name}.antt"
        if not mod_file.exists():
            cleaned = re.sub(r" \{s = [^{}]*\}", "", val)
            if typ in ("Parsed", "Part", "Round", "Named"):
                cleaned = with_strings(cleaned)
            self.define(name, typ, cleaned, [])
        return val

    def check_file(self, rel_path: str) -> None:
        cmd = [
            str(self.antt_bin),
            "check",
            "--step-limit",
            STEP_LIMIT,
            "--memory-limit",
            MEMORY_LIMIT,
            rel_path,
        ]
        res = subprocess.run(
            cmd, cwd=self.work_dir, env=self.env(), capture_output=True, text=True
        )
        if res.returncode != 0:
            sys.stderr.write(f"--- antt check failed for {rel_path} ---\n{res.stderr}\n")
            raise RuntimeError(f"antt check failed for {rel_path}")


def split_pieces(work: BuildWork, crate_name: str, root_file: Path) -> list[tuple[Path, list[str]]]:
    pieces_dir = work.work_dir / "pieces"
    pieces_dir.mkdir(exist_ok=True)
    root_dir = root_file.parent
    rt_files = sorted(p.relative_to(root_dir) for p in root_dir.rglob("*.rt"))
    result: list[tuple[Path, list[str]]] = []
    count = 0
    for rel in rt_files:
        count += 1
        module = [] if rel.name == root_file.name and len(rel.parts) == 1 else list(rel.with_suffix("").parts)
        text = (root_dir / rel).read_text(encoding="utf-8")
        stem = pieces_dir / f"{crate_name}.{count}."
        part_num = 1
        cur_lines: list[str] = []

        def flush_part() -> None:
            nonlocal part_num, cur_lines
            p = Path(f"{stem}{part_num}")
            p.write_text("".join(cur_lines), encoding="utf-8")
            result.append((p, module))
            part_num += 1
            cur_lines = []

        for line in text.splitlines(keepends=True):
            while len(line) > 40000 and "; pub const " in line:
                idx = line.index("; pub const ")
                cur_lines.append(line[: idx + 1] + "\n")
                flush_part()
                line = line[idx + 2 :]
            cur_lines.append(line)
        flush_part()
    return result


def run_stage0_mir(work: BuildWork, crates_spec: list[tuple[str, Path, list[str]]]) -> None:
    work.imports_text = (RATTLE_DIR / "reference/stage0/imports").read_text(encoding="utf-8")

    # 1. Syntax batches
    syntax_batches: dict[str, list[tuple[str, list[tuple[Path, list[str]]]]]] = {}
    all_batches: list[tuple[str, list[tuple[Path, list[str]]]]] = []
    crate_piece_bytes: dict[str, int] = {}

    for cname, root_file, _ in crates_spec:
        pieces = split_pieces(work, cname, root_file)
        crate_piece_bytes[cname] = sum(p.stat().st_size for p, _ in pieces)
        batch_id = 100
        cur_size = 0
        cur_list: list[tuple[Path, list[str]]] = []
        cb: list[tuple[str, list[tuple[Path, list[str]]]]] = []
        for p, mod in pieces:
            if cur_size >= 30000 and cur_list:
                bname = f"Syntax{batch_id}_{cname}"
                cb.append((bname, cur_list))
                all_batches.append((bname, cur_list))
                batch_id += 1
                cur_size = 0
                cur_list = []
            cur_size += p.stat().st_size
            cur_list.append((p, mod))
        bname = f"Syntax{batch_id}_{cname}"
        cb.append((bname, cur_list))
        all_batches.append((bname, cur_list))
        syntax_batches[cname] = cb

    print(f"[stage0] syntax: {len(all_batches)} batch(es)", file=sys.stderr)

    done_syntax = [0]
    syn_lock = threading.Lock()

    def parse_batch(item: tuple[str, list[tuple[Path, list[str]]]]) -> None:
        bname, entries = item
        already = (work.work_dir / bname).exists() and (work.src_dir / f"{bname}.antt").exists()
        if not already:
            sources = ", ".join(
                f"({antt_texts(mod)}, {antt_bytes(p.read_bytes())})" for p, mod in entries
            )
            work.step(bname, "Parsed", f"parse_pieces [ {sources} ]", [])
            work.check_file(f"src/{bname}.antt")
        with syn_lock:
            done_syntax[0] += 1
            if done_syntax[0] % 50 == 0 or done_syntax[0] == len(all_batches):
                print(f"[stage0] syntax: {done_syntax[0]}/{len(all_batches)}", file=sys.stderr, flush=True)

    if work.jobs <= 1 or len(all_batches) <= 1:
        for b in all_batches:
            parse_batch(b)
    else:
        with concurrent.futures.ThreadPoolExecutor(max_workers=work.jobs) as ex:
            list(ex.map(parse_batch, all_batches))

    # 2. Names, crate by crate
    limits = "(record { max_type_depth = DEFAULT_TYPE_DEPTH })"
    effort = "(record { search_depth = DEFAULT_SEARCH_DEPTH; max_macro_depth = DEFAULT_MACRO_DEPTH })"
    every = "(λ _. no_item)"
    items = f"(no_items {limits} {effort})"
    crate_mods: list[str] = []

    for cname, _, deps in crates_spec:
        print(f"[stage0] names: {cname}", file=sys.stderr)
        syn_names = [bname for bname, _ in syntax_batches[cname]]
        crate_expr = (
            f'{items} (record {{ name = text "{cname}"; '
            f"dependencies = {antt_texts(deps)}; files = [] }}) "
            f"(files_of ({antt_list(syn_names)}))"
        )
        parts: list[str] = []
        has_macros = any(
            "macro_rules!" in p.read_text(encoding="utf-8", errors="ignore")
            for _, entries in syntax_batches[cname]
            for p, _ in entries
        )
        if has_macros:
            part_num = 1
            while True:
                pname = f"Part{part_num}_{cname}"
                val = work.step(
                    pname,
                    "Part",
                    f"read_part 600 {crate_expr} ({antt_list(parts)})",
                    syn_names + parts + crate_mods,
                )
                parts.append(pname)
                if re.match(r"^record \{failures = \[\]; unread = none", val):
                    break
                part_num += 1

        if crate_piece_bytes[cname] < 400000:
            work.step(
                f"Crate_{cname}",
                "Named",
                f"name_crate {crate_expr} ({antt_list(parts)})",
                syn_names + parts + crate_mods,
            )
        else:
            # Large crates resolve imports in separate Stage 0 rounds to bound memory.
            rounds: list[str] = []
            while True:
                rname = f"Round{len(rounds) + 1}_{cname}"
                val = work.step(
                    rname,
                    "Round",
                    f"import_round {crate_expr} ({antt_list(parts)}) ({antt_list(rounds)})",
                    syn_names + parts + rounds + crate_mods,
                )
                rounds.append(rname)
                if not re.search(r"^record \{failures = \[\]; more = true", val, re.MULTILINE):
                    break
            work.step(
                f"Imported_{cname}",
                "Named",
                f"import_crate {crate_expr} ({antt_list(parts)}) ({antt_list(rounds)})",
                syn_names + parts + rounds + crate_mods,
            )
            work.step(
                f"Crate_{cname}",
                "Named",
                f"finish_crate {items} Imported_{cname}",
                [f"Imported_{cname}"] + crate_mods,
            )
        crate_mods.append(f"Crate_{cname}")
        every = f"(then_named {every} Crate_{cname})"
        items = f"(items_of {every} Crate_{cname})"

    work.define("Every", "Items", items, crate_mods)

    # 3. MIR batches
    ends_raw = work.evaluate("Ends", "List ℕ", "batch_ends 6000 Every", ["Every"])
    cuts = [0] + [int(x) for x in re.findall(r"\d+", ends_raw)]
    print(f"[stage0] MIR: {len(cuts) - 1} batch(es)", file=sys.stderr)

    below: dict[str, list[str]] = {}
    starts: dict[int, str] = {}
    for cname, _, deps in crates_spec:
        wanted = {crate_mods[0], f"Crate_{cname}"}
        for d in deps:
            wanted.update(below.get(d, []))
        ev = "(λ _. no_item)"
        bl: list[str] = []
        for cm in crate_mods:
            if cm in wanted:
                ev = f"(then_named {ev} {cm})"
                bl.append(cm)
        below[cname] = bl
        work.define(f"Seen_{cname}", "Items", f"items_of {ev} Crate_{cname}", bl)
        head = (work.work_dir / f"Crate_{cname}").read_text(encoding="utf-8")[:200]
        m = re.match(r"^[^=]*= \[\]; count = (\d+)", head)
        if m:
            starts[int(m.group(1))] = cname

    mir_tasks: list[tuple[int, int, str]] = []
    cur_cname = crates_spec[0][0]
    for i in range(1, len(cuts)):
        if cuts[i - 1] in starts:
            cur_cname = starts[cuts[i - 1]]
        mir_tasks.append((cuts[i - 1], cuts[i], cur_cname))

    done_mir = [0]
    mir_lock = threading.Lock()

    def translate_one(t: tuple[int, int, str]) -> None:
        lo, hi, cn = t
        work.step(f"Mir{lo}", "Translated", f"translate_batch Seen_{cn} {lo} {hi}", [f"Seen_{cn}"])
        with mir_lock:
            done_mir[0] += 1
            if done_mir[0] % 100 == 0 or done_mir[0] == len(mir_tasks):
                print(f"[stage0] MIR: {done_mir[0]}/{len(mir_tasks)}", file=sys.stderr, flush=True)

    if work.jobs <= 1 or len(mir_tasks) <= 1:
        for t in mir_tasks:
            translate_one(t)
    else:
        with concurrent.futures.ThreadPoolExecutor(max_workers=work.jobs) as ex:
            list(ex.map(translate_one, mir_tasks))

    # Build Whole : Source
    def search_tree(lo: int, hi: int) -> str:
        mid = (lo + hi) // 2
        if lo == mid:
            return f"Mir{cuts[mid]}"
        return f"(elim (id < {cuts[mid]}) [ true ↦ {search_tree(lo, mid)} | false ↦ {search_tree(mid, hi)} ])"

    work.step("BuiltIn", "List (List ℕ × ℕ)", "built_in_traits Every", ["Every"])
    work.step("Definers", "List (ℕ × ℕ)", "definers Every", ["Every"])
    main_val = work.evaluate("Main", "ℕ", "main_id Every", ["Every"]).strip()
    mir_deps = [f"Mir{c}" for c in cuts[:-1]]
    work.define(
        "Whole",
        "Source",
        f"program_of {limits} BuiltIn Definers {main_val} (λ id. {search_tree(0, len(cuts) - 1)})",
        ["BuiltIn", "Definers"] + mir_deps,
    )

    # Collect static IDs out of order (matching stage0.sh)
    static_ids: list[int] = []
    for mir_dep in mir_deps:
        txt = (work.src_dir / f"{mir_dep}.antt").read_text(encoding="utf-8")
        for m in re.finditer(r"of_static record \{id = (\d+)", txt):
            static_ids.append(int(m.group(1)))
    shuffled = sorted(
        enumerate(static_ids, start=1), key=lambda pair: (pair[0] * 7919) % 10007
    )
    (work.work_dir / "statics").write_text(
        "\n".join(str(sid) for _, sid in shuffled) + ("\n" if shuffled else ""),
        encoding="utf-8",
    )
    print(f"[stage0] MIR complete: main_id={main_val}, statics={len(static_ids)}", file=sys.stderr)


def run_macos_assemble(work: BuildWork, output_path: Path) -> None:
    """Assemble Whole : Source into a native arm64 Mach-O executable using RattleMacOS."""
    work.imports_text = (MACOS_DIR / "imports").read_text(encoding="utf-8")

    # Clean previous assemble artifacts
    for pat in ("Survey*", "Entries*", "Piece*", "Count", "Layout", "Statics", "items", "stubs"):
        for p in work.work_dir.glob(pat):
            if p.is_file():
                p.unlink()
    for pat in ("StepSurvey*", "StepPiece*", "Entries*", "Layout.antt", "Statics.antt"):
        for p in work.src_dir.glob(pat):
            p.unlink()

    # Rebuild Lib.antt without stale assemble modules
    lib_lines = (work.src_dir / "Lib.antt").read_text(encoding="utf-8").splitlines()
    kept = [l for l in lib_lines if not re.search(r"Survey|Piece|Entries|Layout|Statics|StepCount", l)]
    (work.src_dir / "Lib.antt").write_text("\n".join(kept) + ("\n" if kept else ""), encoding="utf-8")
    work.lib_lock_modules = {l.split()[-1] for l in kept if l.strip()}

    def parse_survey(raw: str) -> list[str]:
        lines = []
        for chunk in raw.split(";"):
            m = re.search(r'(needs|code|stub|missing|constant|data|zeros|local) [^"]*[^" ]', chunk)
            if m:
                lines.append(m.group(0))
        return lines

    survey_lines: list[str] = []
    survey_lines.extend(parse_survey(work.evaluate("SurveyRuntime", "List String", "survey_runtime", [])))
    survey_lines.extend(parse_survey(work.evaluate("SurveyMain", "List String", "first_need Whole", ["Whole"])))

    statics_file = work.work_dir / "statics"
    if statics_file.exists():
        for line in statics_file.read_text(encoding="utf-8").splitlines():
            if line.strip():
                survey_lines.append(f"needs static_item {line.strip()}")

    seen_needs: set[str] = set()
    round_num = 1000
    while True:
        new_needs = sorted(
            {l.removeprefix("needs ") for l in survey_lines if l.startswith("needs ")} - seen_needs
        )
        if not new_needs:
            break
        print(f"[macos] survey round {round_num - 999}: {len(new_needs)} item(s)", file=sys.stderr)
        seen_needs.update(new_needs)
        batch_size = max(40, min(300, (len(new_needs) + work.jobs - 1) // max(1, work.jobs)))
        batches = [new_needs[i : i + batch_size] for i in range(0, len(new_needs), batch_size)]

        def do_survey(idx_batch: tuple[int, list[str]]) -> list[str]:
            idx, b = idx_batch
            name = f"Survey_{round_num}_{idx}"
            raw = work.evaluate(name, "List String", f"survey Whole [ {', '.join(b)} ]", ["Whole"])
            return parse_survey(raw)

        if work.jobs <= 1 or len(batches) <= 1:
            for idx, b in enumerate(batches):
                survey_lines.extend(do_survey((idx, b)))
        else:
            with concurrent.futures.ThreadPoolExecutor(max_workers=work.jobs) as ex:
                for res in ex.map(do_survey, enumerate(batches)):
                    survey_lines.extend(res)
        round_num += 1

    # Deduplicate and sort items by hash (field 2, numeric)
    item_lines = sorted(
        {l for l in survey_lines if not l.startswith("needs ")},
        key=lambda l: int(l.split()[1]),
    )
    (work.work_dir / "items").write_text("\n".join(item_lines) + "\n", encoding="utf-8")

    missing = [l for l in item_lines if l.startswith("missing ")]
    if missing:
        for m in missing:
            print("error: missing MIR or layout for:", " ".join(m.split()[5:]), file=sys.stderr)
        sys.exit(1)

    hashes = [l.split()[1] for l in item_lines]
    if len(hashes) != len(set(hashes)):
        sys.exit("error: duplicate item hash in survey")

    stubs = [l for l in item_lines if l.startswith("stub ")]
    (work.work_dir / "stubs").write_text(
        "\n".join(" ".join(s.split()[5:]) for s in stubs) + ("\n" if stubs else ""),
        encoding="utf-8",
    )
    print(f"[macos] surveyed {len(item_lines)} items ({len(stubs)} stubs)", file=sys.stderr)

    # Lay out 16 KiB-aligned Mach-O segments matching RattleMacOS.Directory!
    def pages16(size: int) -> int:
        return (size // PAGE_SIZE + 1) * PAGE_SIZE

    def slot(size: int, align: int) -> int:
        room = ((size + align + 14) // 16) * 16
        return max(16, room)

    sections: dict[str, list[str]] = {k: [] for k in ("constant", "code", "data", "zeros", "local")}
    sec_sizes: dict[str, int] = {k: 0 for k in sections}
    pointers_bytes = 0

    for line in item_lines:
        w = line.split()
        sec = "code" if w[0] == "stub" else w[0]
        sections[sec].append(line)
        sec_sizes[sec] += slot(int(w[2]), int(w[3]))
        pointers_bytes += 24 * int(w[4])

    # Segment layout (16 KiB pages!):
    #   Page 0      (0x0000 .. 0x4000): Mach-O header & load commands
    #   Pointers    (0x4000 ..       ): static pointer relocation table (in __TEXT)
    #   Rodata      (page-aligned    ): constants (in __TEXT)
    #   Text        (page-aligned    ): ARM64 machine code (in __TEXT)
    #   __DATA starts on next 16 KiB page:
    #     Imports   (1 page = 16 KiB ): libSystem.B.dylib chained-fixup GOT slots!
    #     Data      (page-aligned    ): mutable statics (in __DATA)
    #     Bss       (page-aligned    ): zero-init statics (in __DATA, zerofill)
    #     Tables    (1 page = 16 KiB ): empty tables page (in __DATA, zerofill)
    #     Locals    (page-aligned    ): thread-local template (in __DATA, zerofill)
    #   __LINKEDIT starts on next 16 KiB file offset after Data!
    pointers_start = PAGE_SIZE
    rodata_start = pointers_start + pages16(pointers_bytes)
    text_start = rodata_start + pages16(sec_sizes["constant"])
    imports_start = text_start + pages16(sec_sizes["code"])
    data_start = imports_start + PAGE_SIZE
    bss_start = data_start + pages16(sec_sizes["data"])
    tables_start = bss_start + pages16(sec_sizes["zeros"])
    locals_start = tables_start + PAGE_SIZE

    made = 0
    entry_mods: list[str] = []

    def entries_tree(keys: list[str], offs: list[int], items_s: list[str], lo: int, hi: int) -> str:
        if lo > hi:
            return "no_entries"
        mid = (lo + hi) // 2
        return (
            f"(entry {entries_tree(keys, offs, items_s, lo, mid - 1)} {keys[mid]} "
            f"(at ({items_s[mid]}) {offs[mid]}) {entries_tree(keys, offs, items_s, mid + 1, hi)})"
        )

    def batches_tree(terms: list[str], fkeys: list[str], starts_l: list[int], lo: int, hi: int) -> str:
        if lo == hi:
            return terms[lo]
        mid = (lo + hi + 1) // 2
        return (
            f"(split {batches_tree(terms, fkeys, starts_l, lo, mid - 1)} "
            f"{fkeys[mid]} {starts_l[mid]} {batches_tree(terms, fkeys, starts_l, mid, hi)})"
        )

    def lay_section(sec: str, cursor: int) -> str:
        nonlocal made
        sec_lines = sections[sec]
        terms: list[str] = []
        fkeys: list[str] = []
        starts_l: list[int] = []
        i = 0
        while i < len(sec_lines) or not terms:
            made += 1
            bstart = cursor
            keys: list[str] = []
            offs: list[int] = []
            items_s: list[str] = []
            pcount = 0
            while len(keys) < 300 and cursor - bstart < 300000 and i < len(sec_lines):
                line = sec_lines[i]
                w = line.split()
                sz, al, ptrs = int(w[2]), int(w[3]), int(w[4])
                off = ((cursor + al - 1) // al) * al
                item_str = " ".join(w[5:])
                keys.append(w[1])
                offs.append(off)
                items_s.append(item_str)
                cursor += slot(sz, al)
                pcount += 24 * ptrs
                i += 1
            ename = f"Entries{made}"
            work.define(ename, "Entries", entries_tree(keys, offs, items_s, 0, len(keys) - 1), [])
            entry_mods.append(ename)
            fkeys.append(keys[0] if keys else "0")
            starts_l.append(bstart)
            terms.append(
                f"(batch (record {{ start = {bstart}; end = {cursor}; "
                f"pointers = {pcount}; entries = λ _. {ename} }}))"
            )
        return batches_tree(terms, fkeys, starts_l, 0, len(terms) - 1)

    rodata_b = lay_section("constant", rodata_start)
    text_b = lay_section("code", text_start)
    data_b = lay_section("data", data_start)
    bss_b = lay_section("zeros", bss_start)
    locals_b = lay_section("local", locals_start)

    layout_expr = (
        f"record {{ sizes = record {{ pointers = {pointers_bytes}; rodata = {sec_sizes['constant']}; "
        f"text = {sec_sizes['code']}; variables = {sec_sizes['data']}; "
        f"bss = {sec_sizes['zeros']}; locals = {sec_sizes['local']} }}; "
        f"rodata = {rodata_b}; text = {text_b}; variables = {data_b}; bss = {bss_b}; locals = {locals_b} }}"
    )
    work.define("Layout", "Hints", layout_expr, entry_mods)

    if statics_file.exists() and statics_file.read_text(encoding="utf-8").strip():
        listed = [l.strip() for l in statics_file.read_text(encoding="utf-8").splitlines() if l.strip()]
    else:
        sids = []
        for l in item_lines:
            m = re.search(r"static_item (\d+)$", l)
            if m and m.group(1) != "2001":
                sids.append(int(m.group(1)))
        listed = [
            str(sid)
            for _, sid in sorted(enumerate(sids, start=1), key=lambda p: (p[0] * 7919) % 10007)
        ]
    work.define("Statics", "List ℕ", antt_list(listed), [])

    count_raw = work.evaluate("Count", "ℕ", "piece_count Layout", ["Layout"]).strip()
    piece_count = int(count_raw)
    print(f"[macos] emitting {piece_count} Mach-O piece(s)", file=sys.stderr)

    done_pieces = [0]
    piece_lock = threading.Lock()

    def eval_piece(idx: int) -> bytes:
        raw = work.evaluate(
            f"Piece{idx}", "Option (List ℕ)", f"piece Whole Statics Layout {idx}", ["Whole", "Statics", "Layout"]
        ).strip()
        if not raw.startswith("some "):
            raise RuntimeError(f"piece {idx} returned none!")
        words = [int(x) for x in re.findall(r"\d+", raw)]
        with piece_lock:
            done_pieces[0] += 1
            if done_pieces[0] % 20 == 0 or done_pieces[0] == piece_count:
                print(f"[macos] pieces: {done_pieces[0]}/{piece_count}", file=sys.stderr, flush=True)
        return b"".join(struct.pack("<Q", w) for w in words)

    if work.jobs <= 1 or piece_count <= 1:
        chunks = [eval_piece(i) for i in range(piece_count)]
    else:
        with concurrent.futures.ThreadPoolExecutor(max_workers=work.jobs) as ex:
            chunks = list(ex.map(eval_piece, range(piece_count)))

    raw_macho = b"".join(chunks)
    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_bytes(raw_macho)
    output_path.chmod(0o755)
    subprocess.run(["codesign", "-s", "-", "-f", str(output_path)], check=True)
    print(f"[macos] built & ad-hoc signed native arm64 Mach-O: {output_path} ({len(raw_macho)} bytes)", file=sys.stderr)


def main() -> None:
    ap = argparse.ArgumentParser(description="Compile Rattle crates natively on arm64 macOS")
    ap.add_argument("crates_manifest", help="Manifest file: each line is `name root.rt [deps...]`")
    ap.add_argument("output", help="Output arm64 Mach-O executable path")
    ap.add_argument("--work", help="Working directory (reuses intermediate MIR/syntax steps)")
    ap.add_argument("--antt", default=str(DEFAULT_ANTT), help="Path to native macOS antt binary")
    ap.add_argument("--cache", default=str(DEFAULT_CACHE), help="ANTT_CACHE_DIR path")
    ap.add_argument("-j", "--jobs", type=int, default=4, help="Parallel antt worker processes")
    ap.add_argument("--mir-only", action="store_true", help="Stop after lowering crates to MIR (Whole)")
    ap.add_argument("--assemble-only", action="store_true", help="Skip stage0 MIR and run RattleMacOS assembly")
    args = ap.parse_args()

    # Ensure build/mounts exists
    if not (RATTLE_DIR / "build/mounts/object/src/Lib.antt").exists():
        subprocess.run([sys.executable, str(MACOS_DIR / "generate_mounts.py")], check=True)

    manifest_path = Path(args.crates_manifest).resolve()
    crates_spec: list[tuple[str, Path, list[str]]] = []
    for line in manifest_path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        toks = line.split()
        cname = toks[0]
        rpath = Path(toks[1])
        if not rpath.is_absolute():
            rpath = (manifest_path.parent / rpath).resolve()
        crates_spec.append((cname, rpath, toks[2:]))

    work_dir = Path(args.work).resolve() if args.work else Path(tempfile.mkdtemp(prefix="rattle-macos-"))
    work = BuildWork(work_dir, Path(args.antt).resolve(), Path(args.cache).resolve(), args.jobs)
    work.init_project()

    if not args.assemble_only:
        run_stage0_mir(work, crates_spec)
    if not args.mir_only:
        run_macos_assemble(work, Path(args.output).resolve())


if __name__ == "__main__":
    main()
