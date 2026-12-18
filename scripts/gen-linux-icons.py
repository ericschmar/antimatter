#!/usr/bin/env python3
"""Make the Linux desktop icon set from icon.iconset/icon_512x512.png.

The macOS icon is an opaque square with a flat beige background (and a small
generator watermark in the bottom-right corner); on the Linux desktop a window
icon wants a transparent background. The background connected to the border is
made transparent, the watermark is dropped, and the anti-aliased rim is
decontaminated (its colour comes from the nearest solid logo pixel, its alpha
from how far the original pixel was from the background toward that colour)
so no beige fringe shows on a dark panel.

usage: scripts/gen-linux-icons.py   (writes crates/antimatter-app/assets/linux/icons)

Needs Pillow (`pip install Pillow`) and the macOS icon at icon.iconset/icon_512x512.png.
Install the result into the desktop with scripts/install-linux-desktop.py.
"""
import pathlib
from collections import deque
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "icon.iconset/icon_512x512.png"
OUT = ROOT / "crates/antimatter-app/assets/linux/icons/hicolor"
SIZES = [16, 32, 48, 64, 128, 256, 512]
BG = (233, 230, 223)
FLOOD = 28   # colour distance still treated as background-connected
RING = 3     # how far from a solid pixel an edge pixel may lie


def dist(c):
    return max(abs(c[0] - BG[0]), abs(c[1] - BG[1]), abs(c[2] - BG[2]))


def edist(a, b):
    return sum((a[i] - b[i]) ** 2 for i in range(3)) ** 0.5


im = Image.open(SRC).convert("RGBA")
px = im.load()
assert px is not None
w, h = im.size

# Drop the generator watermark bottom-right (outside the logo's bounding box).
for y in range(h):
    for x in range(w):
        if x < 80 or x > 432 or y < 78 or y > 434:
            px[x, y] = (*BG, 255)

# Background connected to the picture's border: the ring outside the logo only.
seen = [[False] * w for _ in range(h)]
q = deque()
for x in range(w):
    for y in (0, h - 1):
        if not seen[y][x] and dist(px[x, y]) <= FLOOD:
            seen[y][x] = True
            q.append((x, y))
for y in range(h):
    for x in (0, w - 1):
        if not seen[y][x] and dist(px[x, y]) <= FLOOD:
            seen[y][x] = True
            q.append((x, y))
while q:
    x, y = q.popleft()
    for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
        if 0 <= nx < w and 0 <= ny < h and not seen[ny][nx] and dist(px[nx, ny]) <= FLOOD:
            seen[ny][nx] = True
            q.append((nx, ny))

# Nearest solid pixel's colour for the edge ring (BFS out from the solid mass).
nearest = [[None] * w for _ in range(h)]
q = deque()
for y in range(h):
    for x in range(w):
        if not seen[y][x]:
            nearest[y][x] = (0, px[x, y][:3])
            q.append((x, y))
while q:
    x, y = q.popleft()
    d, col = nearest[y][x]
    if d >= RING:
        continue
    for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
        if 0 <= nx < w and 0 <= ny < h and nearest[ny][nx] is None:
            nearest[ny][nx] = (d + 1, col)
            q.append((nx, ny))

for y in range(h):
    for x in range(w):
        if not seen[y][x]:
            continue
        c = px[x, y][:3]
        near = nearest[y][x]
        if near is None or edist(c, BG) == 0:
            px[x, y] = (0, 0, 0, 0)
            continue
        col = near[1]
        full = edist(col, BG)
        if full == 0:
            px[x, y] = (0, 0, 0, 0)
            continue
        a = min(1.0, edist(c, BG) / full)
        px[x, y] = (*col, round(a * 255))

for size in SIZES:
    out = im if size == 512 else im.resize((size, size), Image.LANCZOS)
    d = OUT / f"{size}x{size}" / "apps"
    d.mkdir(parents=True, exist_ok=True)
    p = d / "antimatter.png"
    out.save(p)
    print(p.relative_to(ROOT))
