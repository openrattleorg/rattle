"""Tests for tools/check.py: it runs what the required CI jobs run."""
import contextlib
import importlib.util
import io
import re
import shlex
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import pr_box
from stack_scope import EXTERNAL_INPUTS
from test_ci_queue import jobs, workflow_texts

ROOT = Path(__file__).resolve().parents[2]
_spec = importlib.util.spec_from_file_location("check", ROOT / "tools/check.py")
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

def words(steps):
    return "\n".join(" ".join(str(w) for w in s.cmd) for s in steps)


def scripts(text):
    return set(re.findall(r"scripts/(\w+\.py)", text))


def plain(cmd):
    """A command without the words that only say how it is started."""
    cmd = ["python3" if w == C.sys.executable else str(w) for w in cmd if w not in ("-B", "bash")]
    if "--shard" in cmd:  # the parts of the job together run all of them
        del cmd[cmd.index("--shard"):cmd.index("--shard") + 2]
    return cmd


class Ci:
    """What antt.yml runs on a pull request that changes `files`, read from the workflow itself."""

    def __init__(self, files):
        self.jobs = jobs(workflow_texts()["antt.yml"])
        self.required = re.search(r"^    needs: \[(.+)\]$", self.jobs["ci-ok"], re.M)[1].split(", ")
        self.outputs = {**C.stack_scope(files, "BASE"), **C.repo_scope(files)}
        for name, pattern in re.findall(r"echo \"(\w+)=\$\(touches '(.+)'\)\"", self.jobs["changes"]):
            self.outputs[name] = "true" if any(re.search(pattern, f) for f in files) else "false"

    def holds(self, condition):
        """Whether an `if:` of a job or a step lets it run; a condition that is not known here is an error."""
        condition = re.sub(r"\s*&& \(github\.event_name != 'pull_request' \|\| needs\.repo\.result == 'success'\)", "", condition)
        for part in condition.strip("${} ").split(" && "):
            asked = re.fullmatch(r"needs\.changes\.outputs\.(\w+) (==|!=) '(\w*)'", part)
            if asked:
                if (self.outputs[asked[1]] == asked[3]) != (asked[2] == "=="):
                    return False
            elif part not in ("!cancelled()", "strategy.job-index == 0",
                              "(github.event_name != 'pull_request' || needs.changes.result == 'success')"):
                raise AssertionError(f"antt.yml has a condition that this test cannot judge: {part}")
        return True

    def commands(self, job):
        """[(folder, words)] of every line that the job's steps run."""
        head, steps = self.jobs[job].split("    steps:\n", 1)
        if not self.holds(re.search(r"^    if: (.+)$", head, re.M)[1]):
            return []
        folder = re.search(r"^        working-directory: (.+)$", head, re.M)
        found = []
        for step in re.split(r"^      - ", steps, flags=re.M)[1:]:
            step = "        " + step
            condition = re.search(r"^        if: (.+)$", step, re.M)
            run = re.search(r"^        run: (?:\|\n((?: {10}.*\n|\n)+)|(.+))", step, re.M)
            if not run or (condition and not self.holds(condition[1])):
                continue
            env = dict(re.findall(r"^          (\w+): \$\{\{ needs\.changes\.outputs\.(\w+) \}\}$", step, re.M))
            at = re.search(r"^        working-directory: (.+)$", step, re.M) or folder
            for line in (run[1] or run[2]).splitlines():
                words = [w for word in shlex.split(line, comments=True)
                         for w in (self.outputs[env[word[1:]]].split() if word[1:] in env else [word])]
                found.append((at[1] if at else ".", plain(words)))
        return found


class SameAsCi(unittest.TestCase):
    CHANGES = ([".github/workflows/antt.yml"], [".github/scripts/stack_browser.py"], [".github/scripts/stack_scope.py"],
               [".github/scripts/subjects.py"],
               ["antt/lib/x.antt"], ["antt/crates/antt-text/src/lib.rs"], ["stack/ui-web/src/lib.rs"],
               ["stack/postgres/src/lib.rt"], ["stack/cargo-rattle/cargo-rattle"], ["stack/README.md"], ["stack/test.sh"],
               ["docs/a.md"])

    def setUp(self):
        self.jobs = jobs(workflow_texts()["antt.yml"])

    def test_every_repo_check_of_ci_runs_here(self):
        here = C.steps_for([".github/workflows/antt.yml"], "BASE", "UP")
        self.assertLessEqual(scripts(self.jobs["repo"]) - {"tree_checks.py"}, scripts(words(here)))
        for check in C.tree_checks.CHECKS:  # one only warns, on a pull request and on main
            self.assertEqual(check.name in [s.name for s in here], not check.warns, check.name)
        self.assertIn("repo_tests.py run test_", words(here))

    def test_the_unit_tests_and_planted_bugs_of_ci_are_those_of_here(self):
        # The same modules for the same change, on a runner and here: both ask repo_tests.py, and are compared word by word.
        asked = set()
        for files in self.CHANGES + (["MISTAKES.yaml"], ["stack/controls.py", "stack/json/src/lib.rt"]):
            ci = Ci(files).commands("repo")
            steps = {s.name: (s.cwd, plain(s.cmd)) for s in C.repo_steps("BASE", "UP", files)}
            self.assertIn(steps["unit tests of the repo checks"], ci, files)
            controls = [words for _, words in ci if "ci_controls.py" in " ".join(words)]
            self.assertEqual(len(controls), 1, controls)
            if controls[0][-1] == "none":
                self.assertNotIn("planted CI bugs are caught", steps, files)
            else:
                self.assertEqual(steps["planted CI bugs are caught"], (".", controls[0]), files)
            asked.add(controls[0][-1] == "none")
        self.assertEqual(asked, {True, False})

    def test_ci_runs_what_check_runs(self):
        # What --before-ci leaves out runs in the job it names, for the same change and with the same words;
        # what no required job runs is not left out. Both are read from the two lists themselves.
        jobs_named = set()
        for files in self.CHANGES:
            ci, tree = Ci(files), len(C.before_ci(C.steps_for(files, "BASE", "UP", quick=True))[0])
            here, left = C.before_ci(C.steps_for(files, "BASE", "UP"))
            for step in left:
                self.assertIn((step.cwd, plain(step.cmd)), ci.commands(step.job), f"{files}: {step.name}")
                self.assertIn(step.job, ci.required)
                self.assertNotIn("continue-on-error", ci.jobs[step.job])
                jobs_named.add(step.job)
            for step in here[tree:]:
                for job in ("repo", "antt", "stack", "stack-rattle"):
                    self.assertNotIn((step.cwd, plain(step.cmd)), ci.commands(job), f"{files}: {step.name}")
        self.assertEqual(jobs_named, {"repo", "antt", "stack", "stack-rattle"})

    def test_every_folder_of_python_tests_in_stack_has_a_step(self):
        folders = {p.parent.relative_to(ROOT).as_posix() for p in (ROOT / "stack").glob("*/tests/test_*.py")}
        self.assertTrue(folders)
        for folder in folders:
            self.assertIn((".", ["python3", "-m", "unittest", "discover", "-s", folder]), Ci(["stack/test.sh"]).commands("stack"))

    def test_external_stack_inputs_select_the_same_crates_here_and_in_ci(self):
        for target, crate in EXTERNAL_INPUTS.items():
            with self.subTest(target=target):
                expected = Ci([f"stack/{crate}/src/lib.rt"]).outputs["stack_crates"].split()
                self.assertIn(crate, expected)
                command = ["stack/test.sh", *expected]
                self.assertIn((".", command), Ci([target]).commands("stack-rattle"))
                steps = C.steps_for([target], "BASE", "UP")
                self.assertIn(("stack-rattle", command), [(step.job, plain(step.cmd)) for step in steps])

    def test_another_emitted_ptx_does_not_select_stack(self):
        target = next(path for path, folder in EXTERNAL_INPUTS.items() if folder == "gpu")
        files = [Path(target).with_name("group.ptx").as_posix()]
        ci = Ci(files)
        self.assertEqual(ci.outputs["stack"], "false")
        self.assertEqual(ci.outputs["stack_crates"], "")
        self.assertEqual(ci.commands("stack-rattle"), [])
        self.assertFalse(any(step.job == "stack-rattle" for step in C.steps_for(files, "BASE", "UP")))

    def test_stack_node_tests_run_here_and_in_ci(self):
        command = ["node", "--test", "stack/*/test_*.mjs"]
        # With no file to run, node ends green.
        self.assertTrue(list(ROOT.glob(command[-1])))
        for path in ("stack/ui-live/src/live.js", "stack/ui-live/test_live.mjs"):
            with self.subTest(path=path):
                steps = C.steps_for([path], "BASE", "UP")
                self.assertIn(("stack", command), [(s.job, s.cmd) for s in steps])
                self.assertIn((".", command), Ci([path]).commands("stack"))

    def test_every_command_of_the_build_job_runs_here(self):
        here = words(C.antt_steps([]))
        for cmd in ("cargo build --release -p antt -p antt-core", "antt_std_check.py", "first_proof.py"):
            self.assertIn(cmd, self.jobs["antt"])
            self.assertIn(cmd, here)

    def test_every_stack_test_of_ci_runs_here(self):
        here = words(C.stack_steps(["stack/test.sh"], "BASE"))
        for path in re.findall(r"stack/[\w./-]+", self.jobs["stack"].split("steps:")[1]):
            if not path.endswith("/"):
                self.assertIn(path, here)

    def test_the_browser_tests_of_ci_run_here(self):
        self.assertIn("stack_browser.py $TESTS", self.jobs["stack"])
        files = ["stack/ui-pwa/src/lib.rt"]
        scope = C.stack_scope(files, "BASE")
        for wanted in ("ui-pwa/test.py ui-web/test.py", ""):  # (which ones: test_stack_scope.py)
            with mock.patch.object(C, "stack_scope", return_value={**scope, "stack_browser": wanted}):
                steps = [s.cmd for s in C.stack_steps(files, "BASE") if s.name == "browser tests"]
            self.assertEqual([step[-2:] for step in steps], [wanted.split()] if wanted else [])


class ShellSyntax(unittest.TestCase):
    """check_shell_syntax: each tracked script is read by the shell that its first line names."""

    def said(self, **files):
        """The exit code and the errors for a repository with these files; `__` in a name is a dot."""
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            for file, text in files.items():
                (root / file.replace("__", ".")).write_text(text, encoding="utf-8")
            subprocess.run(["git", "add", "--all"], cwd=root, check=True)
            (root / "untracked").write_text("#!/bin/bash\n)\n", encoding="utf-8")
            with contextlib.redirect_stderr(io.StringIO()) as errors:
                return C.check_shell_syntax(root), errors.getvalue()

    def test_good_scripts_pass_and_other_files_are_not_read(self):
        self.assertEqual(self.said(a__sh="values=(ok)\n", runner="#!/usr/bin/env bash\nvalues=(ok)\n", notes="if (\n"), (0, ""))

    def test_a_broken_script_is_named_with_its_line(self):
        code, errors = self.said(good="#!/bin/sh\ntrue\n", bad__sh="true\nif true; then\n)\n", runner="#!/bin/bash\n)\n")
        self.assertEqual(code, 1)
        self.assertRegex(errors, r"bad\.sh: line 3:")
        self.assertRegex(errors, r"runner: line 2:")
        self.assertNotIn("good", errors)

    def test_every_way_to_name_the_shell_counts(self):
        for first in ("/bin/sh", "/usr/bin/sh", "/usr/bin/bash", " /usr/local/bin/bash -e", "/usr/bin/env -S bash -e", "/usr/bin/env -Sbash"):
            with self.subTest(first):
                code, errors = self.said(runner=f"#!{first}\n)\n")
                self.assertEqual(code, 1)
                self.assertIn("runner: ", errors)
        self.assertEqual(self.said(a__sh="true\n", other="#!/usr/bin/env -S python3 -I\n)\n", fish="#!/usr/bin/fish\n)\n"), (0, ""))

    def test_list_names_the_check_and_runs_nothing(self):
        with mock.patch.object(C, "check_shell_syntax") as check, contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(C.main(["--shell-syntax", "--list"]), 0)
        check.assert_not_called()
        self.assertEqual(out.getvalue(), "shell syntax\n")

    def test_no_script_at_all_fails(self):
        self.assertEqual(self.said(notes="text\n")[0], 1)


class Scope(unittest.TestCase):
    def names(self, *files, **kw):
        return [s.name for s in C.steps_for(list(files), "BASE", "UP", **kw)]

    def test_a_docs_change_runs_only_the_repo_checks(self):
        names = self.names("docs/a.md")
        self.assertEqual(names, [s.name for s in C.repo_steps("BASE", "UP", ["docs/a.md"])])
        self.assertIn("shell syntax", names)
        self.assertNotIn("planted CI bugs are caught", names)
        self.assertIn("planted CI bugs are caught", self.names(".github/scripts/plan.py"))

    def test_antt_and_stack_changes_add_their_own(self):
        self.assertIn("release build", self.names("antt/lib/x.antt"))
        self.assertIn("cargo test -p antt-text", self.names("antt/crates/antt-text/src/lib.rs"))
        self.assertNotIn("release build", self.names("stack/ui/src/lib.rt"))
        self.assertIn("stack crate tests", self.names("stack/ui/src/lib.rt"))

    def test_quick_leaves_the_builds_out(self):
        self.assertNotIn("release build", self.names("antt/lib/x.antt", quick=True))

    def test_the_long_test_programs_are_named_and_not_run(self):
        step = [s for s in C.antt_steps(["antt/crates/antt-elab/src/lib.rs"]) if "antt-elab" in s.name][0]
        self.assertIn("devloop.sh antt-elab", step.missing)


class Report(unittest.TestCase):
    def setUp(self):
        # What these tests say holds on any machine, also on the runner that says to have every tool.
        env = mock.patch.dict(C.os.environ)
        env.start()
        self.addCleanup(env.stop)
        C.os.environ.pop("CHECK_HAS_EVERY_TOOL", None)

    def test_a_step_that_a_runner_of_ci_could_not_start_fails_there(self):
        steps = [C.Step("a", ["a"]), C.Step("b", ["b"], missing="cargo is not installed"),
                 C.Step("c", ["c"], missing="long; run it yourself", left_out=True)]
        said = []
        self.assertEqual(C.report(steps, lambda s: (0, "", 0), said.append, equipped=True), (["b"], ["c"]))
        self.assertTrue(any(line.startswith("FAILED   b: cargo is not installed") for line in said), said)
        self.assertEqual(C.report(steps, lambda s: (0, "", 0), said.append, equipped=False), ([], ["b", "c"]))

    def test_the_workflow_that_installs_the_tools_says_so(self):
        # Being a runner is not enough: an older workflow file runs a newer check.py, and has not the newest tool.
        for env, wanted in (({"CHECK_HAS_EVERY_TOOL": "true"}, (["b"], [])), ({"GITHUB_ACTIONS": "true"}, ([], ["b"]))):
            with mock.patch.dict(C.os.environ, env):
                self.assertEqual(C.report([C.Step("b", ["b"], missing="no b")], say=lambda line: None), wanted)

    def test_only_the_long_tests_are_left_out_by_choice(self):
        # (the names are given, so the test is the same in a tree without antt/)
        with mock.patch.object(C.shutil, "which", lambda name: None), \
                mock.patch.object(C, "antt_crates", lambda files: ["antt-elab", "antt-text"]):
            steps = C.antt_steps([])
        crates = {s.name.split()[-1]: s.left_out for s in steps}
        self.assertIn("antt-text", crates)
        self.assertEqual([crate for crate, left_out in crates.items() if left_out], ["antt-elab"])
        self.assertTrue(all(s.missing for s in steps))

    def test_a_failure_does_not_hide_the_next_one(self):
        steps = [C.Step("a", ["a"]), C.Step("b", ["b"]), C.Step("c", ["c"], missing="no c"), C.Step("d", ["d"])]
        codes = {"a": 1, "b": 0, "d": 1}
        said = []
        got = C.report(steps, lambda s: (codes[s.name], "out", 0), said.append)
        self.assertEqual(got, (["a", "d"], ["c"]))
        self.assertTrue(any("NOT RUN  c" in line for line in said))

    def test_a_failure_is_named_however_much_is_printed_after_it(self):
        rest = [f"line {n}" for n in range(500)]
        for name in ("FAIL: test_x (test_y.Z.test_x)", "ERROR: test_x (test_y.Z.test_x)", "test tests::a ... FAILED",
                     "error[E0308]: mismatched types", "error: could not compile", "FAIL log/src/lib.rt: 'a' -> 'b'",
                     "MISSED  test_check.test_x (tools/check.py): no test failed"):
            said = []
            C.report([C.Step("a", ["a"])], lambda s: (1, "\n".join(["before", name, *rest]), 0), said.append)
            lines = [line.strip() for line in "\n".join(said).splitlines()]
            self.assertIn(name, lines)
            self.assertEqual(lines[2:-1], ["(the last 40 of 502 lines)", *rest[-40:]])

    def test_why_a_planted_bug_failed_is_shown_too(self):
        why = ["FAIL a/src/lib.rs: x -> y", "     errored: wanted only one to fail, got ['one', 'two']", "two said:",
               "thread 'tests::two' (7) panicked at a/src/tests.rs:47:66:", "FAIL a/src/lib.rs: v -> w",
               "     undetected: every test passed"]
        rest = [f"ok   {n}" for n in range(500)]
        self.assertEqual(C.shown("\n".join(why + rest)), [*why, "(the last 40 of 506 lines)", *rest[-40:]])

    def test_a_short_output_is_shown_whole_and_a_long_list_of_failures_is_cut(self):
        self.assertEqual(C.shown("FAIL: a\nb\n"), ["FAIL: a", "b"])
        self.assertEqual(C.shown("\n".join(map(str, range(40)))), [str(n) for n in range(40)])
        many = C.shown("\n".join([f"FAIL: {n}" for n in range(90)] + ["end"] * 40))
        self.assertEqual(many[:32], [*(f"FAIL: {n}" for n in range(30)), "(60 more lines like these)", "(the last 40 of 130 lines)"])
        self.assertEqual(many[32:], ["end"] * 40)

    def run_main(self, codes, *argv, files="docs/a.md", conflict=0, heads=("0123456789ab",), statuses=("",),
                 error=""):
        said, self.ran = [], []
        answers = {"merge-base": "b" * 40, "merge-tree": "t" * 40, "diff": files + "\n", "rev-list": "0"}
        heads, statuses = list(heads), list(statuses)

        def take(values):
            return values.pop(0) if len(values) > 1 else values[0]

        def git(*a, check=True):
            out = take(heads) if a[0] == "rev-parse" else take(statuses) if a[0] == "status" else answers[a[0]]
            return mock.Mock(stdout=out, stderr=error, returncode=conflict if a[0] == "merge-tree" else 0)

        def run(step):
            self.ran.append(step.name)
            return codes, "", 0
        with mock.patch.object(C, "git", git), mock.patch.object(C, "fetch", lambda url, ref: ref), \
                mock.patch.object(C, "run", run), \
                mock.patch("builtins.print", lambda *a, **k: said.append(" ".join(map(str, a)))):
            return C.main(list(argv)), "\n".join(said)

    def test_a_pass_prints_the_line_the_gate_accepts(self):
        code, said = self.run_main(0)
        self.assertEqual(code, 0)
        self.assertEqual(pr_box.named(said), ["0123456789ab"])

    def test_before_ci_runs_no_stack_step(self):
        code, said = self.run_main(0, "--before-ci", files="stack/ui-web/src/lib.rs")
        self.assertEqual((code, pr_box.named(said)), (0, ["0123456789ab"]))
        self.assertIn("`tools/check.py --before-ci` passed at", said)
        self.assertEqual(self.ran, [c.name for c in C.tree_checks.CHECKS if not c.warns and not C.tree_checks.missing(c, "UP")]
                         + ["no key or token in a commit"])
        self.assertRegex(said, "left to the pull request's CI: unit tests of the repo checks, .*stack crate tests, .*cargo rattle")

    def test_before_ci_runs_what_no_job_of_ci_runs(self):
        with mock.patch.object(C.shutil, "which", lambda name: name), mock.patch.object(C.tree_checks, "missing", lambda *_: None):
            self.run_main(0, "--before-ci", files="antt/lib/x.antt\n.github/scripts/plan.py")
        self.assertIn("format of antt", self.ran)
        self.assertIn("no key or token in a commit", self.ran)
        self.assertNotIn("planted CI bugs are caught", self.ran)
        self.assertNotIn("release build", self.ran)

    def test_a_branch_that_conflicts_with_main_gets_no_line(self):
        for argv in ([], ["--before-ci"]):
            code, said = self.run_main(0, *argv, conflict=1)
            self.assertEqual((code, self.ran, pr_box.named(said)), (1, [], []), argv)
            self.assertIn("does not merge cleanly into main", said)

    def test_a_git_that_refuses_the_option_is_not_called_a_conflict(self):
        # What a Git older than 2.38 answers: its usage, and exit status 129.
        usage = "usage: git merge-tree <base-tree> <branch1> <branch2>"
        for argv in ([], ["--before-ci"]):
            code, said = self.run_main(0, *argv, conflict=129, error=usage + "\n")
            self.assertEqual((code, self.ran, pr_box.named(said)), (2, [], []), argv)
            self.assertIn("Git 2.38 or newer", said)
            self.assertIn(usage, said)
            self.assertNotIn("does not merge cleanly", said)

    def test_no_line_after_a_failure_or_a_quick_run(self):
        code, said = self.run_main(1)
        self.assertEqual((code, pr_box.named(said)), (1, []))
        self.assertEqual(pr_box.named(self.run_main(1, "--before-ci")[1]), [])
        self.assertEqual(pr_box.named(self.run_main(0, "--quick")[1]), [])

    def test_a_commit_made_during_the_checks_gets_no_green_line(self):
        # The first rev-parse is before the steps, the second after: a commit landed meanwhile.
        for argv in ([], ["--before-ci"]):
            code, said = self.run_main(0, *argv, heads=("0123456789ab", "fedcba987654"))
            self.assertEqual(code, 1, argv)
            self.assertEqual(pr_box.named(said), [], argv)
            self.assertIn("HEAD moved from 0123456789ab to fedcba987654", said)
            self.assertIn("there is no receipt for it", said)
            code, said = self.run_main(0, *argv)
            self.assertEqual((code, pr_box.named(said)), (0, ["0123456789ab"]), argv)

    def test_a_tree_changed_during_the_checks_gets_no_green_line(self):
        for argv in ([], ["--before-ci"]):
            code, said = self.run_main(0, *argv, statuses=("", " M docs/a.md"))
            self.assertEqual(code, 1, argv)
            self.assertEqual(pr_box.named(said), [], argv)
            self.assertIn("the working tree changed", said)
            self.assertIn("there is no receipt for it", said)
            code, said = self.run_main(0, *argv)
            self.assertEqual((code, pr_box.named(said)), (0, ["0123456789ab"]), argv)

    def test_a_merge_with_main_gets_no_line_if_head_moved_during_the_checks(self):
        branch, ours = "a" * 40, "d" * 40
        with mock.patch.object(C, "merge_of", lambda commit, main_ref: ours if commit == branch else None):
            code, said = self.run_main(0, "--merge-of", branch, heads=("0123456789ab", "fedcba987654"))
        self.assertEqual((code, pr_box.named(said)), (1, []))
        self.assertIn("HEAD moved from 0123456789ab to fedcba987654", said)

    def test_a_merge_with_main_names_the_branch_and_not_the_merge(self):
        branch, ours = "a" * 40, "d" * 40
        for codes, argv, wanted in ((0, [], [branch[:12]]), (0, ["--before-ci"], [branch[:12]]), (1, [], []), (0, ["--quick"], [])):
            with mock.patch.object(C, "merge_of", lambda commit, main_ref: ours if commit == branch else None):
                code, said = self.run_main(codes, *argv, "--merge-of", branch)
            self.assertEqual((code, pr_box.named(said)), (codes, wanted), argv)
            self.assertIn(f" at {branch[:12]}, merged with main at {ours[:12]}", said)
            self.assertNotIn("0123456789ab", said)

    def test_a_commit_that_was_not_merged_with_main_gets_no_line(self):
        for commit in ("a" * 40, ""):
            with mock.patch.object(C, "merge_of", lambda *_: None):
                code, said = self.run_main(0, "--merge-of", commit)
            self.assertEqual((code, self.ran, pr_box.named(said)), (2, [], []))
            self.assertIn("is not the clean merge of", said)


class MergeOf(unittest.TestCase):
    """--merge-of believes nothing it is told: it reads the merge itself."""

    def setUp(self):
        made = tempfile.TemporaryDirectory()
        self.addCleanup(made.cleanup)
        at = mock.patch.object(C, "ROOT", Path(made.name))
        at.start()
        self.addCleanup(at.stop)
        self.git("init", "--quiet", "--initial-branch=main")
        first = self.commit("first")
        self.topic = self.commit("topic", first)
        self.other = self.commit("other", first)
        self.main = self.commit("main", first)

    def git(self, *args):
        who = ["-c", "user.name=test", "-c", "user.email=test@localhost"]
        return subprocess.run(["git", *who, *args], cwd=C.ROOT, check=True, capture_output=True, text=True).stdout.strip()

    def commit(self, name, on=None):
        if on:
            self.git("switch", "--quiet", "--detach", on)
        (C.ROOT / name).write_text(name)
        self.git("add", name)
        self.git("commit", "--quiet", "-m", name)
        return self.git("rev-parse", "HEAD")

    def merge(self, one, two):
        self.git("switch", "--quiet", "--detach", one)
        self.git("merge", "--quiet", "--no-ff", "-m", "merge", two)

    def test_a_clean_merge_names_the_commit_of_main(self):
        for pair in ((self.main, self.topic), (self.topic, self.main)):
            self.merge(*pair)
            self.assertEqual(C.merge_of(self.topic, self.main), self.main)
        # main may have moved on while the run was set up.
        later = self.git("commit-tree", "-p", self.main, "-m", "later", f"{self.main}^{{tree}}")
        self.assertEqual(C.merge_of(self.topic, later), self.main)

    def test_a_commit_that_is_no_parent_is_refused(self):
        self.merge(self.main, self.topic)
        for commit in (self.other, self.topic[:12], "", "HEAD^2"):
            self.assertIsNone(C.merge_of(commit, self.main), commit)
        self.git("switch", "--quiet", "--detach", self.topic)
        self.assertIsNone(C.merge_of(self.topic, self.main))

    def test_a_merge_with_something_else_than_main_is_refused(self):
        self.merge(self.other, self.topic)
        self.assertIsNone(C.merge_of(self.topic, self.main))
        # Landed on main through a merge of its own: in main's history, but never main itself.
        self.git("switch", "--quiet", "--detach", self.main)
        self.git("merge", "--quiet", "--no-ff", "-m", "land", self.other)
        landed = self.git("rev-parse", "HEAD")
        self.merge(self.other, self.topic)
        self.assertIsNone(C.merge_of(self.topic, landed))

    def test_a_merge_that_changes_something_by_itself_is_refused(self):
        self.merge(self.main, self.topic)
        (C.ROOT / "slipped-in").write_text("x")
        self.git("add", "slipped-in")
        self.git("commit", "--quiet", "--amend", "-m", "merge")
        self.assertIsNone(C.merge_of(self.topic, self.main))


if __name__ == "__main__":
    unittest.main()
