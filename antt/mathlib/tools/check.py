#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

"""Lays the translator's drafts out as an AnTT library, has antt check it, and prints the verdict.

  check.py [--over] WORK ANTT [--all | LEAN_NAME...]
  check.py --library WORK ANTT

WORK/out/draft holds the drafts. ANTT is antt's folder, for its libraries; the programs antt and antt-core come from PATH.
With --over, the drafts import the library in ../src, which mounts ../coded, and the modules that they need are checked first. --library checks the whole library, ../examples, ../mlkem, ../p256 and ../x25519, and reads no drafts.
With names, only what they need is checked, and each must be proved. With none, all is checked; with --all, all must pass.
If Final.grh is among them, grh/src is checked too, and its theorem grh is shown. With --over, its Facts and Riemann are those of grh/over, and of the names only Final.grh is shown.
A declaration that was not translated, or that antt refuses, is left out with all that uses it (WORK/left-out.tsv).
Nothing stands in for it: no hole, and no axiom but the three in AXIOMS.

Environment: JOBS (threads), BATCH_MB (text for one run of antt), STEPS and TASK_MEMORY (limits of one task; over the library, STEPS is for antt-core alone).
Exit status: 0 passed; 1 what was asked for wasn't translated, or antt refused it; 2 called wrongly; 3 no verdict: a limit was reached, or a program failed.
"""

import bisect
import json
import os
import re
import shutil
import subprocess
import sys
import time
import traceback
from array import array
from collections import deque
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

ALONE = sys.argv[1:2] == ["--library"]
OVER = ALONE or sys.argv[1:2] == ["--over"]
# The library of the drafts, and the library that has Base.
LIB, BASE = ("proof", "mathlib") if OVER else ("ml", "ml")
# The module that declares eps
CHOICE = "coded.Choice" if OVER else "ml.Base.Choice"
AXIOMS = ["Prim.Axiom.ac", "Prim.Axiom.lem", CHOICE + ".eps"]
EXTENSIONS = ["nat"]
# What the kernel must print of eps: its type, and that this type merely has an element by the other two axioms.
EPS = f'axiom "{CHOICE}.eps" {{ℓ}} : "{CHOICE}.Eps" {{ℓ}}\n'
EPS_EXISTS = f' : "Prim.∥◌∥₁" {{ℓ + 1}} ("{CHOICE}.Eps" {{ℓ}})\n'
GRH = '"bridge.Riemann.grh" : "bridge.Statement.GeneralizedRiemannHypothesis"\n'
TOP = Path(__file__).resolve().parent.parent
def processors():
    """The processors that this process may use. macOS can't tell, so there it is all of them."""
    allowed = getattr(os, "sched_getaffinity", None)
    return len(allowed(0)) if allowed else os.cpu_count() or 1


try:
    JOBS = int(os.environ.get("JOBS") or processors())
    BATCH = int(os.environ.get("BATCH_MB") or 400) * 10**6
except ValueError:
    print("JOBS and BATCH_MB must be whole numbers", file=sys.stderr)
    sys.exit(2)
STEPS = ["--step-limit", os.environ.get("STEPS", "500000000")]
LIMITS = ["-j", str(JOBS), "--memory-limit", os.environ.get("TASK_MEMORY", "8GiB")]
START = time.time()


def say(text):
    print(f"[{time.time() - START:.0f} s] {text}", flush=True)


def fail(status, text):
    print("FAILED: " + text, flush=True)
    sys.exit(status)


def status_of(code):
    """Our exit status for a run of antt or antt-core that didn't pass."""
    return code if code in (1, 2) else 3


def clear(folder):
    if folder.exists():
        shutil.rmtree(folder)


def draft(path):
    """The module's name, and its declarations in order."""
    with open(path, encoding="utf-8") as f:
        return json.loads(next(f))["module"], [json.loads(line) for line in f]


def text_of(d):
    """The declaration's text, or None if the translator gave no body."""
    if d["kind"] in ("data", "text"):
        return d["sig"]
    body = d.get("term") or d.get("body")
    return d["sig"] + "\n" + body if body else None


def compares(d):
    """False if the draft held-type-X doesn't list the library's X among its uses: a test for slips.
    A numeric X stands for a row of port/base/NAMES.tsv and isn't tested."""
    x = d["name"].removeprefix("held-type-")
    if x == d["name"] or x.isdigit():
        return True
    uses = d["uses"] + d["term_uses"]
    return any(u[0] == x and u[1].startswith(BASE + ".") for u in uses)


def index(path):
    module, ds = draft(path)
    rows, imports = [], set()
    for d in ds:
        text = text_of(d) if compares(d) else None
        uses = [u for u in d["uses"] + d["term_uses"] if u[1].startswith(LIB + ".")]
        made = [u for u in uses if not u[1].startswith(BASE + ".Base.")]
        imports.update(u[1][len(LIB) + 1 :] for u in made)
        names = [d["name"], *d.get("names", [])]
        size = len(text.encode()) if text else 0
        rows.append((names, d["lean"], size, "\n".join({u[0] for u in made})))
    return path, module, rows, imports - {module}


def write(job):
    """Writes one module with the declarations that are kept. Gives the first line of each."""
    path, target, kids, keep = job
    module, ds = draft(path)
    by, texts = {}, []
    for k in keep:
        texts.append(text_of(ds[k]))
        for name, home, *there in ds[k]["uses"] + ds[k]["term_uses"]:
            if home not in ("Prim", f"{LIB}.{module}"):
                by.setdefault(home, set()).add(" as ".join([*there, name]))
    head = [f"pub mod {k}" for k in kids]
    head += [f"from {m} use {', '.join(sorted(by[m]))}" for m in sorted(by)]
    line, starts = len(head) + 2, []
    for t in texts:
        starts.append(line)
        line += t.count("\n") + 2
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n".join(head) + "\n\n" + "\n\n".join(texts) + "\n", "utf-8")
    return starts


def named(path):
    """The paths into the library that the file mentions, and its private child modules."""
    text = path.read_text("utf-8")
    paths = re.findall(rf"(?<![\w.'-]){BASE}\.([^\s(){{}}⦃⦄,;]+)", text)
    return set(paths), re.findall(r"^mod (\S+)$", text, re.M)


def use_names(lib, base):
    """A worker imports this file anew, on some CPythons without the arguments (gh-143706): it is told the names."""
    global LIB, BASE
    LIB, BASE = lib, base


class Module:
    def __init__(self, path, name, imports):
        self.path, self.name, self.imports = path, name, imports
        self.ids, self.kept, self.starts, self.level = [], None, [], None


class Run:
    def __init__(self, work, antt, pool):
        self.work, self.pool = work, pool
        self.tree, self.top, self.cache = work / "tree", work / "top", work / "cache"
        self.env = {**os.environ, "ANTT_CACHE_DIR": str(self.cache), "TERM": "dumb"}
        self.mounts = {"std": str(antt / "lib"), "native": str(antt / "lib/native")}
        self.reals = {
            "reals": str(antt / "lib/reals"),
            "reals_classical": str(antt / "lib/reals-classical"),
        }
        if OVER:
            self.mounts |= self.reals | {"solver": str(antt / "lib/solver")}
            self.below = {**self.mounts, "coded": str(work / "coded")}
            self.mounts = {**self.mounts, BASE: str(work / "library")}
        self.modules, self.out = {}, {}  # out: what is left out, and why
        self.name, self.lean, self.size, self.home, self.needs = [], [], [], [], []

    def load(self, files):
        ids, needs = {}, []
        for path, name, rows, imports in self.pool.map(index, files):
            plain = re.fullmatch(r"(?i)(?!base\b|lib$)[\w'-]+(\.[\w'-]+)*", name)
            if not plain or name in self.modules:
                fail(3, f"a draft may not have this module name: {name!r}")
            m = self.modules[name] = Module(path, name, imports)
            for names, lean, size, uses in rows:
                i = len(self.name)
                m.ids.append(i)
                if not ids.keys().isdisjoint(names):
                    fail(3, f"two drafts have the name {names[0]}")
                ids.update((n, i) for n in names)
                self.name.append(names[0])
                self.lean.append(lean)
                self.size.append(size)
                self.home.append(name)
                needs.append(uses)
        for i, uses in enumerate(needs):
            found = [ids.get(n, -1) for n in uses.split("\n")] if uses else []
            if not self.size[i] or -1 in found:
                self.out[i] = "not translated"
            self.needs.append(array("i", (j for j in found if j not in (i, -1))))
            needs[i] = None
        for m in self.modules.values():
            m.imports = [self.modules[x] for x in m.imports if x in self.modules]
        todo = list(self.modules.values())
        level = 0
        while todo:
            ready = [m for m in todo if all(x.level is not None for x in m.imports)]
            if not ready:
                fail(
                    3,
                    "modules import each other in a circle, at or below "
                    + todo[0].name,
                )
            for m in ready:
                m.level = level
            todo = [m for m in todo if m.level is None]
            level += 1
        self.order = sorted(self.modules.values(), key=lambda m: (m.level, m.name))

    def narrow(self, roots):
        """Keeps what the roots need."""
        seen, todo = set(roots), list(roots)
        while todo:
            new = [j for j in self.needs[todo.pop()] if j not in seen]
            seen.update(new)
            todo += new
        self.wanted = seen

    def project(self, folder, name, mounts):
        folder.mkdir(parents=True, exist_ok=True)
        doc = {"name": name, "mounts": mounts, "native-extensions": EXTENSIONS}
        (folder / "antt-project.json").write_text(json.dumps({**doc, "axioms": AXIOMS}))

    def lay(self):
        """A new tree and an empty cache: the base or a copy of the library, the modules that hold only others, then the drafts."""
        for folder in (self.tree, self.top, self.cache):
            clear(folder)
        (self.tree / "src").mkdir(parents=True)
        (self.tree / "src/Lib.antt").write_text("" if OVER else "pub mod Base\n")
        if OVER:
            clear(self.work / "library")
            shutil.copytree(TOP / "src", self.work / "library/src")
            self.project(self.work / "library", BASE, self.below)
            clear(self.work / "coded")
            shutil.copytree(TOP / "coded/src", self.work / "coded/src")
            self.project(self.work / "coded", "coded", {"std": self.mounts["std"]})
        else:
            base = TOP / "tools/translate/base/src"
            shutil.copytree(base / "Base", self.tree / "src/Base")
            shutil.copy(base / "Base.antt", self.tree / "src")
        self.project(self.tree, LIB, self.mounts)
        self.project(self.top, "top", {**self.mounts, LIB: str(self.tree)})
        (self.top / "src").mkdir()
        (self.top / "src/Lib.antt").write_text("pub mod All\n")
        self.kids = {}
        for name in self.modules:
            parts = name.split(".")
            for k in range(len(parts)):
                self.kids.setdefault(".".join(parts[:k]), set()).add(parts[k])
        for name, kids in self.kids.items():
            if name not in self.modules:
                path = self.file(name or "Lib")
                path.parent.mkdir(parents=True, exist_ok=True)
                with open(path, "a", encoding="utf-8") as f:
                    f.writelines(f"pub mod {k}\n" for k in sorted(kids))
        self.renew(self.order)

    def file(self, name):
        return self.tree / "src" / (name.replace(".", "/") + ".antt")

    def renew(self, modules):
        """Leaves out what uses something left out, and writes the modules that change. The modules come in order of imports."""
        jobs = []
        for m in modules:
            keep = []
            for k, i in enumerate(m.ids):
                if i in self.wanted and i not in self.out:
                    if self.out.keys().isdisjoint(self.needs[i]):
                        keep.append(k)
                    else:
                        self.out[i] = "uses " + next(
                            self.name[j] for j in self.needs[i] if j in self.out
                        )
            if keep != m.kept:
                m.kept = keep
                jobs.append(m)
        work = [
            (m.path, self.file(m.name), sorted(self.kids.get(m.name, ())), m.kept)
            for m in jobs
        ]
        for m, starts in zip(jobs, self.pool.map(write, work), strict=True):
            m.starts = starts

    def antt(self, folder, command, *flags):
        # The library must check under antt's default step limit, as it does for its users.
        call = ["antt", command, *LIMITS, *([] if OVER else STEPS), *flags, "src"]
        return subprocess.run(
            call, cwd=folder, env=self.env, capture_output=True, text=True
        )

    def bridge(self):
        folder = self.work / "bridge"
        clear(folder)
        shutil.copytree(TOP / "grh/src", folder / "src")
        for name in ("Facts.antt", "Riemann.antt") if OVER else ():
            shutil.copy(TOP / "grh/over" / name, folder / "src")
        mounts = {**self.mounts, **self.reals, LIB: str(self.tree)}
        self.project(folder, "bridge", mounts)
        return folder

    def on_top(self, name, source=None, **more):
        folder = self.work / name
        clear(folder)
        shutil.copytree(TOP / (source or name) / "src", folder / "src")
        self.project(folder, name, {**self.mounts, **more})
        return folder

    def library(self):
        """Checks the modules of the library that the drafts need, or all of them, each after those that it imports."""
        src = self.work / "library/src"
        files = {
            ".".join(p.relative_to(src).with_suffix("").parts): p
            for p in src.rglob("*.antt")
        }
        del files["Lib"]

        def modules(paths):
            found = set()
            for parts in (p.split(".") for p in paths):
                heads = (".".join(parts[:k]) for k in range(len(parts), 0, -1))
                found.add(next((h for h in heads if h in files), None))
            return found - {None}

        found = self.pool.map(named, files.values(), chunksize=50)
        found = dict(zip(files, found, strict=True))
        kids = {m: {f"{m}.{k}" for k in x[1]} & files.keys() for m, x in found.items()}
        imports = {m: modules(x[0]) - {m} | kids[m] for m, x in found.items()}
        # A private module can't be imported from outside. It is checked with its parent.
        private = tuple(k + "." for ks in kids.values() for k in ks)
        drafts = self.pool.map(named, [self.file(m) for m in self.modules])
        roots = files if ALONE else modules(p for x in drafts for p in x[0])
        order, seen = [], set()
        for root in sorted({*roots, "Base.Choice"}):
            todo = [(root, False)]
            while todo:
                m, done = todo.pop()
                if done:
                    order.append(m)
                elif m not in seen:
                    seen.add(m)
                    todo += [(m, True), *((x, False) for x in sorted(imports[m]))]
        level = {}
        for m in order:
            level[m] = 1 + max((level.get(x, 0) for x in imports[m]), default=0)
        order.sort(key=lambda m: level[m])
        first, size = 0, 0
        for k, m in enumerate(order, 1):
            size += files[m].stat().st_size
            if size > BATCH or k == len(order):
                t = time.time()
                group = (x for x in order[first:k] if not (x + ".").startswith(private))
                uses = "".join(f"from {BASE}.{x} use\n" for x in group)
                (self.top / "src/All.antt").write_text(uses, "utf-8")
                r = self.antt(self.top, "check")
                say(
                    f"{k - first} modules of the library, {size / 1e6:.0f} MB, {time.time() - t:.0f} s"
                )
                if r.returncode:
                    print(r.stdout[-2000:] + r.stderr[-2000:])
                    where = f"the library, between {order[first]} and {m}"
                    fail(status_of(r.returncode), f"antt didn't accept {where}")
                first, size = k, 0

    def last(self, folder):
        """Checks the folder with no holes, and makes sure that antt-core will find each module in the cache.
        Gives the number of admitted declarations by module."""
        r = self.antt(folder, "report")
        say(f"antt report {folder}, over this run's cache: exit status {r.returncode}")
        if r.returncode:
            r = self.antt(folder, "check")
            print(r.stdout[-2000:] + r.stderr[-2000:])
            fail(status_of(r.returncode), f"antt didn't accept {folder}")
        doc = json.loads(r.stdout)
        for x in doc["modules"]:
            f = x["checked_file"]
            found = f["found"] in ("held", "stands-as-judged")
            if f["in_part"] or not (found or f["wrote"] == "a-checked-file"):
                fail(
                    3,
                    f"antt couldn't write {x['name']} to the cache; is the disk full?",
                )
        return {x["name"]: x["counts"]["admitted"] for x in doc["modules"]}

    def refuse(self, m, span, why):
        """Leaves out the declaration at this place, or the whole module if the place is in none."""
        k = bisect.bisect_right(m.starts, span["start"][0]) - 1 if span else -1
        gone = [m.kept[k]] if k >= 0 else m.kept
        for k in gone:
            self.out.setdefault(m.ids[k], " ".join(why.split())[:300])

    def batch(self, modules):
        """Checks the modules until antt refuses nothing of what is kept."""
        while True:
            self.renew(self.order)
            before, t = len(self.out), time.time()
            uses = "".join(f"from {LIB}.{m.name} use\n" for m in modules)
            (self.top / "src/All.antt").write_text(uses, "utf-8")
            # --allow-holes lets one run report every refusal. The last checks allow no holes.
            r = self.antt(self.top, "report", "--allow-holes")
            try:
                doc = json.loads(r.stdout)
            except ValueError:
                say(
                    f"antt gave no report (exit status {r.returncode}): {r.stderr[-300:]}"
                )
                if r.returncode == 2 or not any(m.kept for m in modules):
                    fail(r.returncode if r.returncode == 2 else 3, "antt can't run")
                if len(modules) == 1:
                    self.refuse(modules[0], None, "no report: " + r.stderr[-200:])
                    continue
                half = len(modules) // 2
                self.batch(modules[:half])
                return self.batch(modules[half:])
            for x in doc["modules"]:
                m = self.modules.get(x["name"].removeprefix(LIB + "."))
                if not m or not x["name"].startswith(LIB + "."):
                    continue
                for d in x["declaration_reports"]:
                    if d["status"] != "admitted":
                        e = (d["errors"] or [{}])[0]
                        why = (
                            f"{d['status']} {e.get('kind', '')}: {e.get('message', '')}"
                        )
                        if d["status"] == "skipped":
                            why = "uses what was refused"
                        self.refuse(m, d.get("span"), why)
                stop = x.get("stopped")
                if stop and not stop.get("import_refused"):
                    span = stop.get("matter", {}).get("opened_at") or stop.get("span")
                    self.refuse(m, span, "stopped: " + stop["message"])
            size = sum(self.size[m.ids[k]] for m in modules for k in m.kept) / 1e6
            say(
                f"{len(modules)} modules, {size:.0f} MB, {time.time() - t:.0f} s: {len(self.out) - before} refused"
            )
            for i in list(self.out)[before : before + 5]:
                print(f"  {self.lean[i] or self.name[i]}: {self.out[i][:150]}")
            if len(self.out) == before:
                if doc["verdict"] not in ("accepted", "accepted:with-axioms"):
                    fail(
                        3,
                        "antt refused something outside the translated modules, or reached a limit",
                    )
                return

    def count_failures(self):
        """Counts what the translator gave up on and wrote no draft for."""
        drafted = set(self.name)
        with open(self.work / "out/fail.tsv", encoding="utf-8") as f:
            for lean, _, _, name in (row.rstrip("\n").split("\t") for row in f):
                if name not in drafted:
                    self.out[len(self.name)] = "not translated"
                    self.wanted.add(len(self.name))
                    self.name.append(name)
                    self.lean.append(lean)

    def tally(self, roots, whole):
        """Lists what is left out, and fails if that has something that was asked for. Gives the count in words."""
        if not roots:
            self.count_failures()
        out = sorted(i for i in self.out if i in self.wanted)
        with open(self.work / "left-out.tsv", "w", encoding="utf-8") as f:
            f.writelines(
                f"{self.lean[i]}\t{self.name[i]}\t{self.out[i]}\n" for i in out
            )
        first = sum(not self.out[i].startswith("uses ") for i in out)
        kept = f"{len(self.wanted) - len(out)} of {len(self.wanted)} declarations"
        say(
            f"{kept} are kept; {first} weren't translated or were refused, "
            f"and {len(out) - first} more use those ({self.work}/left-out.tsv)"
        )
        lost = [self.lean[i] for i in (out if whole else roots) if i in self.out]
        if lost or len(out) == len(self.wanted):
            why = self.out.values()
            limit = any("ResourceLimit" in w or "no report" in w for w in why)
            fail(3 if limit else 1, "not proved: " + (", ".join(lost[:20]) or "all"))
        return kept

    def batches(self):
        group, size = [], 0
        for m in self.order:
            own = sum(self.size[m.ids[k]] for k in m.kept)
            if group and size + own > BATCH:
                yield group
                group, size = [], 0
            group.append(m)
            size += own
        yield group


def file_name(label):
    """The label as the name of one file: a name in Lean may hold any character between « and », a path's parts too."""
    return label.replace("%", "%25").replace("/", "%2F").replace("\0", "%00") + ".txt"


def recheck(call, folder, labels):
    """Runs antt-core, and files its output: the axioms, then one file for each label.
    Gives the exit status, the last line, the number of items, and for each label the theorem with the definition that its type names."""
    folder.mkdir()
    files = (
        open(folder / file_name(x), "w", encoding="utf-8") for x in ["axioms", *labels]
    )
    f, found, recent, line, items = next(files), [], deque(maxlen=40), "", ""
    with subprocess.Popen(call, stdout=subprocess.PIPE, encoding="utf-8") as p:
        for line in p.stdout:
            if f:
                f.write(line)
            if line.startswith("checked: "):
                items = line.split()[1]
            if line.startswith("-- it rests on"):
                named = recent[-1].split(" : ", 1)[1].strip()[:-1]
                heads = (f'{named}" = ', f'{named}ᵖ" = ', f'{named}ᵖ.@unfolding" = ')
                body = [x for x in recent if x.startswith(heads)]
                found.append(
                    f"\n-- {labels[len(found)]}\n{''.join(body)}{recent[-1]}{line}"
                )
            if line.startswith(("-- it rests on", "native extensions enabled")):
                f.close()
                f = next(files, None)
            recent.append(line)
    return p.returncode, line, items, found


def main(args):
    args = args[OVER:]
    if len(args) < 2 or (ALONE and len(args) > 2):
        print(__doc__, file=sys.stderr)
        return 2
    work, antt, names = Path(args[0]).resolve(), Path(args[1]).resolve(), args[2:]
    whole = names == ["--all"]
    names = [] if whole else names
    held = (work / "held.txt").read_text("utf-8") if OVER and whole else ""
    clear(work / "statements")
    (work / "left-out.tsv").unlink(missing_ok=True)
    with ProcessPoolExecutor(JOBS, initializer=use_names, initargs=(LIB, BASE)) as pool:
        run = Run(work, antt, pool)
        run.load([] if ALONE else sorted((work / "out/draft").glob("*.jsonl")))
        if not (run.name or ALONE):
            fail(3, f"there are no drafts in {work}/out/draft")
        # A copy at Prop of what was asked for has the levels that are zero behind an @.
        roots = [
            i
            for i, n in enumerate(run.lean)
            if n in names or n.rpartition("@")[0] in names
        ]
        if sorted(run.lean[i] for i in roots if run.lean[i] in names) != sorted(names):
            fail(3, "the drafts don't have each name once: " + ", ".join(names))
        run.narrow(roots or range(len(run.name)))
        run.lay()
        if not ALONE:
            say(f"{len(run.wanted)} declarations in {len(run.order)} modules")
        if OVER:
            run.library()
        for group in () if ALONE else run.batches():
            run.batch(group)
    if ALONE:
        admitted = run.last(work / "coded") | run.last(work / "library")
        for name in ("examples", "mlkem", "p256"):
            run.last(run.on_top(name))
        rfc = run.on_top("specs", "x25519/rfc7748")
        run.last(run.on_top("x25519", p256=str(work / "p256"), specs=str(rfc)))
        counts = [n for m, n in admitted.items() if m.split(".")[0] in (BASE, "coded")]
        passed = f"{sum(counts)} declarations in {len(counts)} modules of the library"
    else:
        passed = run.tally(roots, whole)
        admitted = run.last(run.tree)
        for m in run.order:
            if admitted[f"{LIB}.{m.name}"] < len(m.kept):
                fail(3, f"{run.file(m.name)} has fewer declarations than drafts")

    shown = {f"{BASE}.Base.Choice.eps_exists": "eps_exists"}
    shown |= {f"{LIB}.{run.home[i]}.{run.name[i]}": run.lean[i] for i in roots}
    if len(shown) != 1 + len(roots):
        fail(3, "two of the names have one translation")
    if OVER:
        # The other statements mention definitions of the library that are too large for antt-core to print.
        shown = {n: x for n, x in shown.items() if x in ("eps_exists", "Final.grh")}
    if "Final.grh" in names:
        run.last(run.bridge())
        shown["bridge.Riemann.grh"] = "grh"

    call = ["antt-core", "--kernel", "both", *LIMITS, *STEPS]
    call += ["--arena-nodes", "1073741823", "--allow-native-ext", ",".join(EXTENSIONS)]
    call += ["--allow-axioms", ",".join(AXIOMS)]
    call += [x for n in shown for x in ("--show", n)] + [str(run.cache)]
    labels = list(shown.values())
    status, last, items, found = recheck(call, work / "statements", labels)
    say(f"antt-core, the check with no elaborator, ended with exit status {status}")
    if status or last != "passed\n" or len(found) != len(shown):
        fail(status_of(status), "antt-core didn't pass")
    axioms = (work / "statements/axioms.txt").read_text("utf-8")
    if EPS not in axioms or EPS_EXISTS not in found[0] or 'eps"' in found[0]:
        fail(1, "the axiom eps doesn't have the type that eps_exists justifies")
    if any(AXIOMS[0] in x.splitlines()[-1] for x in found[1:]):
        fail(1, "a theorem rests on the axiom ac, which is there for eps_exists")
    if "Final.grh" in names and GRH not in found[-1]:
        fail(1, "grh doesn't have the type that grh/src/Statement.antt states")
    print("".join(found))
    if held:
        print("By the translator's count, which isn't checked:\n" + held)
    print(
        f"PASSED: {passed}; each kernel checked {items} items. "
        f"The axioms and statements, with all that they mention, are in {work}/statements"
    )
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except Exception:
        traceback.print_exc()
        fail(3, "check.py stopped at the error above")
