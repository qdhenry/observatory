"""Draws app/assets/icon.png, the icon of the browser app: `python3 -I app/assets/icon.py`.

The icon is this project's own drawing, made by this file and taken from nowhere: a square with
round corners in the theme's `primary` (app/theme.json, the light set), and on it a white ring with
a white dot in its middle. It is a plain mark, not a logo: PRODUCT.md records that Observatory has
no logo yet. When it gets one, replace the PNG and remove this file.

`app/nsh.json` names the PNG as `icon.web`. `nsh package --target web` resizes it to 32 pixels
(the page's icon), 180, 192 and 512, so the ring and the dot are thick enough to show at 32.

The file needs no package: it writes the PNG with `zlib` alone. Each pixel's cover of a shape is
worked out from its distance to the shape's edge, so the edges are smooth. The output is the same
bytes on every run.
"""

import json
import struct
import zlib
from pathlib import Path

SIZE = 1024
HERE = Path(__file__).resolve().parent
PRIMARY = json.loads((HERE.parent / "theme.json").read_text(encoding="utf-8"))["cssVars"]["light"]["primary"]
FILL = tuple(int(PRIMARY[at : at + 2], 16) for at in (1, 3, 5))
MARK = (255, 255, 255)

CORNER = 224.0
RING_RADIUS = 288.0
RING_WIDTH = 104.0
DOT_RADIUS = 84.0


def cover(distance: float) -> float:
    """How much of a pixel a shape covers, from the pixel's distance to the shape's edge (inside is negative)."""
    return min(1.0, max(0.0, 0.5 - distance))


def square(x: float, y: float) -> float:
    """The distance to the square with round corners that fills the canvas."""
    half = SIZE / 2
    dx = abs(x - half) - (half - CORNER)
    dy = abs(y - half) - (half - CORNER)
    outside = (max(dx, 0.0) ** 2 + max(dy, 0.0) ** 2) ** 0.5
    return outside + min(max(dx, dy), 0.0) - CORNER


def mark(x: float, y: float) -> float:
    """The distance to the ring or the dot, whichever is nearer."""
    from_centre = ((x - SIZE / 2) ** 2 + (y - SIZE / 2) ** 2) ** 0.5
    ring = abs(from_centre - RING_RADIUS) - RING_WIDTH / 2
    dot = from_centre - DOT_RADIUS
    return min(ring, dot)


def chunk(kind: bytes, data: bytes) -> bytes:
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


def main() -> None:
    rows = bytearray()
    for row in range(SIZE):
        rows.append(0)
        for column in range(SIZE):
            x, y = column + 0.5, row + 0.5
            alpha = cover(square(x, y))
            white = cover(mark(x, y))
            rows.extend(round(FILL[at] + (MARK[at] - FILL[at]) * white) for at in range(3))
            rows.append(round(255 * alpha))
    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(bytes(rows), 9)) + chunk(b"IEND", b"")
    (HERE / "icon.png").write_bytes(png)


if __name__ == "__main__":
    main()
