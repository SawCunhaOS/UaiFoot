"""Hair, hats, beards and accessories of the busts, drawn for a head whose skull starts at row 8."""
import random

from .common import (HAIRS, OUTLINE, SKINS, col, edge, ellipse_set, line_set, paint, poly_set, rect_set, shade)
from draw import SHIRT, TRIM


def mx(points):
    return {(47 - x, y) for x, y in points}


def both(points):
    return set(points) | mx(points)


def lines(img, mask, colour, *paths):
    """Hand placed strands, only inside the mask."""
    for path in paths:
        paint(img, line_set(*path) & mask, colour)


def cast_shadow(img, hair, face):
    """One row of shade on the skin right under the front hair."""
    if face is None:
        return
    skin = {col(r[0]): col(r[1]) for r in SKINS}
    for x, y in hair:
        q = (x, y + 1)
        if q in face and q not in hair and img.getpixel(q) in skin:
            img.putpixel(q, skin[img.getpixel(q)])


def mass(img, mask, ramp, face=None, lit=(1, 2), dark=(2, 2)):
    cast_shadow(img, mask, face)
    rim = edge(mask)
    if face is not None:
        paint(img, {q for q in rim if q not in face and 0 <= q[0] < 48 and 0 <= q[1] < 48}, OUTLINE)
    shade(img, mask, ramp, lit, dark)


class Style:
    def __init__(self, front=None, back=None):
        self.front, self.back = front, back


# ---------------------------------------------------------------- women
def _pony_back(img, ramp, top):
    tail = poly_set([(33, 9), (39, 10), (43.5, 15), (44.5, 23), (43, 31), (39, 36), (39.5, 29), (38.5, 22),
                     (34, 17)])
    paint(img, edge(tail), OUTLINE)
    shade(img, tail, ramp)
    lines(img, tail, ramp[2], [(37, 13), (41, 18), (42, 25), (40, 33)], [(36, 16), (39, 21), (39, 27)])
    lines(img, tail, ramp[0], [(39, 12), (42, 16), (43, 22)])


def _pony_front(img, ramp, top, face):
    m = poly_set([(12, 24), (11.5, 14), (13.5, 8.5), (18, 5), (24, 4), (31, 5), (35, 8.5), (36.5, 14),
                  (36, 23), (34, 21), (33.5, 15), (31, 12.5), (28, 13), (23, 15), (18, 16), (15, 17.5),
                  (14, 20), (13.5, 24)])
    mass(img, m, ramp, face)
    lines(img, m, ramp[2], [(33, 10), (28, 10), (22, 13), (16, 15)], [(31, 7), (25, 7), (17, 11), (13, 17)],
          [(34, 12), (35, 18)])
    lines(img, m, ramp[0], [(30, 8), (23, 10), (18, 13)], [(27, 5), (20, 7), (15, 10)])
    band = rect_set(35, 9, 3, 6)
    paint(img, edge(band), OUTLINE)
    shade(img, band, SHIRT, dark=(1, 1))


def _bob_back(img, ramp, top):
    m = poly_set([(9, 31), (8.5, 17), (12, 8), (18, 4), (30, 4), (36, 8), (39.5, 17), (39, 31), (35, 34),
                  (31, 31), (17, 31), (13, 34)])
    paint(img, edge(m), OUTLINE)
    paint(img, m, ramp[2])
    lines(img, m, ramp[1], [(11, 18), (11, 30)], [(37, 18), (36, 30)], [(13, 27), (13, 32)])


def _bob_front(img, ramp, top, face):
    left = poly_set([(9, 30), (9.5, 17), (13, 9), (14.5, 14), (15, 22), (15.5, 30), (13, 33)])
    right = mx(left)
    cap = poly_set([(11, 19), (11.5, 11), (16, 6), (24, 4), (32, 6), (36.5, 11), (37, 19), (34, 17), (32, 15.5),
                    (29, 17), (26, 15), (23, 16.5), (19, 15), (16.5, 17), (14, 16)])
    m = cap | left | right
    mass(img, m, ramp, face)
    lines(img, m, ramp[2], [(24, 6), (21, 10), (19, 14)], [(29, 7), (28, 12), (29, 15)],
          [(34, 10), (33, 14)], [(11, 20), (11, 29)], [(36, 21), (35, 29)], [(15, 9), (13, 13)])
    lines(img, m, ramp[0], [(16, 9), (21, 6), (26, 6)], [(14, 12), (12, 18), (12, 24)], [(26, 9), (24, 13)])
    paint(img, {(33, 11), (34, 11), (35, 11), (33, 12), (34, 12)}, '#ffd21f')      # hair clip
    paint(img, {(32, 11), (36, 11), (33, 10), (34, 10), (35, 10), (33, 13), (34, 13)}, OUTLINE)


def _curls(img, mask, ramp, seed):
    rng = random.Random(seed)
    ys = sorted({y for _, y in mask})
    for y in range(ys[0] + 1, ys[-1], 3):
        row = sorted(x for x, yy in mask if yy == y)
        if not row:
            continue
        x = row[0] + rng.randrange(1, 3)
        while x < row[-1]:
            if (x, y) in mask and (x + 1, y) in mask:
                paint(img, {(x, y), (x + 1, y - 1)} & mask, ramp[0])
                paint(img, {(x + 2, y), (x + 1, y + 1)} & mask, ramp[2])
            x += 4 + rng.randrange(2)


def _puff(blobs, cut):
    m = set()
    for cx, cy, r in blobs:
        m |= ellipse_set(cx, cy, r, r)
    return m - cut


def _short_curls_front(img, ramp, top, face):
    m = _puff([(13.5, 20, 2.6), (13, 16, 3.2), (14, 11.5, 3.8), (18, 7.5, 4.2), (24, 6.5, 4.4), (30, 7.5, 4.2),
               (34, 11.5, 3.8), (35, 16, 3.2), (34.5, 20, 2.6), (24, 10.5, 5), (18, 11, 4), (30, 11, 4)],
              poly_set([(15, 24), (15.5, 17), (18, 14), (22, 13.5), (26, 13.5), (30, 14), (32.5, 17),
                        (33, 24)]))
    mass(img, m, ramp, face)
    _curls(img, m, ramp, 7)


def _braids_back(img, ramp, top):
    for x, y0, y1 in ((10, 16, 43), (13.5, 24, 46), (37.5, 16, 43), (34, 24, 46)):
        x = int(x)
        m = set()
        for k, y in enumerate(range(y0, y1, 3)):
            seg = {(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1), (x + 2, y + 1), (x + 1, y + 2), (x + 2, y + 2),
                   (x, y + 2)}
            m |= seg
        paint(img, edge(m), OUTLINE)
        paint(img, m, ramp[1])
        for y in range(y0, y1, 3):
            paint(img, {(x, y), (x + 1, y + 1)}, ramp[0])
            paint(img, {(x + 2, y + 2), (x + 1, y + 2)}, ramp[2])
        paint(img, {(x, y1), (x + 1, y1), (x + 2, y1)}, '#ffd21f')


def _braids_front(img, ramp, top, face):
    m = poly_set([(12, 22), (11.5, 13), (15, 7.5), (20, 5), (28, 5), (33, 7.5), (36.5, 13), (36, 22), (34, 19),
                  (33, 15), (29, 12), (24, 11), (19, 12), (15, 15), (14, 19)])
    m |= ellipse_set(24, 4.5, 5.5, 3.2)       # the gathered knot
    mass(img, m, ramp, face)
    for path in ([(15, 15), (17, 9), (22, 6)], [(19, 12), (20, 8), (23, 6)], [(24, 11), (24, 8)],
                 [(29, 12), (28, 8), (25, 6)], [(33, 15), (31, 9), (26, 6)], [(12, 18), (14, 11), (18, 7)],
                 [(35, 18), (34, 11), (30, 7)]):
        pts = sorted(line_set(*path) & m, key=lambda q: (q[1], q[0]))
        for i, q in enumerate(pts):
            paint(img, {q}, ramp[0] if i % 2 else ramp[2])
    paint(img, line_set((19, 6), (28, 6)) & m, '#ffd21f')


def _long_back(img, ramp, top):
    m = poly_set([(8, 46), (10, 38), (8.5, 30), (10, 22), (10, 14), (14, 7), (20, 3.5), (28, 3.5), (34, 7),
                  (38, 14), (38, 22), (39.5, 30), (38, 38), (40, 46), (33, 44), (30, 36), (18, 36), (15, 44)])
    paint(img, edge(m), OUTLINE)
    shade(img, m, ramp, dark=(3, 1))
    lines(img, m, ramp[2], [(12, 20), (11, 28), (13, 36), (11, 44)], [(36, 20), (37, 28), (35, 36), (37, 44)],
          [(15, 30), (16, 38)], [(33, 30), (32, 38)])
    lines(img, m, ramp[0], [(11, 22), (10, 28), (11, 34)], [(13, 38), (12, 42)])


def _long_front(img, ramp, top, face):
    m = poly_set([(11, 27), (11, 14), (14, 8), (20, 4.5), (28, 4.5), (33, 7), (37, 13), (37, 27), (34.5, 24),
                  (34, 18), (30, 14), (25, 11), (22, 13), (18, 15), (15.5, 19), (14.5, 24), (13, 28)])
    mass(img, m, ramp, face)
    lines(img, m, ramp[2], [(27, 5), (24, 10), (17, 14), (14, 20)], [(29, 6), (31, 11), (35, 17), (36, 25)],
          [(12, 18), (12, 26)])
    lines(img, m, ramp[0], [(23, 6), (17, 9), (13, 14)], [(30, 7), (34, 12), (35, 18)])


def _bun_front(img, ramp, top, face):
    bun = ellipse_set(24, 5, 6, 4.5)
    m = poly_set([(12.5, 22), (12, 13), (16, 8), (24, 6.5), (32, 8), (36, 13), (35.5, 22), (33.5, 17),
                  (31, 13), (24, 11.5), (17, 13), (14.5, 17)])
    paint(img, edge(bun) - m, OUTLINE)
    shade(img, bun, ramp)
    lines(img, bun, ramp[2], [(20, 7), (24, 4), (28, 6)])
    mass(img, m, ramp, face)
    lines(img, m, ramp[2], [(15, 15), (19, 9), (23, 8)], [(32, 14), (28, 9), (25, 8)])
    lines(img, m, ramp[0], [(17, 11), (21, 8)], [(27, 7), (32, 10)])
    paint(img, rect_set(20, 8, 8, 2), '#86e3bd')


def _puffs_front(img, ramp, top, face):
    """Two round puffs tied with ribbons in the club colour (a child's head, three rows lower)."""
    for cx in (13, 35):
        puff = ellipse_set(cx, 14, 6, 6)
        paint(img, edge(puff), OUTLINE)
        shade(img, puff, ramp)
        _curls(img, puff, ramp, cx)
    m = poly_set([(13, 27), (12.5, 20), (15, 16), (20, 13), (28, 13), (33, 16), (35.5, 20), (35, 27), (33.5, 23),
                  (32, 19.5), (28, 17.5), (20, 17.5), (16, 19.5), (14.5, 23)])
    mass(img, m, ramp, face)
    lines(img, m, ramp[2], [(24, 13), (24, 17)])
    lines(img, m, ramp[0], [(16, 17), (21, 14)], [(27, 14), (31, 16)])
    for x in (16, 29):
        band = rect_set(x, 14, 3, 3)
        paint(img, edge(band), OUTLINE)
        shade(img, band, SHIRT, dark=(1, 1))


PUFFS = Style(_puffs_front)


# ---------------------------------------------------------------- men
def _side_part_front(img, ramp, top, face):
    m = poly_set([(12, 22), (11.5, 13), (14.5, 7.5), (19, 5), (27, 4), (33, 6), (36.5, 12), (36, 22), (34, 20),
                  (33.5, 15), (31, 12.5), (24, 11.5), (19.5, 13), (17, 11), (15, 14), (14, 21)])
    mass(img, m, ramp, face)
    lines(img, m, ramp[2], [(18, 6), (18, 10)], [(33, 13), (34, 19)], [(21, 10), (27, 8), (33, 11)],
          [(13, 16), (13, 20)])
    lines(img, m, ramp[0], [(21, 7), (28, 6), (33, 9)], [(20, 9), (24, 8)], [(14, 11), (16, 8)])


def _neat_front(img, ramp, top, face):
    m = poly_set([(12.5, 21), (12, 13), (15, 8), (20, 6), (28, 6), (33, 8), (36, 13), (35.5, 21), (34, 19),
                  (33, 13.5), (29, 11.5), (19, 11.5), (15, 13.5), (14, 19)])
    mass(img, m, ramp, face)
    lines(img, m, ramp[0], [(16, 10), (22, 7), (28, 7)])
    lines(img, m, ramp[2], [(20, 11), (25, 8), (32, 10)])


def _slick_front(img, ramp, top, face):
    m = poly_set([(12, 23), (11.5, 14), (13, 8), (18, 4), (26, 3), (33, 5), (36.5, 11), (36, 23), (34, 20),
                  (33.5, 13), (30, 10.5), (26, 12), (22, 10.5), (17, 11), (14.5, 15), (14, 22)])
    mass(img, m, ramp, face)
    for path in ([(17, 10), (21, 5), (27, 4)], [(22, 10), (27, 6), (33, 7)], [(29, 10), (34, 10)],
                 [(13, 18), (14, 11), (17, 7)], [(34, 15), (35, 20)]):
        lines(img, m, ramp[0], path)
    lines(img, m, ramp[2], [(19, 10), (24, 6), (31, 6)], [(26, 11), (31, 9), (35, 13)])


def _fade_front(img, ramp, top, face):
    sides = poly_set([(13, 20), (13, 11), (17, 8), (31, 8), (35, 11), (35, 20), (33, 18), (32, 13), (29, 11.5),
                      (19, 11.5), (16, 13), (15, 18)])
    for x, y in sides:
        if (x + y) % 2 == 0 and y >= 11 and (x, y) in face:
            img.putpixel((x, y), col(ramp[1]))
        elif y < 11:
            img.putpixel((x, y), col(ramp[1]))
    crown = poly_set([(15, 12), (15, 7), (18, 4), (25, 3), (31, 4.5), (33, 8), (33, 12), (30, 10.5), (18, 10.5)])
    mass(img, crown, ramp, face)
    _curls(img, crown, ramp, 3)


def _buzz_front(img, ramp, top, face):
    m = poly_set([(13, 19), (12.5, 13), (15, 9), (20, 6.5), (28, 6.5), (33, 9), (35.5, 13), (35, 19), (33, 16),
                  (32, 13), (28, 11.5), (20, 11.5), (16, 13), (15, 16)])
    mass(img, m, ramp, face)
    for x, y in m:
        if (x * 3 + y * 5) % 7 == 0:
            img.putpixel((x, y), col(ramp[0] if y < 10 else ramp[2]))


def _twists_front(img, ramp, top, face):
    spots = [(13.5, 17), (13, 13), (15, 9.5), (18.5, 6.5), (22.5, 5), (26.5, 5), (30, 6.5), (33, 9.5), (35, 13),
             (34.5, 17), (17, 10.5), (21, 9), (25, 8.5), (29, 9), (32, 11.5)]
    for cx, cy in spots:
        t = ellipse_set(cx, cy, 2.6, 2.9)
        cast_shadow(img, t, face)
        paint(img, edge(t), OUTLINE if cy < 9 else ramp[2])
        paint(img, t, ramp[1])
        x, y = int(cx), int(cy)
        paint(img, {(x - 1, y - 2), (x, y - 1), (x - 1, y - 1)} & t, ramp[0])
        paint(img, {(x + 1, y + 1), (x, y + 2)} & t, ramp[2])


def _comb_front(img, ramp, top, face):
    sides = both(poly_set([(12, 25), (11.5, 16), (14, 11), (16, 12), (15, 17), (14.5, 24)]))
    mass(img, sides, ramp, face)
    m = poly_set([(15, 12), (17, 8), (23, 6.5), (31, 8), (34, 12), (30, 10.5), (24, 10), (19, 11)])
    mass(img, m, ramp, face)
    lines(img, m, ramp[2], [(16, 11), (22, 8), (31, 10)])
    lines(img, m, ramp[0], [(18, 9), (26, 7), (31, 9)])


def _tufts_front(img, ramp, top, face):
    left = poly_set([(12, 26), (10.5, 22), (11, 17), (13.5, 13), (15.5, 14), (15, 18), (14.5, 24), (13.5, 27)])
    m = both(left)
    mass(img, m, ramp, face)
    lines(img, m, ramp[2], [(12, 18), (12, 24)], [(35, 18), (35, 24)])
    paint(img, {(17, 12), (18, 11), (19, 10), (20, 10), (21, 10), (17, 13)}, '#ffdcbc')     # shine on the scalp


PONY = Style(_pony_front, _pony_back)
BOB = Style(_bob_front, _bob_back)
SHORT_CURLS = Style(_short_curls_front)
BRAIDS = Style(_braids_front, _braids_back)
LONG = Style(_long_front, _long_back)
BUN = Style(_bun_front)
SIDE_PART = Style(_side_part_front)
NEAT = Style(_neat_front)
SLICK = Style(_slick_front)
FADE = Style(_fade_front)
BUZZ = Style(_buzz_front)
TWISTS = Style(_twists_front)
COMB = Style(_comb_front)
TUFTS = Style(_tufts_front)



# ---------------------------------------------------------------- beards and moustaches
def full_beard(img, ramp, top, face):
    m = poly_set([(13, 23), (15, 24), (16, 28), (19, 28.5), (24, 27.5), (29, 28.5), (32, 28), (33, 24), (35, 23),
                  (35.5, 30), (32, 36), (28, 39.5), (24, 40.5), (20, 39.5), (16, 36), (12.5, 30)])
    mass(img, m, ramp, None)
    paint(img, edge(m) - face, OUTLINE)
    _curls(img, m, ramp, 11)


def short_beard(img, ramp, top, face):
    m = poly_set([(13, 24), (15, 25), (17, 29), (24, 28.5), (31, 29), (33, 25), (35, 24), (34, 30), (31, 34),
                  (28, 36), (20, 36), (17, 34), (14, 30)]) & face
    paint(img, m, ramp[1])
    paint(img, {q for q in m if (q[0] + q[1]) % 3 == 0}, ramp[2])


def goatee(img, ramp, top, face):
    m = poly_set([(20, 32.5), (28, 32.5), (27, 35.5), (24, 36.5), (21, 35.5)]) & face
    shade(img, m, ramp, dark=(1, 1))


def _moustache(img, ramp, y, shape):
    m = poly_set(shape)
    paint(img, edge(m) & rect_set(0, y, 48, 6), ramp[2])
    shade(img, m, ramp, dark=(1, 1))


def moustache_full(img, ramp, mouth_y):
    y = mouth_y
    _moustache(img, ramp, y, [(18, y + 2.5), (19, y - .5), (23, y - .8), (24, y + .2), (25, y - .8), (29, y - .5),
                              (30, y + 2.5), (27, y + 2), (24, y + 1.3), (21, y + 2)])


def moustache_pencil(img, ramp, mouth_y):
    paint(img, both(line_set((19, mouth_y + 1), (20, mouth_y), (23, mouth_y))), ramp[2])


def moustache_handle(img, ramp, mouth_y):
    y = mouth_y
    _moustache(img, ramp, y, [(17.5, y + 3), (18.5, y + .5), (21, y - .8), (24, y), (27, y - .8), (29.5, y + .5),
                              (30.5, y + 3), (28, y + 1.5), (24, y + 1.6), (20, y + 1.5)])


# ---------------------------------------------------------------- hats and things worn
def cap(img, p, expr, top):
    """A soft club cap: domed crown with seams, a button, a small badge and a short curved visor."""
    crown = poly_set([(12, 15), (12, 11), (14, 8), (18, 5.5), (24, 4.5), (30, 5.5), (34, 8), (36, 11), (36, 15)])
    visor = poly_set([(13, 12.5), (35, 12.5), (37.5, 16), (33, 17), (29, 15.5), (19, 15.5), (15, 17), (10.5, 16)])
    for m in (crown, visor):
        paint(img, edge(m), OUTLINE)
    shade(img, crown, SHIRT, lit=(2, 2), dark=(3, 1))
    for seam in (line_set((22, 5), (17, 8), (16, 12)), line_set((26, 5), (31, 8), (32, 12))):
        paint(img, seam & crown, SHIRT[2])
    paint(img, rect_set(23, 4, 2, 1), TRIM[1])
    paint(img, {(23, 8), (24, 8), (22, 9), (23, 9), (24, 9), (25, 9), (23, 10), (24, 10)}, TRIM[0])
    paint(img, visor, SHIRT[2])
    paint(img, {q for q in visor if (q[0], q[1] - 1) not in visor}, SHIRT[0])


def bucket_hat(img, p, expr, top):
    crown = poly_set([(13, 13), (15, 6), (19, 3.5), (29, 3.5), (33, 6), (35, 13)])
    brim = poly_set([(8, 17), (12, 12), (16, 11), (32, 11), (36, 12), (40, 17), (37, 17.5), (32, 14.5),
                     (16, 14.5), (11, 17.5)])
    for m in (crown, brim):
        paint(img, edge(m), OUTLINE)
    shade(img, crown, ('#fbf4d8', '#ebd999', '#c3aa55'), lit=(2, 2), dark=(3, 1))
    paint(img, crown & rect_set(0, 9, 48, 2), SHIRT[1])
    paint(img, crown & rect_set(28, 9, 20, 2), SHIRT[2])
    shade(img, brim, ('#fbf4d8', '#ebd999', '#c3aa55'), dark=(1, 1))
    paint(img, {q for q in brim if (q[0], q[1] + 1) not in brim}, '#c3aa55')


def headscarf(img, p, expr, top):
    wrap = poly_set([(11, 22), (10.5, 13), (14, 7), (19, 4), (29, 4), (34, 7), (37.5, 13), (37, 22), (34.5, 20),
                     (33, 14), (29, 11.5), (19, 11.5), (15, 14), (13.5, 20)])
    knot = ellipse_set(24, 4, 3, 2.5) | poly_set([(25, 4), (31, 0), (33, 3), (28, 6)]) | \
        poly_set([(23, 4), (17, 1), (16, 4), (21, 6)])
    paint(img, edge(wrap | knot), OUTLINE)
    ramp = ('#dd3333', '#9c1f2c', '#8e0f24')
    shade(img, wrap, ramp, dark=(3, 1))
    shade(img, knot, ramp, dark=(1, 1))
    paint(img, edge(ellipse_set(24, 4, 3, 2.5)) & (wrap | knot), '#5c2f00')
    for x, y in ((15, 10), (20, 7), (26, 9), (31, 8), (34, 13), (13, 16), (35, 18), (29, 6), (19, 2), (30, 2),
                 (23, 10)):
        paint(img, {(x, y), (x + 1, y)} & (wrap | knot), '#fbf4d8')
    paint(img, both(line_set((19, 11), (23, 11))) & wrap, '#fbf4d8')


def bandana(img, p, expr, top):
    m = poly_set([(12, 17.5), (12, 11.5), (18, 10), (30, 10), (36, 11.5), (36, 17.5), (30, 15.5), (18, 15.5)])
    tails = poly_set([(35, 12), (42, 11), (41, 14), (43, 18), (39, 18), (36, 15)])
    for part in (m, tails):
        paint(img, edge(part), OUTLINE)
    shade(img, m, SHIRT, dark=(3, 1))
    shade(img, tails, SHIRT, dark=(1, 1))
    paint(img, {q for q in m if q[1] == 13 or (q[1] == 12 and q[0] < 18)}, TRIM[0])


def glasses(img, p, expr, top, round_=True, colour=OUTLINE):
    ey = top + 12
    frame = rect_set(14, ey, 8, 7)
    ring = {q for q in frame if q[0] in (14, 21) or q[1] in (ey, ey + 6)}
    if round_:
        ring -= {(14, ey), (21, ey), (14, ey + 6), (21, ey + 6)}
        ring |= {(15, ey + 1), (20, ey + 1), (15, ey + 5), (20, ey + 5)}
        ring -= {(14, ey), (21, ey)}
    else:
        ring -= {q for q in ring if q[1] == ey}
        ring |= {(x, ey + 1) for x in range(14, 22)}
    paint(img, both(ring), colour)
    paint(img, line_set((22, ey + 2), (25, ey + 2)), colour)
    paint(img, both(line_set((11, ey + 3), (13, ey + 2))), colour)
    paint(img, {(16, ey + 2), (29, ey + 2)}, '#ffffff')


def glasses_rect(img, p, expr, top):
    glasses(img, p, expr, top, False, '#1a5189')


def glasses_old(img, p, expr, top):
    glasses(img, p, expr, top, True, '#6f4024')


def earrings(img, p, expr, top):
    for x in (11, 36):
        paint(img, {(x, top + 20), (x, top + 21)}, '#ffd21f')
        paint(img, {(x, top + 22)}, '#d57f24')
        paint(img, {(x - 1, top + 21), (x + 1, top + 21), (x, top + 23)}, OUTLINE)


def hoops(img, p, expr, top):
    for x in (11, 36):
        m = ellipse_set(x + .5, top + 22, 2.6, 2.8) - ellipse_set(x + .5, top + 22, 1.4, 1.6)
        paint(img, edge(m) - m, OUTLINE)
        paint(img, m, '#f7c62f')


def headphones(img, p, expr, top):
    band = ellipse_set(24, top + 13, 15, 15.5) - ellipse_set(24, top + 14, 13, 14)
    band = {q for q in band if q[1] < top + 13}
    cups = both(poly_set([(8, top + 11), (13, top + 11), (14, top + 13), (14, top + 20), (13, top + 22),
                          (8, top + 21), (7, top + 18), (7, top + 14)]))
    paint(img, edge(band | cups), OUTLINE)
    paint(img, band, '#556b80')
    paint(img, {q for q in band if (q[0], q[1] - 1) not in band}, '#b8ccd6')
    shade(img, cups, ('#7f9aac', '#556b80', '#34313f'), dark=(2, 1))
    paint(img, both(line_set((11, top + 13), (11, top + 19))), '#b8ccd6')


def whistle(img, p, expr, top):
    cord = both(line_set((19, 37), (21, 42), (23, 44)))
    paint(img, cord, '#ffd21f')
    body = ellipse_set(24, 45.5, 2.6, 2.2) | rect_set(24, 43, 4, 2)
    paint(img, edge(body), OUTLINE)
    shade(img, body, ('#eef4f6', '#b8ccd6', '#556b80'), dark=(1, 1))


def towel(img, p, expr, top):
    m = poly_set([(32, 37.5), (38, 38), (40, 42), (40, 48), (33, 48), (34, 43)])
    paint(img, edge(m), OUTLINE)
    shade(img, m, ('#ffffff', '#fbf4d8', '#c9c5bd'), dark=(2, 1))
    paint(img, m & rect_set(0, 45, 48, 1), SHIRT[1])
    paint(img, m & rect_set(0, 47, 48, 1), SHIRT[1])
    paint(img, line_set((37, 40), (37, 44)) & m, '#c9c5bd')


def sash(img, p, expr, top):
    m = poly_set([(35, 37.5), (41, 40), (26, 48), (18, 48)])
    paint(img, edge(m) & rect_set(0, 37, 48, 11), OUTLINE)
    paint(img, m, '#075a49')
    paint(img, poly_set([(37, 38.5), (39, 39.5), (23, 48), (21, 48)]), '#ffd21f')
    medal = ellipse_set(27, 45, 2.6, 2.6)
    paint(img, edge(medal), OUTLINE)
    shade(img, medal, ('#fbf4d8', '#ffd21f', '#d57f24'), dark=(1, 1))
