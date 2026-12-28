#!/usr/bin/env python3
"""Check or print CODEOWNERS owners from MAINTAINERS without rewriting its policy.

Bare F: paths are the human map. Rooted or **/ F: paths and the * fallback
mirror the owned selectors. CODEOWNERS supplies the order and ownerless
exceptions. The generator never adds, removes, or reorders a rule.
"""
import argparse
import difflib
import re
import sys
from pathlib import Path

from trusted_base import FORMS, patterns

ROOT = Path(__file__).resolve().parents[2]
OWNER = re.compile(r"@[A-Za-z0-9][A-Za-z0-9-]*(?:/[A-Za-z0-9][A-Za-z0-9_-]*)?")
OWNER_COLUMNS = re.compile(r"([ \t]*\S+[ \t]+)(\S(?:.*?\S)?)([ \t]*)")


def selector(path):
    if path == "*":
        return path
    if not any(form.fullmatch(path) for form in FORMS):
        raise ValueError(f"unsupported selector: {path!r}")
    literal = path[3:] if path.startswith("**/") else path[1:]
    if any(part in ("", ".", "..") for part in literal.removesuffix("/").split("/")):
        raise ValueError(f"unsupported selector: {path!r}")
    if any(ch.isspace() or ch in "\\#!@" for ch in literal):
        raise ValueError(f"unsupported selector: {path!r}")
    return path


def owners(handles):
    if len(set(handles)) != len(handles) or not all(OWNER.fullmatch(h) for h in handles):
        raise ValueError(f"invalid or duplicate owners: {' '.join(handles)!r}")
    return tuple(handles)


def maintained(text):
    """Read unique F: paths and their section's M: handles."""
    entries = {}
    seen = set()
    for block in re.split(r"\r?\n[ \t]*\r?\n", text):
        paths, handles = [], []
        in_fields = False
        for line in block.splitlines():
            if line.startswith(("M:", "R:", "S:", "L:", "F:")):
                in_fields = True
            elif in_fields and line.strip() and not line.lstrip().startswith("#"):
                raise ValueError(f"expected a MAINTAINERS field or a blank separator: {line!r}")
            if line.startswith(("F:", "M:")):
                fields = line[2:].split()
                if len(fields) != 1:
                    raise ValueError(f"expected a single value after {line[:2]}: {line!r}")
                (paths if line.startswith("F:") else handles).append(fields[0])
        handles = owners(handles)
        for path in paths:
            managed = path == "*" or path.startswith(("/", "**/"))
            key = selector(path if managed else "/" + path)
            if key in seen:
                raise ValueError(f"duplicate MAINTAINERS path: {key}")
            seen.add(key)
            if managed:
                if not handles:
                    raise ValueError(f"owned MAINTAINERS selector has no M: {key}")
                entries[key] = handles
    return entries


def render(human_text, enforced_text):
    expected = maintained(human_text)
    rules = {}
    lines = enforced_text.splitlines(keepends=True)
    for index, line in enumerate(lines):
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        path, *handles = stripped.split("#", 1)[0].split()
        path = selector(path)
        if path in rules:
            raise ValueError(f"duplicate CODEOWNERS selector: {path}")
        if not rules and (path != "*" or not handles):
            raise ValueError("CODEOWNERS must start with an owned * fallback")
        rules[path] = (index, owners(handles))

    if not rules:
        raise ValueError("CODEOWNERS has no rules")
    patterns(enforced_text)  # Existing trusted-base ordering and pattern checks.
    # An ownerless entry is explicit policy, not inherited human ownership.
    synchronized = {path for path, (_, handles) in rules.items() if handles}
    missing = sorted(synchronized - expected.keys())
    extra = sorted(expected.keys() - synchronized)
    if missing or extra:
        raise ValueError(
            f"owned selectors differ; only in CODEOWNERS: {', '.join(missing) or '(none)'}; "
            f"only in MAINTAINERS: {', '.join(extra) or '(none)'}"
        )

    for path in synchronized:
        index, current = rules[path]
        desired = expected[path]
        if current == desired:
            continue
        body = lines[index].rstrip("\r\n")
        ending = lines[index][len(body):]
        body, hash_, comment = body.partition("#")
        comment = hash_ + comment
        prefix, _, suffix = OWNER_COLUMNS.fullmatch(body).groups()
        lines[index] = prefix + " ".join(desired) + suffix + comment + ending
    return "".join(lines)


def main(argv=None):
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--check", action="store_true", help="fail if owners do not match")
    cli.add_argument("--maintainers", type=Path, default=ROOT / "MAINTAINERS")
    cli.add_argument("--codeowners", type=Path, default=ROOT / ".github/CODEOWNERS")
    args = cli.parse_args(argv)
    try:
        original = args.codeowners.read_bytes().decode("utf-8")
        generated = render(args.maintainers.read_bytes().decode("utf-8"), original)
    except (OSError, ValueError) as error:
        print(f"codeowners: {error}", file=sys.stderr)
        return 1
    if not args.check:
        sys.stdout.buffer.write(generated.encode("utf-8"))
    elif original != generated:
        sys.stderr.writelines(difflib.unified_diff(
            original.splitlines(keepends=True), generated.splitlines(keepends=True),
            fromfile=str(args.codeowners), tofile="expected from MAINTAINERS",
        ))
        return 1
    else:
        print("codeowners: owned rules match MAINTAINERS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
