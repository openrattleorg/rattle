"""A finished branch is checked on a runner, by the same command, and a stall is told within two hours."""
import os
import re
import subprocess
import tempfile
import textwrap
import unittest
from pathlib import Path

import ci_slots

ROOT = Path(__file__).resolve().parents[2]
FLOW = (ROOT / ".github/workflows/check-branch.yml").read_text(encoding="utf-8")
CODE = "\n".join(line for line in FLOW.splitlines() if not line.lstrip().startswith("#"))


def step(name):
    """The shell text of one step, as the runner gets it."""
    text = CODE.split(f"      - name: {name}\n", 1)[1].split("\n      - ", 1)[0]
    return textwrap.dedent(text.split("        run: |\n", 1)[1])


def bash(text, cwd, **env):
    """Run a step as the runner does; returns (exit code, all it printed)."""
    done = subprocess.run(["bash", "-e", "-c", text], cwd=cwd, env={**os.environ, **env}, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True)
    return done.returncode, done.stdout


class CheckBranch(unittest.TestCase):
    def test_a_branch_gets_the_whole_check_on_a_runner(self):
        self.assertEqual(set(ci_slots.events(FLOW)), {"workflow_dispatch"})
        self.assertRegex(CODE, r"python3 -u -B tools/check\.py \"\$\{options\[@\]\}\" 2>&1 \| tee")
        self.assertNotIn("--quick", CODE)
        # Without it the step passes whatever the check answered: tee is the last command.
        self.assertIn("set -o pipefail", CODE)

    def test_a_branch_check_ends_within_its_time_unless_the_whole_is_asked_for(self):
        asked = CODE.split("      check:\n", 1)[1].split("\npermissions:", 1)[0]
        self.assertRegex(asked, r"(?m)^ +default: before-ci$")

    def test_the_compiler_is_fetched_before_the_branch_is_there(self):
        # The one step with the token runs main's own script; check.py finds the compiler in STACK_RATTLE.
        fetch = step("The Rattle compiler that builds stack/")
        self.assertIn('rattle_compiler.py fetch "$RUNNER_TEMP/rattle"', fetch)
        self.assertIn('STACK_RATTLE=$RUNNER_TEMP/rattle/package" >> "$GITHUB_ENV"', fetch)
        self.assertLess(CODE.index("rattle_compiler.py fetch"), CODE.index("Merge the branch into main"))
        self.assertEqual(CODE.count("github.token"), 1)

    def test_the_runner_has_the_tools_that_the_repo_checks_need(self):
        # tools/check.py fails a step that a runner can't start. The repo job of antt.yml gets the same file.
        def whole(text):
            return text.split("      - name: Get actionlint\n", 1)[1].split("\n      - ", 1)[0]
        repo = (ROOT / ".github/workflows/antt.yml").read_text(encoding="utf-8")
        self.assertIn("      - name: Get actionlint\n", CODE)
        self.assertIn('          CHECK_HAS_EVERY_TOOL: "true"', CODE.split("      - name: The check\n", 1)[1].split("        run: |\n", 1)[0])
        self.assertEqual(whole(CODE), whole(repo))
        self.assertIn('echo "$SHA256  $f" | sha256sum -c -', step("Get actionlint"))
        self.assertLess(CODE.index("Get actionlint"), CODE.index("Merge the branch into main"))

    def test_the_branch_gets_no_right_and_no_secret(self):
        self.assertEqual(re.findall(r"^permissions:\n((?:  .*\n)+)", CODE, re.M), ["  contents: read\n  actions: read   # the Rattle compiler is an artifact of bootstrap.yml\n"])
        self.assertIn("persist-credentials: false", CODE)
        self.assertNotIn("secrets.", CODE)

    def test_no_input_is_a_part_of_a_shell_text(self):
        for name in ("Merge the branch into main", "The check"):
            self.assertNotIn("$" + "{{", step(name))

    def test_one_checked_branch_does_not_cancel_another(self):
        # Started on main for every branch, the ref alone would be the same for all of them.
        for line in ("run-name:", "  group:"):
            self.assertRegex(CODE, rf"(?m)^{line}.*inputs\.branch && .*inputs\.branch.* \|\| github\.ref")
        self.assertRegex(CODE, r"(?m)^run-name:.*inputs\.commit")

    def test_the_check_gets_the_options_that_were_asked_for(self):
        with tempfile.TemporaryDirectory() as at:
            (Path(at) / "tools").mkdir()
            (Path(at) / "tools/check.py").write_text("import sys\nprint(sys.argv[1:])\nsys.exit(len(sys.argv) == 2)\n")
            for check, commit, wanted in (("whole", "", []), ("whole", "abc", ["--merge-of", "abc"]),
                                          ("before-ci", "abc", ["--before-ci", "--merge-of", "abc"])):
                self.assertEqual(bash(step("The check"), at, CHECK=check, COMMIT=commit), (0, f"{wanted}\n"))
            # The answer of the check is the answer of the step.
            self.assertEqual(bash(step("The check"), at, CHECK="before-ci", COMMIT="")[0], 1)

    def test_a_stall_is_told_within_two_hours(self):
        limits, _ = ci_slots.load_budget(ci_slots.BUDGET.read_text(encoding="utf-8"))
        self.assertLessEqual(limits["stall_hours"], 2)

    def test_the_rules_for_maintainers_say_where_to_check(self):
        self.assertIn("check-branch.yml", (ROOT / "AGENTS.md").read_text(encoding="utf-8"))


class Merge(unittest.TestCase):
    """The step that merges a branch into main, run in a repository made for the test."""

    def setUp(self):
        made = tempfile.TemporaryDirectory()
        self.addCleanup(made.cleanup)
        self.at = made.name
        self.git("init", "--quiet", "--initial-branch=start")
        self.commit("a", "one\n")
        self.commit("only-in-main", "x\n", "refs/remotes/origin/main")
        self.commit("only-in-branch", "y\n", "refs/remotes/origin/some/topic")
        self.commit("only-in-main", "z\n", "refs/remotes/origin/conflict")

    def git(self, *args):
        who = ["-c", "user.name=test", "-c", "user.email=test@localhost"]
        return subprocess.run(["git", *who, *args], cwd=self.at, check=True, capture_output=True, text=True).stdout.strip()

    def commit(self, name, text, ref=None):
        """A commit on top of the first one; with ref, only that ref keeps it."""
        (Path(self.at) / name).write_text(text)
        self.git("add", name)
        self.git("commit", "--quiet", "-m", name)
        if ref:
            self.git("update-ref", ref, "HEAD")
            self.git("reset", "--quiet", "--hard", "HEAD~")

    def merge(self, branch, commit=None):
        commit = self.git("rev-parse", f"origin/{branch}") if commit is None else commit
        return bash(step("Merge the branch into main"), self.at, BRANCH=branch, COMMIT=commit)

    def test_the_branch_is_merged_into_main(self):
        self.assertEqual(self.merge("some/topic")[0], 0)
        self.assertEqual(self.git("rev-parse", "HEAD^1", "HEAD^2"), self.git("rev-parse", "origin/main", "origin/some/topic"))
        self.assertEqual(self.git("ls-files").split(), ["a", "only-in-branch", "only-in-main"])

    def test_a_conflict_is_red_and_says_so(self):
        code, said = self.merge("conflict")
        self.assertEqual(code, 1)
        self.assertIn("::error::The branch does not merge cleanly into main", said)

    def test_only_the_named_head_of_a_branch_is_checked(self):
        # The run is named after the commit that was asked for, so it may check no other one.
        for commit in ("", self.git("rev-parse", "start"), self.git("rev-parse", "--short", "origin/some/topic")):
            code, said = self.merge("some/topic", commit)
            self.assertEqual((code, "::error::The head of the branch is" in said), (1, True), commit)

    def test_a_branch_that_does_not_exist_is_refused(self):
        for branch in ("", "nothing", "some/topic~1", "$(touch made)"):
            code, said = self.merge(branch, self.git("rev-parse", "start"))
            self.assertEqual((code, "::error::This repository has no branch" in said), (1, True), branch)
        self.assertFalse((Path(self.at) / "made").exists())


if __name__ == "__main__":
    unittest.main()
