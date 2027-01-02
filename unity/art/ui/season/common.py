"""Shared ground of the season art: paths, palette, pixel sets and shading."""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
UI_ART = HERE.parent
ART = UI_ART.parent
for p in (str(UI_ART), str(ART)):
    if p not in sys.path:
        sys.path.insert(0, p)

import palette  # noqa: E402
from pal import KEYS, allowed, rgb  # noqa: E402
from people import HAIRS, SKINS  # noqa: E402
from pix import canvas, col  # noqa: E402

ROOT = ART.parent
UI_OUT = ROOT / 'Assets/UaiFoot/Resources/UI16'
OUT = UI_OUT / 'season'

OUTLINE = '#17121f'


def season_allowed():
    """UI and scenery colours plus the skin and hair ramps of people.json (portraits are baked)."""
    ramps = {rgb(c) for r in SKINS + HAIRS for c in r}
    # the coach walks the pitch beside the players, so the fixed colours of art/palette.py count too
    return allowed() | ramps | {rgb(h) for h in palette.FIXED.values()}


def keyed(img):
    """True when the picture carries club key colours, so the game has to recolour it."""
    keys = {rgb(c) for role in ('shirt', 'trim', 'shorts', 'socks') for c in KEYS[role]}
    return any(c in keys for _, c in img.convert('RGBA').getcolors(img.width * img.height))


# ---------------------------------------------------------------- pixel sets
def rect_set(x, y, w, h):
    return {(i, j) for j in range(y, y + h) for i in range(x, x + w)}


def ellipse_set(cx, cy, rx, ry):
    """cx, cy in pixel edge coordinates (24 is the middle of a 48 wide picture)."""
    out = set()
    for j in range(int(cy - ry) - 1, int(cy + ry) + 2):
        for i in range(int(cx - rx) - 1, int(cx + rx) + 2):
            if ((i + 0.5 - cx) / rx) ** 2 + ((j + 0.5 - cy) / ry) ** 2 <= 1:
                out.add((i, j))
    return out


def poly_set(points):
    out = set()
    ys = [p[1] for p in points]
    for y in range(int(min(ys)) - 1, int(max(ys)) + 2):
        cy = y + 0.5
        xs = []
        for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1]):
            if (y0 <= cy < y1) or (y1 <= cy < y0):
                xs.append(x0 + (cy - y0) * (x1 - x0) / (y1 - y0))
        xs.sort()
        for a, b in zip(xs[::2], xs[1::2]):
            x = int(a - 0.5) - 1
            while x + 0.5 < b:
                if x + 0.5 >= a:
                    out.add((x, y))
                x += 1
    return out


def line_set(*points):
    out = set()
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        n = max(abs(x1 - x0), abs(y1 - y0)) or 1
        for i in range(n + 1):
            out.add((int(x0 + (x1 - x0) * i / n + 0.5), int(y0 + (y1 - y0) * i / n + 0.5)))
    return out


def paint(img, mask, colour):
    c = col(colour)
    for x, y in mask:
        if 0 <= x < img.width and 0 <= y < img.height:
            img.putpixel((x, y), c)


def shade(img, mask, ramp, lit=(1, 2), dark=(2, 2)):
    """Light from the upper left: ramp is (light, mid, dark)."""
    light, mid, deep = ramp
    for x, y in mask:
        if not (0 <= x < img.width and 0 <= y < img.height):
            continue
        if (x - lit[0], y - lit[1]) not in mask:
            c = light
        elif (x + dark[0], y + dark[1]) not in mask:
            c = deep
        else:
            c = mid
        img.putpixel((x, y), col(c))


def edge(mask):
    """Pixels just outside the mask (4 neighbours)."""
    out = set()
    for x, y in mask:
        for n in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if n not in mask:
                out.add(n)
    return out


def stamp_map(img, rows, x, y, colours, flip=False):
    """ASCII stamp with its own colour table; '.' stays transparent."""
    for j, row in enumerate(rows):
        if flip:
            row = row[::-1]
        for i, ch in enumerate(row):
            if ch == '.':
                continue
            if 0 <= x + i < img.width and 0 <= y + j < img.height:
                img.putpixel((x + i, y + j), col(colours[ch]))


class Out:
    """Collects the entries of season16.json while the PNGs are written."""

    def __init__(self):
        self.pieces, self.strips = [], []
        OUT.mkdir(parents=True, exist_ok=True)

    def piece(self, name, img, **extra):
        path = OUT / f'{name}.png'
        path.parent.mkdir(parents=True, exist_ok=True)
        img.save(path)
        entry = {'name': name, 'w': img.width, 'h': img.height, 'slice': [0, 0, 0, 0]}
        if keyed(img):
            entry['keyed'] = True
        entry.update(extra)
        self.pieces.append(entry)

    def strip(self, name, frames, fps, loop, **extra):
        from pix import strip
        path = OUT / f'{name}.png'
        path.parent.mkdir(parents=True, exist_ok=True)
        strip(frames).save(path)
        entry = {'name': name, 'cell': list(frames[0].size), 'count': len(frames), 'fps': fps, 'loop': loop}
        if any(keyed(f) for f in frames):
            entry['keyed'] = True
        entry.update(extra)
        self.strips.append(entry)

    def write(self, extra=None):
        def rows(items):
            return ',\n'.join('  ' + json.dumps(i, separators=(',', ':'), ensure_ascii=False) for i in items)

        tail = ''
        for key, value in (extra or {}).items():
            tail += f',\n"{key}":[\n{rows(value)}\n]'
        (OUT / 'season16.json').write_text(
            f'{{"pieces":[\n{rows(self.pieces)}\n],\n"strips":[\n{rows(self.strips)}\n]{tail}}}\n')
