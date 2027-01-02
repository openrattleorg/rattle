#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""No file of ours starts rustc, cargo, rustup, rustfmt or clippy, but for the calls counted in LEFT.

Open Rattle is built with the Rattle compiler, and what that cannot do yet is not done: no other compiler stands in.
This reads the tracked files of the commit, builds nothing, and counts every call: in scripts, workflows, programs, Bazel
files, settings, and the code blocks of a Markdown file. An action that installs a Rust toolchain is a call too, and so is a
Bazel file that loads the Rust rules. "cargo rattle" is our own tool and no call of cargo.

LEFT holds the calls that are still there, file by file, nearly all to build the proof checker. A count that differs is
refused both ways: a call more has to go, and a call less is taken off LEFT, so the list only gets shorter. Not read: antt/, the
proof checker, which is Rust until Rattle builds it, and COMPARES, which only tell what Rust does or what went wrong.

    python3 -B .github/scripts/rustc_uses.py [--left]    --left prints the counts as LEFT has to hold them
"""
import collections
import re
import subprocess
import sys

import subjects

EXEMPT = ("antt/",)
COMPARES = ("MISTAKES.yaml", "FUNCTIONALITY-CHECKLIST.yaml", "NAMING.yaml", "OPTIMIZE.yaml", "reviews/", "rfcs/")
LEFT = {
    ".github/scripts/test_check.py": 2,
    ".github/workflows/antt.yml": 4,
    ".github/workflows/bootstrap.yml": 6,
    ".github/workflows/check-branch.yml": 2,
    ".github/workflows/landing.yml": 3,
    ".github/workflows/last-compiler.yml": 3,
    ".github/workflows/macos-build.yml": 4,
    ".github/workflows/macos.yml": 4,
    ".github/workflows/platforms.yml": 4,
    ".github/workflows/rattle-programs.yml": 6,
    ".github/workflows/slow-kernel.yml": 4,
    ".github/workflows/windows-compiler.yml": 3,
    ".github/workflows/windows-tests.yml": 4,
    "README.md": 1,
    "arm64-model/test/hardware/README.md": 1,
    "rattle/.bazelrc": 1,
    "rattle/MODULE.bazel": 1,
    "rattle/README.md": 1,
    "rattle/bazel/antt.BUILD.bazel": 2,
    "rattle/bazel/antt_src.bzl": 2,
    "rattle/bazel/foreign.bzl": 1,
    "rattle/bootstrap/antt.sh": 2,
    "rattle/bootstrap/image/BUILD.bazel": 1,
    "rattle/bootstrap/image/windows/build.ps1": 2,
    "rattle/bootstrap/linux-arm64/build_rattle_linux.py": 2,
    "rattle/bootstrap/macos/README.md": 1,
    "rattle/bootstrap/macos/build_rattle.py": 1,
    "rattle/bootstrap/notices.sh": 5,
    "rattle/bootstrap/recheck/recheck.sh": 1,
    "rattle/bootstrap/steps.sh": 3,
    "rattle/compiler/antt-facade/BUILD.bazel": 1,
    "rattle/examples/ptx-host/README.md": 10,
    "site/index.html": 1,
    "site/install/index.html": 1,
    "stack/cargo-rattle/tests/test_publish.py": 1,
    "tools/check.py": 4,
    "tools/hooks/pre-push": 2,
}
# A translated page shows the commands of its English page. A call line that is the same, letter for letter, as one of that
# page is its copy and starts nothing new; any other line in a translation is refused like a line anywhere else.
TRANSLATIONS = ((re.compile(r"docs/i18n/README\.[a-z]{2,3}(-[a-z]+)?\.md"), "README.md"),
                (re.compile(r"site/[a-z]{2,3}(-[a-z]+)?/index\.html"), "site/index.html"))
CARGO_COMMANDS = "add|bench|build|check|clippy|doc|fetch|fmt|install|metadata|miri|run|rustc|test|tree|update|vendor"
TOOLS = (r"rustup(?=\s+(?:show|toolchain|target|component|default|update|install|run|override|which|self|set)\b)|rustup-init\b"
         r"|rustfmt(?=\s+(?:-|\S+\.r[st]\b))|clippy-driver\b|cargo-(?:miri|fuzz|nextest|clippy|fmt)\b")
# What installs a toolchain, in any file: an action of others, or the installer's address.
INSTALLS = (r"\b(?:dtolnay|actions-rs|actions-rust-lang|moonrepo/setup-rust|Swatinem/rust-cache)[/@]|\bsh\.rustup\.rs\b"
            r"|@rules_rust//")
# As a word of a shell line, with an argument that a sentence would not have.
SHELL = re.compile(r"(?<![\w./\"'-])(?:rustc(?=\s+(?:-|\"?\$|@))|" + TOOLS + r"|cargo(?=\s+(?:\+\S+\s+)?(?:-|(?:" + CARGO_COMMANDS
                   + r")\b)))|(?<=:-)rustc(?=\})|" + INSTALLS)
# As the program of a list, of a call that takes its arguments, or of a Command; or as a shell line in quotes,
# where a bracket after the command makes it the name of a CI job: "cargo test (Windows)".
QUOTED = re.compile(r"(?:(?:\[|^\s*|\bprogram: |\bCommand::new\(|\bRUSTC[\"'], )[\"']|\([\"'](?=\w+[\"'], *&?[\[\"']))"
                    r"(?:rustc|cargo|rustup|rustfmt)(?=[\"'](?!\]))|(?<=[\"'])(?:rustc(?=\s+-)|cargo(?=\s+(?:-|(?:"
                    + CARGO_COMMANDS + r")\b(?! \())))")
ANY = re.compile(SHELL.pattern + "|" + QUOTED.pattern, re.M)
KINDS = {**dict.fromkeys(("sh", "bash", "ps1", "cmd", "bat", "bzl", "bazel", "bazelrc", "html", "md"), SHELL),
         **dict.fromkeys(("yml", "yaml", "toml", "json"), ANY),
         **dict.fromkeys(("py", "rs", "rt", "js", "mjs", "ts"), QUOTED)}
NAMES = ("BUILD", "WORKSPACE", "Makefile", "Dockerfile", "Containerfile")


def kind(path, text):
    """The pattern for a file, or None for one that starts no program (plain text, data)."""
    name = path.rsplit("/", 1)[-1]
    if name.split(".", 1)[0] in NAMES:
        return SHELL
    if "." in name:
        return KINDS.get(name.rsplit(".", 1)[1])
    first = text.split("\n", 1)[0]
    return None if not first.startswith("#!") else QUOTED if "python" in first else SHELL


def lines(path, text):
    """The lines that can hold a call: all of them, or in Markdown those of a code block."""
    code = not path.endswith(".md")
    for n, line in enumerate(text.splitlines(), 1):
        if path.endswith(".md") and re.match(r"\s*(`{3}|~{3})", line):
            code = not code
        elif code:
            yield n, re.sub(r"(^|\s)(#|//)(\s.*)?$|^\s*(- )?name: .*", "", line)


def calls(path, text):
    """The calls in a file, one entry each."""
    pattern = None if path.startswith(EXEMPT + COMPARES) else kind(path, text)
    return [f"{path}:{n}: {line.strip()[:120]}" for n, line in (lines(path, text) if pattern else ())
            for _ in pattern.finditer(line)]


def git(*args, ok=(0,), said=None):
    done = subprocess.run(["git", "-C", subjects.top("rustc_uses"), *args], capture_output=True, input=said)
    if done.returncode not in ok:
        raise SystemExit(f"rustc_uses: git {args[0]} failed: {done.stderr.decode(errors='replace').strip()[:300]}")
    return done.stdout


def texts(ref, paths):
    """The files of a commit, read by one git for all of them: one each costs seconds in a check that every landing waits for."""
    out = git("cat-file", "--batch", said="".join(f"{ref}:{path}\n" for path in paths).encode())
    at = 0
    for path in paths:
        head = out.index(b"\n", at)
        at = head + 1 + int(out[at:head].split()[-1]) + 1  # "HASH blob SIZE", the bytes, a line end
        yield path, out[head + 1:at - 1].decode("utf-8", "replace")


def tree(ref):
    """The calls of a commit, file by file; only the files that name one of the programs are read."""
    named = git("grep", "-lIzE", "rustc|cargo|rustup|rustfmt|clippy|rules_rust|dtolnay|actions-rs|actions-rust-lang|rust-cache|setup-rust",
                ref, ok=(0, 1)).decode("utf-8", "replace").split("\0")
    # antt/ is written in Rust, so a search that finds no file at all has searched nothing: it is no proof that
    # nothing starts a Rust tool.
    named = subjects.some("rustc_uses", "files of the commit that name a Rust tool, antt/ among them", [name for name in named if name])
    paths = [path for path in (name.partition(":")[2] for name in named) if path and not path.startswith(EXEMPT + COMPARES)]
    return {path: found for path, found in ((path, calls(path, text)) for path, text in texts(ref, paths)) if found}


def copied(path, found):
    """Whether every call of a translated page is a call line of its English page, and no more often than there."""
    for names, source in TRANSLATIONS:
        if names.fullmatch(path):
            here, there = (collections.Counter(call.split(": ", 1)[1] for call in found.get(p, [])) for p in (path, source))
            return not here - there
    return False


def problems(found):
    """What differs from LEFT."""
    out = []
    for path in sorted({*found, *LEFT}):
        if path not in LEFT and copied(path, found):
            continue
        here, left = found.get(path, []), LEFT.get(path, 0)
        if len(here) > left:
            out += [f"{path}: {len(here)} calls and LEFT allows {left}; one more came in:"] * bool(left) + here
        elif len(here) < left:
            out.append(f"{path}: {len(here)} calls left and LEFT says {left}: take the difference off LEFT")
    return out


def main(argv=()):
    found = tree("HEAD")
    if "--left" in argv:
        print("\n".join(f'    "{path}": {len(here)},' for path, here in sorted(found.items())))
        return 0
    wrong = problems(found)
    for line in wrong:
        print(f"rustc_uses: {line}", file=sys.stderr)
    if wrong:
        print("rustc_uses: build it with the Rattle compiler (stack/programs.py, stack/rattle.sh), format it with rattle/tools/format "
              "and check it with rattle lint", file=sys.stderr)
        return 1
    print(f"rustc_uses: ok (nothing new starts a Rust tool; {sum(LEFT.values())} calls in {len(LEFT)} files are left outside antt/)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
