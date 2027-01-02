"""Small drawing kit of the later scenes: shapes with outlines, ASCII sprites and a 5x7 capital font."""
from PIL import Image

from draw import dither

from .common import OUTLINE, canvas, col, edge, ellipse_set, line_set, paint, poly_set, rect_set
from .medals import INK


def clip(img, mask):
    w, h = img.size
    return {(x, y) for x, y in mask if 0 <= x < w and 0 <= y < h}


def fill(img, mask, c, outline=None):
    if outline:
        paint(img, clip(img, edge(mask)), outline)
    paint(img, clip(img, mask), c)


def rect(img, x, y, w, h, c, outline=None):
    fill(img, rect_set(int(x), int(y), int(w), int(h)), c, outline)


def box(img, x, y, w, h, c, hi=None, lo=None, outline=OUTLINE):
    """A block with rounded corners, a lit top and left, a shaded bottom and right."""
    x, y, w, h = int(x), int(y), int(w), int(h)
    body = rect_set(x, y, w, h)
    if w > 3 and h > 3:
        body -= {(x, y), (x + w - 1, y), (x, y + h - 1), (x + w - 1, y + h - 1)}
    fill(img, body, c, outline)
    if hi:
        paint(img, clip(img, {p for p in body if p[1] == y or p[0] == x}), hi)
    if lo:
        paint(img, clip(img, {p for p in body if p[1] >= y + h - 2 or p[0] >= x + w - 2}), lo)
    return body


def poly(img, points, c, outline=None):
    m = poly_set(points)
    fill(img, m, c, outline)
    return m


def ell(img, cx, cy, rx, ry, c, outline=None):
    m = ellipse_set(cx, cy, rx, ry)
    fill(img, m, c, outline)
    return m


def line(img, a, b, c, width=1):
    m = line_set((int(a[0]), int(a[1])), (int(b[0]), int(b[1])))
    if width > 1:
        m = {(x + i, y + j) for x, y in m for i in range(width) for j in range(width)}
    paint(img, clip(img, m), c)
    return m


def speckle(img, mask, c, level):
    paint(img, clip(img, {(x, y) for x, y in mask if dither(x, y, level)}), c)


def sprite(text, ink=INK):
    rows = text.strip('\n').split('\n')
    img = canvas(max(len(r) for r in rows), len(rows))
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch != '.':
                img.putpixel((x, y), col(ink[ch]))
    return img


def outlined(img, colour=OUTLINE):
    """The picture with a one pixel line round everything drawn (same size, so leave a margin)."""
    mask = {(x, y) for y in range(img.height) for x in range(img.width) if img.getpixel((x, y))[3]}
    out = img.copy()
    paint(out, clip(img, edge(mask)), colour)
    return out


def icon(size, text, outline=OUTLINE, ink=INK):
    img = canvas(size, size)
    s = sprite(text, ink)
    box_ = s.getbbox()
    s = s.crop(box_)
    img.alpha_composite(s, ((size - s.width) // 2, (size - s.height) // 2))
    return outlined(img, outline) if outline else img


def put(img, s, x, y, flip=False):
    if flip:
        s = s.transpose(Image.FLIP_LEFT_RIGHT)
    img.alpha_composite(s.crop((max(0, -int(x)), max(0, -int(y)), s.width, s.height)),
                        (max(0, int(x)), max(0, int(y))))


FONT = {
    'A': '.###.#...##...#######...##...##...#', 'B': '####.#...#####.#...##...##...#####.',
    'C': '.###.#...##....#....#....#...#.###.', 'D': '####.#...##...##...##...##...#####.',
    'E': '######....#....####.#....#....#####', 'F': '######....#....####.#....#....#....',
    'H': '#...##...##...#######...##...##...#', 'I': '#####..#....#....#....#....#..#####',
    'L': '#....#....#....#....#....#....#####', 'M': '#...###.###.#.##...##...##...##...#',
    'N': '#...###..##.#.##..###...##...##...#', 'O': '.###.#...##...##...##...##...#.###.',
    'R': '####.#...##...#####.#.#..#..#.#...#', 'S': '.#####....#.....###.....#....#####.',
    'U': '#...##...##...##...##...##...#.###.', 'P': '####.#...##...#####.#....#....#....',
    'T': '#####..#....#....#....#....#....#..', ' ': '.' * 35, '!': '..#....#....#....#....#.........#..',
}


def text(img, x, y, word, colour, gap=1):
    """Capitals 5x7; returns the width written."""
    at = x
    for ch in word:
        g = FONT[ch]
        width = 5 if ch != ' ' else 3
        for i, c in enumerate(g):
            if c == '#':
                img.putpixel((at + i % 5, y + i // 5), col(colour))
        at += width + gap
    return at - x - gap
