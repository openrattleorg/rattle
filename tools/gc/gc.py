#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Run the Actions collector (GC.yaml) from a core maintainer's desktop.

The sweep job in ci-sweep.yml waits in the same queue it is meant to clear,
so any core maintainer's macOS, Linux or Windows desktop runs the same
collector every five minutes. Sweeps are idempotent: many desktops at once
only share the work. Fork contributors cannot cancel runs and need nothing.

    python3 tools/gc/gc.py token       # store the token (asked for, never echoed)
    python3 tools/gc/gc.py once        # one sweep
    python3 tools/gc/gc.py install     # every five minutes: launchd, systemd --user or Task Scheduler
    python3 tools/gc/gc.py uninstall

The token is a fine-grained personal access token with access to
openrattleorg/rattle only, permission "Actions: Read and write", nothing else
(https://github.com/settings/personal-access-tokens/new). The collector is
code any core maintainer can change on main, so it never gets the gh login:
a token that can only cancel runs and delete caches is all it can leak.
Anything but a fine-grained token (github_pat_...) is refused.

Each sweep fetches main's .github/scripts/ci_queue.py and GC.yaml into a
fresh temporary folder and runs it with that token alone: a clean
environment, its own empty gh config folder, and on macOS a sandbox with no
keychain and no reads of credential files.
"""
import getpass
import os
import platform
import shutil
import subprocess
import sys
import tempfile
import urllib.request
from pathlib import Path

REPO = "openrattleorg/rattle"
SERVICE = "openrattle-gc"
LABEL = "org.openrattle.gc"
EVERY_MINUTES = 5
FILES = (".github/scripts/ci_queue.py", "GC.yaml")
SECRET_DIRS = (".ssh", ".config/gh", ".aws", ".wrangler", "Library/Keychains", ".claude", ".codex")
SECRET_FILES = (".git-credentials", ".netrc")


def system():
    return platform.system()


def token_file():
    return Path(os.environ.get("APPDATA", Path.home())) / SERVICE / "token"


def read_token():
    """The stored token, or None. OPENRATTLE_GC_TOKEN wins over the store."""
    if os.environ.get("OPENRATTLE_GC_TOKEN"):
        return os.environ["OPENRATTLE_GC_TOKEN"].strip()
    if system() == "Darwin":
        cmd = ["security", "find-generic-password", "-s", SERVICE, "-w"]
    elif system() == "Linux" and shutil.which("secret-tool"):
        cmd = ["secret-tool", "lookup", "service", SERVICE]
    else:
        path = token_file()
        return path.read_text().strip() if path.exists() else None
    done = subprocess.run(cmd, capture_output=True, text=True)
    return done.stdout.strip() or None if done.returncode == 0 else None


def usable(token):
    """Why the token cannot be used, or None. Only fine-grained tokens pass:
    a classic token or a gh login (ghp_, gho_, ...) reaches every repository
    and org its owner can."""
    if not token:
        return "no token: run `python3 tools/gc/gc.py token` first"
    if not token.startswith("github_pat_"):
        return "refusing a token that is not fine-grained (github_pat_...): it would hand the collector more than this repository's Actions"
    return None


def store_token():
    token = getpass.getpass("Fine-grained token (Actions: read and write on openrattleorg/rattle only): ").strip()
    why = usable(token)
    if why:
        sys.exit(why)
    if system() == "Darwin":
        # -w last with no value makes security ask for it, so it is never on a command line.
        subprocess.run(["security", "delete-generic-password", "-s", SERVICE], capture_output=True)
        print("macOS asks for the token once more, to put it in the keychain.")
        subprocess.run(["security", "add-generic-password", "-s", SERVICE, "-a", getpass.getuser(), "-w"], check=True)
    elif system() == "Linux" and shutil.which("secret-tool"):
        subprocess.run(["secret-tool", "store", "--label", SERVICE, "service", SERVICE], input=token, text=True, check=True)
    else:
        path = token_file()
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(token)
        if system() != "Windows":
            path.chmod(0o600)
    print("stored")


def fetch(token, rel, dest):
    req = urllib.request.Request(
        f"https://api.github.com/repos/{REPO}/contents/{rel}?ref=main",
        headers={"Accept": "application/vnd.github.raw", "Authorization": f"Bearer {token}",
                 "X-GitHub-Api-Version": "2022-11-28"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(resp.read())


def can_push(token):
    import json
    req = urllib.request.Request(f"https://api.github.com/repos/{REPO}",
                                 headers={"Authorization": f"Bearer {token}"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        return bool(json.load(resp).get("permissions", {}).get("push"))


def child_env(token, work):
    """The collector's whole environment: the token and nothing of the user's."""
    env = {
        "GH_TOKEN": token, "GH_REPO": REPO, "DRY_RUN": os.environ.get("DRY_RUN", "false"),
        "GH_CONFIG_DIR": str(work / "gh"), "HOME": str(work), "TMPDIR": str(work),
        "PATH": os.environ.get("PATH", ""), "LANG": "en_US.UTF-8", "GH_PROMPT_DISABLED": "1",
    }
    for key in ("SYSTEMROOT", "COMSPEC", "PATHEXT", "TEMP", "TMP"):  # Windows needs these to start a process
        if key in os.environ:
            env[key] = str(work) if key in ("TEMP", "TMP") else os.environ[key]
    return env


def sandbox_profile(home):
    """macOS sandbox: no keychain, no credential files, no writes outside the temp folder."""
    deny = "".join(f'\n  (subpath "{home}/{d}")' for d in SECRET_DIRS)
    deny += "".join(f'\n  (literal "{home}/{f}")' for f in SECRET_FILES)
    return ('(version 1)\n(allow default)\n'
            '(deny mach-lookup (global-name "com.apple.SecurityServer") (global-name "com.apple.securityd.xpc")'
            ' (global-name "com.apple.security.agent") (global-name "com.apple.security.authhost"))\n'
            f'(deny file-read*{deny})\n'
            f'(deny file-write* (subpath "{home}") (subpath "/Volumes"))\n'
            '(allow file-write* (subpath (param "WORK")))\n')


def command(work):
    cmd = [sys.executable, "-I", "-B", str(work / ".github/scripts/ci_queue.py"), "sweep"]
    if system() == "Darwin":
        home = Path.home().resolve()
        return ["/usr/bin/sandbox-exec", "-D", f"WORK={work}", "-p", sandbox_profile(home), *cmd]
    return cmd


def once():
    token = read_token()
    why = usable(token)
    if why:
        sys.exit(why)
    if not can_push(token):
        print("this token cannot change openrattleorg/rattle's Actions (only core maintainers can); nothing to do")
        return 0
    with tempfile.TemporaryDirectory(prefix="openrattle-gc-") as tmp:
        work = Path(tmp).resolve()
        for rel in FILES:
            fetch(token, rel, work / rel)
        (work / "gh").mkdir()
        return subprocess.run(command(work), env=child_env(token, work), cwd=work).returncode


def schedule_files(script, python):
    """What `install` writes, by system: {path: text}, or a command for Windows."""
    if system() == "Darwin":
        log = Path.home() / "Library/Logs/openrattle-gc.log"
        return {Path.home() / f"Library/LaunchAgents/{LABEL}.plist": f"""<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>{LABEL}</string>
  <key>ProgramArguments</key><array><string>{python}</string><string>{script}</string><string>once</string></array>
  <key>EnvironmentVariables</key><dict><key>PATH</key><string>{os.environ.get("PATH", "/usr/bin:/bin")}</string></dict>
  <key>StartInterval</key><integer>{EVERY_MINUTES * 60}</integer>
  <key>RunAtLoad</key><true/>
  <key>StandardOutPath</key><string>{log}</string>
  <key>StandardErrorPath</key><string>{log}</string>
</dict></plist>
"""}
    if system() == "Linux":
        unit = Path.home() / ".config/systemd/user"
        return {
            unit / "openrattle-gc.service": f"[Unit]\nDescription=Open Rattle Actions collector\n\n[Service]\nType=oneshot\n"
                                            f"Environment=PATH={os.environ.get('PATH', '/usr/bin:/bin')}\n"
                                            f"ExecStart={python} {script} once\n",
            unit / "openrattle-gc.timer": f"[Unit]\nDescription=Open Rattle Actions collector every {EVERY_MINUTES} minutes\n\n"
                                          f"[Timer]\nOnBootSec=1min\nOnUnitActiveSec={EVERY_MINUTES}min\n\n[Install]\nWantedBy=timers.target\n",
        }
    return {}


def windows_task(script, python):
    return ["schtasks", "/Create", "/F", "/SC", "MINUTE", "/MO", str(EVERY_MINUTES), "/TN", "OpenRattleGC",
            "/TR", f'"{python}" "{script}" once']


def install():
    why = usable(read_token())
    if why:
        sys.exit(why)
    script, python = Path(__file__).resolve(), sys.executable
    files = schedule_files(script, python)
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    if system() == "Darwin":
        plist = next(iter(files))
        subprocess.run(["launchctl", "bootout", f"gui/{os.getuid()}/{LABEL}"], capture_output=True)
        subprocess.run(["launchctl", "bootstrap", f"gui/{os.getuid()}", str(plist)], check=True)
    elif system() == "Linux":
        subprocess.run(["systemctl", "--user", "daemon-reload"], check=True)
        subprocess.run(["systemctl", "--user", "enable", "--now", "openrattle-gc.timer"], check=True)
    else:
        subprocess.run(windows_task(script, python), check=True)
    print(f"installed: a sweep every {EVERY_MINUTES} minutes")


def uninstall():
    if system() == "Darwin":
        subprocess.run(["launchctl", "bootout", f"gui/{os.getuid()}/{LABEL}"], capture_output=True)
    elif system() == "Linux":
        subprocess.run(["systemctl", "--user", "disable", "--now", "openrattle-gc.timer"], capture_output=True)
    else:
        subprocess.run(["schtasks", "/Delete", "/F", "/TN", "OpenRattleGC"], capture_output=True)
    for path in schedule_files(Path(__file__).resolve(), sys.executable):
        path.unlink(missing_ok=True)
    print("uninstalled")


def main(argv):
    actions = {"token": store_token, "once": once, "install": install, "uninstall": uninstall}
    if len(argv) != 2 or argv[1] not in actions:
        sys.exit(__doc__)
    return actions[argv[1]]() or 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
