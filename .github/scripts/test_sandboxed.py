#!/usr/bin/env python3
"""The owner's machine runs repo code only inside tools/maintainer/sandboxed.sh.

The scripts in tools/maintainer/ and the git hooks run with the owner's login at
hand, on code a core maintainer may have merged (workflows, CI scripts, build
files). Each call of that code must go through the sandbox, which takes away the
network, the keychain and the git folder, so a merged change cannot use the
login to take the org over. The one other way is a script that is itself
owner-only in CODEOWNERS, run with `python3 -I` so no file beside it can stand
in for a standard module.
"""
import ast
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import trusted_base as T

ROOT = Path(__file__).resolve().parents[2]
BOX = ROOT / "tools/maintainer/sandboxed.sh"
# Every script that runs with the owner's login, new ones included.
RUNNERS = sorted(p.relative_to(ROOT).as_posix() for p in
                 [*(ROOT / "tools/maintainer").glob("*.sh"), *(ROOT / "tools/hooks").iterdir()])
# The folders a runner names by a variable.
FOLDERS = (("$top/", ""), ("$build/run/", ""))
CALL = re.compile(r'(?P<box>"?\$sb"? )?(?:python3(?P<flags>(?: -\w+)*) (?P<py>"[^"]+"|[^\s;)]+)|(?P<cargo>cargo) (?:fmt|test|build|run)\b)')
SHELL = re.compile(r'(?:^|&& |\|\| |; |\(|then |do )(?P<box>"?\$sb"? )?(?P<sh>"[^"]+\.sh"|[^\s"=;]+\.sh)(?=[\s;)]|$)')


def calls(text, runner="tools/maintainer/x.sh"):
    """(line, boxed, flags, the repo path it runs or None) for every call of repo code."""
    found = []
    for n, line in enumerate(text.splitlines(), 1):
        # Advice printed to the user (echo "... run cargo fmt ...") is not a call.
        code = re.sub(r'echo "[^"]*"', "echo", line.split(" #", 1)[0]).strip()
        if code.startswith("#"):
            continue
        for m in [*CALL.finditer(code), *SHELL.finditer(code)]:
            got = m.groupdict()
            path = (got.get("py") or got.get("sh") or "").strip('"')
            if path == "-":  # a program written in the runner itself
                continue
            for name, folder in (*FOLDERS, ("$here/", runner.rpartition("/")[0] + "/")):
                path = path.replace(name, folder, 1) if path.startswith(name) else path
            if path.startswith("$aside/"):  # land-pr.sh's copies of main's own files
                name = path[len("$aside/"):]
                path = next((f + name for f in ("tools/maintainer/", ".github/scripts/") if (ROOT / f / name).is_file()), path)
            found.append((n, bool(got["box"]), (got.get("flags") or "").split(), path or None))
    return found


def owners(path):
    return bool(path) and bool(T.owner_only([path]))


def unboxed(text, runner="tools/maintainer/x.sh"):
    return [n for n, boxed, flags, path in calls(text, runner)
            if not boxed and not (owners(path) and (path.endswith(".sh") or "-I" in flags))]


def with_the_login():
    """The runners, and every owner-only shell script they start outside the box."""
    todo, seen = list(RUNNERS), []
    while todo:
        rel = todo.pop(0)
        if rel in seen:
            continue
        seen.append(rel)
        todo += [path for _, boxed, _, path in calls((ROOT / rel).read_text(), rel)
                 if not boxed and path and path.endswith(".sh")]
    return seen


class Sandboxed(unittest.TestCase):
    def test_every_call_of_repo_code_runs_boxed(self):
        runners = with_the_login()
        for rel in ("tools/maintainer/land-pr.sh", "tools/maintainer/deploy-site.sh", "tools/hooks/pre-push",
                    ".github/scripts/build_site.sh"):
            self.assertIn(rel, runners)
        for rel in runners:
            with self.subTest(rel):
                self.assertEqual(unboxed((ROOT / rel).read_text(), rel), [], rel)

    def test_an_unboxed_call_is_caught(self):
        for bad in ("python3 -B .github/scripts/md_links.py", "(cd antt && cargo fmt --all --check)",
                    '"$top/tools/no-core-in-checkout.sh" || fail=1', ".github/scripts/new_build.sh out",
                    "python3 -I -B .github/scripts/md_links.py", "python3 -B -m unittest test_a",
                    'python3 -B "$here/fork_table.py" page', "[ -f a ] && antt/devloop.sh"):
            self.assertEqual(unboxed("x\n" + bad + "\n", ".github/scripts/build_site.sh"), [2], bad)
        for good in ('$sb x || { echo "run python3 -B .github/scripts/a.py" >&2; }', "$sb cargo fmt --all",
                     '"$sb" python3 -B .github/scripts/md_links.py', "python3 -B - <<'PY'",
                     'python3 -I -B "$here/fork_table.py" page', "# run .github/scripts/new_build.sh"):
            self.assertEqual(unboxed(good + "\n", ".github/scripts/build_site.sh"), [], good)

    def test_a_script_run_with_the_login_needs_no_other_file(self):
        """python3 -I does not look beside the script: what is imported from there is owner-only too, and the script
        adds that folder behind the standard library."""
        local = {p.stem: p.relative_to(ROOT).as_posix() for f in ("tools/maintainer", ".github/scripts") for p in (ROOT / f).glob("*.py")}
        seen = set()
        for rel in with_the_login():
            for _, boxed, _, path in calls((ROOT / rel).read_text(), rel):
                if not boxed and path and path.endswith(".py"):
                    seen.add(path)
                    for node in ast.walk(ast.parse((ROOT / path).read_text())):
                        names = [a.name for a in node.names] if isinstance(node, ast.Import) else \
                            [node.module] if isinstance(node, ast.ImportFrom) else []
                        for name in names:
                            top = name.split(".")[0]
                            if top not in sys.stdlib_module_names:
                                self.assertTrue(owners(local[top]), f"{path} imports {top}")
                                self.assertIn("sys.path", (ROOT / path).read_text(), path)
        self.assertIn(".github/scripts/fork_table.py", seen)
        self.assertIn("tools/maintainer/landing_guard.py", seen)

    def test_the_deploy_starts_wrangler_outside_the_checkout(self):
        """wrangler reads .env and functions/ where it starts; an .env can name another server for the login."""
        text = (ROOT / "tools/maintainer/deploy-site.sh").read_text()
        self.assertIn('(cd "$build/empty" && "${WRANGLER:-wrangler}" pages deploy', text)
        self.assertEqual(text.count("pages deploy"), 1)

    def test_the_sandbox_takes_the_network_and_the_keychain(self):
        text = BOX.read_text()
        for must in ("(deny network-outbound)", "SecurityServer", "Keychains", ".config/gh", "env -i",
                     "(deny file-write*)", '(subpath (param "GITDIR"))', "(deny appleevent-send)", "(deny lsopen)"):
            self.assertIn(must, text)


def box_works():
    """sandbox-exec is on macOS only, and does not start inside another sandbox (the pre-push hook's)."""
    return sys.platform == "darwin" and subprocess.run(
        ["/usr/bin/sandbox-exec", "-p", "(version 1)(allow default)", "/usr/bin/true"], capture_output=True).returncode == 0


@unittest.skipUnless(box_works(), "needs macOS, outside another sandbox")
class TheBox(unittest.TestCase):
    """The box itself, on a small repository."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name).resolve() / "repo"
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        for name in ("tools/maintainer/x.sh", "tools/hooks/pre-commit", "a"):
            (self.top / name).parent.mkdir(parents=True, exist_ok=True)
            (self.top / name).write_text("1\n")
        subprocess.run("git init -q -b main . && git add -A && git -c user.name=t -c user.email=t@t commit -qm x",
                       shell=True, cwd=self.top, env=self.env, check=True)

    def box(self, command, **env):
        return subprocess.run(["bash", str(BOX), "sh", "-c", command], cwd=self.top, env=dict(self.env, **env),
                              capture_output=True, text=True, timeout=60)

    def test_the_git_folder_and_the_owners_tools_cannot_be_written(self):
        for command in ("echo x > .git/refs/heads/evil", "echo x > .git/HEAD", "echo x > .git/config",
                        "echo x > .git/hooks/post-merge", "git commit -q --allow-empty -m x", "git update-ref refs/heads/evil HEAD",
                        "git hash-object -w a", "mv .git moved", "ln .git/config link", "echo x > tools/maintainer/x.sh",
                        "ln tools/maintainer/x.sh link", "mv tools moved", "mv tools/hooks moved",
                        f"mv '{self.top}' \"$TMPDIR/moved\"", f"echo x > '{self.top.parent}/beside'"):
            with self.subTest(command):
                out = self.box("git() { command git -c user.name=t -c user.email=t@t \"$@\"; }\n" + command)
                self.assertNotEqual(out.returncode, 0, command)
                self.assertIn("not permitted", out.stderr.lower() + out.stdout.lower())

    def test_a_check_can_still_do_its_work(self):
        out = self.box('echo 2 > a && echo 3 > new && echo 4 > tools/new && echo 5 > "$TMPDIR/t" && git status --short')
        self.assertEqual((out.returncode, sorted(out.stdout.split())), (0, sorted("M a ?? new ?? tools/new".split())), out.stderr)
        self.assertEqual(self.box("exit 7").returncode, 7)

    def test_it_gets_no_secret_and_no_way_out(self):
        self.assertEqual(self.box("env", GH_TOKEN="secret").stdout.count("secret"), 0)
        self.assertNotEqual(self.box("curl -sm5 https://api.github.com/zen").returncode, 0)
        self.assertNotEqual(self.box("open -g -a NoSuchApp || osascript -e 'tell application \"Finder\" to get name of startup disk'").returncode, 0)

    def test_a_partial_commit_is_checked_in_its_own_index(self):
        """`git commit PATH` hands the hook an index of its own; a check that reads the other one misses the file."""
        out = self.box("echo $GIT_INDEX_FILE", GIT_INDEX_FILE=".git/next-index.lock")
        self.assertEqual(out.stdout.strip(), ".git/next-index.lock")

    def test_its_temp_folder_is_its_own(self):
        folder = self.box("echo $TMPDIR").stdout.strip()
        self.assertNotEqual(Path(folder), Path(os.environ.get("TMPDIR", "/tmp")).resolve())
        self.assertFalse(Path(folder).exists())


if __name__ == "__main__":
    unittest.main()
