#!/usr/bin/env python3
"""Writes the fixed JPEG files of image/src/jpeg/tests.rt, and the pixels
Pillow reads from them, into that file between its GENERATED FIXTURES lines.

Each file is written by another encoder: Pillow 13 (libjpeg-turbo), or
ImageMagick's `convert` for the sampling factors Pillow cannot ask for. The
pixels are what Pillow reads, as RGB, turned upright by the EXIF
orientation as ImageOps.exif_transpose does. Run it again to make them
anew:

    python3 stack/image/jpeg_fixtures.py [path/to/src/jpeg/tests.rt]
"""

import io
import os
import struct
import subprocess
import sys
import tempfile

from PIL import Image, ImageDraw, ImageOps

HERE = os.path.dirname(os.path.abspath(__file__))
TESTS = os.path.join(HERE, "src", "jpeg", "tests.rt")
BEGIN = "// BEGIN GENERATED FIXTURES"
END = "// END GENERATED FIXTURES"

# A size that is not a multiple of 8 or 16 either way.
W, H = 17, 11


def picture(mode="RGB"):
    """Gradients in every channel, a hard-edged red square and a blue ring,
    so that upsampling and edges both show."""
    img = Image.new("RGB", (W, H))
    px = img.load()
    for y in range(H):
        for x in range(W):
            px[x, y] = (15 * x, 255 - 23 * y, (37 * x + 53 * y) % 256)
    d = ImageDraw.Draw(img)
    d.rectangle([2, 2, 6, 5], fill=(230, 20, 30))
    d.ellipse([9, 3, 15, 9], outline=(20, 40, 220), width=2)
    return img.convert(mode)


def pillow(img, **opts):
    buf = io.BytesIO()
    img.save(buf, "JPEG", **opts)
    return buf.getvalue()


def magick(img, *args):
    with tempfile.TemporaryDirectory() as tmp:
        src, dst = os.path.join(tmp, "in.png"), os.path.join(tmp, "out.jpg")
        img.save(src)
        subprocess.run(["convert", src, *args, dst], check=True)
        with open(dst, "rb") as f:
            return f.read()


def pixels(data):
    img = ImageOps.exif_transpose(Image.open(io.BytesIO(data)))
    rgb = img.convert("RGB")
    return rgb.width, rgb.height, rgb.tobytes()


def hex_literal(data, indent):
    """A Rust string literal of hex digits, split over lines with `\\`."""
    text = data.hex()
    lines = [text[i:i + 100] for i in range(0, len(text), 100)] or [""]
    pad = " " * indent
    return '"' + ("\\\n" + pad).join(lines) + '"'


def fixture(name, doc, data):
    w, h, rgb = pixels(data)
    return (f"/// {doc}\n"
            f"const {name}: Fixture = Fixture {{\n"
            f"    width: {w},\n"
            f"    height: {h},\n"
            f"    file: {hex_literal(data, 10)},\n"
            f"    rgb: {hex_literal(rgb, 9)},\n"
            f"}};\n")


def exif(orientation, big_endian):
    """An APP1 EXIF body whose first directory holds only the orientation."""
    e = ">" if big_endian else "<"
    tiff = (b"MM\0*" if big_endian else b"II*\0") + struct.pack(e + "I", 8)
    tiff += struct.pack(e + "H", 1) + struct.pack(e + "HHIHH", 0x0112, 3, 1, orientation, 0)
    tiff += struct.pack(e + "I", 0)
    return b"Exif\0\0" + tiff


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else TESTS
    img = picture()
    exif6 = Image.Exif()
    exif6[0x0112] = 6
    icc = bytes(range(200)) * 2  # Not a real profile: carried, never read.
    parts = [
        fixture("GREY", "One component, from Pillow.", pillow(picture("L"), quality=85)),
        fixture("YCC_444", "YCbCr 4:4:4, from Pillow.", pillow(img, quality=85, subsampling=0)),
        fixture("YCC_422", "YCbCr 4:2:2, from Pillow.", pillow(img, quality=85, subsampling=1)),
        fixture("YCC_420", "YCbCr 4:2:0, from Pillow.", pillow(img, quality=85, subsampling=2)),
        fixture("PROGRESSIVE", "Progressive 4:2:0 with optimised tables, from Pillow.",
                pillow(img, quality=85, subsampling=2, progressive=True, optimize=True)),
        fixture("RESTARTS", "4:4:4 with a restart marker after every MCU (RST0 to RST4), from Pillow.",
                pillow(img, quality=85, subsampling=0, restart_marker_blocks=1)),
        fixture("ADOBE_RGB", "RGB, not YCbCr, as an Adobe APP14 transform of 0 says, from Pillow.",
                pillow(img, quality=90, subsampling=0, keep_rgb=True)),
        fixture("WITH_ICC", "4:2:0 with a 400-byte ICC profile (bytes 0 to 199 twice), from Pillow.",
                pillow(img, quality=85, icc_profile=icc)),
        fixture("ROTATED", "EXIF orientation 6 (turn 90 degrees clockwise to show), from Pillow.",
                pillow(img, quality=85, exif=exif6.tobytes())),
        fixture("YCC_411", "YCbCr 4:1:1 (luma 4x1), from ImageMagick.",
                magick(img, "-sampling-factor", "4x1,1x1,1x1", "-quality", "85")),
        fixture("YCC_440", "YCbCr 4:4:0 (luma 1x2), progressive, from ImageMagick.",
                magick(img, "-sampling-factor", "1x2,1x1,1x1", "-quality", "85", "-interlace", "plane")),
    ]
    cmyk = pillow(Image.new("CMYK", (8, 8), (10, 20, 30, 40)), quality=90)
    parts.append(f"/// Four components (CMYK), from Pillow.\nconst CMYK: &str = {hex_literal(cmyk, 4)};\n")

    # One small picture, and the pixels Pillow shows for each orientation.
    small = Image.new("RGB", (4, 3))
    small.putdata([(60 * (i % 4), 100 * (i // 4), 255 - 20 * i) for i in range(12)])
    base = pillow(small, quality=100, subsampling=0)
    parts.append("/// A 4x3 picture at quality 100, 4:4:4, from Pillow, to which the tests add\n"
                 f"/// EXIF segments.\nconst SMALL: &str = {hex_literal(base, 4)};\n")
    rows = []
    for orientation in range(1, 9):
        with_exif = base[:2] + b"\xff\xe1" + (len(exif(orientation, False)) + 2).to_bytes(2, "big") + \
            exif(orientation, False) + base[2:]
        w, h, rgb = pixels(with_exif)
        rows.append(f"    ({w}, {h}, \"{rgb.hex()}\"),")
    parts.append("/// The size and pixels Pillow shows for SMALL with each EXIF orientation 1 to 8.\n"
                 "const SMALL_ORIENTED: [(u32, u32, &str); 8] = [\n" + "\n".join(rows) + "\n];\n")

    generated = (f"{BEGIN}\n// Written by jpeg_fixtures.py with Pillow {Image.__version__}; run it again rather than\n"
                 f"// editing these by hand.\n\n" + "\n".join(parts) + END)
    with open(path) as f:
        text = f.read()
    start, end = text.index(BEGIN), text.index(END) + len(END)
    with open(path, "w") as f:
        f.write(text[:start] + generated + text[end:])
    print(f"wrote {len(parts)} fixtures into {path}")


if __name__ == "__main__":
    main()
