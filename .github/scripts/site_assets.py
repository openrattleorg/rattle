"""Give every stylesheet and script the page loads a ?v= of its own content hash.

site/_headers lets the browser and Cloudflare's edge keep .css and .js for a
day, while the HTML is kept five minutes. Without a version in the address a
new page can arrive with yesterday's stylesheet: that is how the hidden
"Skip to the content" link showed at the top left after a deploy. With the
hash in the address, a changed file is a new address and is fetched at once.

    python3 .github/scripts/site_assets.py          rewrite the links
    python3 .github/scripts/site_assets.py --check  fail if one is stale
"""
import hashlib
import pathlib
import re
import sys

import subjects

SITE = pathlib.Path(__file__).resolve().parents[2] / "site"
LINK = re.compile(r'((?:href|src)=")/([\w.-]+\.(?:css|js))(?:\?v=[0-9a-f]*)?(")')


def versioned(text):
    def swap(m):
        digest = hashlib.sha256((SITE / m.group(2)).read_bytes()).hexdigest()[:10]
        return f"{m.group(1)}/{m.group(2)}?v={digest}{m.group(3)}"
    return LINK.sub(swap, text)


def main(check):
    stale = []
    for page in subjects.some("site-assets", "pages (site/*.html)", sorted(SITE.glob("*.html"))):
        old = page.read_text(encoding="utf-8")
        new = versioned(old)
        if new != old:
            stale.append(page.name)
            if not check:
                page.write_text(new, encoding="utf-8")
    if check and stale:
        print("stale asset versions in " + ", ".join(stale)
              + ": run python3 .github/scripts/site_assets.py", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main("--check" in sys.argv[1:]))
