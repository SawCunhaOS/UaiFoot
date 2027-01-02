"""The app icon: a ball with the U of the UaiFoot lettering. 64 px and up are whole multiples of one drawing;
48, 32, 24 and 16 are drawn on their own grid, so that the U keeps whole pixel strokes. Writes
Resources/UI16/icon/icon-<size>.png."""
import math
from pathlib import Path

from PIL import Image

from draw import dither
from pal import DEEP, FIELD, INK, IVORY, SIENNA, SIENNA_LIGHT, SIENNA_SHADE, SLATE, TAN, WHITE
from pix import canvas, put

OUT = Path(__file__).resolve().parents[2] / 'Assets/UaiFoot/Resources/UI16/icon'
MASTER, SMALL = 64, (48, 32, 24, 16)
# per size: U width, height, stroke, sienna depth
U = {64: (34, 38, 11, 3), 48: (26, 29, 9, 2), 32: (18, 20, 6, 2), 24: (14, 15, 5, 1), 16: (10, 10, 3, 1)}


def disc(cx, cy, r):
    return {(x, y) for y in range(int(cy - r) - 1, int(cy + r) + 2) for x in range(int(cx - r) - 1, int(cx + r) + 2)
            if math.hypot(x + 0.5 - cx, y + 0.5 - cy) <= r}


def u_mask(w, h, stroke, x0, y0):
    """A chunky U: straight arms, round bowl."""
    r = w / 2

    def inside(i, j, inset, bottom):
        half = r - inset
        bend = h - r
        if j < bend:
            return inset <= i < w - inset
        # a squarish bowl (superellipse), as in the lettering
        dx, dy = abs(i + 0.5 - r) / half, (j + 0.5 - bend) / (bottom - bend)
        return dx ** 2.6 + dy ** 2.6 <= 1

    return {(x0 + i, y0 + j) for j in range(h) for i in range(w)
            if inside(i, j, 0, h) and not inside(i, j, stroke, h - stroke)}


def grow(mask):
    return mask | {(x + dx, y + dy) for x, y in mask for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))}


def draw(size):
    img = canvas(size, size)
    c = size / 2
    r = size / 2 - (1 if size > 16 else 0.5)
    ball = disc(c, c, r)
    for x, y in ball:
        shade = math.hypot(x + 0.5 - r * 0.7, y + 0.5 - r * 0.7) / r
        put(img, x, y, WHITE if shade < 0.55 else FIELD if shade < 1.05 or (shade < 1.2 and dither(x, y, 0.5))
            else TAN)
    if size >= 24:                                  # five patches cut by the rim
        for a in range(-90, 270, 72):
            cx, cy = c + r * 0.98 * math.cos(math.radians(a + 36)), c + r * 0.98 * math.sin(math.radians(a + 36))
            pr = r * 0.27
            patch = [(cx + pr * math.cos(math.radians(a + 216 + k * 72)),
                      cy + pr * math.sin(math.radians(a + 216 + k * 72))) for k in range(5)]
            for x, y in ball:
                if _in(patch, x + 0.5, y + 0.5):
                    put(img, x, y, SLATE if y < c else DEEP)
    for x, y in grow(ball) - ball if size > 16 else {p for p in ball if not all(q in ball for q in grow({p}))}:
        if 0 <= x < size and 0 <= y < size:
            put(img, x, y, INK)
    w, h, stroke, depth = U[size]
    face = u_mask(w, h, stroke, (size - w - depth + 1) // 2, (size - h - depth + 1) // 2)
    side = {(x + d, y + d) for x, y in face for d in range(1, depth + 1)} - face
    body = face | side
    for x, y in grow(body) - body:
        put(img, x, y, INK)
    for x, y in side:
        put(img, x, y, SIENNA_SHADE)
    for x, y in face:
        if size >= 48:
            low = (x, y + 1) not in face or (x, y + 2) not in face
            lit = (x, y - 1) not in face or (x - 1, y) not in face
            colour = SIENNA_LIGHT if lit and not low else SIENNA_SHADE if low else SIENNA
        else:
            colour = SIENNA_LIGHT if (x - 1, y) not in face or (x, y - 1) not in face else SIENNA
        put(img, x, y, colour)
    return img


def _in(points, x, y):
    hit = False
    for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1]):
        if (y0 <= y < y1) or (y1 <= y < y0):
            if x < x0 + (y - y0) * (x1 - x0) / (y1 - y0):
                hit = not hit
    return hit


def build():
    OUT.mkdir(parents=True, exist_ok=True)
    master = draw(MASTER)
    sizes = {s: draw(s) for s in SMALL}
    sizes.update({s: master.resize((s, s), Image.NEAREST) for s in (64, 128, 256, 512, 1024)})
    for s, img in sizes.items():
        img.save(OUT / f'icon-{s}.png')
    return len(sizes)
