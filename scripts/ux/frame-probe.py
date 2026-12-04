#!/usr/bin/env python3
"""Pixel probe for scripts/ux (stdlib only; decodes 8-bit RGB/RGBA PNGs).

  frame-probe.py size   FILE          -> "W H"
  frame-probe.py pixel  FILE X Y      -> "R G B"
  frame-probe.py ground FILE          -> "R G B" at the top bar's own fill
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


def main():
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
