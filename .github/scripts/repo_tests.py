#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""The unit tests of the repo-check scripts: which of them a change can break, and the one way to run them.

    repo_tests.py run [MODULE...]   run these test modules, four at once; with none named, all of them
    repo_tests.py run none          run nothing: the change touches no file that a test reads
    repo_tests.py scope             reads the changed files, one a line, and prints for the workflow
                                    repo_tests=MODULES and repo_controls=MODULES (or none)
    repo_tests.py scope --all       the same for a run that is whole, whatever changed

Every pull request ran every test module and every planted bug of ci_controls.py, 13 to 18 minutes
of the "repo checks" job, also when it changed one library of stack/ or one page of docs/ that none
of them reads (30 Dec 2026). Now a module runs when the change touches a file that the module reads:
any file of .github/, and outside it what READS names for the module. The planted bugs of a module
run when the change touches such a file that ci_controls.py copies for them (ci_controls.in_world):
they run in a copy that holds nothing else, so nothing else can change what they find.

READS is held to what the modules really read. run() watches each module, and the Python programs
that it starts, for the files they open, the folders they list and the programs they start; one of
the repository outside .github/ that READS does not name for the module fails it. A program that is
not Python (git, bash) is seen only by its words and the folder it starts in, and a Python that is
started with -I or without the environment is not watched: the whole run of main once a day
(main-whole.yml) runs every module, whatever changed.

Standard library only; Python 3.9 or newer on Linux, macOS or Windows.
"""
import os
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import subjects

ROOT = Path(__file__).resolve().parents[2]
SCRIPTS = ".github/scripts"
AT_ONCE = 4   # test modules side by side; a runner has 4 processors
NONE = "none"  # the word for "no module"; no words at all means every module, so a scope that got lost runs everything
ALWAYS = (".github/",)  # read by every module: its own code, the scripts it tests, the workflows

# What each test module reads of the repository outside .github/. "folder/" is every file below it,
# "*" is the whole tree (the module lists the tracked files, or runs a check over all of them), and
# any other row is one file. A module without a row reads only .github/.
READS = {
    "test_antt_tools_refuse": ("antt/",),
    "test_automerge_bot": ("GC.yaml", "MAINTAINERS"),
    "test_automerge_gate": ("GC.yaml",),
    "test_bootstrap_half": ("rattle/bootstrap.sh",),
    "test_build_site": ("tools/maintainer/deploy-site.sh",),
    "test_check": ("*",),
    "test_check_branch": ("AGENTS.md",),
    "test_ci_controls": ("AGENTS.md", "CONTRIBUTING.yaml", "GC.yaml", "LICENSE", "MAINTAINERS", "MISTAKES.yaml", "docs/templates/", "ptx-model/emitted/matmul.ptx",
                         "ptx-model/emitted/reductions.ptx", "rattle/tests/checks/", "stack/", "tools/"),
    "test_ci_queue": ("GC.yaml",),
    "test_ci_slots": ("GC.yaml", "MAINTAINERS"),
    "test_claim": ("AGENTS.md", "CONTRIBUTING.yaml"),
    "test_claude_md": ("CLAUDE.md",),
    "test_codeowners": ("MAINTAINERS",),
    "test_compiler_key": ("*",),
    "test_crate_checks": ("rattle/tests/checks/",),
    "test_crate_index": ("rattle/bazel/crates.bzl", "rattle/tests/packages/larger/"),
    "test_crate_site": ("site/",),
    "test_crypto_proofs": ("stack/",),
    "test_first_proof": ("antt/docs/first-proof.md", "antt/docs/first-proof/"),
    "test_flaky_tests": ("*",),
    "test_floor_docs": ("*",),
    "test_fork_changes": ("FORK-CHANGES.yaml",),
    "test_fork_table": ("docs/STATUS.md", "site/status.html", "tools/site-stats/numbers.json"),
    "test_free_ports": ("*",),
    "test_functionality_checklist": ("*",),
    "test_gc_desktop": ("GC.yaml", "tools/gc/gc.py"),
    "test_holds": ("GC.yaml",),
    "test_indexnow": ("site/",),
    "test_land_pr": ("GC.yaml", "tools/maintainer/"),
    "test_land_queue": ("tools/maintainer/land-queue.py",),
    "test_landing_guard": ("GC.yaml", "tools/maintainer/"),
    "test_landing_lanes": ("antt/devloop.sh",),
    "test_landing_proofs": ("GC.yaml", "rattle/", "x86-model/"),
    "test_language_reference": ("*",),
    "test_library_consts": ("rattle/",),
    "test_live_stats": ("AGENTS.md", "site/", "tools/"),
    "test_live_tables": ("FUNCTIONALITY-CHECKLIST.yaml", "site/status.html", "site/live-tables.js", "site/support.json"),
    "test_md_links": ("*",),
    "test_macos_port": ("rattle/",),
    "test_merge_queue": ("GC.yaml",),
    "test_merge_tier": ("tools/maintainer/merge_tier.py",),
    "test_mistakes": ("MISTAKES.yaml",),
    "test_model_checks": ("arm64-model/", "ptx-model/", "win-model/", "x86-model/"),
    "test_model_hardware": ("arm64-model/", "x86-model/"),
    "test_named_scripts": ("*",),
    "test_naming": ("*",),
    "test_plan": ("FUNCTIONALITY-CHECKLIST.yaml", "OPTIMIZE.yaml", "PLAN.yaml", "ROADMAP.yaml", "TODO.yaml", "docs/templates/project-yaml/check_project_yaml.py"),
    "test_playground": ("stack/playground/",),
    "test_pr_box": ("GC.yaml", "MAINTAINERS"),
    "test_pr_closed": ("GC.yaml",),
    "test_pre_commit_hook": ("tools/hooks/pre-commit", "tools/maintainer/sandboxed.sh", "tools/no-core-in-checkout.sh"),
    "test_pre_push_hook": ("tools/",),
    "test_project_yaml": ("antt/crates/antt-cli/templates/project-yaml/", "docs/templates/project-yaml/"),
    "test_proved_text": ("stack/",),
    "test_rattle_refs": ("*",),
    "test_redtest_checklist": ("*",),
    "test_reference_mounts": ("rattle/",),
    "test_repo_tests": ("GC.yaml",),  # (through test_ci_queue, whose reader of workflows it borrows)
    "test_review_hold": ("MAINTAINERS",),
    "test_review_list": ("tools/maintainer/review-list.py",),
    "test_review_score": ("stack/", "tools/maintainer/review-score/"),
    "test_root_yaml": ("docs/templates/project-yaml/check_project_yaml.py",),
    "test_run_tests": ("rattle/bazel/run_tests.sh",),
    "test_sandboxed": ("tools/",),
    "test_site_faq": ("site/faq/index.html",),
    "test_site_fit": ("*",),
    "test_site_stats": ("AGENTS.md", "PROVIDER-SETUP.yaml", "tools/site-stats/"),
    "test_skill_models": ("skills/optimize/SKILL.md", "skills/redtest/SKILL.md"),
    "test_source_language": ("stack/",),
    "test_sponsors": ("tools/site-stats/src/sponsors.js", "tools/site-stats/src/sponsors.mjs"),
    "test_stack_browser": ("stack/ui-web/examples/settings.rt", "stack/ui-web/test_lazy.py"),
    "test_stack_controls": ("stack/",),
    "test_stack_driver": ("stack/compiler.sh", "stack/test.sh"),
    "test_stack_programs": ("stack/",),
    "test_stack_scope": ("*",),
    "test_support_matrix": ("FUNCTIONALITY-CHECKLIST.yaml", "README.md", "docs/STATUS.md", "docs/i18n/", "site/index.html", "site/status.html", "site/style.css", "site/support.json"),
    "test_tracked_binaries": ("tools/maintainer/land-pr.sh",),
    "test_tree_checks": ("*",),
    "test_trusted_base": ("CONTRIBUTING.yaml", "LICENSE", "MAINTAINERS"),
    "test_unsafe_owners": ("*",),
    "test_unwinding_twins": ("rattle/compiler/backend/passes/unwinding/src/", "rattle/compiler/elaborate/src/walk/", "rattle/library/"),
    "test_week_list": ("tools/maintainer/week-list.py",),
    "test_windows_programs": ("rattle/tests/windows/programs/",),
    "test_windows_twins": ("rattle/",),
    "test_workflow_steps": ("stack/", "tools/"),
}

# Loaded by each watched Python as sitecustomize: it writes down what the process reads of the repository.
# F is a file, D a folder that was listed, that a program was started in, or that git was asked about.
WATCH = r'''
import os
import sys

_LOG, _ROOT = os.environ.get("REPO_TESTS_READS"), os.environ.get("REPO_TESTS_ROOT")
if _LOG and _ROOT:
    _busy = [False]
    _out = os.open(_LOG, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o644)

    def _note(kind, path, folder=None):
        if isinstance(path, bytes):
            path = os.fsdecode(path)
        if not isinstance(path, str) or len(path) > 4096 or "\n" in path:
            return
        path = os.path.realpath(os.path.join(folder or os.getcwd(), path))
        if path == _ROOT or path.startswith(_ROOT + os.sep):
            if kind == "?":  # a word of a command: a path only if something is there
                if not os.path.lexists(path):
                    return
                kind = "D" if os.path.isdir(path) else "F"
            os.write(_out, (kind + "\t" + os.path.relpath(path, _ROOT).replace(os.sep, "/") + "\n").encode("utf-8", "replace"))

    def _reads(mode):
        return mode is None or not isinstance(mode, str) or "r" in mode or "+" in mode

    def _hook(event, args):
        if _busy[0]:
            return
        _busy[0] = True
        try:
            if event == "open":
                if isinstance(args[0], (str, bytes)) and _reads(args[1]):
                    _note("F", args[0])
            elif event in ("os.listdir", "os.scandir", "os.walk", "glob.glob"):
                _note("D", args[0] if args and args[0] is not None else ".")
            elif event in ("shutil.copyfile", "shutil.copytree"):
                _note("?", os.fspath(args[0]))
            elif event == "subprocess.Popen":
                words, folder = args[1], args[2]
                folder = os.fspath(folder) if folder else os.getcwd()
                words = [words] if isinstance(words, (str, bytes)) else list(words or ())
                words = [os.fspath(w) for w in words if isinstance(w, (str, bytes, os.PathLike))]
                words = [os.fsdecode(w) if isinstance(w, bytes) else w for w in words]
                _note("D", folder)
                for at, word in enumerate(words):
                    _note("?", word, folder)
                    if word == "-C" and at + 1 < len(words) and os.path.basename(words[0]) in ("git", "git.exe"):
                        _note("D", words[at + 1], folder)
        except Exception:  # what cannot be written down is not worth a test that dies of it
            pass
        finally:
            _busy[0] = False

    sys.addaudithook(_hook)
'''


def modules(root=ROOT):
    """The test modules, by name."""
    found = sorted(path.stem for path in (Path(root) / SCRIPTS).glob("test_*.py"))
    return subjects.some("repo-tests", f"test modules ({SCRIPTS}/test_*.py)", found)


def names(module, reads=None):
    """The rows that say what the module reads."""
    return ALWAYS + tuple((READS if reads is None else reads).get(module, ()))


def selects(row, path):
    """Whether a row of READS names the file."""
    return row == "*" or path == row or (row.endswith("/") and path.startswith(row))


def covers(rows, kind, path):
    """Whether the rows name what was read. A folder is named only by a row for all of it."""
    path = "" if path == "." else path
    if kind == "D":
        path = f"{path}/" if path else ""
    return any(selects(row, path) for row in rows)


def tests_for(files, known, reads=None):
    """The modules that read one of the changed files."""
    return [module for module in known if any(selects(row, f) for row in names(module, reads) for f in files)]


def controls_for(files, known, in_world, with_rows, reads=None):
    """The modules whose planted bugs can end otherwise: those with planted bugs that read a changed file of the copy."""
    return [module for module in tests_for([f for f in files if in_world(f)], known, reads) if module in with_rows]


def words(found):
    return " ".join(found) or NONE


def scope(files, everything=False, root=ROOT):
    """The two lines for the workflow."""
    import ci_controls  # (the copy that the planted bugs run in, and which modules have one)
    known = modules(root)
    with_rows = {row[3].split(".")[0] for row in ci_controls.CONTROLS}
    if everything:
        return [f"repo_tests={words(known)}", f"repo_controls={words([m for m in known if m in with_rows])}"]
    return [f"repo_tests={words(tests_for(files, known))}",
            f"repo_controls={words(controls_for(files, known, ci_controls.in_world, with_rows))}"]


def watched(root, folder):
    """The environment of a watched module: (env, the file that its reads are written to)."""
    Path(folder, "sitecustomize" + ".py").write_text(WATCH, encoding="utf-8")
    log = Path(folder, "reads")
    path = os.pathsep.join(p for p in (str(folder), os.environ.get("PYTHONPATH")) if p)
    return {**os.environ, "PYTHONPATH": path, "REPO_TESTS_READS": str(log),
            "REPO_TESTS_ROOT": os.path.realpath(root)}, log


def unnamed(log, rows):
    """What the log holds that the rows do not name, sorted."""
    if not log.is_file():
        return []
    found = set()
    for line in log.read_text(encoding="utf-8", errors="replace").splitlines():
        kind, _, path = line.partition("\t")
        inside = path.split("/")
        if kind in ("F", "D") and path and inside[0] != ".git" and "__pycache__" not in inside and not covers(rows, kind, path):
            found.add(path if kind == "F" else f"{path}/")  # ("./" is the root: only the row "*" names it)
    return sorted(found)


def run_one(module, root=ROOT, reads=None):
    """Runs one module, watched: (whether it passed, what it said, seconds)."""
    began = time.monotonic()
    with tempfile.TemporaryDirectory(prefix="repo-tests-") as folder:
        env, log = watched(root, folder)
        done = subprocess.run([sys.executable, "-B", "-m", "unittest", module], cwd=Path(root) / SCRIPTS, env=env,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
        said, passed = done.stdout.strip(), done.returncode == 0
        if "\nRan 0 tests in " in f"\n{said}":
            # (unittest of Python 3.12 says so with its exit status, an older one says OK)
            passed, said = False, f"{said}\n{module} ran no test: a file of helpers is not named test_*.py"
        elif passed:
            extra = unnamed(log, names(module, reads))
            if extra:
                shown = ", ".join(extra[:10]) + (f" and {len(extra) - 10} more" if len(extra) > 10 else "")
                passed, said = False, (f"{module} read what READS of repo_tests.py does not name for it: {shown}\n"
                                       "Add a row for it there, or a change to that file will not run this module.")
    return passed, said, time.monotonic() - began


def run(asked, root=ROOT, reads=None, say=print, one=run_one):
    """Runs the modules side by side and says how each ended, in their order; the names of those that failed.
    What a failed one said comes after the list: tools/check.py shows the end of a long output."""
    failed, why = [], []
    with ThreadPoolExecutor(AT_ONCE) as pool:
        for module, (passed, said, took) in zip(asked, pool.map(lambda m: one(m, root, reads), asked)):
            if passed:
                say(f"ok       {module} ({took:.0f} s)")
            else:
                failed.append(module)
                why.append(f"{module} said:\n{said}")
                say(f"FAILED   {module}")
    for text in why:
        say(text)
    return failed


def main(argv):
    if argv[:1] == ["scope"] and argv[1:] in ([], ["--all"]):
        files = [] if argv[1:] else [line for line in sys.stdin.read().splitlines() if line]
        print("\n".join(scope(files, everything=bool(argv[1:]))))
        return 0
    if argv[:1] != ["run"]:
        print(__doc__, file=sys.stderr)
        return 2
    known = modules()
    asked = [] if argv[1:] == [NONE] else argv[1:] or known
    unknown = sorted(set(asked) - set(known))
    if unknown:
        print(f"repo-tests: no such test module: {', '.join(unknown)}", file=sys.stderr)
        return 2
    if not asked:
        print("repo-tests: the change touches no file that a test module reads; none run")
        return 0
    failed = run(asked)
    print(f"repo-tests: {len(failed)} of {len(asked)} modules failed: {', '.join(failed)}" if failed
          else f"repo-tests: {len(asked)} of {len(known)} modules, none failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
