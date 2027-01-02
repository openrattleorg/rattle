#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Which stack/ crates a pull request's negative controls cover, on how many runners, and which browser tests run.

stack/controls.py holds thousands of controls, and every pull request touching
stack/ ran all of them however small the change (22 Dec 2026). A control plants a bug in one crate and
needs that crate's tests to catch it, so a change can only break the controls
of the crates it changes and of the crates built on them (test.sh's CRATES
lists each crate's dependencies).

So a pull request runs the controls of the changed crates and every crate that
depends on them, on one runner for every PER_PART of them (at least one).
Nearly every such change also adds its own controls, to controls.py or to
stack/NAME/controls.txt, and then crate NAME joins in. When controls.py or test.sh differs from BASE only in its rows, the crates of those rows
join in (controls.py: that crate; test.sh: that crate and its dependents). The
same goes for rattle.sh when only the names in its HOST_IMAGE differ. Any
other change to a shared file in stack/ runs everything. A push to main is
judged the same way, by what main changed since its last green run; after a red
run, and in the whole run that main-whole.yml asks for once a day, every control
runs (--all). A push to main leaves out what a merged pull request's own green
run already caught, where the crate, all it builds on and its controls are the
same on main as in that run (--passed, from ci_queue.py); their tests still run. cargo-rattle/ and stack/README.md are read by no control.

The browser tests (stack_browser.py) follow the same rule: one runs when the
change reaches its own crate or a crate that it builds. They are found by what
they say, not listed, so a new one cannot be forgotten. None runs while the
compiler has no target for the browser (the row BROWSER of rattle-compiler.json).

    git diff --name-only --no-renames BASE HEAD | stack_scope.py [--all] [--base BASE] [--passed BASE:TESTED ...]
prints five lines for $GITHUB_OUTPUT:
    stack_crates=NAMES     whose tests run, space separated; empty means every crate
    stack_planted=NAMES    those whose controls run: without what --passed leaves out
    stack_controls=true    false when no control is in scope (the tests still run)
    stack_parts=[1,2,...]  the matrix
    stack_browser=TESTS    space separated, below stack/; empty means none
"""
import ast
import importlib.util
import json
import math
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# A part of 300 controls takes about 3 minutes, inside the job's timeout (#748).
PER_PART = 300
# Files outside stack/ that decide how the controls run: changing one runs them all.
RUNS_ALL = {".github/workflows/antt.yml", ".github/scripts/stack_scope.py", ".github/scripts/stack_browser.py",
            ".github/scripts/rattle_compiler.py", ".github/rattle-compiler.json", ".github/scripts/subjects.py"}
# The program that runs each test (rattle.sh): what another one said of a planted bug is no proof either.
HARNESS = "rattle/bazel/harness/"
# Inputs outside stack/ used by a crate. Keep antt.yml's stack filter in step.
EXTERNAL_INPUTS = {"ptx-model/emitted/matmul.ptx": "gpu", "ptx-model/emitted/reductions.ptx": "gpu"}
# In stack/, but no crate builds or reads them, so no control can notice them.
# `stack/db-proofs/` is a standalone Bazel crate checked by `crypto-proofs.yml`.
NO_CONTROL = ("stack/cargo-rattle/", "stack/db-proofs/", "stack/README.md")
# What a test says when it opens Chrome: with stack/chrome.py, or with a finder of its own.
OPENS_BROWSER = re.compile(r"^from chrome import|^import chrome\b|\bbrowser\(\)", re.M)
BROWSER = "browser-wasm32"
# Folders with a browser test and no crate.
NO_CRATE = {"playground"}
# The controls that a crate keeps beside its code.
OWN_LIST = re.compile(r"stack/([^/]+)/controls\.txt")
CRATES_BLOCK = re.compile(r"^CRATES=\(\n(.*?)^\)", re.M | re.S)
# The names of the crates whose programs rattle.sh links with a host image.
HOST_IMAGE = re.compile(r'^HOST_IMAGE="([\w ]*)"$', re.M)


def crate_rows(test_sh):
    """[(folder, name, names it depends on)] from test.sh's CRATES."""
    return re.findall(r'^\s*"([\w-]+):(\w+):([\w,]*)"', CRATES_BLOCK.search(test_sh)[1], re.M)


def crates(test_sh):
    """{folder: {folders it depends on}} from test.sh's CRATES."""
    rows = crate_rows(test_sh)
    folder_of = {name: folder for folder, name, _ in rows}
    return {folder: {folder_of[d] for d in deps.split(",") if d} for folder, _, deps in rows}


def counts(controls):
    """{crate folder: number of controls} from the rows of controls.py and of the lists beside the crates."""
    out = {}
    for control in controls:
        out[control[0]] = out.get(control[0], 0) + 1
    return out


def load_controls(path):
    """controls.py's own CONTROLS list: its rows come in several spellings, so
    reading the module beats matching its text."""
    spec = importlib.util.spec_from_file_location("stack_controls", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.CONTROLS


def without_controls(source):
    """controls.py's code with its list of controls taken out."""
    tree = ast.parse(source)
    lists = [n for n in tree.body if isinstance(n, ast.Assign)
             and [getattr(t, "id", None) for t in n.targets] == ["CONTROLS"]]
    if len(lists) != 1:
        raise ValueError("controls.py assigns CONTROLS %d times" % len(lists))
    lists[0].value = ast.Constant(None)
    return ast.dump(tree)


def rows_of(source):
    """The controls that this text of controls.py lists, each as (crate folder, its whole row)."""
    with tempfile.TemporaryDirectory(prefix="stack-scope-") as tmp:
        path = Path(tmp) / "controls.py"
        path.write_text(source, encoding="utf-8")
        return {(control[0], repr(control)) for control in load_controls(path)}


def changed_controls(old, new):
    """The crates whose controls differ between two texts of controls.py; None when anything else in it does."""
    if without_controls(old) != without_controls(new):
        return None
    return {folder for folder, _ in rows_of(old) ^ rows_of(new)}


def changed_crates(old, new):
    """The crates whose rows differ between two texts of test.sh; None when anything else in it does."""
    if CRATES_BLOCK.sub("", old, count=1) != CRATES_BLOCK.sub("", new, count=1):
        return None
    lines = [{line.strip() for line in CRATES_BLOCK.search(text)[1].splitlines()} for text in (old, new)]
    differ = lines[0] ^ lines[1]
    rows = [re.fullmatch(r'"([\w-]+):\w+:[\w,]*"', line) for line in differ if line and not line.startswith("#")]
    return {row[1] for row in rows} if all(rows) else None


def changed_images(old, new, test_sh):
    """The crates that only one of two texts of rattle.sh links with a host image; None when anything else differs."""
    lists = [HOST_IMAGE.findall(text) for text in (old, new)]
    if [len(found) for found in lists] != [1, 1] or HOST_IMAGE.sub("HOST_IMAGE", old) != HOST_IMAGE.sub("HOST_IMAGE", new):
        return None
    folder_of = {name: folder for folder, name, _ in crate_rows(test_sh)}
    before, after = (set(found[0].split()) for found in lists)
    return {folder_of[name] for name in before ^ after} if before | after <= set(folder_of) else None


def text_at(commit, name):
    return subprocess.run(["git", "show", f"{commit}:{name}"], cwd=ROOT, capture_output=True, check=True).stdout.decode("utf-8")


def compare(base, files, new=None):
    """What the shared files changed from the commit `base` to `new` (the files here when None):
    {file: crates, or None for everything}."""
    def now(name):
        return text_at(new, name) if new else (ROOT / name).read_text(encoding="utf-8")

    def images(old, text):
        return changed_images(old, text, now("stack/test.sh"))

    out = {}
    for name, differ in (("stack/controls.py", changed_controls), ("stack/test.sh", changed_crates),
                         ("stack/rattle.sh", images)):
        if name not in files:
            continue
        try:
            out[name] = differ(text_at(base, name), now(name))
        except Exception as e:  # a text that cannot be read or compared: run everything
            print(f"stack_scope.py: {name} cannot be compared with {base}: {e}", file=sys.stderr)
            out[name] = None
    return out


def scope(files, graph, shared=None):
    """The folders whose controls a change can break, or None for every crate.
    `shared` is what compare() found; without it a shared file runs everything."""
    shared = shared or {}
    changed, own = set(), set()
    for f in files:
        if f in RUNS_ALL or f.startswith(HARNESS):
            return None
        if f in EXTERNAL_INPUTS:
            changed.add(EXTERNAL_INPUTS[f])
            continue
        if not f.startswith("stack/") or f.startswith(NO_CONTROL):
            continue
        if shared.get(f) is not None:
            # A control runs in its own crate alone; a crate's row also decides what is built on it.
            (own if f == "stack/controls.py" else changed).update(shared[f])
            continue
        beside = OWN_LIST.fullmatch(f)
        if beside and beside[1] in graph:
            own.add(beside[1])
            continue
        parts = f.split("/")
        if len(parts) < 3 or parts[1] not in graph and parts[1] not in NO_CRATE:
            return None  # a shared file
        changed.add(parts[1])
    reach = set(changed)
    grew = True
    while grew:
        grew = False
        for folder, deps in graph.items():
            if folder not in reach and deps & reach:
                reach.add(folder)
                grew = True
    return reach | own


def parts(controls, per_part=PER_PART):
    """The matrix for this many controls: one part for every PER_PART, at least one."""
    return list(range(1, max(1, math.ceil(controls / per_part)) + 1))


def reach_between(old, new, graph):
    """scope() of what changed from one commit to another."""
    files = subprocess.run(["git", "diff", "--name-only", "--no-renames", old, new], cwd=ROOT,
                           capture_output=True, text=True, check=True).stdout.split()
    return scope(files, graph, compare(old, files, new))


def proved(passed, graph, reach=reach_between):
    """The crates whose controls a merged pull request's green run has caught as they are now.

    passed: [(base, tested)], the commit of main that a green run started from and the commit or tree
    that it tested. The run covered what differs between the two, whatever the merge changed in the end. What differs between that and HEAD, and all that is
    built on it, does not count: there only a new run can tell.
    """
    out = set()
    for base, tested in passed:
        try:
            ran, differs = reach(base, tested, graph), reach(tested, "HEAD", graph)
        except (OSError, subprocess.SubprocessError) as e:  # nothing is known of it: its crates run
            print(f"stack_scope.py: {tested} proves nothing: {e}", file=sys.stderr)
            continue
        if differs is not None:
            out |= (set(graph) if ran is None else ran) - differs
    return out


def plan(files, graph, per_crate, everything=False, per_part=PER_PART, shared=None, done=frozenset()):
    """(crate names for controls.py, whether controls run, the parts matrix). `done`: what proved() found."""
    reach = None if everything else scope(files, graph, shared)
    if reach is None and done and not everything:
        reach = set(per_crate)
    if reach is None:
        return [], True, parts(sum(per_crate.values()), per_part)
    wanted = sorted(f for f in reach - done if per_crate.get(f))
    if not wanted:
        return [], False, [1]
    return wanted, True, parts(sum(per_crate[f] for f in wanted), per_part)


def browser_tests(stack, graph):
    """{test, below stack/: the crates it runs}: its own, and each crate that a script beside it names."""
    out = {}
    for path in sorted(stack.rglob("test*.py")):
        if not OPENS_BROWSER.search(path.read_text(encoding="utf-8")):
            continue
        name = path.relative_to(stack).as_posix()
        beside = "\n".join(f.read_text(encoding="utf-8") for f in path.parent.glob("*.py"))
        out[name] = {name.split("/")[0]} | {word for word in re.findall(r"[\"']([\w-]+)[\"']", beside) if word in graph}
    return out


def browser_waits(rows):
    """Whether Rattle builds nothing for the browser yet, so that no browser test could run."""
    return not any(row.get("name") == BROWSER and row.get("state") == "required" for row in rows)


def browser_plan(files, graph, tests, everything=False, shared=None):
    """The browser tests that a change can break. No test reads a list of controls."""
    reach = None if everything else scope([f for f in files if f != "stack/controls.py" and not OWN_LIST.fullmatch(f)], graph, shared)
    return [name for name, uses in tests.items() if reach is None or uses & reach]


def main(argv):
    graph = crates((ROOT / "stack/test.sh").read_text(encoding="utf-8"))
    per_crate = counts(load_controls(ROOT / "stack/controls.py"))
    files = sys.stdin.read().split()
    shared = compare(argv[argv.index("--base") + 1], files) if "--base" in argv else None
    everything = "--all" in argv[1:]
    passed = [pair.split(":") for pair in argv[argv.index("--passed") + 1:]] if "--passed" in argv else []
    done = proved(passed, graph)
    names, _, _ = plan(files, graph, per_crate, everything, shared=shared)
    planted, run, parts = plan(files, graph, per_crate, everything, shared=shared, done=done)
    if done:
        print(f"stack_scope.py: controls that a merged pull request's green run caught: {' '.join(sorted(done))}", file=sys.stderr)
    rows = json.loads((ROOT / ".github/rattle-compiler.json").read_text(encoding="utf-8"))["targets"]
    browser = [] if browser_waits(rows) else browser_plan(files, graph, browser_tests(ROOT / "stack", graph), everything, shared)
    print(f"stack_crates={' '.join(names)}")
    print(f"stack_planted={' '.join(planted)}")
    print(f"stack_controls={'true' if run else 'false'}")
    print(f"stack_parts=[{','.join(map(str, parts))}]")
    print(f"stack_browser={' '.join(browser)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
