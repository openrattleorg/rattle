# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Inspect the HTML and headers produced by the crate-site tests."""
import re
from html.parser import HTMLParser
from pathlib import Path


ALLOWED_TAGS = set("""html head meta title link body a nav div span ul ol li main header footer section h1 h2 h3 h4 h5 h6
p dl dt dd pre code strong em noscript img button script style br form input label details summary aside""".split())
ALLOWED_ATTRS = set("""class href rel id src alt width height lang charset name content type crossorigin data-copy data-query
data-home http-equiv aria-label aria-labelledby for hidden role placeholder defer action method autocomplete autocapitalize
spellcheck maxlength tabindex""".split())
RELATIVE = re.compile(r"[A-Za-z0-9._/#-]*")
BIDI = re.compile("[\u200b-\u200f\u202a-\u202e\u2066-\u2069\ufeff]")


class Scan(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.problems, self.text, self.anchors, self.titles = [], [], [], []
        self.metas, self.head_tags, self.inline, self.refs, self.ids = [], [], {}, [], set()
        self._in_title = False
        self._open = None
        self._in_head = False
        self.forms, self.labels, self.inputs, self.headings = [], set(), [], []
        self._naming = []  # [tag, attrs, text] of the links, buttons and summaries that are open
        self._heading = None
        self.id_list = []

    def _start(self, tag, attrs):
        if tag not in ALLOWED_TAGS:
            self.problems.append("a tag that the page has no use for: <%s>" % tag)
        names = [k for k, _ in attrs]
        for key, value in attrs:
            if key not in ALLOWED_ATTRS:
                self.problems.append("an attribute that the page has no use for: %s=%r on <%s>" % (key, (value or "")[:30], tag))
        values = dict(attrs)
        if tag == "head":
            self._in_head = True
        elif tag == "body":
            self._in_head = False
        if self._in_head and tag != "head":
            self.head_tags.append((tag, values))
        if values.get("id"):
            self.ids.add(values["id"])
            self.id_list.append(values["id"])
        if tag == "form":
            self.forms.append(values)
        elif tag == "label":
            self.labels.add(values.get("for"))
        elif tag == "input":
            self.inputs.append(values)
        elif tag in ("h1", "h2", "h3", "h4", "h5", "h6"):
            self._heading = [tag, []]
        if tag in ("a", "button", "summary"):
            self._naming.append([tag, values, []])
        elif tag == "img" and self._naming and values.get("alt"):
            self._naming[-1][2].append(values["alt"])
        if tag == "meta":
            self.metas.append(values)
        if tag in ("script", "style"):
            self._open = tag
            self.inline.setdefault(tag, [])
            if tag == "script" and values.get("src"):
                if not RELATIVE.fullmatch(values["src"]):
                    self.problems.append("a script that is not a file of the site")
                self.refs.append(values["src"])
                self._open = None
        if tag == "form":
            self.refs.append(values.get("action") or "")
        if tag == "a":
            href = values.get("href") or ""
            self.anchors.append(href)
            self.refs.append(href)
            if "data-home" in values:
                pass  # the 404 page's link to the site's own address, which the script then repoints
            elif href.startswith("https://"):
                if not {"noopener", "noreferrer", "nofollow"} <= set((values.get("rel") or "").split()):
                    self.problems.append("an outside link without rel noopener noreferrer nofollow: %s" % href[:60])
            elif href.startswith("//") or not RELATIVE.fullmatch(href):
                self.problems.append("a link that is neither https:// nor a path of the site: %r" % href[:60])
        if tag == "link":
            href = values.get("href") or ""
            self.refs.append(href)
            if not RELATIVE.fullmatch(href):
                self.problems.append("a <link> to %r" % href[:60])
        if tag == "img":
            self.refs.append(values.get("src") or "")
            if not RELATIVE.fullmatch(values.get("src") or ""):
                self.problems.append("an image from outside the site")
        if "style" in names:
            self.problems.append("an inline style")
        self._in_title = tag == "title"

    def handle_starttag(self, tag, attrs):
        self._start(tag, attrs)

    def handle_startendtag(self, tag, attrs):
        self._start(tag, attrs)

    def handle_endtag(self, tag):
        self._in_title = False
        if self._heading and self._heading[0] == tag:
            self.headings.append((tag, "".join(self._heading[1]).strip()))
            self._heading = None
        if self._naming and self._naming[-1][0] == tag:
            _, values, text = self._naming.pop()
            if not "".join(text).strip() and not values.get("aria-label") and not values.get("aria-labelledby"):
                self.problems.append("a <%s> with no name for a screen reader: %r" % (tag, (values.get("href") or "")[:40]))
        if tag in ("script", "style"):
            self._open = None
        if tag == "head":
            self._in_head = False

    def handle_data(self, data):
        if self._open:
            self.inline[self._open].append(data)
            return
        self.text.append(data)
        for entry in self._naming:
            entry[2].append(data)
        if self._heading:
            self._heading[1].append(data)
        if self._in_title:
            self.titles.append(data)


def html_files(out):
    return sorted(Path(out).rglob("*.html"))


def scan(path):
    scanner = Scan()
    scanner.feed(Path(path).read_text(encoding="utf-8"))
    scanner.close()
    return scanner


def policy_of(scanner):
    """The directives of a page's meta policy: {name: [sources]}, or None if it has none."""
    found = [m.get("content") for m in scanner.metas if (m.get("http-equiv") or "").lower() == "content-security-policy"]
    if len(found) != 1:
        return None
    return {d.split()[0]: d.split()[1:] for d in found[0].split(";") if d.strip()}


def sha_source(text):
    import base64
    import hashlib
    return "'sha256-%s'" % base64.b64encode(hashlib.sha256(text.encode("utf-8")).digest()).decode("ascii")


def check_policy(name, scanner):
    """The policy of a page: there is one, it is the first thing in the head after the charset, it has no directive that a
    meta element ignores, no unsafe source, and an inline script or style is allowed by its hash and nothing else."""
    problems = []
    directives = policy_of(scanner)
    if directives is None:
        return ["%s: no Content-Security-Policy meta element, or more than one" % name]
    tags = [t for t, _ in scanner.head_tags]
    first = next((i for i, (t, v) in enumerate(scanner.head_tags) if t == "meta" and (v.get("http-equiv") or "").lower() == "content-security-policy"), None)
    if first is None or any(t in ("link", "script", "style", "title") for t in tags[:first]):
        problems.append("%s: the policy does not come before every link, script and style" % name)
    for forbidden in ("frame-ancestors", "report-uri", "sandbox"):
        if forbidden in directives:
            problems.append("%s: %s in a meta policy, where it is ignored" % (name, forbidden))
    flat = " ".join(" ".join(v) for v in directives.values())
    if "unsafe-inline" in flat or "unsafe-eval" in flat or "data:" in flat or "*" in flat.replace("'self'", ""):
        problems.append("%s: the policy has unsafe-inline, unsafe-eval, data: or a wildcard" % name)
    for tag, key in (("script", "script-src"), ("style", "style-src")):
        texts = ["".join(t) for t in [scanner.inline.get(tag, [])]] if scanner.inline.get(tag) else []
        hashes = [x for x in directives.get(key, []) if x.startswith("'sha256-")]
        if texts and hashes != [sha_source(texts[0])]:
            problems.append("%s: the inline %s is not allowed by exactly its own hash" % (name, tag))
        if not texts and hashes:
            problems.append("%s: a hash for an inline %s that is not there" % (name, tag))
    if "'self'" in directives.get("script-src", []) and scanner.inline.get("script"):
        problems.append("%s: an inline script on a page that allows 'self' scripts" % name)
    return problems


def parse_policy(text):
    return {d.split()[0]: d.split()[1:] for d in text.split(";") if d.strip()}


def check_headers_file(out):
    """`_headers`: one rule, `/*`, within Cloudflare's limits, with the pages' policy and `frame-ancestors`. Each page's
    meta policy may only ask for what the header allows too (both are enforced at once), so a page is never blocked by
    the one and never freed by the other."""
    problems = []
    out = Path(out)
    text = (out / "_headers").read_text(encoding="utf-8") if (out / "_headers").is_file() else ""
    rules = [line for line in text.splitlines() if line and not line.startswith(("#", " ", "\t"))]
    if rules != ["/*"]:
        problems.append("_headers has the rules %r, expected one, /*" % rules)
    if any(len(line) > 2000 for line in text.splitlines()):
        problems.append("_headers has a line of more than 2,000 characters, Cloudflare's limit")
    found = re.findall(r"^\s+Content-Security-Policy: (.*)$", text, re.M)
    if len(found) != 1:
        return problems + ["_headers has %d Content-Security-Policy lines" % len(found)]
    header = parse_policy(found[0])
    if header.get("frame-ancestors") != ["'none'"]:
        problems.append("_headers has frame-ancestors %r, expected 'none'" % header.get("frame-ancestors"))
    flat = found[0]
    if "unsafe-inline" in flat or "unsafe-eval" in flat or "data:" in flat or "*" in flat.replace("'self'", ""):
        problems.append("the header policy has unsafe-inline, unsafe-eval, data: or a wildcard")
    for need in ("X-Content-Type-Options: nosniff", "X-Frame-Options: DENY", "Referrer-Policy:"):
        if need not in text:
            problems.append("_headers lacks %s" % need)
    for page in html_files(out):
        meta = policy_of(scan(page))
        for key, sources in (meta or {}).items():
            if not set(sources) <= set(header.get(key, [])):
                problems.append("%s: %s allows %r, which the header policy does not" % (page.relative_to(out).as_posix(), key, sorted(set(sources) - set(header.get(key, [])))))
    return problems


def check_controls(name, scanner):
    """What a keyboard and a screen reader meet: ids once, the skip link has its target, one h1, every field has a label
    and every form is a GET form to a page of the site (the CSP's `form-action 'self'` allows nothing else)."""
    problems = []
    if len(scanner.id_list) != len(set(scanner.id_list)):
        problems.append("%s: an id is used twice" % name)
    if "main" not in scanner.ids:
        problems.append("%s: the skip link has no target" % name)
    if [h for h, _ in scanner.headings].count("h1") != 1:
        problems.append("%s: not exactly one h1" % name)
    for field in scanner.inputs:
        if not field.get("id") or field["id"] not in scanner.labels:
            problems.append("%s: a field with no label" % name)
    for form in scanner.forms:
        action = form.get("action") or ""
        if (form.get("method") or "").lower() != "get" or not RELATIVE.fullmatch(action) or action.startswith("//"):
            problems.append("%s: a form that is not a GET form to a page of the site: %r" % (name, action))
    return problems


def check_markup(out):
    """Problems of every page below `out`: tags, attributes, links, scripts, policy, direction characters, names."""
    problems = []
    for path in html_files(out):
        scanner = scan(path)
        name = path.relative_to(out).as_posix()
        problems += ["%s: %s" % (name, p) for p in scanner.problems]
        problems += check_controls(name, scanner)
        problems += check_policy(name, scanner)
        if any("<" in t and re.search(r"<(script|img|svg|iframe)", t, re.I) for t in scanner.titles):
            problems.append("%s: markup in the title" % name)
        if BIDI.search(path.read_text(encoding="utf-8")):
            problems.append("%s: a direction or zero-width character" % name)
    return problems
