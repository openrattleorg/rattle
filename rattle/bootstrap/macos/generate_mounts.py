#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
"""macOS-native equivalent of bootstrap/mounts/generate.sh (no GNU coreutils or Bash 4+ required)."""

from __future__ import annotations

import hashlib
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

RATTLE_DIR = Path(__file__).resolve().parents[2]
HERE = RATTLE_DIR / "bootstrap" / "mounts"
OUT = RATTLE_DIR / "build" / "mounts"
X86_MODEL = Path(os.environ.get("X86_MODEL", str(RATTLE_DIR.parent / "x86-model")))


def model_header_and_body(rel_path: str) -> tuple[str, str]:
    src = X86_MODEL / rel_path
    lines = src.read_text(encoding="utf-8").splitlines(keepends=True)
    header_lines: list[str] = []
    for idx, line in enumerate(lines):
        if idx == 0 and not line.startswith("-- Copyright "):
            break
        if not re.match(r"^--( [^\r\n]*)?\r?\n?$", line):
            break
        header_lines.append(line)
        if re.match(r"^-- (SPDX-License-Identifier: |Modified by )", line):
            break
    else:
        header_lines = []
    header = "".join(header_lines)
    body = "".join(lines[len(header_lines):])
    return header, body


def dir_trees_equal(a: Path, b: Path) -> bool:
    if not b.exists():
        return False
    res = subprocess.run(
        ["diff", "-r", "-q", str(a), str(b)],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    return res.returncode == 0


def replace_dir(new_dir: Path, old_dir: Path) -> None:
    if dir_trees_equal(new_dir, old_dir):
        shutil.rmtree(new_dir)
    else:
        if old_dir.exists():
            shutil.rmtree(old_dir)
        new_dir.rename(old_dir)


def write_model(dest: Path) -> None:
    lock = RATTLE_DIR / "compiler/backend/refinement/model/source/model.lock"
    headers_out: list[str] = []
    for line in lock.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        expected_sum, rel = line.split(None, 1)
        parts = rel.split("/")
        # ${file%%/*}/${file#*/*/*/}
        sub = f"{parts[0]}/{'/'.join(parts[3:])}"
        to = dest / sub
        to.parent.mkdir(parents=True, exist_ok=True)
        header, body = model_header_and_body(rel)
        headers_out.append(f"{sub}:\n{header}\n")
        body_bytes = body.encode("utf-8")
        to.write_bytes(body_bytes)
        actual = hashlib.sha256(body_bytes).hexdigest()
        if actual != expected_sum:
            sys.exit(f"error: sha256 mismatch for {rel}: got {actual}, expected {expected_sum}")
    (dest / "HEADERS").write_text("".join(headers_out), encoding="utf-8")


def write_call_table(dest_src: Path) -> None:
    lock = RATTLE_DIR / "logic/linux/table/model.lock"
    headers_path = dest_src.parent / "HEADERS"
    dest_src.mkdir(parents=True, exist_ok=True)
    headers_out: list[str] = []
    modules: list[str] = []
    for line in lock.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        expected_sum, rel = line.split(None, 1)
        parts = rel.split("/")
        module = "/".join(parts[3:])
        modules.append(module)
        to = dest_src / module
        to.parent.mkdir(parents=True, exist_ok=True)
        header, body = model_header_and_body(rel)
        headers_out.append(f"{module}:\n{header}\n")
        actual = hashlib.sha256(body.encode("utf-8")).hexdigest()
        if actual != expected_sum:
            sys.exit(f"error: {rel} differs from logic/linux/table/model.lock")
        rewritten = re.sub(r"\bX86(User)?\.([A-Z])", r"RattleCallTable.\2", body)
        to.write_text(rewritten, encoding="utf-8")
    headers_path.write_text("".join(headers_out), encoding="utf-8")

    for module in modules:
        parent = dest_src
        for part in module.removesuffix(".antt").split("/"):
            if not Path(str(parent) + ".antt").exists():
                lib = parent / "Lib.antt"
                entry = f"pub mod {part}"
                existing = lib.read_text(encoding="utf-8").splitlines() if lib.exists() else []
                if entry not in existing:
                    existing.append(entry)
                    lib.write_text("\n".join(existing) + "\n", encoding="utf-8")
            parent = parent / part


def parse_constants(prefix: str, file_path: Path, env: dict[str, int]) -> str:
    out: list[str] = []
    text = file_path.read_text(encoding="utf-8")
    for raw_line in text.splitlines():
        line = re.sub(r" as [a-z0-9]+", "", raw_line)
        line = line.replace("u32::MAX", "((1<<32)-1)")
        line = line.replace("i32::MAX", "((1<<31)-1)")
        line = line.replace("i64::MAX", "((1<<62)-1+(1<<62))")
        while True:
            new_line = re.sub(r"\b((?:0x)?[0-9a-fA-F]+)_([0-9a-fA-F])", r"\1\2", line)
            if new_line == line:
                break
            line = new_line
        m = re.match(r"^(?:pub )?const ([A-Z0-9_]+): u[a-z0-9]+ = (.*);$", line)
        if not m:
            continue
        name, expr = m.group(1), m.group(2)
        if not re.match(r"^[A-Za-z0-9_ ()<*/+-]+$", expr):
            sys.exit(f"{file_path}: can't compute {name}: {expr}")
        # Integer division in Rust/bash arithmetic is floor/trunc for non-negative
        py_expr = expr.replace("/", "//")
        val = int(eval(py_expr, {"__builtins__": {}}, env))
        if val < 0:
            sys.exit(f"{file_path}: {name} is negative ({val})")
        env[name] = val
        out.append(f"\nabbrev pub {prefix}{name} : ℕ\n{prefix}{name} = {val}\n")
    return "".join(out)


def prefix_for(path: str) -> str:
    p = path.removeprefix("src/")
    if p == "lib.rt":
        return ""
    return p.removesuffix(".rt").replace("/", "-") + "-"


def translate_types_to_antt(text: str) -> str:
    """Pure-Python equivalent of bootstrap/mounts/types.awk (works without gawk)."""
    prefix = ""
    wanted_re = None
    name = ""
    order: list[str] = []
    kind: dict[str, str] = {}
    named: dict[str, str] = {}
    parameter: dict[str, str] = {}
    body: dict[str, list[str]] = {}
    variant: set[str] = set()
    uses_of: set[tuple[str, str]] = set()
    held = ""

    for raw_line in text.splitlines():
        if raw_line.startswith("#file "):
            toks = raw_line.split()
            prefix = toks[1][:-1]
            wanted_re = re.compile(f"^({toks[2]})$")
            continue
        line = re.sub(r" *//.*", "", raw_line)
        line = re.sub(r"pub(?:\(crate\))? ", "", line)
        if line.startswith("}"):
            name = ""
            continue
        m = re.match(r"^(enum|struct) (\S+)", line)
        if m:
            head = re.split(r"[<>]", m.group(2))
            if wanted_re is None or not wanted_re.match(head[0]):
                continue
            name = head[0]
            order.append(name)
            kind[name] = m.group(1)
            named[name] = prefix + name
            parameter[name] = f" ({head[1]} : Type 0)" if len(head) > 1 and head[1] else ""
            body[name] = []
            continue
        if not name or re.match(r"^ *(#|$)", line):
            continue
        held = f"{held} {line}"
        if kind[name] == "enum" and re.search(r"\{[^}]*$", held):
            continue
        entry = re.sub(r"[(){},]|= [0-9]+", " ", held)
        if kind[name] == "struct":
            entry = entry.replace(":", "", 1)
        words = entry.split()
        if not words:
            held = ""
            continue
        if kind[name] == "enum":
            variant.add(words[0])
        for w in words[1:]:
            clean = re.sub(r"Vec<|>", "", w)
            uses_of.add((name, clean))
        body[name].append(" ".join(words))
        held = ""

    uses: dict[str, set[str]] = {}
    for user, used in uses_of:
        if used in kind:
            uses.setdefault(used, set()).add(user)

    for n in order:
        if named[n] in variant:
            named[n] = named[n] + "-Type"

    def antt_type(it: str) -> str:
        if re.match(r"^u([0-9]|size)", it) or it == "ItemId":
            return "ℕ"
        if re.match(r"^i[0-9]", it):
            return "ℤ"
        if it == "bool":
            return "Bool"
        if it.startswith("Vec<") and it.endswith(">"):
            return "List " + antt_type(it[4:-1])
        if it in named:
            return named[it]
        if it in variant:
            return "the-" + it
        return it

    emitted: set[str] = set()
    out_lines: list[str] = []

    def emit(n: str) -> None:
        if n in emitted:
            return
        emitted.add(n)
        body_text = "\n".join(body[n])
        for w in re.split(r"[^A-Za-z0-9_]+", body_text):
            if w and w in uses and n in uses[w]:
                emit(w)
        kw = "data" if kind[n] == "enum" else "record"
        out_lines.append(f"\npub {kw} {named[n]}{parameter[n]} : Type 0 where")
        for field_line in body[n]:
            words = field_line.split()
            if kind[n] == "struct":
                out_lines.append(f"  pub {words[0]} : {antt_type(words[1])}")
            else:
                parts_l = [f"  {words[0]} :"]
                j = 1
                while j < len(words):
                    if words[j].endswith(":"):
                        parts_l.append(f"({words[j][:-1]} : {antt_type(words[j + 1])}) →")
                        j += 2
                    else:
                        parts_l.append(f"{antt_type(words[j])} →")
                        j += 1
                parts_l.append(named[n])
                out_lines.append(" ".join(parts_l))

    for n in order:
        emit(n)
    return "\n".join(out_lines) + ("\n" if out_lines else "")


def write_types(crate: str, folders: dict[str, str], source_lines: list[str]) -> str:
    parts: list[str] = [
        "from Prim.Native.Nat use ℕ\n"
        "from RattleIntegers.Integer use ℤ\n"
        "from std.Bool use Bool\n"
        "from std.List use List\n"
    ]
    standin = HERE / "stand-ins" / crate / "types.antt"
    standin_imports: list[str] = []
    standin_rest: list[str] = []
    if standin.exists():
        for line in standin.read_text(encoding="utf-8").splitlines(keepends=True):
            if re.match(r"^(from|use) ", line):
                standin_imports.append(line)
            else:
                standin_rest.append(line)
    parts.extend(standin_imports)

    awk_input_chunks: list[str] = []
    for line in source_lines:
        toks = line.split()
        if len(toks) >= 4 and toks[0] == crate and toks[1] == "types":
            f_rel, names = toks[2], toks[3]
            awk_input_chunks.append(f"#file {prefix_for(f_rel)}. {names}\n")
            awk_input_chunks.append((RATTLE_DIR / folders[crate] / f_rel).read_text(encoding="utf-8"))
    if awk_input_chunks:
        parts.append(translate_types_to_antt("".join(awk_input_chunks)))

    parts.extend(standin_rest)

    env: dict[str, int] = {}
    parse_constants("", RATTLE_DIR / "compiler/limits/src/lib.rt", env)
    for line in source_lines:
        toks = line.split()
        if len(toks) >= 3 and toks[0] == crate and toks[1] == "constants":
            f_rel = toks[2]
            parts.append(parse_constants(prefix_for(f_rel), RATTLE_DIR / folders[crate] / f_rel, env))
    return "".join(parts)


def main() -> None:
    os.chdir(RATTLE_DIR)
    build_dir = RATTLE_DIR / "build"
    build_dir.mkdir(exist_ok=True)
    for name in ("x86-model.new", "call-table.new", "mounts.new"):
        p = build_dir / name
        if p.exists():
            shutil.rmtree(p)

    write_model(build_dir / "x86-model.new")
    replace_dir(build_dir / "x86-model.new", build_dir / "x86-model")
    write_call_table(build_dir / "call-table.new" / "src")
    replace_dir(build_dir / "call-table.new", build_dir / "call-table")

    source_lines = (HERE / "sources").read_text(encoding="utf-8").splitlines()
    folders: dict[str, str] = {}
    for line in source_lines:
        toks = line.split()
        if len(toks) >= 3 and toks[1] == "folder":
            folders[toks[0]] = toks[2]

    libraries: dict[str, str] = {}
    for root_name in ("logic", "compiler", "antt/lib", "antt/port"):
        root_path = RATTLE_DIR / root_name
        if not root_path.exists():
            continue
        for dirpath, dirnames, filenames in os.walk(root_path, followlinks=True):
            if "/tests/" in dirpath or dirpath.endswith("/tests"):
                dirnames[:] = []
                continue
            if "antt-project.json" in filenames:
                proj = Path(dirpath) / "antt-project.json"
                m = re.search(r'"name"\s*:\s*"([^"]+)"', proj.read_text(encoding="utf-8"))
                if m:
                    name = m.group(1)
                    rel_dir = os.path.relpath(dirpath, RATTLE_DIR)
                    if name in libraries and libraries[name] != rel_dir:
                        sys.exit(f"{rel_dir} and {libraries[name]} are both named {name}")
                    libraries[name] = rel_dir

    seen: dict[str, str] = {}

    def locate(crate: str, path: str) -> str | None:
        candidates = [
            HERE / "stand-ins" / crate / "specs" / f"{path}.antt",
            RATTLE_DIR / folders[crate] / "specs" / f"{path}.antt",
        ]
        if path.startswith("Lemmas/"):
            candidates.append(RATTLE_DIR / folders[crate] / "lemmas" / f"{path.removeprefix('Lemmas/')}.antt")
        for cand in candidates:
            if cand.is_file():
                return str(cand)
        return None

    def add(crate: str, parts: list[str]) -> None:
        if crate not in folders:
            sys.exit(f"{crate} has no folder in {HERE / 'sources'}")
        path = ""
        found_file: str | None = None
        for part in parts:
            next_path = f"{path}/{part}" if path else part
            cand = locate(crate, next_path)
            if not cand:
                break
            path = next_path
            found_file = cand
        if not found_file or f"{crate}/{path}" in seen:
            return
        seen[f"{crate}/{path}"] = found_file
        follow(crate, path, found_file)

    def follow(crate: str, path: str, file_path: str) -> None:
        text = Path(file_path).read_text(encoding="utf-8")
        for m in sorted(set(re.findall(r"\bRattle\.[a-z0-9_]+\.specs[.A-Za-z0-9]*", text))):
            rest = m.removeprefix("Rattle.")
            target_crate, _, tail = rest.partition(".specs")
            tail_parts = [p for p in tail.split(".") if p]
            if tail_parts:
                add(target_crate, tail_parts)
        for line in text.splitlines():
            m = re.match(r"^(?:pub )?mod (\w+)(?: +--.*)?$", line)
            if m:
                add(crate, path.split("/") + [m.group(1)])

    for line in (HERE / "modules").read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        crate, _, rest = line.partition(".")
        add(crate, rest.split("."))

    out_new = build_dir / "mounts.new"
    parent_mods: dict[Path, set[str]] = {}
    for mod_key, target_file in seen.items():
        crate, _, sub = mod_key.partition("/")
        rel_spec = f"specs/{sub}"
        src_dir = out_new / crate / "src"
        link_path = src_dir / f"{rel_spec}.antt"
        link_path.parent.mkdir(parents=True, exist_ok=True)
        final_parent = OUT / crate / "src" / Path(rel_spec).parent
        rel_target = os.path.relpath(target_file, final_parent)
        os.symlink(rel_target, link_path)

        cur = rel_spec
        while "/" in cur:
            parent, _, leaf = cur.rpartition("/")
            parent_key = f"{crate}/{parent.removeprefix('specs/')}"
            if parent_key not in seen:
                parent_mods.setdefault(src_dir / f"{parent}.antt", set()).add(f"pub mod {leaf}")
            cur = parent

    for pfile, lines_set in parent_mods.items():
        pfile.parent.mkdir(parents=True, exist_ok=True)
        pfile.write_text("\n".join(sorted(lines_set)) + "\n", encoding="utf-8")

    for crate in folders:
        src_dir = out_new / crate / "src"
        src_dir.mkdir(parents=True, exist_ok=True)
        has_types_or_consts = any(
            len(l.split()) >= 2 and l.split()[0] == crate and l.split()[1] in ("types", "constants")
            for l in source_lines
        )
        if has_types_or_consts:
            (src_dir / "types.antt").write_text(write_types(crate, folders, source_lines), encoding="utf-8")

        top_mods = sorted(
            f.stem for f in src_dir.iterdir() if f.suffix == ".antt" and f.name != "Lib.antt"
        )
        (src_dir / "Lib.antt").write_text(
            "".join(f"pub mod {m}\n" for m in top_mods), encoding="utf-8"
        )

        # Scan all .antt files under src_dir (following symlinks) for referenced libraries
        refs: set[str] = set()
        for dirpath, _, filenames in os.walk(src_dir, followlinks=True):
            for fn in filenames:
                if not fn.endswith(".antt"):
                    continue
                txt = (Path(dirpath) / fn).read_text(encoding="utf-8")
                for m in re.finditer(
                    r"\bRattle\.[a-z0-9_]+\.|\b(Rattle[A-Za-z0-9]+|X86|X86User|std|native|text|reals|mathlib|seplogic)\.[A-Z]",
                    txt,
                ):
                    tok = re.sub(r"\.[A-Z]?$", "", m.group(0))
                    refs.add(tok)

        mounts: list[tuple[str, str]] = [(f"Rattle.{crate}", ".")]
        for ref in sorted(refs):
            if ref.startswith("Rattle."):
                if ref != f"Rattle.{crate}":
                    mounts.append((ref, f"../{ref.removeprefix('Rattle.')}"))
            elif ref in libraries:
                mounts.append((ref, f"../../../{libraries[ref]}"))

        mount_lines = ",\n".join(f'    "{k}": "{v}"' for k, v in mounts)
        proj_json = (
            f'{{\n  "name": "Mounted_{crate}",\n  "mounts": {{\n{mount_lines}\n  }},\n'
            f'  "native-extensions": ["nat", "char", "string"]\n}}\n'
        )
        (out_new / crate / "antt-project.json").write_text(proj_json, encoding="utf-8")

    # ---- The runtime's routines, as data (listing)
    listing_src = out_new / "listing" / "src"
    listing_src.mkdir(parents=True, exist_ok=True)
    os.symlink(f"../../../../bootstrap/mounts/listing/Listing.antt", listing_src / "Listing.antt")
    for mod in ("Inputs", "Launch", "Routines", "Vdso"):
        txt = (RATTLE_DIR / folders["runtime"] / "specs" / f"{mod}.antt").read_text(encoding="utf-8")
        txt = re.sub(r"Rattle\.assembler\.specs\.Assembler\b", "RattleListing.Listing", txt)
        txt = txt.replace("Rattle.runtime.specs.", "RattleListing.")
        (listing_src / f"{mod}.antt").write_text(txt, encoding="utf-8")
    (listing_src / "Lib.antt").write_text(
        "".join(f"pub mod {m}\n" for m in ("Inputs", "Launch", "Listing", "Routines", "Vdso")),
        encoding="utf-8",
    )
    rt_proj = (out_new / "runtime" / "antt-project.json").read_text(encoding="utf-8")
    rt_proj = rt_proj.replace("Mounted_runtime", "RattleListing")
    rt_proj = "\n".join(l for l in rt_proj.splitlines() if '"Rattle.runtime"' not in l) + "\n"
    (out_new / "listing" / "antt-project.json").write_text(rt_proj, encoding="utf-8")

    replace_dir(out_new, OUT)
    print("Generated rattle/build/{x86-model,call-table,mounts} natively on macOS.")


if __name__ == "__main__":
    main()
