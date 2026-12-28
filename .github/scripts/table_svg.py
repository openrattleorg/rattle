"""Draw a table as an SVG that shrinks with the page.

GitHub cuts the styles out of a README and puts a scroll bar under every table
wider than the page, which on a phone is nearly all of them. The owner (22 Dec
2026): no table may scroll sideways, on the site or on GitHub, and a picture is
fine there. So support_matrix.py draws the README's tables with this and the
site keeps the same tables as text; each picture links to its text.

An SVG cannot measure its text, so words wrap by the widths below, which are a
little generous for the fonts the systems use. A cell is (state, text, small):
the state is a coloured dot or "", the small words go under the text.
"""
from xml.sax.saxutils import escape

WIDTH = 800
STATES = ("yes", "dev", "no", "na")
SIZE, SMALL, PAD = 14, 12, 6
DOT = 15  # the room a dot takes, its gap included
STYLE = """
svg{font-family:-apple-system,BlinkMacSystemFont,"Segoe UI","Noto Sans",Helvetica,Arial,sans-serif;font-size:14px}
.bg{fill:#fff}.head,.odd{fill:#f6f8fa}.t{fill:#1f2328}.b{font-weight:600}.s{fill:#59636e;font-size:12px}
.l{stroke:#d1d9e0;fill:none}.yes{fill:#1a9c46}.dev{fill:#e3b008}.no{fill:#d1242f}
.na{fill:none;stroke:#818b98;stroke-width:1.5}
@media(prefers-color-scheme:dark){.bg{fill:#0d1117}.head,.odd{fill:#151b23}.t{fill:#f0f6fc}.s{fill:#9198a1}
.l{stroke:#3d444d}.yes{fill:#3fb950}.dev{fill:#f2cc60}.no{fill:#f85149}}
""".replace("\n", "")


def width(text, size=SIZE, bold=False):
    """About how wide the text is drawn, rounded up."""
    total = 0
    for c in text:
        if c in "iIjl.,:;'|!()[]/ ":
            total += .32
        elif c in "frt-":
            total += .42
        elif c in "mwMW@%":
            total += .88
        elif c.isupper():
            total += .68
        elif ord(c) > 0x2000:
            total += 1.1
        else:
            total += .56
    return total * size * (1.07 if bold else 1)


def wrap(text, room, size=SIZE, bold=False):
    """The text in lines no wider than room; a word that is too long breaks after _ : / . or anywhere."""
    lines, line = [], ""
    for word in text.split(" "):  # a no-break space stays
        longer = f"{line} {word}" if line else word
        if width(longer, size, bold) <= room:
            line = longer
            continue
        if line:
            lines.append(line)
        while width(word, size, bold) > room:
            fits = max([n for n in range(1, len(word)) if width(word[:n], size, bold) <= room], default=1)
            soft = max((n for n in range(1, fits + 1) if word[n - 1] in "_:/.-"), default=0)
            cut = soft if soft > fits // 3 else fits
            lines.append(word[:cut])
            word = word[cut:]
        line = word
    return [*lines, line] if line or not lines else lines


def draw(title, heads, rows, widths=None, dense=False):
    """The table as SVG text. heads: the column names; rows: one list of cells each, the first is the row's name.

    dense: smaller letters, for a table of nine columns that must stay upright.
    """
    count, base, little, pad, dot = len(heads), *((12, 11, 4, 13) if dense else (SIZE, SMALL, PAD, DOT))
    widths = widths or [150] + [(WIDTH - 150) / (count - 1)] * (count - 1)
    if len(widths) != count or abs(sum(widths) - WIDTH) > .5:
        raise ValueError(f"{title}: the widths {widths} do not make {WIDTH} for {count} columns")
    left = [sum(widths[:i]) for i in range(count + 1)]
    grid = [[("", h, "") for h in heads], *rows]
    out, top = [], 0
    little_size = f' style="font-size:{little}px"' if dense else ""  # the sheet's own size wins over an attribute
    for n, row in enumerate(grid):
        if len(row) != count:
            raise ValueError(f"{title}: a row has {len(row)} cells, not {count}")
        cells = []
        for i, (state, text, small) in enumerate(row):
            if state and state not in STATES:
                raise ValueError(f"{title}: unknown state {state!r}")
            bold, room = n == 0 or i == 0, widths[i] - 2 * pad
            big = wrap(text, room - (dot if state else 0), base if n else little + 1, bold) if text else []
            cells.append((state, big, wrap(small, room, little) if small else [], bold))
        height = max(18 * len(big) + 15 * len(small) for _, big, small, _ in cells) + 2 * PAD
        if n == 0 or n % 2 == 0:
            out.append(f'<rect class="{"odd" if n else "head"}" y="{top}" width="{WIDTH}" height="{height}"/>')
        for i, (state, big, small, bold) in enumerate(cells):
            x, y = round(left[i] + pad, 1), top + PAD + 13
            if state:
                out.append(f'<circle class="{state}" cx="{x + 5:g}" cy="{y - 5}" r="{4.3 if state == "na" else 5}"/>')
            for text in big:
                size = f' font-size="{base}"' if n and dense else "" if n else f' font-size="{little + 1}"'
                out.append(f'<text class="t{" b" if bold else ""}"{size} x="{x + (dot if state else 0):g}" y="{y}">{escape(text)}</text>')
                y += 18
            for text in small:
                out.append(f'<text class="s"{little_size} x="{x:g}" y="{y - 1}">{escape(text)}</text>')
                y += 15
        top += height
        out.append(f'<path class="l" d="M0 {top - .5:g}H{WIDTH}"/>')
    out += [f'<path class="l" d="M{min(max(x, .5), WIDTH - .5):g} 0V{top}"/>' for x in left]
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{top}" viewBox="0 0 {WIDTH} {top}" role="img">'
            f"<title>{escape(title)}</title><style>{STYLE}</style>"
            f'<rect class="bg" width="{WIDTH}" height="{top}"/><path class="l" d="M0 .5H{WIDTH}"/>\n' + "\n".join(out) + "\n</svg>\n")
