"""Tiny pixel rig: hand-drawn ASCII stamps for head, torso and hips, posed limbs, selective outline."""
import math

from PIL import Image

from palette import color, darkest, tone

CELL = 32


def stamp(rows, x, y, shear=0.0):
    """ASCII map -> {(x, y): char}. shear shifts the top row by that many pixels (torso lean)."""
    out = {}
    h = len(rows)
    for j, row in enumerate(rows):
        dx = int(math.floor(shear * (1 - j / max(1, h - 1)) + 0.5)) if shear else 0
        for i, ch in enumerate(row):
            if ch != '.':
                out[(x + i + dx, y + j)] = ch
    return out


def line(p0, p1):
    (x0, y0), (x1, y1) = p0, p1
    n = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 1
    for i in range(n + 1):
        t = i / n
        yield t, x0 + (x1 - x0) * t, y0 + (y1 - y0) * t


def limb(points, widths, regions, far=False):
    """Polyline limb. points: joints. widths: per segment. regions: per segment a list of
    (end_t, region) so that shorts/skin or sleeve/skin split along the bone."""
    mask = {}
    for (a, b), w, parts in zip(zip(points, points[1:]), widths, regions):
        flat = abs(b[0] - a[0]) > abs(b[1] - a[1])
        for t, x, y in line(a, b):
            region = next(r for end, r in parts if t <= end + 1e-6)
            ox = int(math.floor(x - (w - 1) / 2 + 0.5))
            oy = int(math.floor(y - (w - 1) / 2 + 0.5))
            for i in range(w):
                for j in range(w):
                    mask.setdefault((ox + i, oy + j), (region, flat))
    out = {}
    for (x, y), (region, flat) in mask.items():
        if flat:  # lit from above
            dark = (x, y + 1) not in mask
            lit = (x, y - 1) not in mask
        else:     # lit from the front
            dark = (x - 1, y) not in mask
            lit = (x + 1, y) not in mask
        t = 2 if dark else 0 if lit else 1
        if far:
            t = min(2, t + 1)
        elif t == 2:
            t = 1  # near limbs keep only light and mid: the outline already closes the dark side
        out[(x, y)] = tone(region, t)
    return out


class Frame:
    def __init__(self):
        self.px = {}

    def add(self, layer, sep=False):
        """Paste a layer; with sep, the pixels it touches underneath go dark (selective outline).
        sep='under' darkens only below and behind, so a thin arm does not swallow the shirt."""
        if sep:
            for (x, y) in layer:
                near = ((x - 1, y), (x, y + 1))
                if sep != 'under':
                    near += ((x + 1, y), (x, y - 1))
                for n in near:
                    if n in self.px and n not in layer and self.px[n] not in 'oe':
                        self.px[n] = darkest(self.px[n])
        self.px.update(layer)

    def outline(self):
        edge = set()
        for (x, y) in self.px:
            for n in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                if n not in self.px:
                    edge.add(n)
        for p in edge:
            self.px[p] = 'o'

    def image(self):
        img = Image.new('RGBA', (CELL, CELL), (0, 0, 0, 0))
        for (x, y), ch in self.px.items():
            if not (0 <= x < CELL and 0 <= y < CELL):
                raise ValueError(f'pixel outside the cell at {(x, y)}')
            img.putpixel((x, y), color(ch))
        return img
