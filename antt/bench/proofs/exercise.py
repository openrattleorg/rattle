# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Prepare an isolated AnTT proof-benchmark trial in an empty directory."""

from pathlib import Path
import re

PROJECT_FILE = "antt-project.json"
LIB_FILE = Path("src") / "Lib.antt"
MARKER = b"?answer"

# ASCII reserved words from antt/crates/antt-elab/src/token.rs (never valid identifiers).
_RESERVED_WORDS = frozenset(
    {
        "_",
        "Type",
        "abbrev",
        "as",
        "axiom",
        "coe",
        "com",
        "data",
        "deriving",
        "do",
        "elim",
        "fcoe",
        "hcom",
        "in",
        "infix",
        "infixl",
        "infixr",
        "let",
        "mod",
        "module",
        "mutual",
        "open",
        "package",
        "pub",
        "record",
        "ruleset",
        "tcoe",
        "unfold",
        "unfoldable",
        "unfolding",
        "use",
        "where",
    }
)

_TOKEN_RE = re.compile(
    r"(?P<space> +)"
    r"|(?P<lparen>\()"
    r"|(?P<rparen>\))"
    r"|(?P<comma>,)"
    r"|(?P<proj>\.[01])(?![A-Za-z0-9_'])"
    r"|(?P<name>[A-Za-z_][A-Za-z0-9_']*)"
)


def _split_marker(lib_bytes: bytes) -> tuple[bytes, bytes]:
    lib_bytes.decode("utf-8")
    count = lib_bytes.count(MARKER)
    if count == 0:
        raise ValueError("starter src/Lib.antt is missing the ?answer marker")
    if count > 1:
        raise ValueError("starter src/Lib.antt contains repeated ?answer markers")

    index = lib_bytes.index(MARKER)
    before = lib_bytes[:index]
    after = lib_bytes[index + len(MARKER) :]

    line_start = before.rfind(b"\n") + 1
    line_prefix = before[line_start:]
    if (
        line_prefix.lstrip(b" \t").startswith(b"--")
        or not line_prefix.endswith(b"= ")
        or not line_prefix[:-2].strip()
    ):
        raise ValueError("starter ?answer marker must follow '= ' on a definition line")
    if not after.startswith((b"\n", b"\r\n")):
        raise ValueError("starter ?answer marker must be followed by a newline")

    return before, after


def _validate_term(term: str) -> None:
    if not isinstance(term, str):
        raise ValueError("candidate term must be a string or None")

    depth = 0
    expect_atom = True
    can_project = False
    pos = 0
    end = len(term)

    while pos < end:
        match = _TOKEN_RE.match(term, pos)
        if match is None:
            raise ValueError(f"disallowed syntax in candidate term at offset {pos}: {term[pos]!r}")
        kind = match.lastgroup
        token = match.group()
        pos = match.end()

        if kind == "space":
            can_project = False
        elif kind == "name":
            if token in _RESERVED_WORDS:
                raise ValueError(f"disallowed keyword or wildcard in candidate term: {token!r}")
            expect_atom = False
            can_project = True
        elif kind == "proj":
            if not can_project:
                raise ValueError("projection must immediately follow a name, ')' or projection")
            expect_atom = False
            can_project = True
        elif kind == "lparen":
            depth += 1
            expect_atom = True
            can_project = False
        elif kind == "comma":
            if depth == 0 or expect_atom:
                raise ValueError("unexpected comma in candidate term")
            expect_atom = True
            can_project = False
        elif kind == "rparen":
            if depth == 0 or expect_atom:
                raise ValueError("unexpected ')' in candidate term")
            depth -= 1
            expect_atom = False
            can_project = True

    if depth != 0:
        raise ValueError("unclosed '(' in candidate term")
    if expect_atom:
        raise ValueError("candidate term must not be empty")


def prepare(source: Path, destination: Path, term: str | None) -> None:
    """Copy a trusted starter exercise into an empty directory, optionally filling ?answer."""
    if not source.is_dir():
        raise ValueError(f"source is not an existing directory: {source}")
    project_src = source / PROJECT_FILE
    lib_src = source / LIB_FILE
    if not project_src.is_file():
        raise ValueError(f"source is missing {PROJECT_FILE}: {source}")
    if not lib_src.is_file():
        raise ValueError(f"source is missing {LIB_FILE.as_posix()}: {source}")

    if not destination.is_dir():
        raise ValueError(f"destination is not an existing directory: {destination}")
    if any(destination.iterdir()):
        raise ValueError(f"destination directory is not empty: {destination}")

    project_bytes = project_src.read_bytes()
    lib_bytes = lib_src.read_bytes()
    before, after = _split_marker(lib_bytes)

    if term is None:
        rendered_lib = lib_bytes
    else:
        _validate_term(term)
        rendered_lib = before + term.encode("utf-8") + after

    (destination / PROJECT_FILE).write_bytes(project_bytes)
    lib_dst = destination / LIB_FILE
    lib_dst.parent.mkdir(exist_ok=True)
    lib_dst.write_bytes(rendered_lib)
