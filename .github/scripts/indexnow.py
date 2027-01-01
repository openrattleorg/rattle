#!/usr/bin/env python3
"""Tell search engines (Bing, Yandex and the AI answers built on them) that the
page changed, through IndexNow. The key is public by design: the file
site/<key>.txt on the site proves the site is ours.

Usage: indexnow.py SITE_DIR   (a built site with sitemap.xml and the key file)
Never fails a publish: a refused ping prints a warning and exits 0.
"""
import json
import re
import sys
import urllib.request
from pathlib import Path
from urllib.parse import urlsplit

ENDPOINT = "https://api.indexnow.org/indexnow"


def key(site):
    """The IndexNow key: the one site/*.txt whose name is 32 hex digits and holds itself."""
    for f in sorted(Path(site).glob("*.txt")):
        if re.fullmatch(r"[0-9a-f]{32}", f.stem) and f.read_text().strip() == f.stem:
            return f.stem
    raise SystemExit("indexnow: no key file (32 hex digits .txt holding its own name) in the site")


def urls(site):
    return re.findall(r"<loc>\s*([^<\s]+)\s*</loc>", (Path(site) / "sitemap.xml").read_text())


def bodies(site):
    """One request for each host of the sitemap: IndexNow refuses addresses outside the host it names."""
    k, by_host = key(site), {}
    for u in urls(site):
        by_host.setdefault(urlsplit(u).hostname, []).append(u)
    return [{"host": h, "key": k, "keyLocation": f"https://{h}/{k}.txt", "urlList": us} for h, us in sorted(by_host.items())]


def main(argv):
    if len(argv) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    for b in bodies(argv[0]):
        req = urllib.request.Request(ENDPOINT, data=json.dumps(b).encode(), method="POST",
                                     headers={"Content-Type": "application/json; charset=utf-8"})
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                print(f"IndexNow {b['host']}: HTTP {r.status}")
        except Exception as e:  # a ping is a hint; never fail the publish over it
            print(f"::warning::IndexNow ping failed for {b['host']}: {e}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
