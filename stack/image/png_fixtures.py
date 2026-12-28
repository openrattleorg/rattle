#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Writes the fixed PNG files of src/png/tests.rt, and the pixels they hold,
into that file between its GENERATED FIXTURES lines.

Each file is written here from samples picked for it, in every colour type,
bit depth and interlacing, with every filter type used in turn and the
pixel data split over several IDAT chunks, so the files cover what an
encoder may do. The pixels each should read as are worked out from the
samples, and checked against two other decoders before they are written:
Pillow (for files of at most 8 bits a sample, which it reads exactly) and
ImageMagick (for all, as 8-bit RGBA). Run it again to make them anew:

    python3 stack/image/png_fixtures.py [path/to/src/png/tests.rt]
"""

import io
import os
import struct
import subprocess
import sys
import tempfile
import zlib

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
TESTS = os.path.join(HERE, "src", "png", "tests.rt")
BEGIN = "// BEGIN GENERATED FIXTURES"
END = "// END GENERATED FIXTURES"

# Not a multiple of 8 either way, so Adam7 has passes of uneven sizes.
W, H = 11, 7

ADAM7 = [(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)]
CHANNELS = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


def paeth(a, b, c):
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    return a if pa <= pb and pa <= pc else b if pb <= pc else c


def filter_row(kind, row, prev, step):
    out = bytearray()
    for i, x in enumerate(row):
        a = row[i - step] if i >= step else 0
        b = prev[i]
        c = prev[i - step] if i >= step else 0
        guess = [0, a, b, (a + b) // 2, paeth(a, b, c)][kind]
        out.append((x - guess) & 0xFF)
    return bytes([kind]) + bytes(out)


def pack(samples, depth):
    """One row's samples as bytes, most significant bits first."""
    if depth == 16:
        return b"".join(struct.pack(">H", s) for s in samples)
    if depth == 8:
        return bytes(samples)
    out, acc, n = bytearray(), 0, 0
    for s in samples:
        acc = (acc << depth) | s
        n += depth
        if n == 8:
            out.append(acc)
            acc, n = 0, 0
    if n:
        out.append(acc << (8 - n))
    return bytes(out)


def png(samples, colour, depth, interlaced=False, before=(), idat_parts=3):
    """A file of the samples (rows of pixels of tuples), every filter type
    used in turn, its pixel data in `idat_parts` IDAT chunks."""
    h, w = len(samples), len(samples[0])
    step = max(1, CHANNELS[colour] * depth // 8)
    passes = ADAM7 if interlaced else [(0, 0, 1, 1)]
    raw, turn = b"", 0
    for x0, y0, dx, dy in passes:
        rows = [[samples[y][x] for x in range(x0, w, dx)] for y in range(y0, h, dy)]
        rows = [r for r in rows if r]
        prev = None
        for r in rows:
            line = pack([s for px in r for s in px], depth)
            prev = prev or bytes(len(line))
            raw += filter_row(turn % 5, line, prev, step)
            turn += 1
            prev = line
    packed = zlib.compress(raw, 9)
    cut = [len(packed) * i // idat_parts for i in range(idat_parts + 1)]
    out = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, depth, colour, 0, 0, int(interlaced)))
    for kind, data in before:
        out += chunk(kind, data)
    for i in range(idat_parts):
        out += chunk(b"IDAT", packed[cut[i]:cut[i + 1]])
    return out + chunk(b"IEND", b"")


def to8(v, depth):
    if depth == 16:
        return (v * 255 + 32767) // 65535
    return v * 255 // ((1 << depth) - 1)


def pattern(w, h, channels, depth, seed):
    top = (1 << depth) - 1
    return [[tuple((x * 37 + y * 101 + c * 59 + seed) * 2654435761 % (top + 1) for c in range(channels))
             for x in range(w)] for y in range(h)]


def rgba(samples, colour, depth, palette=None, trns=None):
    out = bytearray()
    for row in samples:
        for px in row:
            if colour == 0:
                g = to8(px[0], depth)
                out += bytes([g, g, g, 0 if trns == px else 255])
            elif colour == 2:
                out += bytes([to8(v, depth) for v in px]) + bytes([0 if trns == px else 255])
            elif colour == 3:
                i = px[0]
                out += bytes(palette[i]) + bytes([trns[i] if trns and i < len(trns) else 255])
            elif colour == 4:
                g = to8(px[0], depth)
                out += bytes([g, g, g, to8(px[1], depth)])
            else:
                out += bytes([to8(v, depth) for v in px])
    return bytes(out)


def magick_rgba(data):
    """The pixels ImageMagick reads, as 16-bit RGBA (little-endian), rounded to 8 bits here:
    its own `-depth 8` rounds down, where this crate rounds to the nearest."""
    with tempfile.TemporaryDirectory() as tmp:
        path = os.path.join(tmp, "in.png")
        with open(path, "wb") as f:
            f.write(data)
        out = subprocess.run(["convert", path, "-depth", "16", "rgba:-"], check=True, capture_output=True).stdout
    return bytes(to8(v, 16) for (v,) in struct.iter_unpack("<H", out))


def checked(name, data, want, depth):
    got = magick_rgba(data)
    assert got == want, f"{name}: ImageMagick reads other pixels"
    if depth <= 8:
        assert Image.open(io.BytesIO(data)).convert("RGBA").tobytes() == want, f"{name}: Pillow reads other pixels"
    return data, want


def cases():
    out = []
    for depth in (1, 2, 4, 8, 16):
        s = pattern(W, H, 1, depth, depth)
        out.append((f"GREY_{depth}", f"Grey, {depth} bits.", *checked(f"grey {depth}", png(s, 0, depth), rgba(s, 0, depth), depth)))
    for colour, name in ((2, "RGB"), (4, "GREY_ALPHA"), (6, "RGBA")):
        for depth in (8, 16):
            s = pattern(W, H, CHANNELS[colour], depth, colour)
            out.append((f"{name}_{depth}", f"Colour type {colour}, {depth} bits.",
                        *checked(f"{name} {depth}", png(s, colour, depth), rgba(s, colour, depth), depth)))
    for depth in (1, 2, 4, 8):
        n = 1 << depth
        palette = [((i * 73) % 256, (i * 151 + 7) % 256, (i * 199 + 13) % 256) for i in range(n)]
        trns = [(i * 97) % 256 for i in range(max(1, n // 2))]
        s = pattern(W, H, 1, depth, 3)
        data = png(s, 3, depth, before=[(b"PLTE", b"".join(bytes(p) for p in palette)), (b"tRNS", bytes(trns))])
        out.append((f"PALETTE_{depth}", f"A palette of {n} colours, {depth} bits, the first half with alpha.",
                    *checked(f"palette {depth}", data, rgba(s, 3, depth, palette, trns), depth)))
    # Transparency by a colour key.
    s = pattern(W, H, 3, 8, 9)
    key = s[3][4]
    data = png(s, 2, 8, before=[(b"tRNS", struct.pack(">HHH", *key))])
    out.append(("RGB_KEY", "RGB, 8 bits, whose tRNS makes one colour transparent.",
                *checked("rgb key", data, rgba(s, 2, 8, trns=key), 8)))
    s = pattern(W, H, 1, 16, 5)
    key = s[2][2]
    data = png(s, 0, 16, before=[(b"tRNS", struct.pack(">H", *key))])
    out.append(("GREY_16_KEY", "Grey, 16 bits, whose tRNS makes one value transparent.",
                *checked("grey 16 key", data, rgba(s, 0, 16, trns=key), 16)))
    # Interlaced.
    for colour, depth, name in ((6, 8, "RGBA_8"), (0, 2, "GREY_2"), (2, 16, "RGB_16"), (3, 4, "PALETTE_4")):
        s = pattern(W, H, CHANNELS[colour], depth, 11)
        before, palette = [], None
        if colour == 3:
            palette = [((i * 31) % 256, (i * 67) % 256, (i * 113) % 256) for i in range(16)]
            before = [(b"PLTE", b"".join(bytes(p) for p in palette))]
        data = png(s, colour, depth, interlaced=True, before=before)
        out.append((f"ADAM7_{name}", f"Colour type {colour}, {depth} bits, interlaced.",
                    *checked(f"adam7 {name}", data, rgba(s, colour, depth, palette), depth)))
    # Interlaced and smaller than the first pass's step, so some passes are empty.
    s = pattern(3, 2, 4, 8, 12)
    out.append(("ADAM7_TINY", "RGBA, 8 bits, interlaced, 3 × 2: four of the seven passes are empty.",
                *checked("adam7 tiny", png(s, 6, 8, interlaced=True, idat_parts=1), rgba(s, 6, 8), 8)))
    return out


def rust(name, doc, data, want):
    def lit(b, indent):
        text = b.hex()
        lines = [text[i:i + 100] for i in range(0, len(text), 100)] or [""]
        return '"' + ("\\\n" + " " * indent).join(lines) + '"'
    w, h = struct.unpack(">II", data[16:24])
    return (f"/// {doc}\nconst {name}: Fixture = Fixture {{\n    width: {w},\n    height: {h},\n"
            f"    file: {lit(data, 10)},\n    rgba: {lit(want, 10)},\n}};\n")


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else TESTS
    all_cases = cases()
    body = "\n".join(rust(*c) for c in all_cases)
    names = ", ".join(c[0] for c in all_cases)
    generated = (f"{BEGIN}\n// Written by png_fixtures.py, checked against Pillow {Image.__version__} and ImageMagick;\n"
                 f"// run it again rather than editing these by hand.\n\n{body}\nconst ALL: &[(&str, Fixture)] = &[\n"
                 + "".join(f"    (\"{c[0]}\", {c[0]}),\n" for c in all_cases) + f"];\n{END}\n")
    with open(path) as f:
        text = f.read()
    if BEGIN in text:
        start, end = text.index(BEGIN), text.index(END) + len(END) + 1
        text = text[:start] + generated + text[end:]
    else:
        text = text.rstrip("\n") + "\n\n" + generated
    with open(path, "w") as f:
        f.write(text)
    print(f"{len(all_cases)} fixtures: {names}")


if __name__ == "__main__":
    main()
