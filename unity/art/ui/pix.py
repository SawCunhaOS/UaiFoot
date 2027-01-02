"""Small pixel helpers: canvases, ASCII stamps and strips. No antialiasing anywhere."""
import math

from PIL import Image

from pal import CLEAR, SCENE, rgb


def canvas(w, h, fill=None):
    return Image.new('RGBA', (w, h), rgb(fill) if fill else CLEAR)


def col(c):
    """A hex string, a one-letter scenery code or None (transparent)."""
    if c is None:
        return CLEAR
    if len(c) == 1:
        return rgb(SCENE[c])
    return rgb(c)


def put(img, x, y, c):
    if 0 <= x < img.width and 0 <= y < img.height:
        img.putpixel((x, y), col(c))


def rect(img, x, y, w, h, c):
    x0, y0, x1, y1 = max(0, x), max(0, y), min(img.width, x + w), min(img.height, y + h)
    if x1 > x0 and y1 > y0:
        img.paste(col(c), (x0, y0, x1, y1))


def hline(img, x, y, w, c):
    rect(img, x, y, w, 1, c)


def vline(img, x, y, h, c):
    rect(img, x, y, 1, h, c)


def box(img, x, y, w, h, fill=None, outline='z', notch=False):
    """Outlined rectangle; notch leaves the four corner pixels out (stepped corner)."""
    if fill:
        rect(img, x, y, w, h, fill)
    hline(img, x, y, w, outline)
    hline(img, x, y + h - 1, w, outline)
    vline(img, x, y, h, outline)
    vline(img, x + w - 1, y, h, outline)
    if notch:
        for p in ((x, y), (x + w - 1, y), (x, y + h - 1), (x + w - 1, y + h - 1)):
            if 0 <= p[0] < img.width and 0 <= p[1] < img.height:
                img.putpixel(p, CLEAR)


def art(rows, colors=None):
    """ASCII map to image. '.' is transparent; other characters come from colors or the scenery table."""
    w = len(rows[0])
    for r in rows:
        if len(r) != w:
            raise ValueError(f'ragged row {r!r} ({len(r)} != {w})')
    img = canvas(w, len(rows))
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch != '.':
                img.putpixel((x, y), col(colors[ch] if colors and ch in colors else ch))
    return img


def stamp(img, rows, x, y, colors=None, flip=False):
    s = art(rows, colors) if isinstance(rows, list) else rows
    if flip:
        s = s.transpose(Image.FLIP_LEFT_RIGHT)
    img.paste(s, (x, y), s)
    return img


def outline(img, c='z', diagonal=False):
    """Adds a one pixel outline around the opaque pixels (inside the canvas)."""
    src = img.copy()
    a = src.getchannel('A').load()
    steps = [(-1, 0), (1, 0), (0, -1), (0, 1)]
    if diagonal:
        steps += [(-1, -1), (1, -1), (-1, 1), (1, 1)]
    for y in range(img.height):
        for x in range(img.width):
            if a[x, y]:
                continue
            if any(0 <= x + i < img.width and 0 <= y + j < img.height and a[x + i, y + j] for i, j in steps):
                img.putpixel((x, y), col(c))
    return img


def poly(img, points, c):
    """Hard edged polygon fill, sampled at pixel centres."""
    ys = [p[1] for p in points]
    color = col(c)
    for y in range(max(0, int(min(ys))), min(img.height, int(max(ys)) + 1)):
        cy = y + 0.5
        xs = []
        for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1]):
            if (y0 <= cy < y1) or (y1 <= cy < y0):
                xs.append(x0 + (cy - y0) * (x1 - x0) / (y1 - y0))
        xs.sort()
        for a, b in zip(xs[::2], xs[1::2]):
            for x in range(max(0, int(math.ceil(a - 0.5))), min(img.width, int(math.ceil(b - 0.5)))):
                img.putpixel((x, y), color)


def line(img, p0, p1, c):
    (x0, y0), (x1, y1) = p0, p1
    n = int(max(abs(x1 - x0), abs(y1 - y0))) or 1
    for i in range(n + 1):
        put(img, math.floor(x0 + (x1 - x0) * i / n + 0.5), math.floor(y0 + (y1 - y0) * i / n + 0.5), c)


def strip(frames):
    w, h = frames[0].size
    out = canvas(w * len(frames), h)
    for i, f in enumerate(frames):
        if f.size != (w, h):
            raise ValueError('strip frames differ in size')
        out.paste(f, (i * w, 0))
    return out
