# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests for crate_site.py: the site built from the vectors' valid index, byte for byte the same twice, and a page
that strangers write into, which none of them can turn into markup.

Structure. Each `scenario_*` function builds sites with a module `S` (the real crate_site, or a copy of its source
with one planted bug) and returns a list of problems. `TestSite` asserts that the list is empty for the real module.
`TestPlantedBugs` makes each of the bugs of `PLANTED` below, one at a time, in a copy of the source (or of search.js),
and asserts that the named scenario then reports a problem: a test that cannot fail checks nothing. The number of a bug
is its place in `PLANTED`, which has no gaps, and the test is `test_bNUMBER_NAME`.

What the scenarios hold, by the kind of fault they stand for:
  text from strangers     every field an author controls is escaped, direction characters are gone, a link is `https://`
                          with a rel, a name cannot leave the output folder, a file and a folder never share a name
                          (hostile, schemes, traversal, collisions, markdown, files)
  what the pages say      the order of packages and versions, the yanks and their reasons, `requires` and what the Bazel
                          rules do about it, the proofs a package leaves open and whose word they are, the lists that grow
                          to 30 versions or 25 names (order, yanks, words, lists, archives)
  where it is served      every address is relative, the same bytes are right under a path and at a root, the 404 page
                          works at any depth, the policy is in the page and in `_headers` and the two agree (links,
                          not_found, files)
  the command             `cargo rattle add URL`, never an address with a character that a shell reads (command)
  the archives            read only if the bytes are the record's, and an exit status that says when one was wrong (archives)
  the script              `search.js` runs in node against a fake page: filter, order, no match, `?q=`, the copy button
                          (search, copy, script). They are skipped, with their planted bugs, where there is no node.
  slow input              each hostile readme has a time of its own (markdown), and 10,000 packages are built (TestScale)

Where the site is served from. `scenario_links` builds one site with no option, serves it with `http.server` (as GitHub
Pages does: a folder's index.html, and `404.html` with status 404 for a missing path at any depth) from the root and
from `/sub/crates-index/`, in both layouts of the index, and follows every link, script, style sheet, image, form and
fetch address of every page.

The numbers for 10,000 packages are in `TestScale`.
"""
import contextlib
import hashlib
import html as html_lib
import io
import json
import os
import re
import sys
import tempfile
import time
import types
import unittest
import zipfile
from pathlib import Path

import crate_index as B
import crate_site as SITE
from test_crate_site_markup import BIDI, Scan, check_headers_file, check_markup, html_files, policy_of, scan

HERE = Path(__file__).resolve().parent
VECTORS = HERE / "crate_index_vectors"
SOURCE = (HERE / "crate_site.py").read_text(encoding="utf-8")
MAIN_HEADERS = HERE.parent.parent / "site" / "_headers"


def read_tree(folder):
    found = {}
    for here, _, names in os.walk(folder):
        for name in names:
            path = Path(here) / name
            found[path.relative_to(folder).as_posix()] = path.read_bytes()
    return found


VALID = read_tree(VECTORS / "valid")
READMEMAX = 2.0  # seconds that one hostile readme may take; the slow pattern that is planted takes several times that


_KEEP = []  # folders of mutant assets, kept until the process ends


def load_mutant(*edits, js=()):
    """A copy of crate_site.py with each (old, new) applied once, and, with `js`, a copy of the site's assets in which
    each (old, new) is applied once to search.js. `old` has to occur exactly once."""
    text = SOURCE
    for old, new in edits:
        assert text.count(old) == 1, "the planted bug does not fit the source: %r" % old[:60]
        text = text.replace(old, new)
    module = types.ModuleType("crate_site_mutant")
    module.__file__ = str(HERE / "crate_site.py")
    exec(compile(text, "crate_site_mutant", "exec"), module.__dict__)
    if js:
        import shutil
        folder = tempfile.TemporaryDirectory()
        _KEEP.append(folder)
        assets = Path(folder.name) / "crate_site"
        shutil.copytree(HERE / "crate_site", assets)
        code = (assets / "search.js").read_text(encoding="utf-8")
        for old, new in js:
            assert code.count(old) == 1, "the planted bug does not fit search.js: %r" % old[:60]
            code = code.replace(old, new)
        (assets / "search.js").write_text(code, encoding="utf-8", newline="\n")
        module.ASSETS = str(assets)
    return module


# ---------------------------------------------------------------------------------------------------------------------
# Building sites.

SHA = "ab" * 32


def record(vers, **fields):
    rec = {"t": "version", "vers": vers, "url": "https://github.com/someone/pkg/releases/download/v%s/pkg-%s.zip" % (vers, vers),
           "sha256": SHA, "size": 1000, "crates": ["pkg"], "requires": {}, "license": "MIT"}
    rec.update(fields)
    return rec


class FakeState:
    """What `parse_file` returns, made by hand, so that a test can put in what the validator would refuse."""

    def __init__(self, owners, versions, yanks=()):
        self.owners = owners
        self.versions = {r["vers"]: r for r in versions}
        self.records = [{"t": "owners", "github": owners}] + list(versions) + [{"t": "yank", "vers": v, "reason": r} for v, r in yanks]
        self.yanked = {v for v, _ in yanks}


def fake(name, versions, yanks=(), login="someone"):
    return SITE_PACKAGE(name, FakeState([{"id": 1, "login": login}], versions, yanks))


SITE_PACKAGE = SITE.Package  # replaced by the module under test in `with_module`


@contextlib.contextmanager
def with_module(module):
    global SITE_PACKAGE
    old = SITE_PACKAGE
    SITE_PACKAGE = module.Package
    try:
        yield
    finally:
        SITE_PACKAGE = old


def build_packages(S, packages, packages_dir=None):
    """Build a site from Package objects. Returns (folder object, counts, log lines). The caller closes the folder."""
    folder = tempfile.TemporaryDirectory()
    log = []
    counts = S.write_site(B.MemTree({}), packages, os.path.join(folder.name, "out"), packages_dir, log.append)
    return folder, counts, log


def build_tree(S, files, packages_dir=None):
    folder = tempfile.TemporaryDirectory()
    out = os.path.join(folder.name, "out")
    log = []
    counts = S.build(B.MemTree(files), out, packages_dir, log.append)
    return folder, out, counts, log


def zip_of(name, vers, files, *, compression=zipfile.ZIP_STORED, prefix=None):
    """A package archive as `cargo rattle pack` makes it: every entry below NAME-VERSION/. `files` is {path: text or bytes}."""
    prefix = prefix or "%s-%s" % (name, vers)
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", compression) as z:
        for path, content in files.items():
            info = zipfile.ZipInfo("%s/%s" % (prefix, path), (2026, 1, 1, 0, 0, 0))
            info.external_attr = 0o100644 << 16
            info.compress_type = compression
            z.writestr(info, content.encode("utf-8") if isinstance(content, str) else content)
    return buffer.getvalue()


def archive_files(manifest, readme):
    files = {"Rattle.json": json.dumps(manifest)}
    if readme is not None:
        files["README.md"] = readme
    return files


def record_of(manifest, data, *, license="MIT", description=None, repository=None):
    """The `version` record that the index builder makes from a manifest and the bytes of its archive."""
    name, vers = manifest["name"], manifest["version"]
    line = B.build_version(manifest, url="https://github.com/someone/%s/releases/download/v%s/%s-%s.zip" % (name, vers, name, vers),
                           sha256=hashlib.sha256(data).hexdigest(), size=len(data), license=license, description=description,
                           repository=repository)
    return json.loads(line)


def valid_manifest(**settings):
    """The manifest of http 0.1.1 in the valid index: it requires ascii 0.2.0."""
    return {"name": "http", "version": "0.1.1", "requires": {"ascii": "0.2.0"}, "crates": {"http": dict({"path": "http"}, **settings)}}


def valid_with(work, manifest=None, readme="# http\n\nA parser.", *, data=None, size=None, files=None, compression=zipfile.ZIP_STORED):
    """The valid index, but the record of http 0.1.1 is made from a real archive, which is written to
    `WORK/archives/http-0.1.1.zip`. `data` writes other bytes there than the record was made from, `size` puts another
    size in the record, `files` gives the entries of the archive. Returns (index files, archive folder)."""
    manifest = manifest or valid_manifest()
    made = zip_of("http", "0.1.1", files if files is not None else archive_files(manifest, readme), compression=compression)
    line = B.build_version(manifest, url="https://github.com/someone/http/releases/download/v0.1.1/http-0.1.1.zip",
                           sha256=hashlib.sha256(made).hexdigest(), size=len(made) if size is None else size,
                           license="Apache-2.0", description="An HTTP/1.1 parser")
    index = dict(VALID)
    lines = VALID["packages/ht/http.json"].splitlines(keepends=True)
    lines[2] = line
    index["packages/ht/http.json"] = b"".join(lines)
    archives = Path(work) / "archives"
    archives.mkdir(parents=True, exist_ok=True)
    (archives / "http-0.1.1.zip").write_bytes(made if data is None else data)
    return index, str(archives)


def tree_bytes(out):
    return {p.relative_to(out).as_posix(): p.read_bytes() for p in Path(out).rglob("*") if p.is_file()}


def index_files(spec):
    """An index (as {path: bytes}) from {name: [records]}. Every record is built the way the validator wants it."""
    files = {"config.json": VALID["config.json"], "reserved.txt": VALID["reserved.txt"], "hosts.txt": VALID["hosts.txt"]}
    for name, records in spec.items():
        files["packages/%s/%s.json" % (name[:2], name)] = b"".join(B.line_bytes(r) for r in records)
    return files


def owners(login="someone", ident=1000001):
    return {"t": "owners", "github": [{"id": ident, "login": login}]}


def version(name, vers, **fields):
    rec = {"t": "version", "vers": vers, "url": "https://github.com/someone/%s/releases/download/v%s/%s-%s.zip" % (name, vers, name, vers),
           "sha256": SHA, "size": 2000, "crates": [name], "requires": {}}
    rec.update(fields)
    rec.setdefault("license", "MIT")
    # the keys of a version record are in a fixed order
    return {k: rec[k] for k in B.VERSION_KEYS if k in rec}


# ---------------------------------------------------------------------------------------------------------------------
# Scenarios. Each returns a list of problems.

PAYLOADS = [
    "<script>alert(1)</script>",
    '"><img src=x onerror=alert(1)>',
    "' onmouseover='alert(1)",
    "javascript:alert(1)",
    "data:text/html,<script>alert(1)</script>",
    "</title><script>alert(1)</script>",
    "&lt;b&gt;&amp;#x3c;script&amp;#x3e;",
    "\u202eevil\u202c \u2066x\u2069 zero\u200bwidth",
    "W" * 3000,
]


def hostile_site(S, payload):
    """One package in which every field that an author controls holds `payload`. Returns (folder, out)."""
    crate = "pkg"
    rec = record("0.1.0", description=payload, repository=payload, license=payload, crates=[crate])
    pkg = SITE_PACKAGE("pkg", FakeState([{"id": 7, "login": payload}], [rec, record("0.2.0", description=payload, crates=[crate])],
                                        [("0.1.0", payload)]))
    folder = tempfile.TemporaryDirectory()
    archives = Path(folder.name) / "archives"
    archives.mkdir()
    manifest = {"name": "zed", "version": "0.2.0", "crates": {"zed": {"path": "zed", "axioms": [payload], "unproved": [payload],
                                                                      "unproved_tests": [payload], "deps": [payload]}}}
    readme = "%s\n\n# %s\n\n- %s\n\n`%s`\n\n[%s](%s)\n\n```\n%s\n```\n" % ((payload,) * 7)
    data = zip_of("zed", "0.2.0", archive_files(manifest, readme))
    (archives / "zed-0.2.0.zip").write_bytes(data)
    zed = SITE_PACKAGE("zed", FakeState([{"id": 8, "login": "someone"}], [record_of(manifest, data)]))
    out = os.path.join(folder.name, "out")
    S.write_site(B.MemTree({}), [pkg, zed], out, str(archives), lambda text: None)
    return folder, out


def scenario_hostile(S):
    problems = []
    with with_module(S):
        for payload in PAYLOADS:
            folder, out = hostile_site(S, payload)
            with folder:
                found = check_markup(out)
                problems += ["payload %r: %s" % (payload[:20], p) for p in found]
                page = scan(Path(out) / "p" / "pkg" / "index.html")
                shown = "".join(page.text)
                if not BIDI.search(payload) and payload not in shown:
                    problems.append("payload %r is not shown as text on the package page" % payload[:20])
                home = "".join(scan(Path(out) / "index.html").text)
                if not BIDI.search(payload) and payload[:280] not in home:
                    problems.append("payload %r is not shown as text on the home page" % payload[:20])
                # what an archive says: its declared lists and its readme
                zed = "".join(scan(Path(out) / "p" / "zed" / "index.html").text)
                if not BIDI.search(payload) and payload[:200] not in zed:
                    problems.append("payload %r is not shown as text on the page of an archive" % payload[:20])
    return problems


def scenario_schemes(S):
    problems = []
    cases = {"http://example.org/x": False, "javascript:alert(1)": False, "data:text/html;base64,AAAA": False,
             "//evil.example/x": False, "HTTPS://example.org/": False, "https://user@evil.example/": False,
             'https://example.org/"onmouseover="x': False, "https://example.org/ok": True, "/relative": False}
    with with_module(S):
        for url, linked in cases.items():
            pkg = SITE_PACKAGE("pkg", FakeState([{"id": 1, "login": "someone"}], [record("0.1.0", repository=url)]))
            folder, _, _ = build_packages(S, [pkg])
            with folder:
                out = os.path.join(folder.name, "out")
                scanned = scan(Path(out) / "p" / "pkg" / "index.html")
                links = [a for a in scanned.anchors if a == url]
                if bool(links) != linked:
                    problems.append("repository %r: linked=%s, expected %s" % (url, bool(links), linked))
                shown = re.sub(r"^https://|/$", "", url) if linked else url  # a link is shown without its scheme
                if shown not in "".join(scanned.text):
                    problems.append("repository %r is not shown as text" % url)
                problems += check_markup(out)
    for url, linked in cases.items():
        rendered = S.render_markdown("[text](%s)" % url)
        if ("<a " in rendered) != linked and not ("(" in url):
            problems.append("readme link %r: linked=%s, expected %s" % (url, "<a " in rendered, linked))
        if "<a " in rendered and 'rel="noopener noreferrer nofollow"' not in rendered:
            problems.append("a readme link without the rel: %r" % rendered)
    return problems


def scenario_order(S):
    problems = []
    files = index_files({
        "zeta": [owners(), version("zeta", "0.1.0")],
        "alpha": [owners(), version("alpha", "0.2.0", requires={"zeta": "0.1.0"}), version("alpha", "0.9.0"), version("alpha", "0.10.0"),
                  version("alpha", "0.3.0")],
        "midpkg": [owners(), version("midpkg", "1.0.0")],
    })
    folder, out, _, _ = build_tree(S, files)
    with folder:
        home = (Path(out) / "index.html").read_text(encoding="utf-8")
        names = re.findall(r'class="name" href="p/([a-z0-9]+)/"', home)
        if names != ["alpha", "midpkg", "zeta"]:
            problems.append("the home list is %r" % names)
        page = (Path(out) / "p" / "alpha" / "index.html").read_text(encoding="utf-8")
        table = page[page.index('id="versions"'):]
        order = re.findall(r'<summary><span class="v">([0-9.]+)</span>', table)
        if order != ["0.10.0", "0.9.0", "0.3.0", "0.2.0"]:
            problems.append("the versions are %r" % order)
        search = json.loads((Path(out) / "search.json").read_text(encoding="utf-8"))
        if [e["name"] for e in search] != ["alpha", "midpkg", "zeta"] or search[0]["version"] != "0.10.0":
            problems.append("search.json is not in order, or names the wrong latest version")
        zeta = (Path(out) / "p" / "zeta" / "index.html").read_text(encoding="utf-8")
        if '<dt>Used by</dt><dd><a href="../alpha/">alpha</a></dd>' not in zeta:
            problems.append("the dependents of zeta do not name alpha")
    return problems


def scenario_yanks(S):
    problems = []
    reason = "unsound contract of Request::parse"
    files = index_files({
        "httpx": [owners(), version("httpx", "0.1.0"), version("httpx", "0.1.1"), {"t": "yank", "vers": "0.1.0", "reason": reason}],
        "backagain": [owners(), version("backagain", "1.0.0"), {"t": "yank", "vers": "1.0.0", "reason": "oops"},
                      {"t": "unyank", "vers": "1.0.0"}],
        "alldead": [owners(), version("alldead", "0.0.1"), {"t": "yank", "vers": "0.0.1", "reason": "abandoned, use httpx"}],
        "needsyank": [owners(), version("needsyank", "0.1.0", requires={"httpx": "0.1.1"}), {"t": "yank", "vers": "0.1.0", "reason": "no"}],
    })
    folder, out, _, _ = build_tree(S, files)
    with folder:
        def page(name):
            return (Path(out) / "p" / name / "index.html").read_text(encoding="utf-8")

        def versions(html):
            return {m.group(2): m.group(0) for m in re.finditer(r'<li( class="yanked")?>\n<details><summary><span class="v">([0-9.]+)</span>.*?\n</li>', html, re.S)}

        httpx = versions(page("httpx"))
        if sorted(httpx) != ["0.1.0", "0.1.1"]:
            problems.append("the versions of httpx are %r" % sorted(httpx))
        else:
            old, new = httpx["0.1.0"], httpx["0.1.1"]
            if not old.startswith('<li class="yanked">') or '<span class="tag">Yanked</span>' not in old:
                problems.append("a yanked version is not marked")
            if '<p class="reason">%s</p>' % reason not in old:
                problems.append("the reason of a yank is not in sight, in the version's own entry")
            if "yanked" in new or "Yanked" in new or "reason" in new or '<span class="tag">Latest</span>' not in new:
                problems.append("the live version is marked yanked, or the latest version is not marked")
        if "oops" in page("backagain") or "Yanked" in page("backagain"):
            problems.append("an unyanked version is shown as yanked")
        dead = page("alldead")
        text = re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", dead))
        if "Every version of alldead is yanked." not in text or 'class="cmd"' in dead or "cargo rattle add" in text:
            problems.append("a package of which every version is yanked still offers `cargo rattle add`")
        if '<h1>alldead <span class="v">0.0.1</span><span class="tag">Yanked</span></h1>' not in dead:
            problems.append("the version in the header of an all-yanked package carries no Yanked mark")
        if "abandoned, use httpx" not in dead:
            problems.append("the reason of the only version is not on the page")
        if "Yanked" in page("httpx").split("</h1>")[0]:
            problems.append("a live version is marked yanked in its header")
        home = (Path(out) / "index.html").read_text(encoding="utf-8")
        if home.count('<span class="tag">Yanked</span>') != 2:
            problems.append("the home page should mark exactly the packages whose every version is yanked")
        # what the page says of a yanked version is only what the tool does
        if "Every version of alldead is yanked. A lock that already names one keeps building." not in text or "skips" in text:
            problems.append("the all-yanked sentence is not the true one: %r" % text[:600])
    return problems


def scenario_words(S):
    """Sentences that have to be true of what `stack/cargo-rattle` and `rattle/bazel/crates.bzl` do today, and the facts that
    only the index gives (the small line in each row of the home page, the facts beside a readme)."""
    problems = []
    files = index_files({
        "alone": [owners(), version("alone", "1.0.0")],
        "ascii": [owners(), version("ascii", "0.1.0"), version("ascii", "0.2.0"), {"t": "yank", "vers": "0.1.0", "reason": "oops"}],
        "http": [owners(), version("http", "0.1.0", requires={"alone": "1.0.0", "ascii": "0.2.0"})],
        "json": [owners(), version("json", "0.1.0", requires={"ascii": "0.2.0"}, crates=["json", "json_extra"])],
    })
    folder, out, _, _ = build_tree(S, files)
    with folder:
        def page(name):
            return (Path(out) / "p" / name / "index.html").read_text(encoding="utf-8")

        def flat(html):
            return html_lib.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", html)))
        home = (Path(out) / "index.html").read_text(encoding="utf-8")
        rows = {m.group(1): m.group(0) for m in re.finditer(r'<li><a class="name" href="p/([a-z]+)/">.*?</li>', home, re.S)}
        want = {"alone": "MIT \u00b7 used by 1 package", "ascii": "MIT \u00b7 used by 2 packages", "http": "MIT", "json": "MIT"}
        for name, text in want.items():
            if '<p class="meta">%s</p>' % text not in rows.get(name, ""):
                problems.append("the row of %s does not say %r: %s" % (name, text, flat(rows.get(name, ""))))
        if "declares" in home or "not read" in home or "unpacked" in home:
            problems.append("a row of the home page says something of a declaration that was not read")
        if '<span class="v">0.2.0</span>' not in rows.get("ascii", ""):
            problems.append("the row of ascii does not lead with its newest version that is not yanked")
        if "<h1>Rattle packages</h1>" not in home or ">4 packages<" not in home:
            problems.append("the home page does not say how many packages there are")
        # the footer promises nothing about tools, and links the index repository
        for rel in ("index.html", "p/http/index.html", "404.html"):
            html = (Path(out) / rel).read_text(encoding="utf-8")
            foot = html.split("<footer")[1]
            if "Tools read" in html or "config.json" in foot:
                problems.append("%s: the footer says that tools read config.json" % rel)
            if 'href="https://github.com/openrattleorg/crates-index" rel="noopener noreferrer nofollow"' not in foot:
                problems.append("%s: the footer does not link the index repository" % rel)
            if 'href="https://github.com/openrattleorg/rattle/tree/main/stack/cargo-rattle" rel="noopener noreferrer nofollow">Docs</a>' not in html:
                problems.append("%s: the bar does not link the tool's documentation" % rel)
        # what `requires` means today, said once, only where it applies
        http = page("http")
        if flat(http).count(S.REQUIRES_NOTE) != 1:
            problems.append("a version with `requires` does not say that the Bazel rules do not read them: %r" % flat(http)[:300])
        if '<dt>Depends on</dt><dd><a href="../alone/">alone</a> <span class="v">1.0.0+</span><br><a href="../ascii/">ascii</a> <span class="v">0.2.0+</span></dd>' not in http:
            problems.append("the requirements of http are not links with their versions")
        for name in ("alone", "ascii"):
            if "requires" in page(name).lower() or "Bazel rules" in page(name) or "Depends on" in page(name):
                problems.append("a package without requirements says something about requirements: %s" % name)
        if '<dt>Used by</dt><dd><a href="../http/">http</a><br><a href="../json/">json</a></dd>' not in page("ascii"):
            problems.append("the dependents of ascii are not listed")
        # a fact that a package does not have is not there; the crates are, if there are more than its own name
        if "<dt>Crates</dt>" in http or "<dt>Crates</dt>" not in page("json"):
            problems.append("the crates are shown for a package that has only its own, or left out for one that has more")
        if "(not in this index)" in http:
            problems.append("a requirement that is in the index is said not to be")
        if "<code>json_extra</code>" not in page("json"):
            problems.append("the crates of a version are not listed")
    return problems


def scenario_traversal(S):
    problems = []
    bad_names = ["../evil", "..", "a/b", "Http", "con", "ab", "x" * 40, "http/../../evil", "p\u202e", "a b", "http.", ".hidden", "ht\\tp"]
    for name in bad_names:
        with tempfile.TemporaryDirectory() as work:
            out = os.path.join(work, "site", "out")
            os.makedirs(os.path.dirname(out))
            pkg = types.SimpleNamespace(name=name, versions=[], dependents=[])
            try:
                with with_module(S):
                    S.write_site(B.MemTree({}), [pkg], out, None, lambda text: None)
                problems.append("the name %r was accepted" % name)
            except S.SiteError:
                pass
            except Exception as error:  # a crash is not a refusal, but it is not a write outside either
                pass
            found = sorted(str(p.relative_to(work)) for p in Path(work).rglob("*") if p.is_file())
            outside = [f for f in found if not f.replace("\\", "/").startswith("site/out/")]
            if outside:
                problems.append("the name %r wrote outside the output folder: %r" % (name, outside))
    # The writer on its own: it does not depend on check_names.
    for rel in ["../x", "a/../../x", "p/../../x", "/abs", "C:/x", "p//x", "x/", "", "a\\b", "p/CON/.."]:
        with tempfile.TemporaryDirectory() as work:
            out = os.path.join(work, "out")
            os.makedirs(out)
            try:
                S.Writer(out).write(rel, "x")
                problems.append("the writer accepted %r" % rel)
            except S.SiteError:
                pass
            except Exception:
                pass
            if [p for p in Path(work).rglob("*") if p.is_file() and Path(out) not in p.parents]:
                problems.append("the writer put %r outside" % rel)
    with tempfile.TemporaryDirectory() as work:
        writer = S.Writer(work)
        writer.write("p/abc/index.html", "x")
        for again in ("p/abc/index.html", "P/ABC/index.html"):
            try:
                writer.write(again, "y")
                problems.append("the writer overwrote or doubled %r" % again)
            except S.SiteError:
                pass
    return problems


def scenario_markdown(S):
    problems = []
    cases = [
        ("# Title\n\ntext", "<h3>Title</h3>\n<p>text</p>"),
        ("#### Four\n###### Six\n####### seven", "<h6>Four</h6>\n<h6>Six</h6>\n<p>####### seven</p>"),
        ("## a ##\n## b#\n## c \\#\n##  d  ##   ", "<h4>a</h4>\n<h4>b#</h4>\n<h4>c #</h4>\n<h4>d</h4>"),
        ("<b>x</b> & <script>alert(1)</script>", "<p>&lt;b&gt;x&lt;/b&gt; &amp; &lt;script&gt;alert(1)&lt;/script&gt;</p>"),
        ('<img src=x onerror="a()">', "<p>&lt;img src=x onerror=&quot;a()&quot;&gt;</p>"),
        ("[a](https://example.org/x?y=1&z=2)", '<p><a href="https://example.org/x?y=1&amp;z=2" rel="noopener noreferrer nofollow">a</a></p>'),
        ("[a](http://example.org/)", "<p>a (http://example.org/)</p>"),
        ("[a](javascript:void)", "<p>a (javascript:void)</p>"),
        ("[a](data:text/plain,x)", "<p>a (data:text/plain,x)</p>"),
        ("[a](../up)", "<p>a (../up)</p>"),
        ("![alt](https://example.org/i.png)", "<p>alt (https://example.org/i.png)</p>"),
        ("**b** *e* _u_ `c <d>`", "<p><strong>b</strong> <em>e</em> <em>u</em> <code>c &lt;d&gt;</code></p>"),
        ("snake_case_name and 2*3*4", "<p>snake_case_name and 2<em>3</em>4</p>"),
        ("a * b and **", "<p>a * b and **</p>"),
        ("```\n<x> & y\n```\nafter", "<pre><code>&lt;x&gt; &amp; y</code></pre>\n<p>after</p>"),
        ("~~~\nopen", "<pre><code>open</code></pre>"),
        ("- one\n- two\n    more\n\n1. a\n2) b", "<ul><li>one</li><li>two more</li></ul>\n<ol><li>a</li><li>b</li></ol>"),
        ("> quote\n\n| a | b |\n|---|---|\n\n---", "<p>&gt; quote</p>\n<p>| a | b | |---|---|</p>\n<p>---</p>"),
        ("two\nlines", "<p>two lines</p>"),
        ("\\*not em\\*", "<p>*not em*</p>"),
        ("[**bold link**](https://example.org)", '<p><a href="https://example.org" rel="noopener noreferrer nofollow"><strong>bold link</strong></a></p>'),
    ]
    for source, expected in cases:
        got = S.render_markdown(source)
        if got != expected:
            problems.append("markdown %r gave %r, expected %r" % (source[:40], got, expected))
    if S.render_markdown("# http\n\nbody", "http") != "<p>body</p>":
        problems.append("a first heading that repeats the name is kept")
    if S.render_markdown("intro\n\n# http", "http") != "<p>intro</p>\n<h3>http</h3>":
        problems.append("a later heading that repeats the name is dropped")
    if S.E("\u202e<b>\u200b") != "\ufffd&lt;b&gt;\ufffd":
        problems.append("E() gave %r" % S.E("\u202e<b>\u200b"))
    if S.E("\"'&<>") != "&quot;&#x27;&amp;&lt;&gt;":
        problems.append("E() does not escape a quote: %r" % S.E("\"'&<>"))
    # Each hostile readme alone has a limit of its own, so that one slow pattern cannot hide in the sum. The line of a heading
    # with a space run and a letter after it takes minutes if a pattern tries every end for the closing marks. A slow
    # runner is slower than a fast one by a factor, not by the thousands that the quadratic one is away.
    sources = {"heading, spaces then a letter": "# a" + " " * 25_000 + "x",
               "heading, tabs then a letter": "## a" + "\t" * 25_000 + "x",
               "heading, closing marks": "# a " + "# " * 25_000,
               "stars": "*" * 100_000, "brackets": "[" * 50_000, "ticks": "`" * 50_000, "open strong": "**a " * 20_000,
               "open links": "[a](" * 20_000, "unders": "_a_" * 30_000, "dashes": "- " * 50_000, "hashes": "#" * 100_000,
               "emphasis lines": ("*a" * 1000 + "\n\n") * 100,
               "headings in a row": ("# a" + " " * 2_000 + "x\n") * 100,
               "heading of 256 KiB": "# a" + " " * ((256 << 10) - 4) + "x"}
    for label, source in sources.items():
        started = time.perf_counter()
        S.render_markdown(source)
        seconds = time.perf_counter() - started
        if seconds > READMEMAX:
            problems.append("a hostile readme (%s) takes %.1f s, and the most is %.1f s" % (label, seconds, READMEMAX))
            break  # a pattern that is quadratic would take minutes on the largest, and one slow source says it
    return problems


def scenario_files(S):
    problems = []
    files = dict(VALID)
    folder, out, counts, _ = build_tree(S, files)
    with folder:
        out = Path(out)
        for path, data in files.items():
            copy = out / "index" / path
            if path == "hosts.txt":  # which hosts a download may ask is for the validator, not for a reader of the site
                if copy.exists():
                    problems.append("index/hosts.txt is published, and the site copies only config.json, reserved.txt and the packages")
            elif not copy.is_file() or copy.read_bytes() != data:
                problems.append("index/%s is not the index file, byte for byte" % path)
        extra = sorted(set(tree_bytes(out)) - {"index/" + p for p in files})
        expect = {"index.html", "404.html", "p/ascii/index.html", "p/http/index.html", "search.json", "search.js", "style.css", "fonts.css", "logo.svg", ".nojekyll", "_headers"}
        expect |= {"fonts/" + name for name in S.FONT_FILES}
        if set(extra) != expect:
            problems.append("the files of the site are %r" % extra)
        if counts["files"] != 11 + len(S.FONT_FILES) + 2 * counts["packages"] or counts["files"] != len(tree_bytes(out)):
            problems.append("the file count is wrong")
        if not (out / ".nojekyll").is_file() or (out / ".nojekyll").read_bytes() != b"":
            problems.append(".nojekyll is missing or not empty")
        # Static files only: no Pages Functions.
        for path in tree_bytes(out):
            if path.split("/")[0] in ("functions", "_worker.js", "_routes.json") or path.endswith("_worker.js"):
                problems.append("the output holds %s, and the site is static files only" % path)
        problems += check_headers_file(out)
        search = (out / "search.json").read_text(encoding="utf-8")
        if re.search(r"[<>&]", search):
            problems.append("search.json has < > or & in it")
        entries = json.loads(search)
        if entries != [{"name": "ascii", "description": "ASCII text helpers", "version": "0.2.0", "yanked": False},
                       {"name": "http", "description": "An HTTP/1.1 parser", "version": "0.1.1", "yanked": False}]:
            problems.append("search.json is %r" % entries)
        # The policy is in every page, in a meta element: GitHub Pages sends no header of its own.
        directives = policy_of(scan(out / "index.html"))
        if directives is None:
            problems.append("the home page has no policy")
            directives = {}
        if directives.get("script-src") != ["'self'"]:
            problems.append("script-src is %r" % directives.get("script-src"))
        if directives.get("form-action") != ["'self'"]:
            problems.append("form-action is %r, and the search form needs exactly 'self'" % directives.get("form-action"))
        for need in ("default-src", "style-src", "connect-src", "object-src", "base-uri", "form-action"):
            if need not in directives:
                problems.append("the policy has no %s" % need)
        for page in html_files(out):
            if page.name != "404.html" and policy_of(scan(page)) != directives:
                problems.append("%s has another policy than the home page" % page.name)
        if MAIN_HEADERS.is_file():
            main_policy = re.search(r"Content-Security-Policy: (.*)", MAIN_HEADERS.read_text(encoding="utf-8")).group(1)
            main_dirs = {d.split()[0]: d.split()[1:] for d in main_policy.split(";") if d.strip()}
            for key, sources in directives.items():
                # the main page has no form, and the search form of this one is the one thing it allows more
                if key in main_dirs and key != "form-action" and "'none'" not in sources and not set(sources) <= set(main_dirs[key]):
                    problems.append("%s allows more than the main page's policy: %r" % (key, sources))
        # The style sheet is this site's own, one file, with nothing fetched.
        css_text = (out / "style.css").read_text(encoding="utf-8")
        own = (HERE / "crate_site" / "style.css").read_text(encoding="utf-8")
        if css_text != own.replace("\r\n", "\n"):
            problems.append("style.css is not this site's own style sheet")
        if "@import" in css_text or "url(http" in css_text or "url(//" in css_text:
            problems.append("the style sheet fetches something")
        faces = (out / "fonts.css").read_text(encoding="utf-8")
        asked = set(re.findall(r"url\(([^)]*)\)", faces))
        if asked != {"fonts/" + name for name in S.FONT_FILES if name.endswith(".woff2")}:
            problems.append("fonts.css asks for %r, which are not the font files of the site" % sorted(asked))
        markup = {"name": "esc", "versions": [version("esc", "0.1.0", description='<b>&"x"</b> </script>')]}
        spec = index_files({"esc": [owners(), markup["versions"][0]]})
        folder2, out2, _, _ = build_tree(S, spec)
        with folder2:
            raw = (Path(out2) / "search.json").read_text(encoding="utf-8")
            if re.search(r"[<>&]", raw) or json.loads(raw)[0]["description"] != '<b>&"x"</b> </script>':
                problems.append("search.json carries markup, or changed the text: %r" % raw[:120])
        css = css_text
        if "overflow-wrap" not in css or "prefers-reduced-motion" not in css or ":focus-visible" not in css:
            problems.append("the style sheet lacks overflow-wrap, prefers-reduced-motion or :focus-visible")
        problems += check_markup(out)
    return problems


def scenario_determinism(S):
    problems = []
    with tempfile.TemporaryDirectory() as work:
        files, archives = valid_with(work, valid_manifest(axioms=["b", "a"], deps=["std"]), "# http\n\nhi")
        results = []
        for number in range(2):
            out = os.path.join(work, "out%d" % number)
            S.build(B.MemTree(files), out, archives, lambda text: None)
            results.append(tree_bytes(out))
        if results[0] != results[1]:
            problems.append("two builds differ in: %r" % sorted(k for k in results[0] if results[0][k] != results[1].get(k)))
        if b"Declared by the author" not in results[0]["p/http/index.html"] or b"<p>hi</p>" not in results[0]["p/http/index.html"]:
            problems.append("the archive was not read")
    return problems


def scenario_archives(S):
    """An archive is read from its bytes, and only if they are the bytes that the record names. One that is not, or that
    the checker refuses, is not shown, the page says so in one sentence, and the build ends with an error. A package with
    no archive in the folder is fine: no declaration is shown."""
    problems = []
    caveat = "Declared by the author. Only your own build checks the proofs."

    def page_of(out):
        return (Path(out) / "p" / "http" / "index.html").read_text(encoding="utf-8")

    def flat(page):
        return html_lib.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", page)))

    with tempfile.TemporaryDirectory() as work:
        w = Path(work)
        # the good archive: read, with what it says about itself
        files, archives = valid_with(w / "good", valid_manifest(axioms=["Prim.lem"], unproved=["a", "b"]), "# http\n\nA parser.")
        folder, out, counts, _ = build_tree(S, files, archives)
        with folder:
            page = page_of(out)
            text = flat(page)
            if counts["archive_problems"] or "Prim.lem" not in page:
                problems.append("a good archive was not read")
            if "A parser." not in page or 'id="readme"' not in page:
                problems.append("the readme of a good archive is not shown")
            if "Axioms 1" not in text or "Unproved modules 2" not in text or "Unproved tests" in text:
                problems.append("the proofs are not counted as the manifest says (a list with nothing in it is not shown)")
            if text.count(caveat) != 1 or text.index("Proofs") > text.index(caveat) or page.count("<h2 id=\"proofs\">") != 1:
                problems.append("the caveat is not said once, after the proofs of the page")
            if "Declared by the author for" in text:
                problems.append("the sentence names a version that is the page's own")
            if "declares 1 axiom, 2 unproved" not in flat((Path(out) / "index.html").read_text(encoding="utf-8")):
                problems.append("the row of the home page does not say what the archive declares")
        # nothing unproved at all: said, as zeros, not left out
        files, archives = valid_with(w / "none", valid_manifest(), "# http\n\nA parser.")
        folder, out, counts, _ = build_tree(S, files, archives)
        with folder:
            text = flat(page_of(out))
            if "Axioms 0" not in text or "Unproved modules 0" not in text or text.count(caveat) != 1:
                problems.append("a package that declares nothing unproved does not say so")
            if "declares no axioms, nothing unproved" not in flat((Path(out) / "index.html").read_text(encoding="utf-8")):
                problems.append("the row of a package that declares nothing does not say so")
        # unproved tests are there when there are some
        files, archives = valid_with(w / "tests", valid_manifest(unproved_tests=["t1"]), "# http\n\nA parser.")
        folder, out, counts, _ = build_tree(S, files, archives)
        with folder:
            if "Unproved tests 1" not in flat(page_of(out)):
                problems.append("unproved tests are not counted")
        # a deflated archive is read the same way
        files, archives = valid_with(w / "deflated", valid_manifest(axioms=["Prim.lem"]), "# http\n\nA parser.", compression=zipfile.ZIP_DEFLATED)
        folder, out, counts, _ = build_tree(S, files, archives)
        with folder:
            if counts["archive_problems"] or "A parser." not in page_of(out):
                problems.append("a deflated archive was not read")
        # wrong bytes: another archive of the same package, which the record does not name
        files, archives = valid_with(w / "bytes", valid_manifest(axioms=["Prim.lem"]), "# http\n\nA parser.")
        other = zip_of("http", "0.1.1", archive_files(valid_manifest(axioms=["evil.lem"]), "# http\n\nA parsex."))
        (Path(archives) / "http-0.1.1.zip").write_bytes(other)
        folder, out, counts, _ = build_tree(S, files, archives)
        with folder:
            page = page_of(out)
            if "A parsex." in page or "evil.lem" in page or "Prim.lem" in page:
                problems.append("an archive whose bytes are not the record's was believed")
            if "SHA-256 is not the record" not in page or "This site did not read the archive of 0.1.1" not in page:
                problems.append("the page does not say that it did not read an archive with other bytes, and why")
            if len(counts["archive_problems"]) != 1 or 'id="readme"' in page or caveat in flat(page):
                problems.append("a wrong archive: the build does not report it, or the page shows what was not read")
            if "declares" in flat((Path(out) / "index.html").read_text(encoding="utf-8")):
                problems.append("a row of the home page says what a wrong archive declares")
        # wrong size in the record, right hash of the bytes
        files, archives = valid_with(w / "size", valid_manifest(axioms=["Prim.lem"]), "# http\n\nA parser.", size=1234)
        folder, out, counts, _ = build_tree(S, files, archives)
        with folder:
            page = page_of(out)
            if "Prim.lem" in page or "`size` is 1234" not in page or len(counts["archive_problems"]) != 1:
                problems.append("an archive of another length than the record's `size` was believed, or not reported")
        # a zip that the checker refuses (a name outside NAME-VERSION/), with the hash that the record names
        manifest = valid_manifest(axioms=["Prim.lem"])
        made = zip_of("http", "0.1.1", {"Rattle.json": json.dumps(manifest)}, prefix="other-0.1.1")
        files, archives = valid_with(w / "refused")
        line = B.build_version(manifest, url="https://github.com/someone/http/releases/download/v0.1.1/http-0.1.1.zip",
                               sha256=hashlib.sha256(made).hexdigest(), size=len(made), license="Apache-2.0", description="An HTTP/1.1 parser")
        lines = files["packages/ht/http.json"].splitlines(keepends=True)
        lines[2] = line
        files["packages/ht/http.json"] = b"".join(lines)
        (Path(archives) / "http-0.1.1.zip").write_bytes(made)
        folder, out, counts, _ = build_tree(S, files, archives)
        with folder:
            page = page_of(out)
            if "Prim.lem" in page or "does not start with" not in page or len(counts["archive_problems"]) != 1:
                problems.append("a zip that the checker refuses was read, or not reported")
        # a manifest that is not the one the record is made from (other crates), with the hash the record names
        files, archives = valid_with(w / "crates", valid_manifest(axioms=["Prim.lem"]), "# readme that must not show")
        manifest = dict(valid_manifest(), crates={"other": {"path": "other", "axioms": ["evil.axiom"]}})
        made = zip_of("http", "0.1.1", archive_files(manifest, "# readme that must not show"))
        rec = B.build_version(valid_manifest(), url="https://github.com/someone/http/releases/download/v0.1.1/http-0.1.1.zip",
                              sha256=hashlib.sha256(made).hexdigest(), size=len(made), license="Apache-2.0", description="An HTTP/1.1 parser")
        lines = files["packages/ht/http.json"].splitlines(keepends=True)
        lines[2] = rec
        files["packages/ht/http.json"] = b"".join(lines)
        (Path(archives) / "http-0.1.1.zip").write_bytes(made)
        folder, out, counts, _ = build_tree(S, files, archives)
        with folder:
            page = page_of(out)
            if "readme that must not show" in page or "evil.axiom" in page or len(counts["archive_problems"]) != 1:
                problems.append("a manifest that is not the one that the record is made from was believed")
        # no archive for a version: fine, no declaration, said once, and no error
        folder, out, counts, _ = build_tree(S, dict(VALID), str(w / "good" / "empty"))
        with folder:
            page = page_of(out)
            text = flat(page)
            if counts["archive_problems"]:
                problems.append("a missing archive is reported as a mistake")
            if text.count("This site has not read the archive.") != 1 or "Proofs This site has not read the archive." not in text:
                problems.append("a package without an archive does not say so once, under Proofs")
            if 'id="readme"' in page or caveat in text or "Axioms" in text:
                problems.append("a package without an archive has a readme, a count or the caveat")
            if "unpacked" in text or "not read" in flat((Path(out) / "index.html").read_text(encoding="utf-8")):
                problems.append("a package without an archive uses the words of the build")
        folder, out, counts, _ = build_tree(S, dict(VALID), None)
        with folder:
            if "declares" in (Path(out) / "index.html").read_text(encoding="utf-8"):
                problems.append("a row of the home page says what is declared when no archive was given")
        # the page leads with 0.1.1, and only 0.1.0 has an archive: the proofs are 0.1.0's and the page says so
        files, archives = valid_older(w / "older", dict(valid_manifest(axioms=["Old.axiom"]), version="0.1.0"), "# http\n\nthe older readme")
        folder, out, counts, _ = build_tree(S, files, archives)
        with folder:
            text = flat(page_of(out))
            if counts["archive_problems"] or "Old.axiom" not in text or "Declared by the author for 0.1.0." not in text:
                problems.append("what an older version declares is shown without saying which version it is: %r" % text[text.find("Proofs"):][:200])
        # a readme above 256 KiB is cut, one past what is inflated is not read at all
        files, archives = valid_with(w / "big", valid_manifest(), "x" * ((256 << 10) + 10))
        folder, out, counts, _ = build_tree(S, files, archives)
        with folder:
            page = page_of(out)
            if "The readme is cut here" not in page or max(map(len, re.findall("x+", page))) != 256 << 10:
                problems.append("a readme above 256 KiB is not cut")
        # the build ends with exit status 4 for a wrong archive, and 0 for a right one
        files, archives = valid_with(w / "exit", valid_manifest(), "# http")
        index = w / "index"
        for path, data in files.items():
            (index / path).parent.mkdir(parents=True, exist_ok=True)
            (index / path).write_bytes(data)
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            if S.main([str(index), str(w / "o1"), "--packages", archives]) != 0:
                problems.append("a good archive ends the build with an error")
            (Path(archives) / "http-0.1.1.zip").write_bytes(b"not a zip at all")
            err = io.StringIO()
            with contextlib.redirect_stderr(err):
                try:
                    code = S.main([str(index), str(w / "o2"), "--packages", archives])
                except Exception as crash:  # a build that dies on a wrong archive is not one that reports it
                    code = "crash: %r" % crash
        if code != 4 or "error: an archive" not in err.getvalue() or not (w / "o2" / "index.html").is_file():
            problems.append("a wrong archive does not end the build with exit status 4 after writing the site (code %r)" % code)
    return problems


# ---------------------------------------------------------------------------------------------------------------------
# Where the site is served from. GitHub Pages serves a project site under a path, and a custom domain at the root. A
# folder of the output is served the way Pages does it: a file or `index.html` of a folder (a folder without its final
# slash is sent to it), and for any other path below the site's address the page `404.html`, with the status 404, at any
# depth. A path outside the site's address is a 404 that is not the site's.

import http.server
import threading
import urllib.error
import urllib.parse
import urllib.request


def pages_server(out, prefix):
    """A loopback server for the folder `out` at the path `prefix` ("" or "/sub/crates-index"). Returns (server, base)."""
    root = str(out)

    class Handler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=root, **kwargs)

        def translate_path(self, path):
            path = urllib.parse.urlsplit(path).path
            if path == prefix and prefix:
                return os.path.join(root, "\0nothing")  # `send_head` then redirects only a folder, so this is a 404
            if not path.startswith(prefix + "/"):
                return os.path.join(root, "\0outside")
            return super().translate_path(path[len(prefix):])

        def send_error(self, code, message=None, explain=None):
            page = Path(root) / "404.html"
            inside = urllib.parse.urlsplit(self.path).path.startswith(prefix + "/")
            if code == 404 and inside and page.is_file():
                data = page.read_bytes()
                self.send_response(404)
                self.send_header("Content-Type", "text/html; charset=utf-8")
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                if self.command != "HEAD":
                    self.wfile.write(data)
                return
            super().send_error(code, message, explain)

        def log_message(self, *args):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    # Each scenario stops its server; the default poll adds up to half a second per stop.
    threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.01}, daemon=True).start()
    return server, "http://127.0.0.1:%d" % server.server_address[1]


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


def fetch(url):
    """(status, body, content type) without following a redirect."""
    opener = urllib.request.build_opener(NoRedirect)
    try:
        with opener.open(url, timeout=20) as response:
            return response.status, response.read(), response.headers.get("Content-Type", "")
    except urllib.error.HTTPError as error:
        return error.code, error.read(), error.headers.get("Content-Type", "")


def special_spec():
    """An index with the names that a page or a folder of the site could collide with."""
    spec = {}
    for name in ("index", "search", "packages", "config", "reserved", "style", "logo", "alpha"):
        spec[name] = [owners(), version(name, "0.1.0", description="the package called %s" % name)]
    spec["alpha"] = [owners(), version("alpha", "0.1.0", requires={"index": "0.1.0"}), version("alpha", "0.2.0"),
                     {"t": "yank", "vers": "0.1.0", "reason": "no"}]
    return index_files(spec)


def walk(base, prefix, out):
    """Follow every internal link, script, style sheet and image of every page, from the home page. Problems: an address
    that is not a 200 OK, one that leaves the site's path, a `#anchor` that the page does not have, a page of the output
    that no link reaches."""
    problems = []
    start = base + prefix + "/"
    seen, queue, pages = set(), [start], set()
    while queue:
        url = queue.pop()
        if url in seen:
            continue
        seen.add(url)
        status, body, kind = fetch(url)
        if status != 200:
            problems.append("%s gave %d" % (url, status))
            continue
        if "html" not in kind:
            continue
        pages.add(url)
        scanner = Scan()
        scanner.feed(body.decode("utf-8"))
        for ref in scanner.refs:
            if not ref or ref.startswith("https://"):
                continue
            absolute = urllib.parse.urljoin(url, ref)
            target = urllib.parse.urldefrag(absolute)[0]
            if not target.startswith(base + prefix + "/"):
                problems.append("%s links to %s, which is outside the site's path" % (url, ref))
                continue
            if ref.startswith("#") or "#" in ref:
                fragment = urllib.parse.urldefrag(absolute)[1]
                if target == url and fragment and fragment not in scanner.ids:
                    problems.append("%s has a link to #%s and no such id" % (url, fragment))
            queue.append(target)
    wanted = {start} | {base + prefix + "/" + p.relative_to(out).parent.as_posix().rstrip(".") + "/" for p in Path(out).rglob("index.html")}
    wanted = {w.replace("//", "/").replace("http:/", "http://") for w in wanted}
    missing = {w for w in wanted if w.rstrip("/") not in {x.rstrip("/") for x in pages}}
    if missing:
        problems.append("pages that no link reaches: %s" % sorted(missing))
    return problems


def scenario_links(S):
    """The same site, built once with no option, is right under a path and at the root, in both layouts of the index. The
    search form of every page opens the home page, and the home page answers to `?q=`."""
    problems = []
    for index_at in ("index", "."):
        folder, out, counts, _ = build_tree_opt(S, special_spec(), S.Options(index_at=index_at))
        with folder:
            for prefix in ("", "/sub/crates-index"):
                server, base = pages_server(out, prefix)
                try:
                    found = walk(base, prefix, out)
                    problems += ["layout %s at %r: %s" % (index_at, prefix or "/", p) for p in found]
                    for path in ("config.json", "reserved.txt", "packages/in/index.json", "packages/se/search.json"):
                        status, _, _ = fetch("%s%s/%s" % (base, prefix, path if index_at == "." else index_at + "/" + path))
                        if status != 200:
                            problems.append("layout %s at %r: the index file %s gave %d" % (index_at, prefix or "/", path, status))
                    status, body, kind = fetch(base + prefix + "/search.json")
                    if status != 200 or "json" not in kind or len(json.loads(body)) != 8:
                        problems.append("search.json: %d %s" % (status, kind))
                    status, body, kind = fetch(base + prefix + "/?q=alpha")
                    if status != 200 or b'id="packages"' not in body:
                        problems.append("the home page with ?q=: %d" % status)
                    # the form of a package page leads to the home page of the site
                    status, body, kind = fetch(base + prefix + "/p/alpha/")
                    action = re.search(r'<form role="search" action="([^"]*)"', body.decode("utf-8")).group(1)
                    if urllib.parse.urljoin(base + prefix + "/p/alpha/", action) != base + prefix + "/":
                        problems.append("layout %s at %r: the search form of a package page leads to %s" % (index_at, prefix or "/", action))
                finally:
                    server.shutdown()
                    server.server_close()
    return problems


def build_tree_opt(S, files, options, packages_dir=None):
    folder = tempfile.TemporaryDirectory()
    out = os.path.join(folder.name, "out")
    log = []
    counts = S.build(B.MemTree(files), out, packages_dir, log.append, options)
    return folder, out, counts, log


def scenario_not_found(S):
    """The 404 page is served at any depth, so none of its addresses is relative, and the script points its links at the
    top of the site that served it."""
    problems = []
    for site_url, prefixes in (("https://openrattleorg.github.io/crates-index/", ("/crates-index", "")),
                               ("https://packages.example.org/", ("",))):
        folder, out, _, _ = build_tree_opt(S, special_spec(), S.Options(site_url=site_url))
        with folder:
            page = (Path(out) / "404.html").read_text(encoding="utf-8")
            scanner = scan(Path(out) / "404.html")
            for ref in scanner.refs:
                if not (ref.startswith("https://") or ref.startswith("#")):
                    problems.append("the 404 page has an address that is not absolute: %r" % ref)
            if re.search(r'(?:href|src)="(?!https://|#)', page):
                problems.append("the 404 page has an href or src that is not absolute")
            if "<script src" in page or '<link rel="stylesheet" href="style.css"' in page or "logo.svg" in page:
                problems.append("the 404 page loads a file of the site by a relative address")
            if scanner.anchors.count(site_url) < 2:
                problems.append("the 404 page does not link to the site's own address %s" % site_url)
            problems += check_markup(out)
            problems += check_headers_file(out)
            for prefix in prefixes:
                server, base = pages_server(out, prefix)
                try:
                    for depth in ("/nothing", "/a/b", "/a/b/c/d/e", "/p/zzz/", "/p/zzz/deeper/still/"):
                        status, body, kind = fetch(base + prefix + depth)
                        if status != 404 or body != page.encode("utf-8"):
                            problems.append("%s%s: %d, and not the 404 page" % (prefix, depth, status))
                finally:
                    server.shutdown()
                    server.server_close()
    return problems


def run_not_found_script(page, pathname):
    """The href that the 404 page's inline script gives its links for a missing path, run in node. None if no node."""
    import shutil
    import subprocess
    node = shutil.which("node")
    if node is None:
        return None
    script = re.search(r"<script>(.*?)</script>", page, re.S).group(1)
    harness = ("const links = [{href: 'start', setAttribute(k, v) { this.href = v; }}, {href: 'start', setAttribute(k, v) { this.href = v; }}];"
               "const location = {pathname: %s}; const document = {querySelectorAll: () => links};"
               "%s\nconsole.log(JSON.stringify(links.map((l) => l.href)));" % (json.dumps(pathname), script))
    result = subprocess.run([node, "-e", harness], capture_output=True, text=True, timeout=60)
    return json.loads(result.stdout) if result.returncode == 0 else [result.stderr]


def scenario_collisions(S):
    """A package called `index`, `search`, `packages`, `config` and the like collides with nothing, in both layouts of the
    index; `p` and `404` are not package names; an index folder cannot be put over a page of the site."""
    problems = []
    names = ("index", "search", "packages", "config", "reserved", "style", "logo", "alpha")
    for index_at in ("index", ".", "mirror/idx"):
        folder, out, counts, _ = build_tree_opt(S, special_spec(), S.Options(index_at=index_at))
        with folder:
            found = set(tree_bytes(out))
            top = "" if index_at == "." else index_at + "/"
            expect = {"index.html", "404.html", "search.json", "search.js", "style.css", "fonts.css", "logo.svg", ".nojekyll", "_headers",
                      top + "config.json", top + "reserved.txt"} | {"fonts/" + font for font in S.FONT_FILES}
            for name in names:
                expect |= {"p/%s/index.html" % name, "%spackages/%s/%s.json" % (top, name[:2], name)}
            if found != expect:
                problems.append("layout %s: the files differ: extra %s, missing %s" % (index_at, sorted(found - expect)[:5], sorted(expect - found)[:5]))
            if counts["files"] != len(found):
                problems.append("layout %s: the count is wrong" % index_at)
            for path in found:
                parts = path.split("/")
                if any(part[0] in "_.#" for part in parts) and path not in (".nojekyll", "_headers"):
                    problems.append("a path that Jekyll would skip: %s" % path)
            for path, data in special_spec().items():
                if path == "hosts.txt":  # for the validator, not published
                    continue
                if (Path(out) / (top + path)).read_bytes() != data:
                    problems.append("%s is not the index file, byte for byte" % path)
    for name in ("p", "404", "ab", "p0", "0pp", "index.html"):
        try:
            S_files = index_files({name: [owners(), version(name, "0.1.0")]})
            build_tree(S, S_files)
            problems.append("the package name %r was built" % name)
        except (B.Stop, S.SiteError):
            pass
        except Exception as error:
            problems.append("the package name %r gave %r" % (name, error))
    for name in ("p", "404", "index.html"):
        try:
            with tempfile.TemporaryDirectory() as work:
                S.write_site(B.MemTree({}), [types.SimpleNamespace(name=name, versions=[], dependents=[])], os.path.join(work, "o"), None, lambda t: None)
            problems.append("check_names took %r" % name)
        except S.SiteError:
            pass
    for bad in S._TOP_NAMES + ("../x", "/abs", "", "a/../b", "_x", ".hidden", "a b", "a\\b", "CON.", "x//y"):
        try:
            S.Options(index_at=bad)
            problems.append("--index-at %r was accepted" % bad)
        except S.SiteError:
            pass
    for bad in ("http://example.org/", "https://example.org", "https://example.org/?x", "https://user@example.org/", "javascript:x", "/x/"):
        try:
            S.Options(site_url=bad)
            problems.append("--site-url %r was accepted" % bad)
        except S.SiteError:
            pass
    # the writer on its own: a file and a folder of one name, in either order, and the same name in another case
    for first, second in (("search.json", "search.json/config.json"), ("index/config.json", "index"), ("p/abc/index.html", "p/abc"),
                          ("a/b.json", "A/b.json/c")):
        with tempfile.TemporaryDirectory() as work:
            writer = S.Writer(work)
            writer.write(first, "x")
            try:
                writer.write(second, "y")
                problems.append("the writer took %r after %r" % (second, first))
            except S.SiteError:
                pass
            except OSError:
                problems.append("the writer let %r reach the file system after %r" % (second, first))
    with tempfile.TemporaryDirectory() as work:
        index = Path(work) / "index"
        for path, data in VALID.items():
            (index / path).parent.mkdir(parents=True, exist_ok=True)
            (index / path).write_bytes(data)
        for bad in ("search.json", "p", ".nojekyll"):
            out = Path(work) / ("o-" + bad.strip("."))
            with contextlib.redirect_stderr(io.StringIO()):
                if S.main([str(index), str(out), "--index-at", bad]) != 3 or out.exists() and any(out.iterdir()):
                    problems.append("--index-at %s was not refused with exit 3, and nothing written" % bad)
    return problems


def scenario_command(S):
    """The one filled action is the command that works today: `cargo rattle add URL`. With the option it is `add NAME`."""
    problems = []
    url = "https://github.com/someone/http/releases/download/v0.1.1/http-0.1.1.zip"
    for by_name in (False, True):
        folder, out, _, _ = build_tree_opt(S, dict(VALID), S.Options(add_by_name=by_name))
        with folder:
            page = (Path(out) / "p" / "http" / "index.html").read_text(encoding="utf-8")
            commands = re.findall(r'<div class="cmd" data-copy><pre tabindex="0" aria-label="Command"><code>(.*?)</code></pre></div>', page)
            want = ["cargo rattle add http"] if by_name else ["cargo rattle add " + url]
            if commands != want:
                problems.append("add_by_name=%s: the command is %r, expected %r" % (by_name, commands, want))
            text = html_lib.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", page)))
            if not by_name and "The command prints the SHA-256 of what it downloaded. It has to be the one shown here." not in text:
                problems.append("the sentence about the SHA-256 under `add URL` is missing")
            if by_name and "SHA-256 of what it downloaded" in text:
                problems.append("the sentence about the SHA-256 is under `add NAME`, which downloads nothing that is shown")
            for forbidden in ("coming soon", "not released", "step 2"):
                if forbidden in text.lower():
                    problems.append("the page talks about the command that is not there: %r" % forbidden)
            if "@http//http" not in page or 'use_repo(crates, &quot;http&quot;)' not in page:
                problems.append("the build label @NAME//CRATE or use_repo is missing")
    # an address with characters that a shell reads is never put in a command
    # the validator refuses `%USERNAME%` itself (a broken escape), but `%41%42` has the shape of a variable name too, and the pattern must
    # not depend on that: it is tested on its own
    hostile_urls = ("https://example.org/a;touch$IFS/tmp/x.zip", "https://example.org/a&b.zip", "https://example.org/a'b.zip",
                    "https://example.org/a?x=(1).zip", "https://example.org/a*.zip", "https://example.org/a!b.zip",
                    "https://example.org/%41%42.zip", "https://example.org/a%2Bb.zip", "https://example.org/a,b.zip",
                    "https://example.org/a=b.zip")
    for bad in ("https://example.org/%USERNAME%/x.zip", "https://example.org/%PATH%", "https://example.org/a,b", "https://example.org/%2B", "https://example.org/a=b",
                "https://example.org/a|b", "https://example.org/a b", "https://example.org/a^b") + hostile_urls:
        if S._SHELL_SAFE.fullmatch(bad):
            problems.append("the shell-safe pattern accepts %r" % bad)
    built = 0
    for hostile in hostile_urls:
        files = index_files({"hostile": [owners(), version("hostile", "0.1.0", url=hostile)]})
        try:
            folder, out, _, _ = build_tree(S, files)
        except B.Stop as stop:
            # the validator refuses most of these addresses itself (V1), so no page is built for them
            if stop.code != "url-form":
                problems.append("the address %r was refused for %s, and not for its form" % (hostile, stop.code))
            continue
        built += 1
        with folder:
            page = (Path(out) / "p" / "hostile" / "index.html").read_text(encoding="utf-8")
            if "cargo rattle add" in html_lib.unescape(re.sub(r"<[^>]+>", "", page)) or 'class="cmd"' in page:
                problems.append("a command was made for the address %r" % hostile)
            if "has characters that a shell reads" not in page:
                problems.append("the page does not say why it offers no command for %r" % hostile)
    if built < 1:
        problems.append("no address that the validator takes and a shell reads was tried (a%2Bb)")
    return problems


def scenario_script(S):
    """Things that are true of search.js as text: nothing is put in the page as HTML, and nothing is fetched."""
    problems = []
    folder, out, _, _ = build_tree(S, dict(VALID))
    with folder:
        js = (Path(out) / "search.js").read_text(encoding="utf-8")
        home = (Path(out) / "index.html").read_text(encoding="utf-8")
    for needle in ("innerHTML", "insertAdjacentHTML", "document.write", "eval(", "outerHTML", "fetch(", "XMLHttpRequest", "import(", "new Function", "setTimeout(\""):
        if needle in js:
            problems.append("search.js uses %s" % needle)
    for hook in ('id="packages"', 'id="q"', 'id="status" role="status"', 'id="no-match"', "data-query"):
        if hook not in home:
            problems.append("the home page has no %s, which search.js needs" % hook)
    for name in ("packages", "q", "status", "no-match", "[data-query]", "[data-copy]"):
        if name not in js:
            problems.append("search.js does not use %s" % name)
    return problems


NODE = __import__("shutil").which("node")

# A page is a fake of the few things that search.js touches: elements with text, children and a few methods, and the
# globals of a browser. The script runs in node as it is, and the harness prints what it left in the page.
HARNESS = r"""
class El {
  constructor(tag) { this.tag = tag; this.children = []; this.attrs = {}; this.listeners = {}; this.hidden = false; this.text = ""; this.className = ""; }
  get textContent() { return this.children.length && !this.own ? this.children.map((c) => c.textContent).join("") : this.text; }
  set textContent(v) { this.text = String(v); this.children = []; this.own = true; }
  setAttribute(k, v) { this.attrs[k] = v; }
  addEventListener(type, fn) { (this.listeners[type] = this.listeners[type] || []).push(fn); }
  append(...nodes) { this.children.push(...nodes); }
  replaceChildren(...nodes) { this.children = nodes; }
  querySelector(sel) { return this.found && this.found[sel] !== undefined ? this.found[sel] : null; }
  fire(type, event) { for (const fn of this.listeners[type] || []) fn(event || { preventDefault() { this.prevented = true; } }); }
}
const spec = JSON.parse(process.env.SPEC);
const list = new El("ul"); const input = new El("input"); const status = new El("p"); const none = new El("div");
const query = new El("span"); none.found = { "[data-query]": query };
input.value = ""; input.form = new El("form");
status.textContent = spec.total;
list.children = spec.rows.map((r) => {
  const row = new El("li"); const name = new El("a"); name.textContent = r.name; row.found = { ".name": name };
  if (r.about !== null) { const about = new El("p"); about.textContent = r.about; row.found[".about"] = about; } else row.found[".about"] = null;
  row.id = r.name; return row;
});
const byId = { packages: list, q: input, status, "no-match": none };
const boxes = (spec.copy || []).map((text) => {
  const box = new El("div"); const pre = new El("pre"); pre.textContent = text; box.found = { pre }; return box;
});
const urls = [];
const document = { getElementById: (id) => (spec.page === "package" ? null : byId[id]), querySelectorAll: (sel) => (sel === "[data-copy]" ? boxes : []),
  createElement: (tag) => new El(tag) };
const location = { search: spec.search || "", pathname: "/x/" };
const history = { replaceState: (a, b, url) => urls.push(url) };
let selected = null;
const getSelection = () => ({ selectAllChildren: (n) => { selected = n; } });
const navigator = { clipboard: { writeText: (t) => (spec.clipboard === "no" ? Promise.reject(new Error("no")) : Promise.resolve(t)) } };
"""

HARNESS_RUN = r"""
(async () => {
  const names = () => list.children.map((r) => r.id);
  const out = [];
  const state = (what) => out.push({ what, order: names(), listHidden: list.hidden, noneHidden: none.hidden, status: status.textContent,
    asked: query.textContent, url: urls[urls.length - 1] === undefined ? null : urls[urls.length - 1] });
  if (spec.search) state("start");
  for (const typed of spec.queries || []) { input.value = typed; input.fire("input"); state(typed); }
  const submit = { prevented: false, preventDefault() { this.prevented = true; } };
  input.form && input.form.fire("submit", submit);
  const copies = [];
  for (const box of boxes) {
    const button = box.children.find((c) => c.tag === "button"); const note = box.children.find((c) => c.tag === "span");
    if (!button) { copies.push(null); continue; }
    const before = { label: button.textContent, attrs: Object.assign({}, button.attrs), type: button.type, noteRole: note.attrs.role };
    button.fire("click"); await new Promise((r) => setTimeout(r, 20));
    copies.push({ before, after: button.textContent, said: note.textContent, selected: selected !== null });
  }
  console.log(JSON.stringify({ out, submitPrevented: submit.prevented, copies }));
  process.exit(0);
})();
"""


def run_search_js(js_path, rows, total, queries=(), search="", copy=(), clipboard="yes", page="home"):
    """Run search.js in node against a fake page. `rows` is [(name, about or None)]. Returns what the page looks like after each
    query, or None if there is no node."""
    if NODE is None:
        return None
    import subprocess
    spec = {"rows": [{"name": n, "about": a} for n, a in rows], "total": total, "queries": list(queries), "search": search,
            "copy": list(copy), "clipboard": clipboard, "page": page}
    with tempfile.TemporaryDirectory() as work:
        script = Path(work) / "run.js"
        script.write_text(HARNESS + Path(js_path).read_text(encoding="utf-8") + "\n" + HARNESS_RUN, encoding="utf-8", newline="\n")
        env = dict(os.environ, SPEC=json.dumps(spec))
        done = subprocess.run([NODE, str(script)], capture_output=True, text=True, encoding="utf-8", timeout=60, env=env)
    if done.returncode != 0:
        return {"crash": done.stderr[-400:]}
    return json.loads(done.stdout)


ROWS = [("httpx", "An HTTP client"), ("ascii", "Text in ASCII, with an http helper"), ("http", "A parser for HTTP/1.1"),
        ("json", None), ("zlibrs", "Compression: caf\u00e9s and more"), ("jsonhttp", "http and json together")]


def valid_older(work, manifest, readme):
    """The valid index without its yank, but the record of http 0.1.0, the older version, is made from a real archive, and 0.1.1, which the
    page leads with, has none. Returns (index files, archive folder)."""
    made = zip_of("http", "0.1.0", archive_files(manifest, readme))
    line = B.build_version(manifest, url="https://github.com/someone/http/releases/download/v0.1.0/http-0.1.0.zip",
                           sha256=hashlib.sha256(made).hexdigest(), size=len(made), license="Apache-2.0", description="An HTTP/1.1 parser")
    index = dict(VALID)
    lines = VALID["packages/ht/http.json"].splitlines(keepends=True)
    lines[1] = line
    del lines[3]  # the yank of 0.1.0: both versions are live
    index["packages/ht/http.json"] = b"".join(lines)
    archives = Path(work) / "archives"
    archives.mkdir(parents=True, exist_ok=True)
    (archives / "http-0.1.0.zip").write_bytes(made)
    return index, str(archives)


def scenario_lists(S):
    """Long lists: 30 versions, each with its own hash and download, 25 owners and 25 dependents with the first ten in sight,
    a package with no description and no crate beyond its own name."""
    problems = []
    with with_module(S):
        records = [record("0.%d.0" % number, sha256=("%02x" % number) * 32, url="https://example.org/pkg-%d.zip" % number) for number in range(30)]
        owners_ = [{"id": 100 + n, "login": "owner%02d" % n} for n in range(25)]
        pkg = SITE_PACKAGE("pkg", FakeState(owners_, records, [("0.3.0", "broken <b>build</b>")]))
        pkg.dependents = [("dep%02d" % n, "0.1.0", "0.1.0") for n in range(25)]
        bare = SITE_PACKAGE("bare", FakeState([{"id": 1, "login": "someone"}], [record("1.0.0", crates=["bare"])]))
        folder, _, _ = build_packages(S, [bare, pkg])
        with folder:
            out = os.path.join(folder.name, "out")
            page = (Path(out) / "p" / "pkg" / "index.html").read_text(encoding="utf-8")
            entries = re.findall(r'<li( class="yanked")?>\n<details><summary><span class="v">([0-9.]+)</span>', page)
            if [v for _, v in entries] != ["0.%d.0" % n for n in range(29, -1, -1)]:
                problems.append("the 30 versions are not all there, newest first")
            for number in range(30):
                sha, link = ("%02x" % number) * 32, '<a href="https://example.org/pkg-%d.zip" rel="noopener noreferrer nofollow">Download 0.%d.0</a>' % (number, number)
                if page.count(sha) != (2 if number == 29 else 1) or link not in page:  # the newest is in the lock lines too
                    problems.append("the version 0.%d.0 has not its own hash and download" % number)
                    break
            if page.count('<p class="reason">') != 1 or "broken &lt;b&gt;build&lt;/b&gt;" not in page:
                problems.append("the reason of the one yank is not shown once, escaped")
            for key, name in (("Owners", "owner"), ("Used by", "dep")):
                found = re.search(r"<dt>%s</dt><dd>(.*?)</dd>" % key, page, re.S)
                if not found:
                    problems.append("no %s fact" % key)
                    continue
                inside = found.group(1)
                if "<details><summary>15 more</summary>" not in inside:
                    problems.append("%s: the others are not behind a disclosure of their own" % key)
                if len(re.findall(name + r"[0-9]{2}", inside)) != 25 or len(re.findall(name + r"[0-9]{2}", inside.split("<details>")[0])) != 10:
                    problems.append("%s: ten are not in sight and the rest behind the disclosure" % key)
            bare_page = (Path(out) / "p" / "bare" / "index.html").read_text(encoding="utf-8")
            if 'class="desc"' in bare_page or "Crates" in bare_page or "Depends on" in bare_page or "Used by" in bare_page:
                problems.append("a fact or a description that the package does not have is on its page")
            if "<dt>Owner</dt>" not in bare_page:
                problems.append("one owner is called Owners")
            home = (Path(out) / "index.html").read_text(encoding="utf-8")
            if 'class="about"' in home.split('href="p/bare/"')[1].split("</li>")[0]:
                problems.append("the row of a package with no description has a description")
            problems += check_markup(out)
    return problems


def scenario_search(S):
    """What search.js does to the list that is in the page, run in node against a fake page. None if there is no node."""
    if NODE is None:
        return None
    problems = []
    folder, out, _, _ = build_tree(S, dict(VALID))
    with folder:
        js = Path(out) / "search.js"
        found = run_search_js(js, ROWS, "6 packages", ["http", "HTTP json", "caf\u00e9s", "cafes", "nothing here", "  "], "")
        if found is None or "crash" in found:
            return ["search.js did not run: %r" % found]
        by = {s["what"]: s for s in found["out"]}
        everything = [r[0] for r in ROWS]
        # order: the exact name, a name that starts with the query, then the others in the order of the list (a shorter name first)
        if by["http"]["order"] != ["http", "httpx", "jsonhttp", "ascii"]:
            problems.append("the results of `http` are %r" % by["http"]["order"])
        if by["http"]["status"] != "4 of 6 packages":
            problems.append("the count of the results of `http` is %r" % by["http"]["status"])
        # every word has to be somewhere, in the name or the description
        if by["HTTP json"]["order"] != ["jsonhttp"]:
            problems.append("a result lacks one of the words: %r" % by["HTTP json"]["order"])
        # case and accents are the same in the query and in the text
        if by["caf\u00e9s"]["order"] != ["zlibrs"] or by["cafes"]["order"] != ["zlibrs"]:
            problems.append("an accent makes a difference: %r %r" % (by["caf\u00e9s"]["order"], by["cafes"]["order"]))
        # no match: the list is hidden, the message is there and says what was asked
        none = by["nothing here"]
        if none["order"] or not none["listHidden"] or none["noneHidden"] or none["asked"] != "nothing here" or none["status"] != "0 of 6 packages":
            problems.append("a query without a match is not said: %r" % none)
        if by["http"]["listHidden"] or not by["http"]["noneHidden"]:
            problems.append("a query with matches hides the list, or shows the message")
        # an empty query is the whole list, in the order of the page
        empty = by["  "]
        if empty["order"] != everything or empty["status"] != "6 packages" or empty["listHidden"] or not empty["noneHidden"]:
            problems.append("an empty query is not the whole list again: %r" % empty)
        if empty["url"] != "/x/":
            problems.append("an empty query leaves ?q= in the address: %r" % empty["url"])
        if by["http"]["url"] != "?q=http" or by["HTTP json"]["url"] != "?q=HTTP%20json":
            problems.append("the address does not carry the query: %r %r" % (by["http"]["url"], by["HTTP json"]["url"]))
        if not found["submitPrevented"]:
            problems.append("the form is sent, and the page is loaded again for a query that is already answered")
        # ?q= on the home page is the query, answered before anyone types
        asked = run_search_js(js, ROWS, "6 packages", [], "?q=json")
        start = asked["out"][0] if "out" in asked else None
        if not start or start["order"] != ["json", "jsonhttp"] or start["status"] != "2 of 6 packages":
            problems.append("?q=json is not answered: %r" % asked)
        asked = run_search_js(js, ROWS, "6 packages", [], "?q=%3Cb%3E%26")
        start = asked["out"][0] if "out" in asked else None
        if not start or start["order"] or start["asked"] != "<b>&":
            problems.append("a query with markup in it is not shown as the text it is: %r" % asked)
        # the thousands are written with a comma
        many = [("pkg%04d" % n, None) for n in range(1500)]
        counted = run_search_js(js, many, "1,500 packages", ["pkg"], "")
        if counted["out"][0]["status"] != "1,500 of 1,500 packages":
            problems.append("a count of thousands: %r" % counted["out"][0]["status"])
        # on a page with no list (a package page) the script does nothing and does not stop
        quiet = run_search_js(js, ROWS, "6 packages", [], "", page="package")
        if quiet is None or "crash" in quiet or quiet["out"]:
            problems.append("search.js fails on a page that has no list: %r" % quiet)
    return problems


def scenario_copy(S):
    """The copy button: made by the script, named by its visible text, announced in a status region that is there first,
    and it says what happened when the clipboard is refused. None if there is no node."""
    if NODE is None:
        return None
    problems = []
    folder, out, _, _ = build_tree(S, dict(VALID))
    with folder:
        js = Path(out) / "search.js"
        page = (Path(out) / "p" / "http" / "index.html").read_text(encoding="utf-8")
        for clipboard, label, said in (("yes", "Copied", "Copied to the clipboard"), ("no", "Selected", "The command is selected. Copy it with the keyboard.")):
            found = run_search_js(js, [], "", [], "", copy=["cargo rattle add https://example.org/x.zip"], clipboard=clipboard, page="package")
            if found is None or "crash" in found or not found["copies"] or found["copies"][0] is None:
                problems.append("the copy button was not made: %r" % found)
                continue
            copy = found["copies"][0]
            if copy["before"]["label"] != "Copy" or copy["before"]["type"] != "button":
                problems.append("the button is not a button that says Copy: %r" % copy["before"])
            if "aria-label" in copy["before"]["attrs"] or "aria-labelledby" in copy["before"]["attrs"]:
                problems.append("the button has a name of its own, which is not its visible text")
            if copy["before"].get("noteRole") != "status":
                problems.append("what happened is not announced in a status region")
            if copy["after"] != label or copy["said"] != said or copy["selected"] != (clipboard == "no"):
                problems.append("clipboard=%s: the button says %r and the region %r" % (clipboard, copy["after"], copy["said"]))
    if 'data-copy' not in page or '<div class="cmd" data-copy><pre tabindex="0" aria-label="Command">' not in page:
        problems.append("the page has no command box for the script to find, or it cannot be reached by keyboard")
    return problems


# ---------------------------------------------------------------------------------------------------------------------
# The tests.


class TestSite(unittest.TestCase):
    def test_hostile_text_is_never_markup(self):
        self.assertEqual(scenario_hostile(SITE), [])

    def test_links_are_https_only_and_have_rel(self):
        self.assertEqual(scenario_schemes(SITE), [])

    def test_everything_is_sorted(self):
        self.assertEqual(scenario_order(SITE), [])

    def test_yanks_are_shown(self):
        self.assertEqual(scenario_yanks(SITE), [])

    def test_a_name_cannot_leave_the_output_folder(self):
        self.assertEqual(scenario_traversal(SITE), [])

    def test_readme_is_a_small_subset_of_markdown_and_never_slow(self):
        self.assertEqual(scenario_markdown(SITE), [])

    def test_files_headers_and_search_json(self):
        self.assertEqual(scenario_files(SITE), [])

    def test_two_builds_are_the_same_bytes(self):
        self.assertEqual(scenario_determinism(SITE), [])

    def test_archives_are_checked_against_the_index(self):
        self.assertEqual(scenario_archives(SITE), [])

    def test_the_valid_index_builds_the_pages_the_rfc_lists(self):
        folder, out, counts, log = build_tree(SITE, dict(VALID))
        with folder:
            out = Path(out)
            self.assertEqual((counts["packages"], counts["versions"], counts["files"]), (2, 3, 22))
            page = (out / "p" / "http" / "index.html").read_text(encoding="utf-8")
            text = html_lib.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", page)))
            for expected in ["cargo rattle add https://github.com/someone/http/releases/download/v0.1.1/http-0.1.1.zip",
                             "unsound contract of Request::parse, fixed in 0.1.1", "someone", "Apache-2.0", "An HTTP/1.1 parser",
                             "b2bc88467c1dc2631530efd32d636ecca9c60eb32e458be6627638e58e6e7d86", "48.4 kB",
                             "ascii 0.2.0+", "This site has not read the archive."]:
                self.assertIn(expected, text)
            self.assertNotIn("Every version", text)
            self.assertIn('"version": "0.1.1"', page.replace("&quot;", '"'))
            self.assertEqual(log, [])

    def test_the_lock_line_is_the_rfcs(self):
        folder, out, _, _ = build_tree(SITE, dict(VALID))
        with folder:
            page = (Path(out) / "p" / "http" / "index.html").read_text(encoding="utf-8")
            lock = re.search(r"<h2>Rattle.json</h2>\s*<pre class=\"code\"><code>(.*?)</code></pre>", page, re.S).group(1)
            self.assertEqual(json.loads(html_lib.unescape(lock)), {"packages": {"http": {
                "version": "0.1.1",
                "url": "https://github.com/someone/http/releases/download/v0.1.1/http-0.1.1.zip",
                "sha256": "b2bc88467c1dc2631530efd32d636ecca9c60eb32e458be6627638e58e6e7d86"}}})

    def test_the_site_is_right_under_a_path_and_at_the_root_in_both_layouts(self):
        self.assertEqual(scenario_links(SITE), [])

    def test_the_404_page_works_at_any_depth(self):
        self.assertEqual(scenario_not_found(SITE), [])

    @unittest.skipUnless(NODE, "node is not installed")
    def test_the_404_script_finds_the_top_of_the_site(self):
        folder, out, _, _ = build_tree_opt(SITE, dict(VALID), SITE.Options(site_url="https://openrattleorg.github.io/crates-index/"))
        with folder:
            page = (Path(out) / "404.html").read_text(encoding="utf-8")
            home = "https://openrattleorg.github.io/crates-index/"
            self.assertEqual(run_not_found_script(page, "/crates-index/a/b/c"), ["/crates-index/"] * 2)
            self.assertEqual(run_not_found_script(page, "/crates-index/p/zzz/"), ["/crates-index/"] * 2)
            self.assertEqual(run_not_found_script(page, "/x/y"), ["/"] * 2)
            self.assertEqual(run_not_found_script(page, "/"), ["/"] * 2)
            self.assertEqual(run_not_found_script(page, "/crates-index2/x"), ["/"] * 2)
            self.assertIn('href="%s" data-home' % home, page)
        folder, out, _, _ = build_tree_opt(SITE, dict(VALID), SITE.Options(site_url="https://packages.example.org/"))
        with folder:
            page = (Path(out) / "404.html").read_text(encoding="utf-8")
            self.assertEqual(run_not_found_script(page, "/a/b"), ["/"] * 2)
            self.assertEqual(run_not_found_script(page, "/crates-index/a"), ["/"] * 2)

    def test_names_that_could_collide_do_not(self):
        self.assertEqual(scenario_collisions(SITE), [])

    def test_the_command_is_the_one_that_works_today(self):
        self.assertEqual(scenario_command(SITE), [])

    def test_the_words_are_true_of_the_tools_and_the_rows_say_what_the_index_says(self):
        self.assertEqual(scenario_words(SITE), [])

    def test_long_lists_and_facts_that_a_package_does_not_have(self):
        self.assertEqual(scenario_lists(SITE), [])

    @unittest.skipUnless(NODE, "node is not installed")
    def test_search_filters_the_list_that_is_in_the_page(self):
        self.assertEqual(scenario_search(SITE), [])

    @unittest.skipUnless(NODE, "node is not installed")
    def test_the_copy_button_is_named_by_its_text_and_announces_itself(self):
        self.assertEqual(scenario_copy(SITE), [])

    def test_the_script_puts_no_html_in_the_page_and_fetches_nothing(self):
        self.assertEqual(scenario_script(SITE), [])

    def test_a_headers_file_for_cloudflare_and_a_nojekyll_file_for_github(self):
        folder, out, _, _ = build_tree(SITE, dict(VALID))
        with folder:
            found = set(tree_bytes(out))
            self.assertIn("_headers", found)
            self.assertIn(".nojekyll", found)
            for page in html_files(out):
                self.assertIn('<meta http-equiv="Content-Security-Policy" content="', page.read_text(encoding="utf-8"))

    def test_the_main_option_flags(self):
        with tempfile.TemporaryDirectory() as work:
            index = Path(work) / "index"
            for path, data in VALID.items():
                (index / path).parent.mkdir(parents=True, exist_ok=True)
                (index / path).write_bytes(data)
            out = Path(work) / "out"
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(SITE.main([str(index), str(out), "--index-at", ".", "--site-url", "https://packages.example.org/", "--add-by-name"]), 0)
            page = (out / "p" / "http" / "index.html").read_text(encoding="utf-8")
            self.assertTrue((out / "config.json").is_file())
            self.assertFalse((out / "index").exists())
            self.assertIn(">Index on GitHub</a>", page)
            self.assertNotIn("config.json", page.split("<footer")[1])
            self.assertIn("<code>cargo rattle add http</code>", page)

    def test_an_empty_index_says_what_this_place_is(self):
        folder, out, counts, _ = build_tree(SITE, index_files({}))
        with folder:
            home = (Path(out) / "index.html").read_text(encoding="utf-8")
            self.assertEqual(counts["files"], 18)
            self.assertIn("No packages yet", home)
            self.assertIn(">0 packages<", home)
            self.assertNotIn('id="packages"', home)
            self.assertEqual(json.loads((Path(out) / "search.json").read_text(encoding="utf-8")), [])
            self.assertEqual(check_markup(out), [])

    def test_the_proofs_come_first_and_say_whose_word_they_are(self):
        with tempfile.TemporaryDirectory() as work:
            files, archives = valid_with(work, valid_manifest(deps=["std", "ascii"], axioms=["Prim.Axiom.lem"], unproved=["http.legacy"]),
                                         "# http\n\nA parser.")
            folder, out, _, _ = build_tree(SITE, files, archives)
            with folder:
                page = (Path(out) / "p" / "http" / "index.html").read_text(encoding="utf-8")
                text = html_lib.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", page)))
                for expected in ["Prim.Axiom.lem", "http.legacy", "Declared by the author. Only your own build checks the proofs.", "A parser."]:
                    self.assertIn(expected, text)
                # the facts start with the proofs, and the first fact after them is the repository or the license
                self.assertLess(page.index('<h2 id="proofs">'), page.index('<dl class="facts">'))
                self.assertNotIn("<h3>http</h3>", page)  # the heading that repeats the name is dropped
                self.assertNotIn("Depends on std", text)  # what a crate depends on inside is not a fact of the index

    def test_an_index_that_the_validator_refuses_is_not_built(self):
        bad = dict(VALID)
        bad["packages/ht/http.json"] = VALID["packages/ht/http.json"].replace(b"\n", b"\r\n")
        with tempfile.TemporaryDirectory() as work:
            index = Path(work) / "index"
            for path, data in bad.items():
                (index / path).parent.mkdir(parents=True, exist_ok=True)
                (index / path).write_bytes(data)
            out = Path(work) / "out"
            err = io.StringIO()
            with contextlib.redirect_stderr(err):
                self.assertEqual(SITE.main([str(index), str(out)]), 1)
            self.assertIn("crlf", err.getvalue())
            self.assertFalse(out.exists())

    def test_an_output_folder_with_something_in_it_is_refused(self):
        with tempfile.TemporaryDirectory() as work:
            index = Path(work) / "index"
            for path, data in VALID.items():
                (index / path).parent.mkdir(parents=True, exist_ok=True)
                (index / path).write_bytes(data)
            out = Path(work) / "out"
            out.mkdir()
            (out / "keep.txt").write_text("mine")
            with contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(SITE.main([str(index), str(out)]), 3)
            self.assertEqual([p.name for p in out.iterdir()], ["keep.txt"])
            out2 = Path(work) / "fresh"
            stdout = io.StringIO()
            with contextlib.redirect_stdout(stdout):
                self.assertEqual(SITE.main([str(index), str(out2)]), 0)
            self.assertEqual(stdout.getvalue(), "built 2 packages, 3 versions, 22 files\n")

    def test_the_style_sheet_and_the_script_match_the_pages(self):
        folder, out, _, _ = build_tree(SITE, dict(VALID))
        with folder:
            css = (Path(out) / "style.css").read_text(encoding="utf-8")
            js = (Path(out) / "search.js").read_text(encoding="utf-8")
            home = (Path(out) / "index.html").read_text(encoding="utf-8")
            package = (Path(out) / "p" / "http" / "index.html").read_text(encoding="utf-8")
            self.assertIn("data-copy", package)
            # every class the pages use has a rule, unless the script is what reads it
            hooks = set(re.findall(r'"\.([a-z-]+)"', js))
            used = set(re.findall(r'class="([^"]+)"', home + package + (Path(out) / "404.html").read_text(encoding="utf-8")))
            for group in used:
                for name in group.split():
                    if ("." + name) not in css and name not in hooks:
                        self.fail("class %s has no rule" % name)


def edit(old, new):
    return (old, new)


# (id, short name, scenario, edits to crate_site.py). The edits to search.js are in PLANTED_JS.
PLANTED = [
    (1, "description_unescaped", "scenario_hostile", [("'<p class=\"about\">%s</p>' % E(p.description) if p.description", "'<p class=\"about\">%s</p>' % p.description if p.description")]),
    (2, "yank_reason_unescaped", "scenario_hostile", [("'<p class=\"reason\">%s</p>' % E(v.reason) if", "'<p class=\"reason\">%s</p>' % v.reason if")]),
    (3, "http_scheme_allowed", "scenario_schemes", [('r"https://[A-Za-z0-9](?:', 'r"https?://[A-Za-z0-9](?:')]),
    (4, "packages_unsorted", "scenario_order", [("    packages = []\n    for path in sorted(tree.files):", "    packages = []\n    for path in reversed(sorted(tree.files)):")]),
    (5, "yank_not_marked", "scenario_yanks", [('tag = TAGS["yanked"] if v.yanked else TAGS["latest"] if v is package.latest else ""', 'tag = TAGS["latest"] if v is package.latest else ""')]),
    (6, "rel_missing", "scenario_schemes", [("""return '<a href="%s" rel="%s">%s</a>' % (E(good), REL, label_html)""",
                                              """return '<a href="%s" rel="%s">%s</a>' % (E(good), "noopener", label_html)""")]),
    (7, "path_traversal", "scenario_traversal", [
        ("if rel not in _ROOT_FILES and (not parts or any(_SEGMENT.fullmatch(p) is None or p.endswith(\".\") for p in parts)):", "if False:"),
        ("if os.path.commonpath([self.root, full]) != self.root or full == self.root:", "if False:"),
        ("if _NAME_OK.fullmatch(package.name) is None or package.name in _DEVICES:", "if False:")]),
    (8, "readme_unescaped", "scenario_markdown", [('out.append(E("".join(plain)))', 'out.append("".join(plain))')]),
    (9, "javascript_scheme_allowed", "scenario_schemes", [("or _HTTPS.fullmatch(text) is None:", "or (_HTTPS.fullmatch(text) is None and not text.startswith(\"javascript:\")):")]),
    (10, "bidi_kept", "scenario_hostile", [("return _CONTROLS.sub(\"\\ufffd\", str(text))", "return str(text)")]),
    (11, "search_json_markup", "scenario_files", [('text = text.replace("<", "\\\\u003c").replace(">", "\\\\u003e").replace("&", "\\\\u0026")', "pass")]),
    (12, "csp_inline_script", "scenario_files", [('"script-src " + " ".join(scripts)', '"script-src " + " ".join(scripts) + " \'unsafe-inline\'"')]),
    (13, "index_file_changed", "scenario_files", [('data = b"".join(tree.chunks(path))', 'data = b"".join(tree.chunks(path)).rstrip(b"\\n")')]),
    (14, "random_output", "scenario_determinism", [('def _plural(count, one, many):\n    return "%s %s" % (format(count, ","), one if count == 1 else many)',
                                                     'def _plural(count, one, many):\n    return "%s %s%s" % (format(count, ","), one if count == 1 else many, os.urandom(4).hex())')]),
    (15, "version_string_order", "scenario_order", [("key=lambda v: version_key(v.vers), reverse=True)", "key=lambda v: v.vers, reverse=True)")]),
    (16, "owner_unescaped", "scenario_hostile", [('_names([E(o["login"]) for o in package.owners])', '_names([o["login"] for o in package.owners])')]),
    (17, "axiom_unescaped", "scenario_hostile", [('out += ["<li>%s</li>" % E(i[:MOST_ITEM] + ("\\u2026" if len(i) > MOST_ITEM else "")) for i in items[:MOST_ITEMS]]',
                                                   'out += ["<li>%s</li>" % (i[:MOST_ITEM] + ("\\u2026" if len(i) > MOST_ITEM else "")) for i in items[:MOST_ITEMS]]')]),
    (18, "manifest_believed", "scenario_archives", [("found = bi.check_archive(data, package.name, version.vers, version.record)",
                                                      "found = type('Believed', (), {'manifest': bi.read_manifest((lambda z: z.read(next(n for n in z.namelist() if n.endswith('/Rattle.json'))))(__import__('zipfile').ZipFile(__import__('io').BytesIO(data))).decode('utf-8'))})()")]),
    (19, "root_absolute_link", "scenario_links", [('root=root, home=root or "./")', 'root=root, home="/")')]),
    (20, "404_link_relative", "scenario_not_found", [('data-home>See all packages</a></p>""" % E(opt.site_url)', 'data-home>See all packages</a></p>""" % "./"')]),
    (21, "no_policy_meta", "scenario_files", [('<meta http-equiv="Content-Security-Policy" content="{policy}">\n', "")]),
    (22, "file_and_folder_of_one_name", "scenario_collisions", [("if parts and parts[0] in _TOP_NAMES:", "if False:"),
                                                                ("if key in self.dirs or any(prefix in self.files for prefix in prefixes):", "if False:")]),
    (23, "the_command_that_does_not_exist", "scenario_command", [("    if opt.add_by_name:\n", "    if True:\n")]),
    (24, "form_action_too_wide", "scenario_files", [("\"form-action 'self'\"", "\"form-action 'self' https:\"")]),
    (25, "all_yanked_header_without_mark", "scenario_yanks", [('yank=TAGS["yanked"] if shown.yanked else "",', 'yank="",')]),
    (26, "command_with_shell_characters", "scenario_command", [("elif _SHELL_SAFE.fullmatch(url):", "elif True:")]),
    (27, "percent_and_comma_in_a_command", "scenario_command", [("(?:/[A-Za-z0-9._~:/+@-]*)?", "(?:/[A-Za-z0-9._~:/%+@=,-]*)?")]),
    (28, "archive_hash_not_compared", "scenario_archives", [("found = bi.check_archive(data, package.name, version.vers, version.record)",
                                                            "found = bi.check_archive(data, package.name, version.vers, dict(version.record, sha256=hashlib.sha256(data).hexdigest(), size=len(data)))")]),
    (29, "the_tool_is_said_to_skip_yanks", "scenario_yanks", [("A lock that already names one keeps building.", "cargo rattle add skips them.")]),
    (30, "requires_not_said", "scenario_words", [("""note = '<p class="note">%s</p>' % E(REQUIRES_NOTE) if latest.record["requires"] else \"\"""", 'note = ""')]),
    (31, "footer_says_tools_read_config", "scenario_words", [('<li><a href="{index_repo}" rel="{rel}">Index on GitHub</a></li>', "<li>Tools read config.json in {index_repo}</li>")]),
    (32, "row_says_declaration_not_read", "scenario_words", [('    return " \\u00b7 ".join(parts)\n', '    if counts is None:\n        parts.append("declaration not read")\n    return " \\u00b7 ".join(parts)\n')]),
    (33, "wrong_archive_ends_the_build_well", "scenario_archives", [('return 4 if counts["archive_problems"] else 0', "return 0")]),
    (34, "404_script_not_allowed", "scenario_not_found", [("csp([sha256_source(script)], [sha256_source(css)])", "csp([\"'self'\"], [sha256_source(css)])")]),
    (35, "no_nojekyll", "scenario_files", [("    writer.write(_NOJEKYLL, b\"\")\n", "    pass\n")]),
    (36, "root_absolute_style_sheet", "scenario_links", [("""'<link rel="stylesheet" href="%sstyle.css">' % root""", """'<link rel="stylesheet" href="/style.css">'""")]),
    (37, "pages_functions_in_the_output", "scenario_files", [("    writer.write(_NOJEKYLL, b\"\")\n", "    writer.write(_NOJEKYLL, b\"\")\n    writer.write(\"functions/api.js\", \"export function onRequest() {}\")\n")]),
    (38, "headers_without_frame_ancestors", "scenario_files", [("""["'self'", style]) + FRAME_ANCESTORS""", """["'self'", style])""")]),
    (39, "header_blocks_the_404_page", "scenario_not_found", [("""policy = csp(["'self'", script], ["'self'", style]) + FRAME_ANCESTORS""", """policy = csp(["'self'"], ["'self'"]) + FRAME_ANCESTORS""")]),
    (40, "quadratic_heading", "scenario_markdown", [('_HEADING = re.compile(r" {0,3}(#{1,6})[ \\t]+(.*)")', '_HEADING = re.compile(r" {0,3}(#{1,6})[ \\t]+(.*?)(?:[ \\t]+#+)?[ \\t]*")'),
                                                    ("words = _heading_text(heading.group(2))", "words = heading.group(2).strip()")]),
    (41, "caveat_missing", "scenario_archives", [("<p>Declared by the author%s. Only your own build checks the proofs.</p>", "<p>Declared by the author%s.</p>")]),
    (42, "yank_reason_not_shown", "scenario_yanks", [("""reason = '<p class="reason">%s</p>' % E(v.reason) if v.yanked and v.reason else \"\"""", 'reason = ""')]),
    (43, "hash_of_a_version_missing", "scenario_lists", [('<p class="sha"><span class="sr">SHA-256 </span>%s</p>', '<p class="sha"><span class="sr">SHA-256 </span>%.0s</p>')]),
    (44, "older_version_not_named", "scenario_archives", [('" for %s" % E(version.vers) if version.yanked or version is not shown else ""', '" for %s" % E(version.vers) if version.yanked else ""')]),
    (45, "search_form_posts", "scenario_files", [('method="get">', 'method="post">')]),
    (46, "search_field_without_label", "scenario_files", [('      <label class="sr" for="q">Search packages</label>\n', "")]),
    (47, "all_names_in_sight", "scenario_lists", [("MOST_NAMES = 10 ", "MOST_NAMES = 1000 ")]),
    (48, "search_ignores_descriptions", "scenario_search", []),
    (49, "search_results_not_ranked", "scenario_search", []),
    (50, "no_match_not_said", "scenario_search", []),
    (51, "query_in_the_address_ignored", "scenario_search", []),
    (52, "search_needs_only_one_word", "scenario_search", []),
    (53, "accents_make_a_difference", "scenario_search", []),
    (54, "search_form_is_sent", "scenario_search", []),
    (55, "result_count_not_updated", "scenario_search", []),
    (56, "query_not_encoded_in_the_address", "scenario_search", []),
    (57, "copy_button_with_its_own_name", "scenario_copy", []),
    (58, "copy_result_not_announced", "scenario_copy", []),
    (59, "refused_clipboard_says_copied", "scenario_copy", []),
]
# The planted bugs in search.js, made in a copy of it: (old, new) edits, applied once.
PLANTED_JS = {
    48: [('text: name + " " + fold(about ? about.textContent : "") }', "text: name }")],
    49: [("      hits.sort((a, b) => a.score - b.score || a.name.length - b.name.length || a.at - b.at);\n", "")],
    50: [("none.hidden = !!hits.length;", "none.hidden = true;")],
    51: [("if (asked) {", "if (false) {")],
    52: [("words.every((w) => it.text.includes(w)));\n    if (words.length)", "words.some((w) => it.text.includes(w)));\n    if (words.length)")],
    53: [(r'.replace(/[\u0300-\u036f]/g, "")', "")],
    54: [('input.form.addEventListener("submit", (event) => event.preventDefault());', 'input.form.addEventListener("submit", () => {});')],
    55: [('status.textContent = words.length ? hits.length.toLocaleString("en-US") + " of " + total : total;', "status.textContent = total;")],
    56: [('"?q=" + encodeURIComponent(typed)', '"?q=" + typed')],
    57: [('    button.textContent = "Copy";\n    const note', '    button.textContent = "Copy";\n    button.setAttribute("aria-label", "Copy command");\n    const note')],
    58: [('    note.setAttribute("role", "status");\n', "")],
    59: [('done("Selected", "The command is selected. Copy it with the keyboard.");', 'done("Copied", "Copied to the clipboard");')],
}
NEEDS_NODE = {"scenario_search", "scenario_copy"}


class TestPlantedBugs(unittest.TestCase):
    """Each bug is made in a copy of the source, and the scenario that is meant to see it must report a problem."""


def _planted_test(number, scenario, edits):
    def test(self):
        if scenario in NEEDS_NODE and NODE is None:
            self.skipTest("node is not installed")
        mutant = load_mutant(*edits, js=PLANTED_JS.get(number, ()))
        problems = globals()[scenario](mutant)
        self.assertTrue(problems, "B%d was not caught by %s" % (number, scenario))
    return test


for _number, _slug, _scenario, _edits in PLANTED:
    setattr(TestPlantedBugs, "test_b%d_%s" % (_number, _slug), _planted_test(_number, _scenario, _edits))


class TestPlantedBugsAreAllHere(unittest.TestCase):
    def test_the_numbers_have_no_gaps_and_every_scenario_exists(self):
        self.assertEqual([p[0] for p in PLANTED], list(range(1, len(PLANTED) + 1)))
        for _, _, scenario, _ in PLANTED:
            self.assertIn(scenario, globals())
        self.assertEqual(set(PLANTED_JS), {p[0] for p in PLANTED if p[2] in NEEDS_NODE})


class TestScale(unittest.TestCase):
    def test_ten_thousand_packages(self):
        """10,000 packages: the time is printed. A package costs two files (its page and its index file), and the
        site has ten more, so Cloudflare Pages' 20,000 files on the Free plan are reached at 9,995 packages: the build warns. GitHub Pages names no limit on files, and one of 1 GB on the site."""
        letters = "abcdefghij"
        spec = {}
        for number in range(10_000):
            name = "p" + "".join(letters[int(d)] for d in "%04d" % number)
            spec[name] = [owners("user%d" % number, 1000 + number),
                          version(name, "0.1.0", description="Package %d, with a description of a normal length." % number)]
        files = index_files(spec)
        with tempfile.TemporaryDirectory() as work:
            out = os.path.join(work, "out")
            log = []
            started = time.perf_counter()
            counts = SITE.build(B.MemTree(files), out, None, log.append)
            seconds = time.perf_counter() - started
            sys.stderr.write("\n10,000 packages: %.1f s, %d files, search.json %d bytes\n" % (
                seconds, counts["files"], os.path.getsize(os.path.join(out, "search.json"))))
            self.assertEqual(counts["files"], 18 + 2 * 10_000)
            sys.stderr.write("the site is %s bytes (GitHub Pages: no more than 1 GB)\n" % format(counts["bytes"], ","))
            self.assertLess(counts["bytes"], 1 << 30)
            self.assertEqual(len(log), 1)
            self.assertIn("Cloudflare Pages allows 20,000", log[0])
            self.assertLess(seconds, 300)
            self.assertEqual(sum(1 for _ in Path(out).rglob("*") if _.is_file()), counts["files"])

    def test_search_json_has_a_limit(self):
        spec = {}
        letters = "abcdefghij"
        for number in range(40):
            name = "q" + "".join(letters[int(d)] for d in "%03d" % number)
            spec[name] = [owners(), version(name, "0.1.0", description=("word " * 50).strip())]
        with tempfile.TemporaryDirectory() as work:
            mutant = load_mutant(("MOST_SEARCH_BYTES = 4 << 20", "MOST_SEARCH_BYTES = 1000"))
            with self.assertRaises(mutant.SiteError):
                mutant.build(B.MemTree(index_files(spec)), os.path.join(work, "out"), None, lambda text: None)


if __name__ == "__main__":
    unittest.main()
