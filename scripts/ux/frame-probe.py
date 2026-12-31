#!/usr/bin/env python3
"""Pixel probe for scripts/ux (stdlib only; decodes 8-bit RGB/RGBA PNGs).

  frame-probe.py size   FILE          -> "W H"
  frame-probe.py pixel  FILE X Y      -> "R G B"
  frame-probe.py ground FILE          -> "R G B" at the top bar's own fill
  frame-probe.py diff   A B SCALE    -> "same" | "alike W H" | "different W H"
                                         (task 090: W H = the bounding box of
                                         the differing pixels, physical px;
                                         "alike" means the box is the size of a
                                         text caret, which iced blinks, so two
                                         frames that are alike show the same
                                         screen. Task 123, D-110: that size is
                                         held in LOGICAL px and multiplied by
                                         SCALE, the scale the frames were
                                         rendered at — the NESTED output's, which
                                         is not the host's. SCALE is required: a
                                         missing, unparsable or non-positive one
                                         exits 4 and says so, never a default.)
                                         Needs Pillow; exits 3 without it.
  frame-probe.py check               -> exit 0 if `diff` can run, 3 if Pillow is missing
  frame-probe.py count  FILE R G B [TOL] -> number of pixels within TOL (default 6)
                                         per channel of R,G,B — e.g. how many
                                         pixels of a preset's primary colour
                                         (the keyboard ring) a frame carries

The "ground" point is inside the top bar (`panel_style`), between its status
chips and its buttons, at 62% of the width and 4.5% of the height — present
on every workspace screen at every window size and scale this directory
drives, and a different colour in each of the four theme presets.
"""
import struct
import sys
import zlib
from fractions import Fraction


def header(path):
    """-> (data, width, height, bytes per pixel), reading IHDR only."""
    data = open(path, "rb").read()
    if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
        sys.exit(f"{path}: not a PNG")
    w, h, depth, ct = struct.unpack(">IIBB", data[16:26])
    if depth != 8 or ct not in (2, 6) or data[28] != 0:
        sys.exit(f"{path}: only 8-bit non-interlaced RGB/RGBA supported")
    return data, w, h, 3 if ct == 2 else 4


def load(path, upto=None):
    """Decode rows 0..upto-1 (all rows when upto is None) and stop there.

    PNG filters make a row depend on the one above it, so decoding always
    starts at row 0 — but nothing below the last row asked for is needed,
    and the unfilter loop is where the time goes (pure Python, per byte).
    """
    data, w, h, bpp = header(path)
    stride = w * bpp
    count = h if upto is None else min(upto, h)
    need = count * (stride + 1)
    inflate, raw, pos = zlib.decompressobj(), bytearray(), 8
    while pos < len(data) and len(raw) < need:
        (n,) = struct.unpack(">I", data[pos : pos + 4])
        kind, body = data[pos + 4 : pos + 8], data[pos + 8 : pos + 8 + n]
        pos += 12 + n
        if kind == b"IDAT":
            raw += inflate.decompress(body, need - len(raw))
    if len(raw) < need:
        sys.exit(f"{path}: truncated PNG")
    prev, rows, p = bytearray(stride), [], 0
    for _ in range(count):
        f, line = raw[p], bytearray(raw[p + 1 : p + 1 + stride])
        p += 1 + stride
        for i in range(stride):
            a = line[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if f == 1:
                line[i] = (line[i] + a) & 255
            elif f == 2:
                line[i] = (line[i] + b) & 255
            elif f == 3:
                line[i] = (line[i] + (a + b) // 2) & 255
            elif f == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                line[i] = (line[i] + pr) & 255
        rows.append(line)
        prev = line
    return w, h, bpp, rows


def pixel(path, x, y):
    _, w, h, bpp = header(path)
    if not (0 <= x < w and 0 <= y < h):
        sys.exit(f"{path}: ({x},{y}) outside {w}x{h}")
    rows = load(path, upto=y + 1)[3]
    return tuple(rows[y][x * bpp : x * bpp + 3])


# The caret is a thin full-line-height bar: 1 or 2 physical pixels wide (it
# lands on a fractional x) and about 21 tall at a scale of 1.2. The stem of
# a typed "l" is 2 x 14 there: found live in task 090, where a width-only tolerance
# took a typed "l" for a caret blink. So a difference is a caret only if it is
# narrow AND as tall as a text line. A glyph taller than the floor and no wider than
# the caret ("|", a descending bar) would still be taken for one, and so would any
# caret in a field with a line shorter than the floor (README: what a wait cannot see).
#
# THE BOUNDS ARE LOGICAL PIXELS, scaled by the frames' own scale (task 123, D-110). They
# were 2, 16 and 48 *physical* pixels, which is right at 1.2 and nowhere else: at the
# 200% combination (nested scale 2.4) the same caret is 2-4 wide and ~42 tall, `w <= 2`
# failed, and a blinking caret read as a redraw that never held still (task 122's death).
# 5/3, 40/3 and 40 logical are exactly 2, 16 and 48 at 1.2, so every answer at 1.2 is
# unchanged; at 2.4 they are 4, 32 and 96, and all THREE move: a width-only scaling would
# take the 4 x 28 stem of a typed "l" for a caret (28 >= 16), where the height floor at 32
# keeps it different. Fractions, so 5/3 x 6/5 is 2 and not 2.0000000000000004.
CARET_MAX_W = Fraction(5, 3)
CARET_MIN_H = Fraction(40, 3)
CARET_MAX_H = Fraction(40)


def parse_scale(text):
    """The scale the frames were rendered at: a positive decimal, or exit 4 saying what was not one."""
    try:
        scale = Fraction(text)
    except (ValueError, ZeroDivisionError):
        scale = None
    if scale is None or scale <= 0:
        sys.stderr.write(
            f"frame-probe: diff needs the nested output's scale as a positive number, got {text!r}; "
            "it does not guess one (D-110)\n"
        )
        sys.exit(4)
    return scale


def diff(a, b, scale):
    try:
        from PIL import Image, ImageChops
    except ImportError:
        sys.exit(3)
    ia, ib = Image.open(a).convert("RGB"), Image.open(b).convert("RGB")
    if ia.size != ib.size:
        return f"different {ia.size[0]}x{ia.size[1]} vs {ib.size[0]}x{ib.size[1]}"
    box = ImageChops.difference(ia, ib).getbbox()
    if box is None:
        return "same"
    w, h = box[2] - box[0], box[3] - box[1]
    caret = w <= CARET_MAX_W * scale and CARET_MIN_H * scale <= h <= CARET_MAX_H * scale
    return f"{'alike' if caret else 'different'} {w} {h}"


def main():
    if sys.argv[1] == "check":
        # Task 118: can `diff` run at all? Exit 0 yes, 3 no (Pillow is not installed).
        try:
            import PIL  # noqa: F401
        except ImportError:
            sys.exit(3)
        return
    if sys.argv[1] == "diff":
        # The scale is parsed before anything else is looked at, so a call without one is
        # refused even when Pillow is missing or the frames are identical.
        scale = parse_scale(sys.argv[4]) if len(sys.argv) > 4 else parse_scale("")
        print(diff(sys.argv[2], sys.argv[3], scale))
        return
    cmd, path = sys.argv[1], sys.argv[2]
    if cmd == "size":
        _, w, h, _ = header(path)
        print(w, h)
    elif cmd == "pixel":
        print(*pixel(path, int(sys.argv[3]), int(sys.argv[4])))
    elif cmd == "ground":
        _, w, h, _ = header(path)
        print(*pixel(path, int(w * 0.62), int(h * 0.045)))
    elif cmd == "count":
        r, g, b = (int(v) for v in sys.argv[3:6])
        tol = int(sys.argv[6]) if len(sys.argv) > 6 else 6
        _, _, bpp, rows = load(path)
        n = 0
        for line in rows:
            for x in range(0, len(line), bpp):
                if (
                    abs(line[x] - r) <= tol
                    and abs(line[x + 1] - g) <= tol
                    and abs(line[x + 2] - b) <= tol
                ):
                    n += 1
        print(n)
    else:
        sys.exit(__doc__)


main()
