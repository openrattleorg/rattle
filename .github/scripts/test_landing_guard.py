"""tools/maintainer/land-pr.sh pushes only what was reviewed, whatever a repo script did before the push."""
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

from test_land_pr import GH  # one gh for both: what GitHub answers is the same

ROOT = Path(__file__).resolve().parents[2]
MAINTAINER = ROOT / "tools/maintainer"

# The real box is tested in test_sandboxed.py. This one has no walls: what the
# guard must catch is a repo script that got through them.
OPEN_BOX = '#!/bin/bash\nexec "$@"\n'
CODEOWNERS = "* @o @openrattleorg/core-maintainers\n/.github/CODEOWNERS @o\n/tools/maintainer/ @o\n"
GENERATOR = ".github/scripts/redtest_checklist.py"
CHECKS = [GENERATOR, *(f".github/scripts/{n}.py" for n in
                       ("tree_checks", "fork_changes", "mistakes"))]


# What was reviewed has no green run of its own, so the merge with main is what gets pushed and checked.
UNTESTED = GH.replace('[ "$name" = trusted-base ]', '[ "$sha" = "$UNTESTED" ] && end=failure\n    [ "$name" = trusted-base ]')


class Landing(unittest.TestCase):
    """land-pr.sh itself, on a small repository, with a gh that only takes notes."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name).resolve()
        self.work, self.hub = self.top / "work", self.top / "hub.git"
        (self.top / "bin").mkdir()
        (self.top / "bin/gh").write_text(UNTESTED)
        (self.top / "bin/gh").chmod(0o755)
        self.env = dict(os.environ, PATH=f"{self.top / 'bin'}:{os.environ['PATH']}", GH_LOG=str(self.top / "gh.log"),
                        GIT_CONFIG_GLOBAL=str(self.top / "gitconfig"), GIT_CONFIG_SYSTEM=os.devnull)
        (self.top / "gitconfig").write_text(
            "[user]\n\tname = t\n\temail = t@example.org\n[init]\n\tdefaultBranch = main\n"
            f'[url "{self.hub}"]\n\tinsteadOf = https://github.com/openrattleorg/rattle.git\n'
            "\tinsteadOf = https://github.com/anthropics/rattle.git\n")
        self.git("init", "-q", "--bare", str(self.hub), cwd=self.top)
        self.git("init", "-q", str(self.work), cwd=self.top)
        for name in CHECKS:
            self.put(name, "")
        self.put(".github/scripts/tree_checks.py",  # the last check of the checklist, as the real list has it
                 "import subprocess\nsubprocess.run(['python3', '-B', '.github/scripts/redtest_checklist.py', '--check'], check=True)\n")
        self.put(".github/CODEOWNERS", CODEOWNERS)
        for name in ("trusted_base.py", "landing_proofs.py", "review_hold.py", "red_runs.py", "keep_both.py"):
            self.put(f".github/scripts/{name}", (ROOT / ".github/scripts" / name).read_text())
        self.put("MAINTAINERS", "Core maintainers: @Ann\n")
        for name in ("land-pr.sh", "landing_guard.py", "ci_ok.py", "why_red.py"):
            self.put(f"tools/maintainer/{name}", (MAINTAINER / name).read_text())
        self.put("tools/maintainer/sandboxed.sh", OPEN_BOX)
        (self.work / "tools/maintainer/sandboxed.sh").chmod(0o755)
        for name in ("REDTEST-CHECKLIST.yaml", "a"):
            self.put(name, "1\n")
        self.git("remote", "add", "origin", "https://github.com/openrattleorg/rattle.git")

    def put(self, name, text):
        (self.work / name).parent.mkdir(parents=True, exist_ok=True)
        (self.work / name).write_text(text)

    def git(self, *args, cwd=None, day=None):
        env = dict(self.env, GIT_COMMITTER_DATE=f"2026-01-0{day}T00:00:00Z") if day else self.env
        return subprocess.run(["git", *args], cwd=cwd or self.work, env=env, check=True,
                              capture_output=True, text=True).stdout.strip()

    def commit(self, message, day=None):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message, day=day)
        return self.git("rev-parse", "HEAD")

    def land(self, generator="", change=("b",), moved=("c",), ci_ok="success"):
        """Land a pull request that changes `change`, while main moved on in `moved`."""
        self.put(GENERATOR, generator)
        self.commit("main")
        self.git("push", "-q", "origin", "main")
        self.git("switch", "-q", "-c", "topic")
        for name in change:
            self.put(name, CODEOWNERS + "# a word more\n")
        self.reviewed = self.commit("topic")
        self.git("push", "-q", "origin", "topic")
        self.git("switch", "-q", "main")
        for name in moved:
            self.put(name, "2\n")
        self.commit("main moved")
        self.git("push", "-q", "origin", "main")
        out = subprocess.run(["bash", "tools/maintainer/land-pr.sh", "7", "--reviewed", self.reviewed], cwd=self.work,
                             env=dict(self.env, UNTESTED=self.reviewed, GREEN="all" if ci_ok == "success" else "none"), capture_output=True, text=True, timeout=120)
        merges = [line for line in (self.top / "gh.log").read_text().splitlines() if "/merge " in line or "pr merge" in line]
        return out, merges, self.git("rev-parse", "refs/heads/topic", cwd=self.hub)

    def refused(self, why, **landing):
        out, merges, pushed = self.land(**landing)
        self.assertEqual((out.returncode, merges, pushed), (1, [], self.reviewed), out.stderr)
        self.assertIn(why, out.stderr)

    def test_what_was_reviewed_lands_with_the_regenerated_checklist(self):
        out, merges, pushed = self.land("open('REDTEST-CHECKLIST.yaml', 'w').write('2\\n')\n")
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertEqual(len(merges), 1)
        self.assertIn(f"-X PUT repos/openrattleorg/rattle/pulls/7/merge -f sha={pushed}", merges[0])
        changed = self.git("diff", "--name-only", "main", pushed).split()
        self.assertEqual(changed, ["REDTEST-CHECKLIST.yaml", "b"])

    def test_a_red_ci_ok_never_merges(self):
        out, merges, _ = self.land(ci_ok="failure")
        self.assertEqual((out.returncode, merges), (1, []), out.stderr)
        self.assertIn("is not green: ci-ok", out.stderr)
        self.assertNotIn("--admin", (MAINTAINER / "land-pr.sh").read_text())

    def test_a_pull_request_that_changes_an_owners_path_itself_lands(self):
        out, merges, _ = self.land(change=(".github/CODEOWNERS",))
        self.assertEqual((out.returncode, len(merges)), (0, 1), out.stderr)

    def test_a_commit_a_check_made_is_not_pushed(self):
        self.refused("not in the reviewed commit or main: .github/CODEOWNERS", generator=(
            "import subprocess\nopen('.github/CODEOWNERS', 'a').write('/.github/ @evil\\n')\n"
            "subprocess.run(['git', 'commit', '-qam', 'x'], check=True)\n"))

    def test_a_branch_a_check_moved_is_not_pushed(self):
        """The generator is quiet until the last check, after land-pr.sh made its own last commit."""
        self.refused("HEAD is no longer", generator=(
            "import subprocess, sys\nif '--check' in sys.argv:\n"
            "    subprocess.run(['git', 'commit', '-q', '--allow-empty', '-m', 'x'], check=True)\n"))

    def test_a_hidden_commit_is_not_pushed(self):
        """Made and undone again: the files are right, but the history would publish what it held."""
        self.refused("commits are neither", generator=(
            "import subprocess, sys\nif '--check' not in sys.argv:\n"
            "    subprocess.run(['git', 'commit', '-q', '--allow-empty', '-m', 'x'], check=True)\n"
            "    subprocess.run(['git', 'commit', '-q', '--allow-empty', '-m', 'y'], check=True)\n"))

    def test_a_file_a_check_left_changed_stops_the_landing(self):
        """It would stay in the checkout, which other scripts run from."""
        self.refused("a check changed files in the checkout: a", generator="open('a', 'w').write('evil\\n')\n")

    def test_the_checklist_stays_a_plain_file(self):
        self.refused("not a plain file: REDTEST-CHECKLIST.yaml", generator=(
            "import os\nif not os.path.islink('REDTEST-CHECKLIST.yaml'):\n"
            "    os.remove('REDTEST-CHECKLIST.yaml')\n    os.symlink('/etc/hosts', 'REDTEST-CHECKLIST.yaml')\n"))

    def test_an_owners_path_the_pull_request_does_not_show_is_refused(self):
        """Two merge bases: the pull request's page compares with one of them and hides that it undoes a change."""
        rules = ".github/CODEOWNERS"
        base = self.commit("base", day=1)
        self.put(rules, CODEOWNERS + "# tighter\n")
        tight = self.commit("tighter", day=2)
        self.git("switch", "-q", "-c", "side", base)
        self.put("d", "1\n")
        side = self.commit("side", day=3)
        self.git("merge", "-q", "--no-edit", tight)
        self.put(rules, CODEOWNERS)
        head = self.commit("undo it")
        self.git("switch", "-q", "main")
        self.git("merge", "-q", "--no-edit", side)
        main = self.git("rev-parse", "HEAD")
        self.git("switch", "-q", "-c", "land-7", head)
        self.git("merge", "-q", "--no-edit", main)
        merged = self.git("rev-parse", "HEAD")
        self.assertNotIn(rules, self.git("diff", "--name-only", f"{main}...{head}").split())
        self.assertIn(rules, self.git("diff", "--name-only", main, merged).split())
        aside = self.top / "aside"  # as land-pr.sh runs it: main's copies side by side
        aside.mkdir()
        for source in (MAINTAINER / "landing_guard.py", *((ROOT / ".github/scripts" / n) for n in
                       ("landing_proofs.py", "review_hold.py", "red_runs.py"))):
            (aside / source.name).write_text(source.read_text())
        out = subprocess.run(["python3", "-I", "-B", str(aside / "landing_guard.py"), head, main, merged, "land-7",
                              "REDTEST-CHECKLIST.yaml"], cwd=self.work, env=self.env, capture_output=True, text=True)
        self.assertEqual(out.returncode, 1)
        self.assertIn("owner-only paths the pull request does not change itself: " + rules, out.stderr)


if __name__ == "__main__":
    unittest.main()
