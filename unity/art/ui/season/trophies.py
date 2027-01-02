"""The three division cups (48x48) with an 8 frame shine: gold for A, silver for B, bronze for C."""
from .common import OUTLINE, canvas, col, edge, ellipse_set, line_set, paint, poly_set, rect_set

# highlight, light, mid, shade, deep
GOLD = ('#fbf4d8', '#ffd21f', '#f7c62f', '#d57f24', '#7f4100')
SILVER = ('#ffffff', '#eef4f6', '#b8ccd6', '#7f9aac', '#556b80')
BRONZE = ('#f0bb95', '#d8794a', '#b85a36', '#8c3f2c', '#4f2c1e')
WOOD = ('#c9854c', '#a9683a', '#8a5030', '#6f4024', '#4f2c1e')


def turned(img, rows, metal, cx=24):
    """A lathe piece: rows is [(y, half width)]; lit as a polished cylinder."""
    mask = set()
    for y, h in rows:
        mask |= rect_set(cx - h, y, h * 2, 1)
    paint(img, edge(mask) & rect_set(0, 0, 48, 48), OUTLINE)
    hl, light, mid, shade_, deep = metal
    for y, h in rows:
        for x in range(cx - h, cx + h):
            t = (x - (cx - h) + 0.5) / (2 * h)
            c = (mid if t < .12 else light if t < .24 else hl if t < .32 else light if t < .42 else
                 mid if t < .64 else shade_ if t < .76 else deep if t < .88 else shade_)
            img.putpixel((x, y), col(c))
    return mask


def ring(img, y, half, metal, cx=24):
    """A raised band: one light row over one dark row, a pixel wider than the body."""
    turned(img, [(y, half), (y + 1, half)], metal, cx)
    paint(img, rect_set(cx - half, y + 1, half * 2, 1), metal[4])


def plate(img, y, metal):
    m = rect_set(20, y, 8, 3)
    paint(img, edge(m), OUTLINE)
    paint(img, m, metal[1])
    paint(img, rect_set(22, y + 1, 4, 1), metal[4])


def base(img, metal):
    turned(img, [(39, 9), (40, 10)], WOOD)
    turned(img, [(y, 12) for y in range(41, 46)], WOOD)
    turned(img, [(46, 13)], WOOD)
    plate(img, 42, metal)


def handle(img, points, metal, thick=2):
    m = set()
    for dx in range(thick):
        for dy in range(thick):
            m |= line_set(*[(x + dx, y + dy) for x, y in points])
    mirrored = {(47 - x, y) for x, y in m}
    for part, colours in ((m, (metal[1], metal[2])), (mirrored, (metal[2], metal[3]))):
        paint(img, edge(part), OUTLINE)
        paint(img, part, colours[0])
        paint(img, {(x, y) for x, y in part if (x, y + 1) not in part}, colours[1])


def star(img, cx, cy, metal):
    m = poly_set([(cx, cy - 6), (cx + 1.8, cy - 1.8), (cx + 6, cy - 1.6), (cx + 2.8, cy + 1.2),
                  (cx + 4, cy + 5.6), (cx, cy + 3), (cx - 4, cy + 5.6), (cx - 2.8, cy + 1.2), (cx - 6, cy - 1.6),
                  (cx - 1.8, cy - 1.8)])
    paint(img, edge(m), OUTLINE)
    paint(img, m, metal[1])
    paint(img, {q for q in m if q[0] >= cx}, metal[3])
    paint(img, {(cx - 1, cy - 2), (cx - 1, cy - 3), (cx - 3, cy - 1)} & m, metal[0])


def serie_a():
    img = canvas(48, 48)
    handle(img, [(15, 14), (9, 13), (6, 16), (6, 20), (9, 24), (15, 27)], GOLD)
    turned(img, [(13, 12), (14, 12)] + [(y, 11) for y in range(15, 21)] + [(21, 10), (22, 10), (23, 9),
                 (24, 9), (25, 8), (26, 7), (27, 5), (28, 4), (29, 3)], GOLD)
    ring(img, 12, 13, GOLD)
    ring(img, 17, 11, GOLD)
    turned(img, [(30, 2), (31, 2), (32, 2), (33, 3), (34, 2), (35, 3), (36, 4), (37, 6), (38, 8)], GOLD)
    turned(img, [(11, 7), (10, 5)], GOLD)
    star(img, 24, 7, GOLD)
    base(img, GOLD)
    return img


def serie_b():
    img = canvas(48, 48)
    handle(img, [(9, 15), (4, 16), (3, 19), (5, 23), (9, 25), (14, 24)], SILVER)
    bowl = [(15, 15), (16, 15)] + [(17, 14), (18, 14), (19, 14), (20, 13), (21, 13), (22, 12), (23, 11),
            (24, 10), (25, 8), (26, 6)]
    turned(img, bowl, SILVER)
    ring(img, 14, 16, SILVER)
    turned(img, [(27, 3), (28, 3), (29, 2), (30, 2), (31, 4), (32, 4), (33, 2), (34, 2), (35, 3), (36, 5),
                 (37, 7), (38, 8)], SILVER)
    turned(img, [(8, 5), (9, 7), (10, 9), (11, 11), (12, 12), (13, 13)], SILVER)      # lid
    turned(img, [(5, 2), (6, 2), (7, 1)], SILVER)
    for x in (14, 19, 24, 29, 33):                                                     # engraved garland
        paint(img, {(x, 20), (x + 1, 21), (x + 2, 20)}, SILVER[4])
    base(img, SILVER)
    return img


def serie_c():
    img = canvas(48, 48)
    handle(img, [(17, 23), (12, 20), (11, 17)], BRONZE)
    turned(img, [(20, 10)] + [(y, 9) for y in range(21, 25)] + [(25, 8), (26, 8), (27, 7), (28, 5), (29, 3)],
           BRONZE)
    ring(img, 18, 11, BRONZE)
    turned(img, [(30, 2), (31, 2), (32, 3), (33, 2), (34, 2), (35, 3), (36, 4), (37, 6), (38, 8)], BRONZE)
    # a ball on top of the cup
    ball = ellipse_set(24, 11.5, 7, 7)
    paint(img, edge(ball), OUTLINE)
    paint(img, ball, BRONZE[2])
    paint(img, ellipse_set(22, 9.5, 4, 4) & ball, BRONZE[1])
    paint(img, ellipse_set(21.5, 8.5, 1.6, 1.4), BRONZE[0])
    paint(img, ball - ellipse_set(22.5, 10, 7, 7), BRONZE[3])
    for cx, cy in ((24, 11), (19, 13), (28, 8), (26, 16)):
        paint(img, {(cx, cy - 1), (cx - 1, cy), (cx, cy), (cx + 1, cy), (cx, cy + 1)} & ball, BRONZE[4])
    base(img, BRONZE)
    return img


# a pixel one step brighter, per metal
def _brighter(metal):
    return {col(metal[i]): col(metal[max(0, i - 2)]) for i in range(5)}


def shine(img, metal):
    """8 frames: a slanted glint crosses the cup, then two sparkles open and close."""
    table = _brighter(metal)
    frames = []
    for k in range(8):
        f = img.copy()
        if k < 5:
            start = 14 + k * 11
            for y in range(48):
                for x in range(48):
                    d = x + y - start
                    px = f.getpixel((x, y))
                    if px in table and 0 <= d < 5 and y < 39:
                        f.putpixel((x, y), table[px] if d in (1, 2, 3) else table.get(table[px], table[px]))
        for frame, (cx, cy), size in ((3, (36, 9), 1), (4, (36, 9), 3), (5, (36, 9), 2), (6, (36, 9), 1),
                                      (5, (9, 30), 1), (6, (9, 30), 3), (7, (9, 30), 1)):
            if k == frame:
                arms = {(cx + s * i, cy) for i in range(size + 1) for s in (-1, 1)}
                arms |= {(cx, cy + s * i) for i in range(size + 1) for s in (-1, 1)}
                paint(f, edge(arms), metal[4])
                paint(f, arms, '#ffffff')
        frames.append(f)
    return frames


CUPS = (('serie-a', serie_a, GOLD), ('serie-b', serie_b, SILVER), ('serie-c', serie_c, BRONZE))


def build(out):
    for name, fn, metal in CUPS:
        img = fn()
        out.piece(f'trophy/{name}', img)
        out.strip(f'trophy/{name}-shine', shine(img, metal), 10, True)
