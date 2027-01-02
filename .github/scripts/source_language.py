#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Every source file is in the language its folder is written in.

Open Rattle is written in Rattle. A `.rs` file is Rattle too, in its Rust dialect
(rattle/tests/dialect/README.md), but only where the Rattle compiler builds it. Until
24 Dec 2026 only rustc built stack/ in CI, so it was Rattle by name alone (MISTAKES.yaml
stack-was-rattle-in-name-only). This reads names and a few lines, builds nothing, and refuses:

- rust-outside: a `.rs` file outside antt/, rattle/ and stack/;
- cargo: a Cargo.toml, Cargo.lock or build.rs in stack/, or a Cargo.toml outside CARGO;
- crate-not-built: a crate of stack/ that CRATES of stack/test.sh does not name, so that
  stack/rattle.sh, which reads that list, would never build it with Rattle;
- not-built: a `.rs` file of stack/ outside a crate's src/ and outside WAITING;
- two-files: NAME.rt beside NAME.rs or NAME/mod.rs in stack/, which Rattle refuses;
- left-out-list: a crate of stack/ with a line such as `#[cfg(all(panic = "unwind", panic = "abort"))]` that the list at the top of
  stack/rattle.sh does not name with its reason, or a crate in that list that has no such line;
and with --base REF, against that commit (a pull request into another branch than main may also bring what main
already has, since it came in there by this same check):
- no-doc-comment: a function or type of stack/ or rattle/ that comes in with no /// comment (not a test, main or a method of a
  trait impl, and not one of upstream's);
- hidden-from-rattle: more lines such as `#[cfg(all(panic = "unwind", panic = "abort"))]` in a crate than before
  (what it marks is in no build, since a panic never does both);
- contracts-lost: NAME.rt gone and NAME.rs there in its place;
- rust-comes-back: a `.rs` file, or a file that only a Rust tool reads (TOOL_FILES), that the commit does not have,
  wherever it is. Rust only goes: a new file is a `.rt` file. Upstream's own files, with --upstream=REF, and those of
  BEFORE_THE_BAN may come in;
- other-language-comes-in: a new file in one of OTHER (Python, shell, PowerShell and more). Upstream's own files and those
  of OPEN_BEFORE_THE_REFUSAL may come in, and those that KEPT names with a reason;
- dialect-comes-in: `#![dialect(Rust)]` in a crate that was all plain Rattle in that commit.

    python3 -B .github/scripts/source_language.py [--base REF] [--upstream=REF]
"""
import collections
import re
import subprocess
import sys

import subjects

RUST_ROOTS = ("antt/", "rattle/", "stack/")
# Upstream's Rust, built with Cargo, and the hosts that have to be Rust.
CARGO = ("antt/", "rattle/bootstrap/image/", "rattle/examples/ptx-host/")
# Programs for a browser, macOS or Windows: they wait for Rattle's target (.github/rattle-compiler.json).
WAITING = ("stack/ui-web/examples/", "stack/ui-web/tests/", "stack/ui-desktop/examples/",
              "stack/ui-live/examples/", "stack/ui-primitives/examples/", "stack/ui-state/browser/")
# What only Cargo, rustup, rustfmt or clippy reads.
TOOL_FILES = ("Cargo.toml", "Cargo.lock", "build.rs", "rust-toolchain", "rust-toolchain.toml", "rustfmt.toml", ".rustfmt.toml",
              "clippy.toml", ".clippy.toml", "miri.sh")
CARGO_CONFIG = (".cargo/config", ".cargo/config.toml")
# New tests of antt/ in a pull request that was approved before the ban of 27 Dec 2026. Cargo still builds antt/, so they cannot be
# .rt files yet. No path is added here, and the list goes with its merge.
BEFORE_THE_BAN = (
    # 2099
    "antt/crates/antt-elab/src/fixity/barred.rs",
    "antt/crates/antt-elab/src/lookup.rs",
    "antt/crates/antt-elab/tests/e280_covered_mutual.rs",
    "antt/crates/antt-elab/tests/e280_covered_where.rs",
    "antt/crates/antt-elab/tests/e280_ghost_opus.rs",
    "antt/crates/antt-elab/tests/e280_ghost_waiver.rs",
    "antt/crates/antt-elab/tests/e280_hidden_face.rs",
    "antt/crates/antt-elab/tests/e280_hidden_fixity.rs",
    "antt/crates/antt-elab/tests/e280_hidden_longer.rs",
    "antt/crates/antt-elab/tests/e280_hidden_plain.rs",
    "antt/crates/antt-elab/tests/e280_hidden_where.rs",
    "antt/crates/antt-elab/tests/e280_reading_pairs.rs",
    "antt/crates/antt-elab/tests/e281_offered_by_a_glob.rs",
    "antt/crates/antt-elab/tests/syntax_beside_an_operator.rs",
)
# The other languages that Rattle does the job of. What has to be in its own language is none of them: proofs (.lean, .antt),
# build rules (BUILD.bazel, .bzl), code that a browser runs (.js) and code that stands for a C program (.c).
OTHER = (".py", ".sh", ".bash", ".zsh", ".ps1", ".cmd", ".bat", ".awk", ".pl", ".rb", ".ts", ".go", ".java", ".kt", ".swift", ".lua")
# New files in those languages of pull requests that were open before the refusal of 29 Dec 2026. No path is added here.
OPEN_BEFORE_THE_REFUSAL = (
    # 998
    ".github/scripts/test_macos_port.py",
    "rattle/bootstrap/linux-arm64/build_rattle_linux.py",
    "rattle/bootstrap/linux-arm64/tests/run_musl_and_bionic_test.sh",
    "rattle/bootstrap/macos/build_rattle.py",
    "rattle/bootstrap/macos/check_native.py",
    "rattle/bootstrap/macos/compile.py",
    "rattle/bootstrap/macos/cross.sh",
    "rattle/bootstrap/macos/generate_mounts.py",
    "rattle/bootstrap/macos/generate_sources.py",
    "rattle/bootstrap/macos/prepare_std.py",
    "rattle/bootstrap/macos/prove_macos.py",
    "rattle/bootstrap/macos/rebuild_local.py",
    "rattle/bootstrap/macos/tests/arm64_cpu_lse/run_tests.sh",
    "rattle/bootstrap/macos/tests/arm64_incremental/run_tests.py",
    "rattle/bootstrap/macos/tests/linux_arm64_dynamic/run_docker_test.sh",
    # 1028
    "rattle/tests/unproved/return_slot.sh",
    # 1086
    ".github/scripts/test_owner_audit.py",
    "tools/maintainer/owner_audit.py",
    # 1104
    "wasm-model/wasm/scripts/run_spec_tests.py",
    "wasm-model/wasm/scripts/test_run_spec_tests.py",
    # 1172
    "stack/cargo-rattle/tests/test_advisories.py",
    # 1230
    "stack/cargo-rattle/tests/test_clean.py",
    # 1281
    "rattle/tests/ptx/driver_faults.py",
    "rattle/tests/ptx/gpu_check.sh",
    "rattle/tests/ptx/programs.py",
    "rattle/tests/ptx/random_kernels.py",
    # 1290
    "rattle/bootstrap/macos/check_programs.py",
    # 1317
    "antt/bench/proofs/strict.py",
    "antt/bench/proofs/test_strict.py",
    # 1341
    "rattle/bootstrap/linux-arm64/check_host.py",
    # 1577
    ".github/scripts/test_crypto_proofs.py",
    # 1869
    "rattle/tests/unproved/analysis.sh",
    # 2066
    ".github/scripts/test_upstream_sync.py",
    # 2133
    ".github/scripts/test_windows_programs.py",
    # 2185
    "ptx-model/cosim/fresh_emitted.py",
    "ptx-model/cosim/test_fresh_emitted.py",
    # 2191
    "ptx-model/antt/check_emitted_controls.py",
    # 2193
    "rattle/tests/unproved/joined_objects.sh",
)
# Where another language is, for the long term, the better make than Rattle (the owner, 29 Dec 2026): path, or folder ending
# in "/", and the reason. A pull request that adds a line says what Rattle cannot do there, and why that will stay so.
KEPT = {
    "rattle/compiler/backend/pe/check/test_check_image.py": "tests of check_image.rt beside it, which makes small PE images and runs the compiled reader",
    "tools/maintainer/landing_guard.py": "part of land-pr.sh, run on a machine with the owner's login before any compiler is built",
    "tools/maintainer/sandboxed.sh": "starts macOS sandbox-exec around repo scripts, the Rattle compiler's build included",
    "antt/mathlib/tools/port/test_workers.py": "tests of check.py and find.py beside it, which are Python of the original project",
    "rattle/logic/linux/disk/tests/planted.py": "plants errors in copies of AnTT files and runs antt on them, where no Rattle compiler is built, like model_checks.py",
    "win-model/win-load/trace/check_image.py": "writes an .exe as an AnTT project, on any machine and with no compiler there, like win-user/trace",
    "win-model/win-load/trace/record_entry.py": "stops a program under a debugger on a Windows machine that has no compiler, like win-user/trace",
    "rattle/tests/debug_info/gdb.sh": "drives gdb, a program of the system, as lines.sh beside it drives addr2line",
    "rattle/tests/debug_info/gdb_planted.sh": "runs gdb.sh on a damaged program and reads how it fails",
    ".github/scripts/language_reference.py": "a check of tree_checks.py, which runs on any machine and in the merge bot, with no compiler there",
    ".github/scripts/test_language_reference.py": "tests of that check",
    ".github/scripts/test_landing_guard.py": "tests of the shell and Python landing tools",
    ".github/scripts/repo_tests.py": "picks and runs the Python tests of .github/scripts, in the first job of a pull request, with no compiler there",
    ".github/scripts/test_repo_tests.py": "tests of that runner",
    ".github/scripts/crate_site_markup.py": "a helper of test_crate_site.py, renamed because it holds no tests",
    ".github/scripts/test_sandboxed.py": "tests of the shell sandbox and of who calls it",
    ".github/scripts/test_build_site.py": "tests of the shell script that builds the page",
    "stack/guide/test.py": "builds and starts the guide's programs through the shell, as a reader of the guide does",
    "rattle/tests/ffi/python/test_python_ext.py": "pytest suite loading the hand-written RFC 0075 step 2 CPython abi3 extension on Linux x86-64",
}
HIDDEN = '#[cfg(all(panic = "unwind", panic = "abort"))]'
# The same mark in each spelling, also with more conditions, and a mark for abort alone: no build of stack/ has what it marks,
# since each is made with --panic unwind. stack/controls.py (Waiting.left_out) looks for them too, and test_source_language.py
# holds the two together.
HIDES = re.compile(r'#!?\[\s*cfg\s*\((?:(?!not)(?:[^\n]*?|[^\]]*?)panic\s*=\s*"(?:unwind|abort)"|not\(panic\s*=\s*"unwind")')
# The list in stack/rattle.sh of what such a mark leaves out: comment lines, up to the first line that is none.
LEFT_OUT = re.compile(r"^# Left out, and not in the lists below:[^\n]*\n((?:#[^\n]*\n)*)", re.M)
ROOTS = ("src/lib.rs", "src/main.rs", "src/lib.rt", "src/main.rt")
# Built and proved by crypto-proofs.yml instead of stack/rattle.sh.
PROVED_ALONE = ("db-proofs",)


def crates(test_sh):
    """The folders that CRATES of stack/test.sh names."""
    block = re.search(r"^CRATES=\(\n(.*?)^\)", test_sh, re.S | re.M)
    return set(re.findall(r'^\s*"([^:"]+):', block.group(1), re.M)) if block else set()


def crate_of(path):
    parts = path.split("/")
    return parts[1] if len(parts) > 2 and parts[0] == "stack" else None


def state_problems(files, built):
    """What is wrong in a tree: `files` are its tracked paths, `built` the crates of test.sh."""
    out, have = [], set(files)
    for f in sorted(files):
        name = f.rsplit("/", 1)[-1]
        if f.endswith(".rs") and not f.startswith(RUST_ROOTS):
            out.append(f"rust-outside: {f}: Rust source belongs to antt/ (the proof checker), and Rattle's "
                       "Rust dialect to rattle/ and stack/. Write this in Rattle (.rt)")
        if f.startswith("stack/") and name in ("Cargo.toml", "Cargo.lock", "build.rs"):
            out.append(f"cargo: {f}: a crate of stack/ uses the standard library only and Cargo never builds it; "
                       "name it in CRATES of stack/test.sh instead")
        elif name == "Cargo.toml" and not f.startswith(CARGO):
            out.append(f"cargo: {f}: a new Cargo crate is a new program in Rust. Rattle code needs no Cargo.toml; "
                       "if this must be Rust, add its folder to CARGO in this script and say why in the pull request")
        crate = crate_of(f)
        if crate is None:
            continue
        rest = f.split("/", 2)[2]
        if rest in ROOTS and crate not in built and crate not in PROVED_ALONE:
            out.append(f"crate-not-built: {f}: stack/{crate} is not in CRATES of stack/test.sh, so the "
                       "Rattle compiler (stack/rattle.sh) would not build it. Add its line there")
        if f.endswith(".rs") and name != "build.rs" and not rest.startswith("src/") and not f.startswith(WAITING):
            out.append(f"not-built: {f}: nothing builds a .rs file outside its crate's src/. "
                       f"Move it under stack/{crate}/src/ so that stack/rattle.sh builds it")
        if f.endswith(".rt") and (f[:-3] + ".rs" in have or f[:-3] + "/mod.rs" in have):
            out.append(f"two-files: {f}: the same module also has a .rs file. Rattle refuses a module with two files, "
                       "so the crate does not build. Give the .rs copy another name")
    return out


def hidden(texts):
    """crate -> how many lines hide a test or a module from the Rattle build."""
    count = {}
    for path, text in texts.items():
        if path.endswith((".rs", ".rt")) and crate_of(path):
            count[crate_of(path)] = count.get(crate_of(path), 0) + len(HIDES.findall(text))
    return count


def left_out(rattle_sh):
    """The crates that the comment at the top of stack/rattle.sh says to have something in no Rattle build."""
    said = LEFT_OUT.search(rattle_sh)
    return set(re.findall(r"^#   ([\w-]+): ", said[1], re.M)) if said else set()


def list_problems(now_hidden, rattle_sh):
    """Where the list of stack/rattle.sh and the marks in the sources say different things."""
    listed, marked = left_out(rattle_sh), {crate.replace("_", "-") for crate, count in now_hidden.items() if count}
    out = [f"left-out-list: stack/{crate} has lines like {HIDDEN}, and the list at the top of stack/rattle.sh does not name it. "
           "Write there what is left out, and why" for crate in sorted(marked - listed)]
    return out + [f"left-out-list: the list at the top of stack/rattle.sh names {crate}, which has no line like {HIDDEN}. "
                  "Delete its lines there" for crate in sorted(listed - marked)]


def delta_problems(old_files, new_files, old_hidden, new_hidden, main_gained=None):
    """What a change makes worse. What main itself gained since the two parted is not the change's."""
    out, new = [], set(new_files)
    for crate in sorted(new_hidden):
        was, now = old_hidden.get(crate, 0) + (main_gained or {}).get(crate, 0), new_hidden[crate]
        if now > was:
            out.append(f"hidden-from-rattle: stack/{crate}: {now} lines like {HIDDEN}, and {was} before. What it marks "
                       "is in no build. Write the test so that Rattle runs it too")
    for f in sorted(set(old_files) - new):
        if f.endswith(".rt") and f.startswith(("stack/", "rattle/")) and f[:-3] + ".rs" in new:
            out.append(f"contracts-lost: {f} became {f[:-3]}.rs: a .rs file can hold no contract. Keep the .rt file")
    return out


ITEM = re.compile(r'\s*(?:pub(?:\([^)]*\))? )?(?:(?:const|unsafe|async|extern "[^"]*") )*(fn|struct|enum|trait) (\w+)')
DOCUMENTED = ("///", "/**", "*/", "#[doc")
# A comment is found first, so that a quote in it opens no string; a character such as '"' opens none either.
STRING_OR_COMMENT = re.compile(r"""//[^\n]*|/\*.*?\*/|\bb?r(#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\.|[^\\'\n])'""", re.S)


def strings_emptied(text):
    """The text without what strings hold, so each takes one line: a program in a string has no items of this file."""
    return STRING_OR_COMMENT.sub(lambda found: found[0] if found[0].startswith(("//", "/*", "'")) else '""', text)


def undocumented(path, text):
    """How often each item of a file has no doc comment. As in Rust, tests and what a trait already explains need none."""
    out = collections.Counter()
    if "/tests/" in path or path.endswith("/tests.rt"):
        return out
    lines = strings_emptied(text).split("\n")
    for number, line in enumerate(lines):
        found = ITEM.match(line)
        if not found or found[2] == "main":
            continue
        above = number - 1
        while above >= 0 and lines[above].strip().startswith(("#[", "#!")) and not lines[above].strip().startswith("#[doc"):
            if lines[above].strip() == "#[test]":
                break
            above -= 1
        if above >= 0 and (lines[above].strip() == "#[test]" or lines[above].strip().startswith(DOCUMENTED)):
            continue
        indent, around = len(line) - len(line.lstrip()), []
        for outer in reversed(lines[:number]):
            if outer.strip() and len(outer) - len(outer.lstrip()) < indent and not outer.lstrip().startswith(("//", "#", ")", "where")):
                around.append(outer.strip())
                indent = len(outer) - len(outer.lstrip())
        # A method of a trait impl has the trait's comment; a function inside a function is nobody's interface.
        if around and (re.match(r"(unsafe )?impl\b.*\sfor\s", around[0]) or re.search(r"\bfn \w", around[0])):
            continue
        if not any(re.match(r"(pub(\([^)]*\))? )?mod tests\b", a) for a in around):
            out[found[2]] += 1
    return out


def comment_problems(old, new, upstream=None, main=None, parted=None):
    """Items that a change brings in with no doc comment. Each argument is path -> text of the files it touches; an
    item that was moved is not new, and upstream's bare items may come in. For a pull request into another branch than
    main, so may those that main got since the commit where the two parted; what both have counts once."""
    had, theirs = collections.Counter(), collections.defaultdict(collections.Counter)
    for path, text in (upstream or {}).items():
        theirs[path] = undocumented(path, text)
    for path, text in (main or {}).items():
        theirs[path] |= undocumented(path, text) - undocumented(path, (parted or {}).get(path, ""))
    for path, text in old.items():
        had += undocumented(path, text)
    out = []
    for path in sorted(new):
        for name, count in sorted((undocumented(path, new[path]) - theirs[path]).items()):
            moved = min(count, had[name])
            had[name] -= moved
            if count > moved:
                out.append(f"no-doc-comment: {path}: `{name}` comes in without one. Write a short /// line above it that says "
                           "what it is for")
    return out


def kept(path, table):
    """Whether a line of KEPT names the file or a folder above it."""
    return any(path == k or k.endswith("/") and path.startswith(k) for k, why in table.items() if why.strip())


def comes_back(old_files, new_files, upstream=()):
    """The files in Rust and the other languages that a change brings in; a moved one counts too."""
    known = {*old_files, *upstream, *BEFORE_THE_BAN, *OPEN_BEFORE_THE_REFUSAL}
    out = []
    for f in sorted(set(new_files) - known):
        if f.endswith(".rs"):
            how = ("antt/ becomes Rattle, so put this into a file that is there" if f.startswith("antt/") else
                   f"name it {f[:-3]}.rt, and if its code is in the Rust dialect, give it the line #![dialect(Rust)] after its header")
            out.append(f"rust-comes-back: {f}: no new Rust file comes in. We write Rattle: {how}")
        elif f.rsplit("/", 1)[-1] in TOOL_FILES or f.endswith(CARGO_CONFIG):
            out.append(f"rust-comes-back: {f}: no new Cargo crate and no new settings of a Rust tool come in. The Rattle compiler, "
                       "its formatter and its linter need none")
        elif f.endswith(OTHER) and not kept(f, KEPT):
            out.append(f"other-language-comes-in: {f}: no new file in another language comes in. We write Rattle: "
                       "write this program in a .rt file, or add it to a file that is there. If another language is the better "
                       "make here for the long term, add the path to KEPT in this script with the reason")
    return out


def folder(path):
    """The crate that a file of Rattle belongs to, by its folder, or None outside a crate. The dialect's own tests are left out."""
    crate, src, _ = path.partition("/src/")
    return crate if src and not path.startswith("rattle/tests/") else None


def dialect_comes_in(old_files, old_marked, new_marked, main_marked=()):
    """The files that bring the Rust dialect into a crate that had none of it. Those that main has may come in, and excuse no other."""
    had = {folder(f) for f in old_files if f.endswith(".rs")} | {folder(f) for f in old_marked}
    plain = {folder(f) for f in old_files if f.endswith(".rt")} - had - {None}
    return [f"dialect-comes-in: {f}: {folder(f)} is plain Rattle, and the Rust dialect only goes. Write this file in plain Rattle"
            for f in sorted(set(new_marked) - {*old_marked, *main_marked}) if folder(f) in plain]


def git(*args):
    return subprocess.run(["git", "-C", subjects.top("source_language"), *args], check=True, capture_output=True, text=True).stdout


def tree(ref):
    """The paths of a commit, and the text of each stack/ file that may have the mark."""
    files = [f for f in git("ls-tree", "-rz", "--name-only", ref).split("\0") if f]
    marked = git("grep", "-lF", "-e", '"unwind"', "-e", '"abort"', ref, "--", "stack/*.rs", "stack/*.rt").splitlines() if any(
        f.startswith("stack/") for f in files) else []
    texts = {m.split(":", 1)[1]: git("show", m) for m in marked}
    return files, texts


def marked(ref):
    """The .rt files of a commit that say they are in the Rust dialect."""
    said = subprocess.run(["git", "-C", subjects.top("source_language"), "grep", "-lzE", r"^#!\[dialect\(Rust\)\]", ref, "--", "*.rt"], capture_output=True, text=True)
    if said.returncode > 1:
        raise SystemExit(f"source_language: git grep failed: {said.stderr.strip()[:300]}")
    return [name.split(":", 1)[1] for name in said.stdout.split("\0") if name]


def taken_from_main(base, main="refs/remotes/origin/main"):
    """The commit of main that a change into another branch stands on; empty when `base` is itself a commit of main, or when
    main is not here. Without it, a pull request that brings such a branch up to date is blamed for all that main got since."""
    def said(*args):
        done = subprocess.run(["git", "-C", subjects.top("source_language"), *args], capture_output=True, text=True)
        return done.stdout.strip() if done.returncode == 0 else None
    if said("rev-parse", "--verify", "--quiet", main + "^{commit}") is None or said("merge-base", "--is-ancestor", base, main) is not None:
        return ""
    return said("merge-base", "HEAD", main) or ""


def changed(base, *others):
    """The texts of the .rt files of stack/ and rattle/ that the change touches: before, after, and those of the other commits."""
    said = git("diff", "--name-only", "--no-renames", "-z", base, "HEAD").split("\0")
    paths = [f for f in said if f.endswith(".rt") and f.startswith(("stack/", "rattle/"))]
    out = []
    for ref in (base, "HEAD", *others):
        there = set(git("ls-tree", "-rz", "--name-only", ref, "--", *paths).split("\0")) if ref and paths else set()
        out.append({path: git("show", f"{ref}:{path}") for path in paths if path in there})
    return out


def main(argv):
    base = argv[argv.index("--base") + 1] if "--base" in argv else None
    # As one word, so that tree_checks.py can leave it empty where upstream's main is not here.
    upstream = next((a.split("=", 1)[1] for a in argv if a.startswith("--upstream=")), "")
    files, texts = tree("HEAD")
    problems = state_problems(files, crates(git("show", "HEAD:stack/test.sh")))
    problems += list_problems(hidden(texts), git("show", "HEAD:stack/rattle.sh"))
    if base:
        (old_files, old_texts), main_has = tree(base), taken_from_main(base)
        main_files, main_texts = tree(main_has) if main_has else ([], {})
        parted = git("merge-base", base, main_has).strip() if main_has else ""
        gained = collections.Counter(hidden(main_texts)) - collections.Counter(hidden(tree(parted)[1]) if parted else {})
        problems += delta_problems(old_files, files, hidden(old_texts), hidden(texts), gained)
        problems += comes_back(old_files, files, {*(tree(upstream)[0] if upstream else ()), *main_files})
        problems += dialect_comes_in(old_files, marked(base), marked("HEAD"), marked(main_has) if main_has else ())
        problems += comment_problems(*changed(base, upstream, main_has, parted))
    for line in problems:
        print(f"source_language: {line}", file=sys.stderr)
    if problems:
        print(f"source_language: {len(problems)} problem(s). We write Rattle: see the rule "
              "\"We write Rattle\" in CONTRIBUTING.yaml", file=sys.stderr)
        return 1
    print(f"source_language: ok ({sum(f.endswith('.rs') for f in files)} .rs and "
          f"{sum(f.endswith('.rt') for f in files)} .rt files)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
