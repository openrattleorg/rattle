"""Fail when the page's FAQ structured data and its visible questions differ.

Search engines ignore (or penalize) FAQ markup that isn't on the page, so
every Question in the JSON-LD must be a visible question with the same
answer text, and the other way round.

Usage: site_faq.py [PAGE]   (default site/index.html)
"""
import html
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VISIBLE = re.compile(r"<tr><td><strong>(.*?)</strong></td><td>(.*?)</td></tr>")


PAGES = ("site/index.html", "site/faq/index.html")  # the pages that hold questions


def marked(page):
    block = re.search(r'<script type="application/ld\+json">(.*?)</script>', page, re.S).group(1)
    for node in json.loads(block)["@graph"]:
        if node.get("@type") == "FAQPage":
            return {q["name"]: q["acceptedAnswer"]["text"] for q in node["mainEntity"]}
    return {}


def shown(page):
    text = lambda s: html.unescape(re.sub(r"<[^>]+>", "", s))
    return {text(q): text(a) for q, a in VISIBLE.findall(page)}


def problems(page):
    m, s = marked(page), shown(page)
    out = [f"in the markup but not on the page: {q}" for q in m if q not in s]
    out += [f"on the page but not in the markup: {q}" for q in s if q not in m]
    out += [f"answers differ: {q}" for q in m if q in s and m[q] != s[q]]
    return out


def main(argv):
    found = False
    for rel in argv or PAGES:
        for msg in problems((ROOT / rel).read_text(encoding="utf-8")):
            print(f"::error file={rel}::FAQ {msg}")
            found = True
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
