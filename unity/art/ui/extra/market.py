"""E04: the transfer market. The representative, the table and what crosses it, the scenes of a signing."""
import math
import random

from season.bust import bust
from season.people48 import CAST
from season import hair as H

from . import heads, photos, farewell
from .actors import DARK_TROUSERS, front_person, recolour
from .body import arm, leg, torso
from .common import HAIRS, OUTLINE, SKINS, canvas, col, edge, ellipse_set, line_set, paint, poly_set, rect_set
from .fig import HAIR, SHIRT, SHORTS, SKIN, SOCKS, TRIM, Pen, add, boot, capsule, fist, ik, polygon
from .kit import box, clip, ell, icon, line, outlined, poly, put, rect, speckle, sprite, text

PAPER, PAPER_LO = '#fbf6dc', '#d8cc9c'
WOOD_HI, WOOD, WOOD_LO, WOOD_DEEP = '#c9854c', '#a9683a', '#8a5030', '#6f4024'
NIGHT = ('#262134', '#17121f')


# ---------------------------------------------------------------- the representative, three of them
def shades(img, p, expr, top):
    """Dark glasses; the brows above and the mouth below carry the mood."""
    ey = top + 12
    glint = '#eef4f6'
    for x0 in (14, 26):
        lens = rect_set(x0, ey, 8, 6) - {(x0, ey), (x0 + 7, ey), (x0, ey + 5), (x0 + 7, ey + 5)}
        paint(img, edge(lens), OUTLINE)
        paint(img, lens, '#262134')
        paint(img, {(x0 + 1, ey + 2), (x0 + 2, ey + 1), (x0 + 3, ey + 1)}, glint)
        if expr == 'happy':
            paint(img, {(x0 + 2, ey + 2), (x0 + 3, ey + 2), (x0 + 5, ey + 4)}, '#b9e3f3')
    paint(img, rect_set(22, ey + 1, 4, 1), OUTLINE)


def phones(img, p, expr, top):
    """One at the ear, one in the hand."""
    for x, y, w, h in ((35, top + 12, 6, 12), (4, 34, 9, 13)):
        box(img, x, y, w, h, '#4a4855', hi='#85828e', lo='#34313f')
        rect(img, x + 1, y + 2, w - 2, h // 3, '#9ad3ee')
        for j in range(y + 2 + h // 3 + 1, y + h - 1, 2):
            for i in range(x + 1, x + w - 1, 2):
                img.putpixel((i, j), col('#eef4f6'))
    line(img, (38, top + 11), (38, top + 8), OUTLINE, 2)
    mask = rect_set(6, 43, 10, 5)
    paint(img, edge(mask) & rect_set(0, 0, 48, 48), OUTLINE)
    paint(img, mask, SKINS[p['skin']][1])
    for x in (8, 10, 12, 14):
        paint(img, {(x, 44), (x, 45)}, SKINS[p['skin']][2])


def vein(img, p, expr, top):
    if expr == 'angry':
        for d in ((0, 0), (1, 1), (3, 1), (4, 0), (0, 4), (1, 3), (3, 3), (4, 4)):
            img.putpixel((33 + d[0], top - 2 + d[1]), col('#dd3333'))


def teeth(img, p, expr, top):
    """A wide salesman's grin or a hard shout, readable without colour."""
    y = top + 22 + (1 if p.get('moustache') else 0)
    if expr == 'happy':
        grin = poly_set([(18, y), (30, y), (28, y + 4), (20, y + 4)])
        paint(img, edge(grin), OUTLINE)
        paint(img, grin, '#fbf4d8')
        paint(img, {(x, y + 2) for x in range(20, 28)}, '#d8cc9c')
        img.putpixel((27, y + 1), col('#ffd21f'))
    elif expr == 'angry':
        mouth = rect_set(19, y, 10, 5) - {(19, y), (28, y), (19, y + 4), (28, y + 4)}
        paint(img, edge(mouth), OUTLINE)
        paint(img, mouth, '#8e0f24')
        paint(img, rect_set(20, y, 8, 1), '#fbf4d8')


def representatives():
    base = next(p for p in CAST if p['id'] == 'presi')
    common = dict(base, body='suit', extras=[teeth, shades, vein, phones], mouth={}, pin=False, age=0)
    return (
        dict(common, head='square', skin=1, hair=0, style=H.SLICK, cloth=('#dd3333', '#9c1f2c', '#8e0f24'),
             tie=('#ffd21f', '#d57f24'), nose='hook', moustache=None),
        dict(common, head='heart', skin=0, hair=4, style=H.BOB, cloth=('#5fb0e4', '#1a5189', '#1b3644'),
             tie=('#ff7a66', '#dd3333'), nose='small', lashes=True, lip='#8e0f24', neck=4),
        dict(common, head='round', skin=3, hair=6, style=H.SHORT_CURLS, cloth=('#c9854c', '#8a5030', '#4f2c1e'),
             tie=('#86e3bd', '#075a49'), nose='wide', moustache=H.moustache_full, neck=6, broad=1),
    )


MOODS = ('neutral', 'happy', 'angry')


def rep(n, mood):
    return bust(representatives()[n - 1], mood)


# ---------------------------------------------------------------- the table, the folder, the stamps
def paper_sheet(img, x, y, w, h, lines=True):
    box(img, x, y, w, h, PAPER, lo=PAPER_LO)
    if lines:
        for j in range(y + 3, y + h - 3, 3):
            rect(img, x + 3, j, w - 6 - (j % 5), 1, '#9d99aa')


def cup(img, x, y):
    box(img, x, y, 10, 9, '#f4f1dc', hi='#ffffff', lo='#c9c6d2')
    rect(img, x + 1, y + 1, 8, 2, '#4f2c1e')
    for d in ((10, 2), (11, 3), (11, 4), (10, 5)):
        img.putpixel((x + d[0], y + d[1]), col(OUTLINE))
    for i in range(5):
        img.putpixel((x + 4 + (i % 4 > 1), y - 3 - i), col('#c9c6d2'))


def table_top(img, x0, x1, y, surface, front):
    """A heavy table seen from the front: the top leaning away, the apron with two panels."""
    w = img.width
    top = poly_set([(x0 + 10, y), (x1 - 10, y), (x1, y + surface), (x0, y + surface)])
    paint(img, clip(img, edge(top)), OUTLINE)
    paint(img, clip(img, top), WOOD)
    paint(img, clip(img, {p for p in top if p[1] < y + 2}), WOOD_HI)
    rng = random.Random(5)
    for _ in range((x1 - x0) // 9):
        px, py, n = rng.randrange(x0 + 8, x1 - 20), rng.randrange(y + 3, y + surface - 2), rng.randrange(4, 14)
        paint(img, clip(img, {(px + i, py) for i in range(n)} & top), WOOD_LO)
    rect(img, x0, y + surface, x1 - x0, 5, WOOD_HI, outline=OUTLINE)
    rect(img, x0 + 4, y + surface + 5, x1 - x0 - 8, front, WOOD_LO, outline=OUTLINE)
    half = (x1 - x0 - 8) // 2
    for i in range(2):
        px = x0 + 14 + i * half
        if front > 10:
            rect(img, px, y + surface + 9, half - 20, front - 8, WOOD_DEEP)
            rect(img, px, y + surface + 9, half - 20, 1, '#4f2c1e')


def table():
    img = canvas(272, 64)
    table_top(img, 2, 270, 12, 28, 18)
    paper_sheet(img, 104, 16, 30, 20)
    paper_sheet(img, 136, 18, 30, 20)
    line(img, (170, 34), (184, 20), OUTLINE, 2)
    line(img, (170, 33), (183, 20), '#1a5189')
    cup(img, 40, 14)
    cup(img, 222, 16)
    box(img, 62, 22, 14, 9, '#34313f', hi='#6d6a7e')                     # the visitor's phones
    rect(img, 64, 24, 7, 4, '#9ad3ee')
    box(img, 78, 25, 14, 9, '#34313f', hi='#6d6a7e')
    rect(img, 80, 27, 7, 4, '#9ad3ee')
    return img


def folder(img, x, y, lean=0, loose=0):
    body = [(x + 4 - lean, y), (x + 32 - lean, y), (x + 34, y + 14), (x + 2, y + 14)]
    if loose:
        poly(img, [(x + 10 - lean, y - loose), (x + 28 - lean, y - loose), (x + 28, y + 4), (x + 10, y + 4)], PAPER,
             outline=OUTLINE)
    poly(img, [(x + 5 - lean, y - 3), (x + 15 - lean, y - 3), (x + 17 - lean, y), (x + 5 - lean, y)], '#d57f24',
         outline=OUTLINE)
    poly(img, body, '#f7c62f', outline=OUTLINE)
    line(img, (x + 5 - lean, y + 1), (x + 31 - lean, y + 1), '#fbf4d8')
    line(img, (x + 3, y + 13), (x + 33, y + 13), '#d57f24')
    rect(img, x + 12, y + 5, 14, 5, PAPER, outline='#d57f24')


def folder_frames():
    out = []
    for i, (x, y, lean, streaks) in enumerate(((10, 12, 5, 3), (11, 11, 5, 3), (11, 12, 4, 2), (10, 13, 2, 1),
                                              (8, 14, -2, 0), (7, 14, 0, 0))):
        img = canvas(48, 32)
        for k in range(streaks):
            rect(img, 1, y + 2 + k * 5, 8 - k * 2, 1, '#eef4f6')
        folder(img, x, y, lean, loose=2 if i == 4 else 0)
        out.append(img)
    return out


def stamp(word, ink, dark):
    """A rubber stamp print: the word between two bars, the ink a little worn."""
    img = canvas(48, 24)
    rect(img, 1, 2, 46, 20, PAPER)
    for y in (3, 19):
        rect(img, 2, y, 44, 2, ink)
    narrow = word
    width = len(narrow) * 5 - 1
    at = (48 - width) // 2
    for ch in narrow:
        glyph = NARROW[ch]
        for i, c in enumerate(glyph):
            if c == '#':
                rect(img, at + i % 4, 6 + (i // 4) * 2 - (i // 4) // 2, 1, 2, ink)
        at += 5
    speckle(img, {(x, y) for x in range(2, 46) for y in range(3, 21) if img.getpixel((x, y)) == col(ink)
                  and (x * 7 + y * 13) % 29 == 0}, PAPER, 1.0)
    return outlined(img, dark)


NARROW = {  # 4 x 7
    'F': '#####...#...###.#...#...#...', 'E': '#####...#...###.#...#...####', 'C': '.####...#...#...#...#....###',
    'H': '#..##..##..######..##..##..#', 'A': '.##.#..##..#####' + '#..##..##..#',
    'D': '###.#..##..##..##..##..####.', 'O': '.##.#..##..##..##..##..#.##.', 'R': '###.#..##..####.#.#.#..##..#',
    'U': '#..##..##..##..##..##..#.##.', 'S': '.####...#....##....#...####.',
}


def suitcase(img, x, y, boots=True):
    """A 18 x 15 leather suitcase with two straps; the boots hang from the handle."""
    for d in ((6, -1), (6, -2), (7, -3), (8, -3), (9, -3), (10, -3), (11, -2), (11, -1)):
        img.putpixel((x + d[0], y + d[1]), col(OUTLINE))
    box(img, x, y, 18, 14, WOOD, hi=WOOD_HI, lo=WOOD_LO)
    for sx in (x + 4, x + 12):
        rect(img, sx, y, 2, 14, '#4f2c1e')
        rect(img, sx, y + 5, 2, 3, '#f7c62f')
    if boots:
        line(img, (x + 13, y - 2), (x + 17, y + 3), '#f4f1dc')
        for bx, by in ((x + 13, y + 5), (x + 16, y + 3)):
            poly(img, [(bx, by), (bx + 3, by), (bx + 3, by + 5), (bx + 6, by + 6), (bx + 6, by + 8), (bx, by + 8)],
                 '#34313f', outline=OUTLINE)
            rect(img, bx, by + 7, 6, 1, '#f4f1dc')


def suitcase_piece():
    img = canvas(24, 24)
    suitcase(img, 1, 6)
    return img


def clock_frames():
    """The window closing: the hand runs down and the last quarter turns red."""
    out = []
    for f in range(4):
        img = canvas(48, 48)
        for x in (10, 38):
            ell(img, x, 9, 6, 6, '#d57f24', outline=OUTLINE)
        line(img, (24, 3), (24, 9), OUTLINE, 2)
        ell(img, 24, 26, 19, 19, '#9c1f2c', outline=OUTLINE)
        face = ell(img, 24, 26, 15, 15, '#f4f1dc', outline=OUTLINE)
        paint(img, {(x, y) for x, y in face if x < 24 and y < 26}, '#ff7a66')
        for a in range(12):
            img.putpixel((int(24 + 13 * math.cos(a / 12 * math.tau)), int(26 + 13 * math.sin(a / 12 * math.tau))),
                         col(OUTLINE))
        a = math.radians(-180 + f * 24)
        line(img, (23, 25), (23 + 12 * math.cos(a), 25 + 12 * math.sin(a)), OUTLINE, 2)
        line(img, (23, 25), (23, 16), '#34313f', 2)
        ell(img, 24, 26, 2, 2, OUTLINE)
        for x in (12, 36):
            line(img, (x, 42), (x + (-3 if x < 24 else 3), 46), OUTLINE, 3)
        if f % 2:
            for a, b in (((2, 20), (4, 22)), ((45, 20), (43, 22)), ((2, 30), (4, 30)), ((45, 30), (43, 30))):
                line(img, a, b, '#ffd21f')
        out.append(img)
    return out


ICONS = {
    'coin': """
....yyyyy....
..yywwyyyyy..
.ywyyYYYyyyy.
.yyyYyyyYyyY.
yyyyYyyyyyyYY
yyyyyYYYyyyYY
yyyyyyyyYyyYY
.yyYyyyYyyYY.
.yyyyYYYyYYY.
..yyyyyyYYY..
....YYYYY....""",
    'contract': """
.wwwwwwwww...
.wGGGGGGww...
.wwwwwwwww...
.wGGGGGwww...
.wwwwwwwwwby.
.wGGGGwwwbbb.
.wwwwwwwbbb..
.wllwwwbbb...
.wlllwbbb....
.wwwwwwww....
.TTTTTTTT....""",
    'loan': """
.......l.....
.......ll....
.llllllll....
.llllllllll..
.......ll....
.......l.....
.....y.......
....yy.......
....yyyyyyyy.
..yyyyyyyyyy.
....yy.......
.....y.......""",
    'free': """
....ggggg....
...gg...gg...
...g.....g...
.........g...
.........g...
..yyyyyyyyy..
..ywyyyyyyY..
..yyyoooyyY..
..yyyoooyyY..
..yyyyoyyyY..
..yyyyyyyyY..
..YYYYYYYYY..""",
    'up': """
.....ee......
....eeee.....
...eeeeee....
..eeeeeeee...
.eeeeeeeeee..
....eeee.....
....eeee.....
....eeee.....
....EEEE.....""",
    'down': """
....rrrr.....
....rrrr.....
....rrrr.....
....rrrr.....
.rrrrrrrrrr..
..rrrrrrrr...
...rrrrrr....
....RRRR.....
.....RR......""",
    'retired': """
......g......
.....g.g.....
....g...g....
...g.....g...
..bbb...bbb..
..bwb...bwb..
..bbb...bbb..
..bbbbb.bbbbb
..BBBBB.BBBBB
..w.w.w.w.w.w""",
}


# ---------------------------------------------------------------- newspaper photographs
def _person(cell, pivot, k, table, **more):
    return recolour(front_person(cell, pivot, k, **more), table)


def photo_signing():
    img = photos.backdrop('#c4a874')
    for x in range(8, 120, 24):
        poly(img, [(x, 6), (x + 8, 6), (x + 8, 12), (x + 4, 17), (x, 12)], '#9c805a')
    img.alpha_composite(bust(representatives()[0], 'happy'), (66, 14))
    p = front_person((64, 72), (32, 96), 1.05, skin=2, hair=1, face='smile')
    img.alpha_composite(recolour(p, photos.LIGHT_KIT), (6, 4))
    rect(img, 0, 60, 120, 20, '#6f5842')
    rect(img, 0, 60, 120, 2, '#c9854c')
    paper_sheet(img, 40, 58, 34, 18)
    line(img, (52, 70), (68, 58), OUTLINE, 2)
    return photos.print_(img)


def photo_goodbye():
    img = photos.backdrop('#9d99aa')
    rect(img, 0, 34, 120, 30, '#9c805a')
    for x in range(72, 118, 7):
        rect(img, x, 10, 2, 56, OUTLINE)
    rect(img, 70, 16, 50, 3, OUTLINE)
    rect(img, 0, 66, 120, 14, '#85828e')
    wave = (((-18, -38), (-19, -27), (0, 1), 'fist'), ((24, -56), (26, -70), (0, -1), 'open'))
    p = front_person((72, 80), (34, 76), 0.86, skin=2, hair=1, face='glum', arms=wave)
    img.alpha_composite(recolour(p, photos.LIGHT_KIT), (8, 0))
    suitcase(img, 4, 62)
    return photos.print_(img)


def photo_lastday():
    img = photos.backdrop('#c4a874')
    img.alpha_composite(clock_frames()[3], (64, 0))
    rect(img, 0, 56, 120, 24, '#6f4024')
    rect(img, 0, 56, 120, 2, '#c9854c')
    img.alpha_composite(bust(representatives()[2], 'angry'), (6, 14))
    fax_body(img, 70, 44, 0.5)
    return photos.print_(img)


def fax_body(img, x, y, scale=1.0):
    w, h = int(64 * scale), int(28 * scale)
    box(img, x, y, w, h, '#c9c5bd', hi='#eef4f6', lo='#85828e')
    rect(img, x + 4, y + 2, w - 8, 3, '#34313f')
    for j in range(2):
        for i in range(4):
            rect(img, x + 6 + i * int(8 * scale), y + int(12 * scale) + j * int(7 * scale), max(2, int(4 * scale)),
                 max(1, int(4 * scale)), '#55505f')
    rect(img, x + w - int(20 * scale), y + int(12 * scale), int(14 * scale), int(8 * scale), '#53a446',
         outline=OUTLINE)


def fax_frames():
    """The proposal coming through, line by line."""
    out = []
    for f in range(8):
        img = canvas(80, 96)
        n = 6 + f * 7
        top = 58 - n
        paper_sheet(img, 20, top, 40, n + 4, lines=False)
        for j in range(top + 4, 56, 5):
            rect(img, 24, j, 30 - (j * 7) % 11, 1, '#6d6a7e')
        if f >= 6:
            rect(img, 40, top + 6, 14, 6, '#dd3333', outline='#8e0f24')
        fax_body(img, 8, 58 + (f % 2 if f < 7 else 0))
        for x in (14, 62):
            rect(img, x, 86 + (f % 2 if f < 7 else 0), 5, 6, '#4a4855', outline=OUTLINE)
        out.append(img)
    return out


def phone_frames():
    """The red telephone jumping as it rings."""
    out = []
    for f in range(6):
        img = canvas(64, 48)
        ring = f < 4
        dx, dy = ((-1, 0), (1, -2), (-1, -1), (1, 0), (0, -1), (0, 0))[f]
        x, y = 16 + dx, 20 + dy
        body = poly(img, [(x + 6, y + 8), (x + 26, y + 8), (x + 32, y + 24), (x, y + 24)], '#dd3333', outline=OUTLINE)
        paint(img, {p for p in body if p[1] > y + 20}, '#9c1f2c')
        ell(img, x + 16, y + 16, 7, 6, '#f4f1dc', outline=OUTLINE)
        for a in range(8):
            img.putpixel((int(x + 16 + 4.6 * math.cos(a / 8 * math.tau)), int(y + 16 + 3.8 * math.sin(a / 8 * math.tau))),
                         col(OUTLINE))
        lift = 2 if ring and f % 2 else 0
        for ex in (x + 1, x + 24):
            box(img, ex, y + 1 - lift, 8, 8, '#dd3333', hi='#ff7a66', lo='#9c1f2c')
        rect(img, x + 6, y - lift, 22, 4, '#dd3333', outline=OUTLINE)
        rect(img, x + 7, y - lift, 20, 1, '#ff7a66')
        for i in range(6):
            img.putpixel((x - 1 - (i % 2), y + 10 + i * 2), col(OUTLINE))
        if ring:
            for s, cx in ((-1, x - 2), (1, x + 34)):
                for k in range(1 + f % 2 + 1):
                    for j in range(-3 - k * 2, 4 + k * 2):
                        px = cx + s * (k * 5 + (3 + k * 2 - abs(j)) // 3)
                        py = y + 4 + j
                        if 0 <= px < 64 and 0 <= py < 48:
                            img.putpixel((px, py), col('#ffd21f'))
        out.append(img)
    return out


# ---------------------------------------------------------------- the representative at the table
AGENT_COAT = ('#dd3333', '#9c1f2c', '#8e0f24')


def agent(mood, f):
    """Sitting across the table, seen from the waist up; the table of the office hides nothing."""
    k = 1.35
    t = f / 6 * math.tau
    breathe = round(math.sin(t) * 0.8, 1)
    rest_l = ((-20, -36), (-11, -37), (1, 0.1), 'fist')
    rest_r = ((20, -36), (11, -37), (-1, 0.1), 'fist')
    face, head_dy, arms = 'focus', breathe, (rest_l, rest_r)
    if mood == 'idle':                                   # drumming the fingers
        arms = (rest_l, ((20, -36), (11, -37 - (f % 2) * 2), (-1, 0.1), 'fist'))
    elif mood == 'think':
        face = 'calm'
        arms = (rest_l, ((17, -35), (6 + (0, 1, 2, 2, 1, 0)[f] * 1.0, -45 - (f % 2)), (-0.4, -1), 'fist'))
    elif mood == 'refuse':
        face = 'shout' if f in (1, 2, 3) else 'grit'
        x = (-2, 0, 2, 0, -2, 0)[f]
        arms = (((-24, -36), (-22 + x, -50), (0, -1), 'open'), ((24, -36), (22 + x, -50), (0, -1), 'open'))
    else:
        face = 'joy' if f in (2, 3, 4) else 'smile'
        head_dy = (0, 1, 0, 1, 0, 0)[f]
        arms = (rest_l, ((24, -40), (22, -50 - (f % 2)), (0, -1), 'fist'))
    pivot = (56, 119 + int(29 * k))
    img = front_person((112, 120), pivot, k, coat=AGENT_COAT, trousers=DARK_TROUSERS, skin=1, hair=0, face=face,
                       arms=arms, head_dy=head_dy)
    hx, hy = 56, int(round(pivot[1] - (61 - head_dy) * k))
    for s in (-1, 1):                                    # dark glasses over the eyes
        x0 = hx - 7 if s < 0 else hx + 1
        lens = rect_set(x0, hy - 1, 6, 4) - {(x0, hy + 2), (x0 + 5, hy + 2)}
        paint(img, edge(lens), OUTLINE)
        paint(img, lens, '#262134')
        paint(img, {(x0 + 1, hy), (x0 + 2, hy - 1)}, '#eef4f6')
    paint(img, rect_set(hx - 1, hy, 2, 1), OUTLINE)
    if mood == 'idle' or mood == 'think':                # a phone in the resting hand
        box(img, hx - 23, 100 - (f % 2 if mood == 'idle' else 0), 9, 11, '#4a4855', hi='#85828e')
        rect(img, hx - 21, 102 - (f % 2 if mood == 'idle' else 0), 5, 4, '#9ad3ee')
    if mood == 'agree' and f in (2, 3, 4):
        for a, b in (((76, 62), (81, 57)), ((80, 72), (87, 70)), ((69, 58), (69, 51))):
            line(img, a, b, '#ffd21f', 2)
    if mood == 'refuse':
        for a, b in (((40, 70), (33, 63)), ((72, 70), (79, 63))):
            line(img, a, b, '#dd3333', 2)
    cut = 112                                              # below the table's far edge nothing shows
    for x in range(112):
        if img.getpixel((x, cut - 1))[3]:
            img.putpixel((x, cut - 1), col(OUTLINE))
    img.paste((0, 0, 0, 0), (0, cut, 112, 120))
    return img


# ---------------------------------------------------------------- the office of the negotiation
def wall(img, h):
    rect(img, 0, 0, img.width, h, '#e2cd9c')
    for x in range(6, img.width, 14):
        rect(img, x, 0, 3, h, '#c4a874')


def office():
    img = canvas(480, 270)
    wall(img, 270)
    rect(img, 0, 0, 480, 10, WOOD_DEEP)
    rect(img, 0, 10, 480, 3, WOOD)
    rect(img, 0, 13, 480, 1, OUTLINE)
    rect(img, 0, 150, 480, 120, WOOD_LO)
    rect(img, 0, 147, 480, 4, WOOD, outline=OUTLINE)
    for x in range(8, 480, 62):
        rect(img, x, 160, 48, 60, '#76452f', outline=WOOD_DEEP)
    # window on the town
    box(img, 176, 30, 108, 92, WOOD_DEEP, hi=WOOD_LO)
    rect(img, 182, 36, 96, 80, '#9ad3ee', outline=OUTLINE)
    rect(img, 182, 36, 96, 30, '#7cc6ea')
    for cx, cy, r in ((204, 58, 8), (214, 55, 10), (225, 60, 7), (254, 74, 7), (263, 72, 9)):
        ell(img, cx, cy, r, r * 0.6, '#ffffff')
    for x in range(182, 278):
        top = int(96 + 5 * math.sin(x / 11))
        rect(img, x, top, 1, 116 - top, '#53a446')
    for x in (190, 214, 244, 262):
        rect(img, x, 100, 10, 12, '#f4f1dc', outline=OUTLINE)
        poly(img, [(x - 2, 100), (x + 5, 94), (x + 12, 100)], '#b85a36', outline=OUTLINE)
    rect(img, 229, 36, 3, 80, WOOD_DEEP)
    rect(img, 182, 74, 96, 3, WOOD_DEEP)
    # team photographs and a calendar with the last days crossed
    for x in (66, 118, 316, 368):
        y = 34 if x < 200 else 30
        box(img, x, y, 44, 34, WOOD_DEEP, hi=WOOD_LO)
        rect(img, x + 4, y + 4, 36, 26, '#d8cc9c')
        for i in range(5):
            ell(img, x + 9 + i * 7, y + 12, 2.5, 2.5, '#6f5842')
            rect(img, x + 6 + i * 7, y + 15, 6, 8, ('#9c805a', '#f4f1dc')[i % 2])
        rect(img, x + 4, y + 23, 36, 7, '#9c805a')
    box(img, 428, 44, 40, 46, '#f4f1dc', lo='#c9c6d2')
    rect(img, 428, 44, 40, 9, '#dd3333', outline=OUTLINE)
    for j in range(4):
        for i in range(5):
            x, y = 432 + i * 7, 57 + j * 8
            rect(img, x, y, 4, 5, '#c9c5bd')
            if j * 5 + i < 17:
                line(img, (x, y), (x + 3, y + 4), '#dd3333')
    # side table with the fax, coat stand of pennants
    rect(img, 6, 132, 78, 6, WOOD_HI, outline=OUTLINE)
    for x in (10, 74):
        rect(img, x, 138, 6, 66, WOOD_DEEP, outline=OUTLINE)
    for i, x in enumerate(range(96, 170, 24)):
        line(img, (x, 96), (x + 24, 96), '#4f2c1e')
        poly(img, [(x + 4, 97), (x + 20, 97), (x + 12, 118)], ('#dd3333', '#1a5189')[i % 2], outline=OUTLINE)
        rect(img, x + 8, 101, 9, 3, '#f7c62f')
    # the floor
    rect(img, 0, 224, 480, 46, WOOD_DEEP)
    for y in range(230, 270, 9):
        rect(img, 0, y, 480, 1, '#4f2c1e')
    # the visitor's chair back, behind where the representative sits
    box(img, 258, 130, 84, 100, '#34313f', hi='#55505f', lo='#262134')
    table_top(img, 90, 470, 207, 38, 22)
    paper_sheet(img, 130, 222, 30, 18)
    cup(img, 352, 222)
    return img


# ---------------------------------------------------------------- the stands, the scout, the binoculars
def crowd_row(img, y, x0, x1, seed, size=1.0):
    rng = random.Random(seed)
    for x in range(x0, x1, int(9 * size)):
        if rng.random() < 0.18:
            continue
        shirt = rng.choice(['#dd3333', '#1a5189', '#f4f1dc', '#f7c62f', '#3e8a3c', '#6d6a7e', '#b85a36'])
        skin = SKINS[rng.randrange(len(SKINS))]
        ell(img, x + 4, y + 8 * size, 4.5 * size, 4 * size, shirt)
        ell(img, x + 4, y + 3 * size, 2.8 * size, 3 * size, skin[1])
        ell(img, x + 4, y + 1 * size, 2.8 * size, 1.6 * size, rng.choice(['#2c2635', '#653b22', '#b4b2c2']))


def stands():
    img = canvas(480, 270, '#9ad3ee')
    rect(img, 0, 0, 480, 26, '#7cc6ea')
    for cx, cy, r in ((60, 22, 14), (80, 18, 18), (100, 24, 12), (360, 30, 12), (378, 27, 16)):
        ell(img, cx, cy, r, r * 0.55, '#ffffff')
    for x in (30, 450):                                                     # floodlights
        rect(img, x, 14, 4, 60, '#6d6a7e', outline=OUTLINE)
        box(img, x - 12, 4, 28, 14, '#4a4855')
        for i in range(3):
            for j in range(2):
                rect(img, x - 9 + i * 8, 7 + j * 6, 5, 3, '#fbf4d8')
    rect(img, 0, 50, 480, 12, '#4a4855', outline=OUTLINE)                    # roof
    rect(img, 0, 50, 480, 3, '#6d6a7e')
    for row, y in enumerate(range(64, 204, 20)):
        rect(img, 0, y, 480, 20, '#a6a3a8' if row % 2 else '#c9c5bd')
        rect(img, 0, y + 15, 480, 5, '#85828e')
        crowd_row(img, y + 2, -row % 3 * 3, 480, 40 + row, 1.0 + row * 0.06)
    for x in (120, 356):                                                     # the stairways
        rect(img, x, 62, 18, 148, '#9d99aa', outline=OUTLINE)
        for y in range(68, 210, 8):
            rect(img, x, y, 18, 2, '#65626f')
    # an empty stretch around the scout, and the front rail
    rect(img, 196, 160, 90, 44, '#a6a3a8')
    for x in (200, 228, 256):
        box(img, x, 176, 22, 24, '#d57f24', hi='#f7c62f', lo='#b85e00')
    rect(img, 0, 206, 480, 20, '#85828e', outline=OUTLINE)
    rect(img, 0, 206, 480, 3, '#c9c5bd')
    rect(img, 0, 228, 480, 6, '#eef4f6', outline=OUTLINE)
    for x in range(10, 480, 40):
        rect(img, x, 234, 4, 18, '#b8ccd6', outline=OUTLINE)
    rect(img, 0, 252, 480, 18, '#3e8a3c', outline=OUTLINE)
    return img


def scout_frames():
    out = []
    for f in range(6):
        up = f >= 2
        x = (0, 0, 0, -2, 0, 2)[f]
        if up:
            arms = (((-18, -38), (-8 + x * 0.4, -54), (0.3, -1), 'fist'), ((18, -38), (8 + x * 0.4, -54), (-0.3, -1), 'fist'))
        else:
            arms = (((-17, -36), (-7, -34 - f * 6), (1, -0.4), 'fist'), ((17, -36), (7, -34 - f * 6), (-1, -0.4), 'fist'))
        pivot = (64, 120)
        k = 1.45
        coat = ('#77993a', '#58771e', '#3a5011')
        img = front_person((128, 128), pivot, k, coat=coat, tie=coat, skin=2, hair=0, face='focus', arms=arms,
                           hands=False)
        hx, hy = 64, int(round(pivot[1] - 61 * k))
        # flat cap
        poly(img, [(hx - 12, hy - 5), (hx - 9, hy - 12), (hx + 7, hy - 13), (hx + 12, hy - 7), (hx + 15, hy - 5)],
             '#8a5030', outline=OUTLINE)
        rect(img, hx - 11, hy - 6, 27, 2, '#6f4024')
        # binoculars
        by = (hy - 2) if up else int(pivot[1] + (-34 - f * 6) * k) - 6
        bx = hx + (x if up else 0)
        for s in (-1, 1):
            cx = bx + s * 7
            box(img, cx - 6, by - 4, 12, 10, '#34313f', hi='#6d6a7e', lo='#262134')
            ell(img, cx, by + 1, 4, 4, '#1a5189', outline=OUTLINE)
            ell(img, cx - 1, by, 1.6, 1.6, '#b9e3f3')
        rect(img, bx - 2, by - 1, 4, 3, '#55505f', outline=OUTLINE)
        for s in (-1, 1):                                                   # fingers round the barrels
            hx2 = bx + s * 14
            box(img, hx2 - 4, by - 2, 8, 9, SKINS[2][1], hi=SKINS[2][0], lo=SKINS[2][2])
            for j in (by + 1, by + 4):
                rect(img, hx2 - 3, j, 5, 1, SKINS[2][2])
        out.append(img)
    return out


def binocular_view():
    img = canvas(480, 270, '#17121f')
    holes = ellipse_set(172, 135, 126, 126) | ellipse_set(308, 135, 126, 126)
    rim = ellipse_set(172, 135, 130, 130) | ellipse_set(308, 135, 130, 130)
    paint(img, clip(img, rim - holes), '#34313f')
    for x, y in clip(img, holes):
        img.putpixel((x, y), (0, 0, 0, 0))
    for cx, sx in ((172, -1), (308, 1)):                                     # a glint on each lens
        for x, y in ellipse_set(cx, 135, 122, 122) - ellipse_set(cx, 135, 119, 119):
            a = math.atan2(y - 135, x - cx)
            if -2.6 < a < -1.9 and 0 <= y < 270:
                img.putpixel((x, y), col('#eef4f6'))
    return img


# ---------------------------------------------------------------- signing, medical, arrival
def signing_frames():
    """Close on the paper: the pen writes the name, then the stamp of the club seals it."""
    out = []
    rng = random.Random(3)
    pts = [(74 + i * 2.1, 98 - 7 * math.sin(i * 1.15) * (1 - i / 60) - 3 * math.sin(i * 0.37)) for i in range(40)]
    for f in range(8):
        img = canvas(240, 135, WOOD)
        for y in range(6, 135, 14):
            rect(img, 0, y, 240, 1, WOOD_LO)
        for _ in range(60):
            x, y = rng.randrange(236), rng.randrange(135)
            rect(img, x, y, rng.randrange(3, 10), 1, WOOD_HI)
        paper_sheet(img, 46, 4, 148, 127, lines=False)
        rect(img, 70, 12, 100, 4, '#34313f')
        for j in range(24, 80, 6):
            rect(img, 58, j, 124 - (j * 13) % 31, 1, '#9d99aa')
        rect(img, 70, 108, 100, 1, OUTLINE)
        shown = min(40, int(40 * f / 5))
        for a, b in zip(pts[:shown], pts[1:shown]):
            line(img, a, b, '#1a5189', 2)
        if f >= 6:
            r = 13 if f == 6 else 12
            ell(img, 170, 90, r, r, '#dd3333', outline='#8e0f24')
            ell(img, 170, 90, r - 3, r - 3, PAPER)
            poly(img, [(165, 85), (175, 85), (175, 92), (170, 97), (165, 92)], '#dd3333')
        tip = pts[max(0, shown - 1)] if f < 6 else (176, 120)
        tx, ty = int(tip[0]), int(tip[1])
        poly(img, [(tx, ty), (tx + 8, ty - 4), (tx + 44, ty - 40), (tx + 38, ty - 46), (tx + 3, ty - 10)], '#1a5189',
             outline=OUTLINE)
        line(img, (tx + 8, ty - 10), (tx + 38, ty - 40), '#5fb0e4', 2)
        poly(img, [(tx, ty), (tx + 7, ty - 3), (tx + 3, ty - 9)], '#f7c62f', outline=OUTLINE)
        skin = SKINS[1]
        # the hand holding it, coming from the lower right
        poly(img, [(tx + 30, ty + 4), (tx + 58, ty - 14), (tx + 92, ty + 20), (tx + 66, ty + 40)], '#1a5189',
             outline=OUTLINE)
        poly(img, [(tx + 28, ty + 3), (tx + 36, ty - 2), (tx + 66, ty + 38), (tx + 58, ty + 42)], '#f4f1dc',
             outline=OUTLINE)
        ell(img, tx + 32, ty - 12, 17, 13, skin[1], outline=OUTLINE)
        ell(img, tx + 29, ty - 16, 10, 7, skin[0])
        for a, b in (((tx + 24, ty - 20), (tx + 9, ty - 17)), ((tx + 24, ty - 10), (tx + 11, ty - 5)),
                     ((tx + 30, ty - 2), (tx + 18, ty + 4))):
            line(img, (a[0], a[1] - 1), (b[0], b[1] - 1), OUTLINE, 7)
            line(img, a, b, skin[1], 5)
            line(img, a, b, skin[0], 2)
        out.append(img)
    return out


def medical_frames():
    """The new player running on the treadmill, wired to the monitor, the doctor noting it down."""
    from . import kicker
    out = []
    for f in range(6):
        img = canvas(240, 135, '#dcf1f4')
        for x in range(0, 240, 20):
            rect(img, x, 0, 1, 100, '#b8ccd6')
        for y in range(0, 100, 20):
            rect(img, 0, y, 240, 1, '#b8ccd6')
        rect(img, 0, 100, 240, 35, '#86b7a2')
        rect(img, 0, 99, 240, 2, OUTLINE)
        # eye chart and red cross
        box(img, 14, 14, 30, 46, '#ffffff', lo='#c9c6d2')
        for j, (n, s) in enumerate(((1, 9), (2, 6), (3, 4), (4, 3), (5, 2))):
            for i in range(n):
                rect(img, 29 - (n * (s + 2)) // 2 + i * (s + 2), 19 + j * 8, s, s if j < 3 else 2, OUTLINE)
        box(img, 206, 12, 22, 22, '#ffffff', lo='#c9c6d2')
        rect(img, 214, 16, 6, 14, '#dd3333')
        rect(img, 210, 20, 14, 6, '#dd3333')
        # the monitor with the heartbeat running
        box(img, 160, 40, 46, 30, '#34313f', hi='#6d6a7e')
        rect(img, 164, 44, 38, 22, '#0c1f29', outline=OUTLINE)
        trace = [55, 55, 55, 50, 62, 46, 57, 55, 55, 55]
        for i in range(0, 36, 2):
            j = (i // 2 + f * 2) % 12
            y0, y1 = trace[j % 10], trace[(j + 1) % 10]
            line(img, (165 + i, y0), (167 + i, y1), '#86e3bd')
        rect(img, 180, 70, 5, 30, '#6d6a7e', outline=OUTLINE)
        # treadmill
        box(img, 66, 110, 92, 10, '#4a4855', hi='#85828e', lo='#34313f')
        for x in range(70 + (f * 3) % 8, 154, 8):
            rect(img, x, 111, 3, 2, '#c9c5bd')
        line(img, (150, 110), (156, 66), OUTLINE, 4)
        line(img, (150, 110), (156, 66), '#b8ccd6', 2)
        line(img, (140, 70), (158, 66), '#34313f', 3)
        runner = arrival_frame(f / 6, run=True)
        put(img, runner, 68, 2)
        for a, b in (((112, 52), (140, 40)), ((140, 40), (162, 54)), ((112, 56), (146, 52)), ((146, 52), (162, 60))):
            line(img, a, b, '#dd3333')
        # the doctor
        doc = front_person((72, 112), (36, 110), 1.05, coat=('#ffffff', '#eef4f6', '#b8ccd6'), skin=3, hair=6,
                           face='focus' if f < 4 else 'smile',
                           arms=(((-18, -40), (-6, -38), (1, -0.2), 'fist'),
                                 ((17, -36), (4 + f % 2 * 2, -40), (-1, -0.5), 'fist')))
        box_y = 110 - int(47 * 1.05)                          # the clipboard sits at the hands
        put(img, doc, 188, 22)
        box(img, 212, box_y + 20, 15, 19, WOOD, hi=WOOD_HI)
        paper_sheet(img, 214, box_y + 23, 11, 14)
        out.append(img)
    return out


JEANS = ('#556b80', '#37576a', '#1b3644')
JEANS_FAR = ('#37576a', '#1b3644', '#0c1f29')


def arrival_frame(phase, run=False, cell=(80, 112), pivot=(40, 108)):
    """The signing from the side, walking to the screen's right with the suitcase, chin up (or running)."""
    pen = Pen(cell, pivot)
    bob = round(-2.0 * abs(math.sin(phase * math.tau)))
    hip, neck = (-2, -40 + bob), (2 if run else 0, -72 + bob)
    swing = math.sin(phase * math.tau)
    legs = []
    for offset in (0.5, 0.0):
        t = (phase + offset) % 1.0
        stride = 17 if run else 13
        if t < 0.5:
            foot = (stride - stride * 4 * t, -4)
        else:
            u = (t - 0.5) * 2
            foot = (-stride + 2 * stride * u, -4 - (18 if run else 8) * math.sin(u * math.pi))
        legs.append((ik(hip, foot, 19, 19, -1), foot, offset))
    sh = (neck[0] - 1, neck[1] + 7)

    def swung(a, length):
        return sh[0] + length * math.sin(a), sh[1] + length * math.cos(a)

    far_a = (1.0 if run else 0.55) * swing
    arm(pen, sh, swung(far_a, 16), swung(far_a + (1.2 if run else 0.25), 29), 1.0, sleeve='short')
    for knee, foot, offset in legs:
        if run:
            leg(pen, hip, knee, foot, 1.15, toe=(1, 0.05))
        else:                                             # jeans: only the shirt takes the club's colour
            ramp = JEANS_FAR if offset == 0.5 else JEANS
            pen.part(capsule(hip, knee, 6.2, 5.0) | capsule(knee, foot, 5.0, 3.6), ramp)
            boot(pen, foot, (foot[0] + 7, foot[1] + 0.5), 3.4)
    body = polygon([(neck[0] - 6, neck[1] - 1), (neck[0] + 6, neck[1]), (neck[0] + 10, neck[1] + 10),
                    (hip[0] + 8, hip[1] - 8), (hip[0] + 8, hip[1] + 1), (hip[0] - 8, hip[1] + 1),
                    (neck[0] - 10, neck[1] + 14), (neck[0] - 10, neck[1] + 4)])
    pen.part(body, SHIRT, lit=(2, 2), dark=(3, 2))
    waist = 8 if run else 3
    wide = 9 if run else 7
    pen.part(polygon([(hip[0] - wide, hip[1] - 5), (hip[0] + wide, hip[1] - 5), (hip[0] + wide + 1, hip[1] + waist),
                      (hip[0] - wide - 1, hip[1] + waist)]), SHORTS if run else JEANS)
    pen.line((neck[0] - 4, neck[1] + 1), (neck[0] + 6, neck[1] + 4), TRIM[0], 2.0, clip=body)
    head = (neck[0] + 3, neck[1] - 8)
    pen.part(capsule(neck, head, 4.4), SKIN)
    pen.stamp(heads.side('calm' if run else 'smile'), head)
    near_a = -far_a if run else 0.12 * swing
    elbow = swung(near_a, 16)
    wrist = swung(near_a + (1.2 if run else 0.0), 31)
    arm(pen, sh, elbow, wrist, 1.08, sleeve='short')
    if run:
        fist(pen, wrist, (1, 0.2), -1, 0.9, SKIN)
    img = pen.img
    if not run:                                           # the suitcase, then the fingers over its handle
        wx, wy = int(round(wrist[0] + pivot[0])), int(round(wrist[1] + pivot[1]))
        suitcase(img, wx - 8, wy + 8)
        box(img, wx - 3, wy + 1, 8, 7, SKIN[1], hi=SKIN[0], lo=SKIN[2])
    white = ('#ffffff', '#eef4f6', '#b8ccd6')
    return recolour(img, {SKIN: tuple(SKINS[2]), HAIR: tuple(HAIRS[1]), SHORTS: white, SOCKS: white})


def entrance():
    """The club's gate by day: the walk of someone arriving."""
    img = farewell.gate(day=True)
    for cx, cy, r in ((40, 30, 12), (56, 26, 16), (74, 32, 11), (300, 44, 10), (314, 40, 14), (330, 46, 9)):
        ell(img, cx, cy, r, r * 0.55, '#ffffff')
    return img


PAINT = {'market/table': table, 'market/folder': folder_frames,
         'market/stamp-closed': lambda: stamp('FECHADO', '#2d6a38', OUTLINE),
         'market/stamp-refused': lambda: stamp('RECUSADO', '#9c1f2c', OUTLINE),
         'market/gate': lambda: gate_with_case(), 'market/suitcase': suitcase_piece, 'market/clock': clock_frames,
         'market/photo-signing': photo_signing, 'market/photo-goodbye': photo_goodbye,
         'market/photo-lastday': photo_lastday, 'market/office': office, 'market/phone': phone_frames,
         'market/fax': fax_frames, 'market/stands': stands, 'market/scout': scout_frames,
         'market/binocular-view': binocular_view, 'market/signing': signing_frames, 'market/medical': medical_frames,
         'market/entrance': entrance, 'market/arrival': lambda: [arrival_frame(i / 8) for i in range(8)]}


def gate_with_case():
    img = farewell.gate().crop((24, 40, 424, 265))
    suitcase(img, 250, 186)
    return img


for _n in (1, 2, 3):
    for _m in MOODS:
        PAINT[f'market/rep-{_n}-{_m}'] = lambda n=_n, m=_m: rep(n, m)
for _m in ('idle', 'think', 'refuse', 'agree'):
    PAINT[f'market/agent-{_m}'] = lambda m=_m: [agent(m, f) for f in range(6)]
for _n, _a in ICONS.items():
    PAINT[f'market/icon-{_n}'] = lambda a=_a: icon(16, a)
