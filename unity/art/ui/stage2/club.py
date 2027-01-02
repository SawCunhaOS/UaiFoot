"""E06: the stadium from the street in five sizes, the layered club scene of docs/design/club.md, the
facilities, the sponsors and the people of the works."""
import math
import random

from PIL import Image

import rooms
from extra.actors import recolour
from extra.fig import HAIR, SHIRT, SHORTS, SKIN, SOCKS, TRIM
from extra.kit import box, clip, ell, icon, line, outlined, poly, put, rect, speckle, sprite, text
from season import hair as H
from season.bust import bust
from season.people48 import CAST

from . import manifest
from .common import HAIRS, OUTLINE, SKINS, canvas, col, ellipse_set, paint, rect_set, season_allowed
from .training import _cache, man

KEY_SHIRT, KEY_SHIRT2, KEY_TRIM = SHIRT[1], SHIRT[2], TRIM[0]
CROWD = ('#dd3333', '#1a5189', '#f4f1dc', '#f7c62f', '#3e8a3c', '#6d6a7e', '#b85a36')


# ---------------------------------------------------------------- night: every colour sinks into the dark
def _night_table():
    allowed = [c for c in season_allowed() if c[3] == 255]
    keys = {col(c) for c in SHIRT + TRIM}
    allowed = [c for c in allowed if c not in keys]
    cache = {}

    def dim(c):
        if c not in cache:
            want = (c[0] * 0.34 + 8, c[1] * 0.38 + 12, c[2] * 0.5 + 24)
            cache[c] = min(allowed, key=lambda a: 2 * (a[0] - want[0]) ** 2 + 4 * (a[1] - want[1]) ** 2
                           + 3 * (a[2] - want[2]) ** 2)
        return cache[c]
    return dim


DIM = _night_table()


def darken(img):
    keys = {col(c) for c in SHIRT + TRIM}
    px = img.load()
    for y in range(img.height):
        for x in range(img.width):
            if px[x, y][3] and px[x, y] not in keys:
                px[x, y] = DIM(px[x, y])
    return img


def glow(img, mask, c, level):
    speckle(img, mask, c, level)


# ---------------------------------------------------------------- the stadium from the street
def sky(img):
    for i, (y, c) in enumerate(((0, '#5fb0e4'), (40, '#7cc6ea'), (90, '#9ad3ee'), (140, '#b9e3f3'))):
        rect(img, 0, y, 480, 230 - y, c)
        if i:
            speckle(img, rect_set(0, y - 5, 480, 5), c, 0.5)


def clouds(img):
    for cx, cy, r in ((56, 40, 13), (74, 34, 18), (95, 42, 12), (392, 28, 11), (408, 24, 15), (424, 30, 10)):
        ell(img, cx, cy, r, r * 0.55, '#ffffff')


def hills(img):
    for x in range(480):
        far = int(150 + 12 * math.sin(x / 53) + 5 * math.sin(x / 17))
        near = int(172 + 7 * math.sin(x / 33 + 2) + 3 * math.sin(x / 11))
        rect(img, x, far, 1, 220 - far, '#6a9f7e')
        rect(img, x, near, 1, 220 - near, '#53a446')


def street(img, level):
    rect(img, 0, 214, 480, 14, '#53a446' if level > 1 else '#bd7f55')
    if level == 1:
        rect(img, 0, 228, 480, 42, '#a9683a')
        speckle(img, rect_set(0, 228, 480, 42), '#c9854c', 0.25)
        for x in range(0, 480, 37):
            rect(img, x, 240 + (x * 7) % 25, 5, 2, '#8a5030')
    else:
        rect(img, 0, 226, 480, 10, '#a6a3a8', outline=OUTLINE)
        rect(img, 0, 236, 480, 34, '#55505f' if level > 2 else '#85828e')
        for x in range(12, 480, 52):
            rect(img, x, 254, 24, 3, '#f7c62f' if level > 2 else '#c9c5bd')


def person(img, x, y, i, flag=False):
    skin = SKINS[i % len(SKINS)][1]
    shirt = (KEY_SHIRT, CROWD[i % len(CROWD)])[i % 3 > 0]
    rect(img, x - 2, y - 5, 2, 5, '#34313f')
    rect(img, x + 1, y - 5, 2, 5, '#34313f')
    box(img, x - 3, y - 12, 7, 8, shirt)
    ell(img, x + 0.5, y - 15, 3, 3, skin, outline=OUTLINE)
    rect(img, x - 2, y - 18, 5, 2, HAIRS[(i * 3) % len(HAIRS)][1])
    if flag:
        line(img, (x + 4, y - 9), (x + 8, y - 22), OUTLINE)
        rect(img, x + 8, y - 23, 8, 5, KEY_SHIRT, outline=OUTLINE)
        rect(img, x + 8, y - 21, 8, 1, KEY_TRIM)


def tree(img, x, y, r=14):
    rect(img, x - 2, y - r, 5, r, '#6f4024', outline=OUTLINE)
    for dx, dy, k in ((-r * 0.6, -r - 2, 0.7), (r * 0.6, -r - 3, 0.75), (0, -r - r * 0.7, 0.9)):
        ell(img, x + dx, y + dy, r * k, r * k * 0.85, '#2d6a38', outline=OUTLINE)
        ell(img, x + dx - 2, y + dy - 3, r * k * 0.55, r * k * 0.4, '#3e8a3c')


def bleacher(img, x0, x1, y_top, rows, wood, seed, roof=None):
    rng = random.Random(seed)
    for i in range(rows):
        y = y_top + i * 9
        inset = (rows - 1 - i) * 3
        rect(img, x0 + inset, y, x1 - x0 - inset * 2, 9, '#c9854c' if wood else '#c9c5bd', outline=OUTLINE)
        rect(img, x0 + inset, y + 6, x1 - x0 - inset * 2, 3, '#8a5030' if wood else '#85828e')
        for x in range(x0 + inset + 5, x1 - inset - 4, 8):
            if rng.random() < (0.35 if wood else 0.75):
                rect(img, x, y + 1, 5, 5, rng.choice(CROWD + (KEY_SHIRT, KEY_SHIRT)))
                rect(img, x + 1, y - 2, 3, 3, SKINS[rng.randrange(len(SKINS))][1])
    if roof:
        for x in range(x0 + 4, x1, 40):
            rect(img, x, y_top - 16, 3, 16, '#4a4855', outline=OUTLINE)
        poly(img, [(x0 - 4, y_top - 12), (x0 + 6, y_top - 24), (x1 - 6, y_top - 24), (x1 + 4, y_top - 12)], roof,
             outline=OUTLINE)
        for x in range(x0 + 8, x1 - 4, 9):
            line(img, (x, y_top - 23), (x - 4, y_top - 13), '#4a4855')


def floodlight(img, x, top, base, size):
    """A tower with a bank of lamps; size 1..3."""
    for dx in (-size * 2, size * 2):
        line(img, (x + dx * 1.6, base), (x + dx * 0.4, top), OUTLINE, 2)
    for y in range(top + 8, base - 6, 12):
        line(img, (x - size * 2, y), (x + size * 2, y + 6), '#6d6a7e')
    w, h = 10 + size * 8, 6 + size * 4
    box(img, x - w // 2, top - h, w, h, '#4a4855', hi='#85828e')
    for i in range(w // 7):
        for j in range(h // 6):
            rect(img, x - w // 2 + 3 + i * 7, top - h + 2 + j * 6, 4, 3, '#eef4f6')


LAMPS = {1: [], 2: [(80, 74, 1), (400, 74, 1)], 3: [(52, 66, 2), (428, 66, 2)],
         4: [(30, 50, 3), (450, 50, 3), (150, 44, 2), (330, 44, 2)],
         5: [(22, 40, 3), (458, 40, 3), (110, 34, 2), (370, 34, 2)]}


def sign(img, x, y, word, board, ink):
    w = len(word) * 6 + 9
    rect(img, x - w // 2, y, w, 13, board, outline=OUTLINE)
    text(img, x - w // 2 + 5, y + 3, word, ink)


PLATE_W, PLATE_H = 152, 18
PLATE_Y = {1: 128, 2: 142, 3: 122, 4: 126, 5: 171}      # top of the name plate of each stadium
PLATE_INK = '#17121f'


def plate_rect(level):
    return (240 - PLATE_W // 2, PLATE_Y[level], PLATE_W, PLATE_H)


def name_plate(img, level):
    """The blank sign of the ground: the game writes the stadium's name inside layout['name']."""
    x, y, w, h = plate_rect(level)
    wood = level == 1
    rect(img, x, y, w, h, '#8a5030' if wood else KEY_SHIRT, outline=OUTLINE)
    rect(img, x + 2, y + 2, w - 4, h - 4, '#f7eec8')
    rect(img, x + 2, y + h - 3, w - 4, 1, '#e2cd9c')
    for px_, py_ in ((x + 3, y + 3), (x + w - 5, y + 3), (x + 3, y + h - 5), (x + w - 5, y + h - 5)):
        rect(img, px_, py_, 2, 2, '#c9854c' if wood else '#c9c5bd')


def flag_pole(img, x, y, h=18):
    rect(img, x, y - h, 2, h, '#b8ccd6', outline=OUTLINE)
    poly(img, [(x + 2, y - h), (x + 16, y - h + 2), (x + 13, y - h + 6), (x + 16, y - h + 10), (x + 2, y - h + 9)],
         KEY_SHIRT, outline=OUTLINE)
    rect(img, x + 3, y - h + 4, 9, 2, KEY_TRIM)


def build_1(img):
    """A wooden fence round a dirt pitch."""
    bleacher(img, 150, 300, 146, 3, True, 5)
    for x in (96, 392):                                     # goal posts peeking over the fence
        rect(img, x, 150, 2, 24, '#f4f1dc', outline=OUTLINE)
    line(img, (96, 150), (130, 150), '#f4f1dc', 2)
    rng = random.Random(1)
    for x in range(40, 440, 11):
        if 216 <= x <= 264:
            continue
        top = 172 + rng.randrange(-3, 5)
        poly(img, [(x, 214), (x, top), (x + 4, top - 4), (x + 9, top), (x + 9, 214)],
             rng.choice(['#a9683a', '#8a5030', '#c9854c']), outline=OUTLINE)
    for y in (181, 201):
        for a, b in ((40, 216), (265, 440)):
            rect(img, a, y, b - a, 3, '#6f4024')
    for x in (212, 262):
        rect(img, x, 156, 6, 58, '#6f4024', outline=OUTLINE)
    rect(img, 206, 150, 68, 4, '#8a5030', outline=OUTLINE)
    for x in (170, 306):
        rect(img, x, 140, 4, 74, '#6f4024', outline=OUTLINE)
    tree(img, 24, 220, 18)
    tree(img, 456, 218, 15)
    rect(img, 136, 112, 3, 62, '#6f4024', outline=OUTLINE)    # one lamp on a wooden post
    ell(img, 138, 110, 5, 4, '#b8ccd6', outline=OUTLINE)
    flag_pole(img, 332, 150, 22)
    for x, i in ((130, 2), (146, 5), (330, 7)):
        person(img, x, 226, i)
    for x, y in ((356, 232), (372, 238)):                    # hens
        ell(img, x, y, 5, 4, '#f4f1dc', outline=OUTLINE)
        ell(img, x + 4, y - 4, 2.5, 2.5, '#f4f1dc', outline=OUTLINE)
        rect(img, x + 3, y - 7, 3, 2, '#dd3333')
        rect(img, x + 7, y - 4, 2, 1, '#f7c62f')
    name_plate(img, 1)
    return [(136, 108, 5, 4)]


def build_2(img):
    """Brick wall, ticket window and the first concrete stand."""
    bleacher(img, 110, 370, 104, 5, False, 7)
    rect(img, 40, 148, 400, 66, '#b85a36', outline=OUTLINE)
    for j, y in enumerate(range(152, 214, 7)):
        rect(img, 40, y, 400, 1, '#8c3f2c')
        for x in range(46 + (j % 2) * 7, 438, 14):
            rect(img, x, y - 6, 1, 6, '#8c3f2c')
    rect(img, 36, 144, 408, 6, '#c9c5bd', outline=OUTLINE)
    rect(img, 40, 192, 400, 8, KEY_SHIRT)
    rect(img, 40, 194, 400, 2, KEY_TRIM)
    rect(img, 208, 160, 64, 54, '#34313f', outline=OUTLINE)
    for x in range(212, 272, 7):
        rect(img, x, 162, 2, 52, '#85828e')
    rect(img, 208, 176, 64, 2, '#85828e')
    for x in (146, 316):
        rect(img, x, 164, 22, 20, '#e2cd9c', outline=OUTLINE)
        rect(img, x + 4, 169, 14, 10, '#262134', outline=OUTLINE)
        rect(img, x - 3, 160, 28, 5, KEY_SHIRT, outline=OUTLINE)
    tree(img, 18, 220, 15)
    tree(img, 462, 220, 17)
    flag_pole(img, 60, 144)
    flag_pole(img, 412, 144)
    for k, x in enumerate((126, 182, 286, 300, 352)):
        person(img, x, 228, k, flag=k == 2)
    name_plate(img, 2)
    return [(150, 169, 14, 10), (320, 169, 14, 10)]


def facade(img, x0, x1, y, wall, shade_, cap):
    rect(img, x0, y, x1 - x0, 214 - y, wall, outline=OUTLINE)
    rect(img, x0 - 4, y - 5, x1 - x0 + 8, 7, cap, outline=OUTLINE)
    rect(img, x0, 206, x1 - x0, 8, shade_)


def build_3(img):
    """Two covered stands, a proper front and four light towers."""
    bleacher(img, 40, 172, 100, 4, False, 11, roof='#b85a36')
    bleacher(img, 308, 440, 100, 4, False, 12, roof='#b85a36')
    facade(img, 56, 424, 138, '#e2cd9c', '#9c805a', '#c4a874')
    windows = []
    for x in range(70, 410, 26):
        if 170 < x < 290:
            continue
        rect(img, x, 150, 14, 18, '#5fb0e4', outline=OUTLINE)
        rect(img, x + 6, 150, 2, 18, '#c4a874')
        rect(img, x - 2, 168, 18, 3, '#c4a874', outline=OUTLINE)
        windows.append((x, 150, 14, 18))
    for x in range(66, 420, 52):
        if not 180 < x < 280:
            rect(img, x, 178, 12, 28, KEY_SHIRT, outline=OUTLINE)
            rect(img, x, 188, 12, 3, KEY_TRIM)
    rect(img, 184, 118, 112, 96, '#c4a874', outline=OUTLINE)       # the gate tower
    poly(img, [(180, 120), (240, 98), (300, 120)], KEY_SHIRT, outline=OUTLINE)
    line(img, (186, 117), (240, 100), KEY_TRIM, 2)
    line(img, (294, 117), (240, 100), KEY_TRIM, 2)
    for x in (194, 244):
        rect(img, x, 160, 42, 54, '#34313f', outline=OUTLINE)
        for i in range(x + 4, x + 40, 7):
            rect(img, i, 162, 2, 52, '#6d6a7e')
        windows.append((x + 10, 150, 22, 6))
        rect(img, x + 10, 150, 22, 6, '#f7eec8', outline=OUTLINE)
    flag_pole(img, 118, 78, 16)
    flag_pole(img, 356, 78, 16)
    tree(img, 30, 222, 13)
    tree(img, 452, 222, 13)
    for k, x in enumerate((96, 110, 150, 172, 292, 310, 330, 384)):
        person(img, x, 226, k + 2, flag=k in (1, 6))
    name_plate(img, 3)
    return windows


def arches(img, x0, x1, y, w, h, fill):
    out = []
    for x in range(x0, x1 - w + 1, w + 8):
        ell(img, x + w / 2, y + w / 2, w / 2, w / 2, fill, outline=OUTLINE)
        rect(img, x, y + w / 2, w, h - w / 2, fill)
        rect(img, x - 1, y + w / 2, 1, h - w / 2, OUTLINE)
        rect(img, x + w, y + w / 2, 1, h - w / 2, OUTLINE)
        out.append((x, y + w // 2, w, h - w // 2))
    return out


def build_4(img):
    """The ring closed and covered, arches along the street."""
    facade(img, 36, 444, 104, '#c9c5bd', '#85828e', '#eef4f6')
    poly(img, [(28, 100), (60, 76), (420, 76), (452, 100)], '#eef4f6', outline=OUTLINE)
    for x in range(60, 428, 23):
        line(img, (x, 78), (x - 12, 98), '#9d99aa')
    rect(img, 36, 100, 408, 4, '#65626f')
    windows = []
    for x in range(52, 430, 20):
        rect(img, x, 110, 12, 14, '#5fb0e4', outline=OUTLINE)
        windows.append((x, 110, 12, 14))
    rect(img, 36, 130, 408, 10, KEY_SHIRT, outline=OUTLINE)
    rect(img, 36, 134, 408, 2, KEY_TRIM)
    windows += arches(img, 46, 180, 148, 22, 66, '#34313f')
    windows += arches(img, 306, 440, 148, 22, 66, '#34313f')
    rect(img, 188, 142, 104, 72, '#556b80', outline=OUTLINE)
    for x in (196, 228, 260):
        rect(img, x, 168, 24, 46, '#262134', outline=OUTLINE)
        rect(img, x + 11, 168, 2, 46, '#6d6a7e')
        windows.append((x + 2, 172, 20, 10))
    for x in (64, 132, 344, 412):
        flag_pole(img, x, 76, 20)
    for x in (24, 456):
        tree(img, x, 222, 12)
    rect(img, 398, 226, 74, 24, KEY_SHIRT, outline=OUTLINE)        # the team bus
    for x in range(404, 462, 14):
        rect(img, x, 230, 10, 8, '#b9e3f3', outline=OUTLINE)
    rect(img, 398, 242, 74, 3, KEY_TRIM)
    for x in (414, 456):
        ell(img, x, 250, 6, 6, '#34313f', outline=OUTLINE)
        ell(img, x, 250, 2, 2, '#c9c5bd')
    for k in range(18):
        x = 56 + k * 19
        if not 190 < x < 250:
            person(img, x, 228 + (k % 3), k, flag=k % 5 == 1)
    name_plate(img, 4)
    return windows


def build_5(img):
    """The great arena: curved shell, glass, masts and the big screen."""
    for x in (96, 176, 304, 384):                           # masts and cables
        rect(img, x, 40, 3, 70, '#eef4f6', outline=OUTLINE)
        for dx in (-34, 34):
            line(img, (x + 1, 42), (x + dx, 96), '#b8ccd6')
    shell = []
    for x in range(20, 461):
        t = (x - 240) / 220
        shell.append((x, 64 + 44 * t * t))
    poly(img, [(20, 214)] + shell + [(460, 214)], '#b8ccd6', outline=OUTLINE)
    poly(img, shell + [(460, shell[-1][1] + 13), (240, 82), (20, shell[0][1] + 13)], '#ffffff', outline=OUTLINE)
    windows = []
    for x in range(30, 452, 14):
        t = (x + 5 - 240) / 220
        top = int(86 + 40 * t * t)
        rect(img, x, top, 10, 150 - top, '#5fb0e4', outline=OUTLINE)
        line(img, (x + 2, top + 12), (x + 7, top + 3), '#b9e3f3')
        windows.append((x, top, 10, 150 - top))
    rect(img, 20, 154, 440, 9, KEY_SHIRT, outline=OUTLINE)
    rect(img, 20, 157, 440, 2, KEY_TRIM)
    for x in range(30, 452, 30):
        rect(img, x, 164, 20, 40, '#37576a', outline=OUTLINE)
        windows.append((x, 166, 20, 38))
    rect(img, 176, 112, 128, 60, '#17121f', outline=OUTLINE)      # the screen: ball and score
    rect(img, 180, 116, 120, 52, '#1a5189')
    ell(img, 202, 142, 14, 14, '#f4f1dc', outline=OUTLINE)
    poly(img, [(202, 136), (208, 140), (206, 147), (198, 147), (196, 140)], '#34313f')
    for x in (228, 262):                                        # the score, two blank boards
        rect(img, x, 124, 24, 18, '#fbf4d8', outline=OUTLINE)
        rect(img, x + 8, 128, 8, 10, '#1b3644')
    for y in (129, 136):
        rect(img, 256, y, 3, 3, '#ffd21f')
    for i in range(5):
        rect(img, 228 + i * 13, 150, 8, 8, KEY_SHIRT if i % 2 else KEY_TRIM)
    windows.append((180, 116, 0, 0))
    for i, y in enumerate(range(188, 216, 5)):                    # the wide steps
        rect(img, 180 - i * 8, y, 120 + i * 16, 5, '#eef4f6' if i % 2 == 0 else '#c9c5bd', outline=OUTLINE)
    for x in (40, 78, 402, 440):
        tree(img, x, 226, 10)
    for k in range(34):
        x = 14 + k * 14
        person(img, x, 231 + (k * 7) % 9, k, flag=k % 4 == 2)
    name_plate(img, 5)
    return windows


BUILDERS = {1: build_1, 2: build_2, 3: build_3, 4: build_4, 5: build_5}
SCREEN = (180, 116, 120, 52)


def stadium(level, night=False):
    img = canvas(480, 270)
    sky(img)
    if not night:
        clouds(img)
    hills(img)
    street(img, level)
    for x, top, size in LAMPS[level]:
        floodlight(img, x, top, 214, size)
    windows = BUILDERS[level](img)
    if not night:
        return img
    screen = img.crop((180, 116, 300, 168))
    x0, y0, w0, h0 = plate_rect(level)
    board = img.crop((x0, y0, x0 + w0, y0 + h0))                # the plate stays lit
    darken(img)
    rng = random.Random(level)
    for _ in range(70):
        x, y = rng.randrange(480), rng.randrange(60)
        if img.getpixel((x, y)) == DIM(col('#5fb0e4')):
            img.putpixel((x, y), col(rng.choice(['#fbf4d8', '#b9e3f3', '#eef4f6'])))
    ell(img, 420 if level < 4 else 240, 22, 9, 9, '#fbf4d8')
    ell(img, 424 if level < 4 else 244, 19, 7, 7, '#1b3644')
    for x, y, w, h in windows:                               # windows lit
        if w and rng.random() < 0.8:
            rect(img, x + 1, y + 1, w - 2, h - 2, '#f7c62f' if level > 1 else '#fbf4d8')
            rect(img, x + w // 2 - 1, y + 1, 1, h - 2, '#d57f24')
    if level == 5:
        img.paste(screen, (180, 116))
    for x, top, size in LAMPS[level]:                        # the towers burn
        w, h = 10 + size * 8, 6 + size * 4
        cone = {(i, j) for j in range(top, 150 + size * 10)
                for i in range(int(x - w / 2 - (j - top) * 0.22), int(x + w / 2 + (j - top) * 0.22) + 1)}
        speckle(img, cone, '#c4a874', 0.1)
        for i in range(w // 7):
            for j in range(h // 6):
                rect(img, x - w // 2 + 3 + i * 7, top - h + 2 + j * 6, 4, 3, '#fbf4d8')
        speckle(img, ellipse_set(x, top - h / 2, w * 0.75, h * 1.1) - rect_set(x - w // 2, top - h, w, h),
                '#f6d878', 0.3)
    if level == 1:
        speckle(img, ellipse_set(138, 126, 22, 28), '#f6d878', 0.25)
        ell(img, 138, 110, 4, 3, '#fbf4d8')
    img.paste(board, (x0, y0))
    return img


def _name_layout():
    out = {}
    for n in (1, 2, 3, 4, 5):
        x, y, w, h = plate_rect(n)
        for suffix in ('', '-night'):
            out[f'club/stadium-{n}{suffix}'] = {'layout': {'name': [x + 7, y + 3, w - 14, h - 6]}}
    return out


# ---------------------------------------------------------------- facility icons
def lock_over(img):
    """Greyed into slate, a padlock on the corner."""
    ramp = ('#262134', '#34313f', '#4a4855', '#55505f', '#6d6a7e', '#85828e')
    px = img.load()
    for y in range(img.height):
        for x in range(img.width):
            r, g, b, a = px[x, y]
            if a and (r, g, b, a) != col(OUTLINE):
                px[x, y] = col(ramp[min(5, int((0.3 * r + 0.59 * g + 0.11 * b) / 44))])
    for d in range(2):
        for a in range(180, 361, 6):
            r = 6 - d
            img.putpixel((int(35 + r * math.cos(math.radians(a))), int(32 + r * math.sin(math.radians(a)))),
                         col('#eef4f6'))
    rect(img, 29, 32, 2, 3, '#eef4f6')
    rect(img, 39, 32, 2, 3, '#eef4f6')
    box(img, 26, 34, 18, 13, '#f7c62f', hi='#fbf4d8', lo='#d57f24')
    rect(img, 34, 37, 2, 6, OUTLINE)
    rect(img, 33, 38, 4, 2, OUTLINE)
    return img


def icon_academy():
    img = canvas(48, 48)
    poly(img, [(4, 22), (24, 6), (44, 22)], '#dd3333', outline=OUTLINE)
    line(img, (9, 21), (24, 9), '#ff7a66', 2)
    box(img, 8, 22, 32, 22, '#f7eec8', lo='#e2cd9c')
    rect(img, 19, 29, 10, 15, '#8a5030', outline=OUTLINE)
    for x in (11, 32):
        rect(img, x, 27, 5, 7, '#5fb0e4', outline=OUTLINE)
    put(img, man('idle', 'down', 0, who=3).crop((6, 4, 26, 30)), 28, 20)
    ell(img, 12, 41, 4.5, 4.5, '#f4f1dc', outline=OUTLINE)
    rect(img, 11, 40, 3, 3, '#55505f')
    return img


def icon_medical():
    img = canvas(48, 48)
    rect(img, 17, 8, 14, 8, '#9c1f2c', outline=OUTLINE)
    rect(img, 20, 11, 8, 5, '#f7eec8', outline=OUTLINE)
    box(img, 6, 14, 36, 28, '#eef4f6', hi='#ffffff', lo='#b8ccd6')
    rect(img, 20, 18, 8, 20, '#dd3333', outline=OUTLINE)
    rect(img, 14, 24, 20, 8, '#dd3333', outline=OUTLINE)
    rect(img, 20, 25, 8, 6, '#dd3333')
    rect(img, 6, 36, 36, 2, '#9d99aa')
    return img


def icon_pitch():
    img = canvas(48, 48)
    poly(img, [(12, 10), (36, 10), (45, 40), (3, 40)], '#3e8a3c', outline=OUTLINE)
    for a, b in ((0.0, 0.2), (0.4, 0.6), (0.8, 1.0)):
        poly(img, [(12 + 24 * a, 11), (12 + 24 * b, 11), (3 + 42 * b, 39), (3 + 42 * a, 39)], '#53a446')
    line(img, (8, 25), (40, 25), '#f4f1dc')
    for i in range(30):
        t = i / 30 * math.tau
        img.putpixel((int(24 + 8 * math.cos(t)), int(25 + 5 * math.sin(t))), col('#f4f1dc'))
    for y, x0, x1 in ((13, 18, 30), (37, 14, 34)):
        line(img, (x0, y), (x1, y), '#f4f1dc')
    for x in (18, 30):
        rect(img, x, 4, 1, 7, '#f4f1dc', outline=OUTLINE)
    rect(img, 18, 4, 13, 1, '#f4f1dc')
    rect(img, 3, 41, 43, 4, '#8a5030', outline=OUTLINE)
    return img


def icon_shop():
    img = canvas(48, 48)
    box(img, 6, 10, 36, 34, '#f7eec8', lo='#e2cd9c')
    for i, x in enumerate(range(4, 44, 8)):
        c = KEY_SHIRT if i % 2 == 0 else '#f4f1dc'
        rect(img, x, 8, 8, 9, c)
        ell(img, x + 3.5, 17, 3.8, 3.2, c)
    line(img, (4, 7), (43, 7), OUTLINE)
    rect(img, 10, 23, 28, 16, '#5fb0e4', outline=OUTLINE)
    poly(img, [(18, 26), (22, 26), (24, 28), (26, 26), (30, 26), (34, 30), (31, 32), (29, 31), (29, 38), (19, 38),
               (19, 31), (17, 32), (14, 30)], KEY_SHIRT, outline=OUTLINE)
    rect(img, 19, 33, 10, 2, KEY_TRIM)
    rect(img, 4, 44, 40, 2, '#8a5030', outline=OUTLINE)
    return img


def icon_stands():
    img = canvas(48, 48)
    bleacher(img, 4, 44, 16, 3, False, 31)
    poly(img, [(2, 12), (10, 4), (38, 4), (46, 12)], KEY_SHIRT, outline=OUTLINE)
    line(img, (12, 7), (36, 7), KEY_TRIM)
    for x in (6, 40):
        rect(img, x, 12, 2, 32, '#4a4855', outline=OUTLINE)
    rect(img, 4, 44, 40, 2, '#53a446', outline=OUTLINE)
    return img


ICONS48 = {'academy': icon_academy, 'medical': icon_medical, 'pitch': icon_pitch, 'shop': icon_shop,
           'stands': icon_stands}


def pip(on):
    img = canvas(12, 12)
    pts = [(6, 0.5), (7.5, 4), (11.5, 4.5), (8.5, 7.5), (9.5, 11.5), (6, 9.5), (2.5, 11.5), (3.5, 7.5), (0.5, 4.5),
           (4.5, 4)]
    m = poly(img, pts, '#f7c62f' if on else '#37576a')
    if on:
        paint(img, {p for p in m if p[0] < 6 and p[1] < 7}, '#fbf4d8')
    return outlined(img)


# ---------------------------------------------------------------- the layered scene of "Meu clube"
def club_scene():
    img = canvas(324, 117, '#9ad3ee')
    rect(img, 0, 0, 324, 18, '#7cc6ea')
    for cx, cy, r in ((40, 9, 8), (51, 7, 11), (63, 10, 7), (270, 8, 8), (281, 11, 7)):
        ell(img, cx, cy, r, r * 0.55, '#ffffff')
    for x in range(324):
        top = int(30 + 6 * math.sin(x / 29) + 3 * math.sin(x / 11))
        rect(img, x, top, 1, 62 - top, '#6a9f7e')
    rect(img, 0, 56, 324, 61, '#53a446')
    for i, y in enumerate(range(62, 117, 9)):
        if i % 2:
            rect(img, 0, y, 324, 9, '#46963f')
    rng = random.Random(3)
    for _ in range(240):
        rect(img, rng.randrange(324), rng.randrange(60, 116), 1, 2, '#3e8a3c')
    rect(img, 0, 112, 324, 5, '#bd7f55')
    return img


def hoarding(w, h):
    """The works board: striped planks, a ladder and a pile of sand."""
    img = canvas(w, h)
    top = max(2, h // 4)
    base = h - 2
    for i, x in enumerate(range(3, w - 10, 7)):
        rect(img, x, top, 7, base - top, '#c9854c' if i % 2 else '#a9683a', outline=OUTLINE)
    for x, y in rect_set(3, top + 3, w - 13, max(4, h // 8)):
        img.putpixel((x, y), col('#f7c62f' if ((x + y) // 4) % 2 else '#34313f'))
    rect(img, 3, top + 2, w - 13, 1, OUTLINE)
    for x in (w - 14, w - 8):
        line(img, (x - 4, base), (x, top - 6 if top > 7 else 1), '#6f4024', 2)
    for y in range(top, base, 5):
        line(img, (w - 16, y), (w - 10, y), '#6f4024')
    r = min(10, h // 4)
    poly(img, [(w // 3 - r, base), (w // 3, base - r), (w // 3 + r, base)], '#e2cd9c', outline=OUTLINE)
    if w > 60:
        sign(img, w // 2, top + h // 3, 'OBRA', '#f7c62f', '#17121f')
    return img


def layer_stands(level):
    if level == 'work':
        img = canvas(324, 48)
        bleacher(img, 40, 284, 22, 2, False, 51)
        for x in range(46, 282, 22):                            # scaffolding
            rect(img, x, 4, 2, 40, '#85828e', outline=OUTLINE)
        for y in (6, 20):
            rect(img, 46, y, 234, 2, '#b8ccd6', outline=OUTLINE)
        poly(img, [(70, 8), (140, 8), (132, 30), (78, 28)], '#5fb0e4', outline=OUTLINE)
        img.alpha_composite(hoarding(110, 30), (170, 16))
        return img
    img = canvas(324, 48)
    if level == 1:
        bleacher(img, 78, 246, 21, 3, True, 41)
        for x in range(80, 246, 24):
            rect(img, x, 45, 2, 3, '#6f4024')
    elif level == 2:
        bleacher(img, 40, 284, 10, 4, False, 42)
    else:
        bleacher(img, 6, 110, 20, 3, False, 43, roof='#eef4f6')
        bleacher(img, 214, 318, 20, 3, False, 44, roof='#eef4f6')
        bleacher(img, 104, 220, 12, 4, False, 45)
        rect(img, 96, 0, 132, 6, '#eef4f6', outline=OUTLINE)
        for x in range(100, 228, 25):
            rect(img, x, 6, 2, 6, '#4a4855')
        rect(img, 6, 47, 312, 1, KEY_SHIRT)
        flag_pole(img, 2, 12, 11)
        flag_pole(img, 304, 12, 11)
    return img


def layer_pitch(level):
    img = canvas(200, 40)
    shape = [(22, 1), (177, 1), (198, 38), (1, 38)]
    base = {1: '#a9683a', 2: '#53a446', 3: '#3e8a3c', 'work': '#8a5030'}[level]
    m = poly(img, shape, base, outline=OUTLINE)
    rng = random.Random(61)
    if level == 1:
        speckle(img, m, '#c9854c', 0.3)
        for _ in range(16):
            ell(img, rng.randrange(20, 180), rng.randrange(6, 34), rng.randrange(3, 8), 2, '#77993a')
    elif level == 2:
        for _ in range(12):
            ell(img, rng.randrange(20, 180), rng.randrange(6, 34), rng.randrange(4, 10), 2.5, '#bd7f55')
    elif level == 3:
        for i in range(10):
            if i % 2:
                poly(img, [(22 + i * 15.5, 2), (22 + (i + 1) * 15.5, 2), (1 + (i + 1) * 19.7, 37),
                           (1 + i * 19.7, 37)], '#53a446')
    chalk = '#f4f1dc' if level != 1 else '#e2cd9c'
    if level != 'work':
        for a, b in (((26, 4), (173, 4)), ((8, 35), (191, 35)), ((26, 4), (8, 35)), ((173, 4), (191, 35)),
                     ((100, 4), (100, 35))):
            line(img, a, b, chalk)
        for i in range(48):
            t = i / 48 * math.tau
            img.putpixel((int(100 + 20 * math.cos(t)), int(19 + 8 * math.sin(t))), col(chalk))
        for x0, s in ((23, 1), (176, -1)):
            for a, b in (((x0, 11), (x0 + s * 18, 11)), ((x0 + s * 18, 11), (x0 + s * 14, 28)),
                         ((x0 + s * 14, 28), (x0 - s * 9, 28))):
                line(img, a, b, chalk)
        for x in (20, 180):                                     # goals
            rect(img, x - 4 if x > 100 else x - 3, 8, 7, 1, '#ffffff')
            for dx in (-4, 3):
                rect(img, x + dx, 8, 1, 14, '#ffffff', outline=None)
    else:
        for x in (60, 120):
            poly(img, [(x - 16, 30), (x, 14), (x + 16, 30)], '#e2cd9c', outline=OUTLINE)
        box(img, 140, 16, 26, 12, '#f7c62f', hi='#fbf4d8', lo='#d57f24')
        ell(img, 146, 30, 4, 4, '#34313f', outline=OUTLINE)
        ell(img, 162, 30, 4, 4, '#34313f', outline=OUTLINE)
        for x in range(24, 182, 14):
            rect(img, x, 2, 2, 7, '#f4f1dc', outline=OUTLINE)
        line(img, (24, 3), (178, 3), '#dd3333')
    return img


def house_shape(img, x0, y0, w, h, wall, roof, windows=1, door=True):
    poly(img, [(x0 - 4, y0 + 2), (x0 + w / 2, y0 - 11), (x0 + w + 4, y0 + 2)], roof, outline=OUTLINE)
    box(img, x0, y0, w, h, wall, lo='#9c805a')
    for i in range(windows):
        x = x0 + 4 + i * 13
        rect(img, x, y0 + 5, 8, 8, '#5fb0e4', outline=OUTLINE)
        rect(img, x + 3, y0 + 5, 1, 8, '#f4f1dc')
    if door:
        rect(img, x0 + w - 12, y0 + h - 14, 8, 14, '#6f4024', outline=OUTLINE)


def layer_training(level):
    if level == 'work':
        return hoarding(72, 48)
    img = canvas(72, 48)
    if level == 1:
        rect(img, 4, 30, 64, 14, '#bd7f55', outline=OUTLINE)
        for x in (10, 60):
            rect(img, x, 18, 2, 18, '#f4f1dc', outline=OUTLINE)
        rect(img, 10, 18, 52, 1, '#f4f1dc')
        ell(img, 24, 38, 7, 5, '#34313f', outline=OUTLINE)
        ell(img, 24, 38, 3, 2, '#bd7f55')
        for x in (40, 50):
            poly(img, [(x, 42), (x + 3, 34), (x + 6, 42)], '#d57f24', outline=OUTLINE)
    elif level == 2:
        house_shape(img, 8, 22, 52, 22, '#c4a874', '#85828e', 2)
        for x in (62, 68):
            poly(img, [(x - 4, 44), (x - 1, 37), (x + 2, 44)], '#d57f24', outline=OUTLINE)
    else:
        box(img, 4, 14, 64, 30, '#eef4f6', hi='#ffffff', lo='#b8ccd6')
        rect(img, 2, 10, 68, 6, KEY_SHIRT, outline=OUTLINE)
        rect(img, 8, 20, 40, 18, '#5fb0e4', outline=OUTLINE)
        for x in range(16, 48, 10):
            rect(img, x, 20, 1, 18, '#eef4f6')
        for x in (14, 34):                                     # weights behind the glass
            rect(img, x - 3, 30, 12, 2, '#34313f')
            rect(img, x - 5, 27, 3, 8, '#34313f')
            rect(img, x + 8, 27, 3, 8, '#34313f')
        rect(img, 54, 28, 10, 16, '#37576a', outline=OUTLINE)
        flag_pole(img, 58, 10, 9)
    return img


def layer_house(level):
    if level == 'work':
        return hoarding(72, 48)
    img = canvas(72, 48)
    if level == 1:
        house_shape(img, 6, 24, 34, 20, '#bd7f55', '#8a5030', 1)
        for x in (46, 68):
            rect(img, x, 20, 2, 24, '#6f4024', outline=OUTLINE)
        line(img, (46, 22), (68, 24), OUTLINE)
        for i, c in enumerate((KEY_SHIRT, '#f4f1dc', KEY_SHIRT)):   # shirts on the line
            rect(img, 49 + i * 6, 24, 5, 8, c, outline=OUTLINE)
    elif level == 2:
        house_shape(img, 8, 20, 54, 24, '#f7eec8', '#b85a36', 3)
    else:
        house_shape(img, 8, 12, 56, 32, '#f7eec8', KEY_SHIRT, 4)
        for i in range(3):
            x = 12 + i * 13
            rect(img, x, 30, 8, 9, '#5fb0e4', outline=OUTLINE)
        rect(img, 10, 27, 38, 2, '#c4a874', outline=OUTLINE)
    return img


def layer_door(level):
    if level == 'work':
        return hoarding(40, 40)
    img = canvas(40, 40)
    wall = {1: '#bd7f55', 2: '#e2cd9c', 3: '#eef4f6'}[level]
    box(img, 3, 7, 34, 32, wall, lo='#9c805a')
    rect(img, 1, 3, 38, 6, '#8a5030' if level == 1 else KEY_SHIRT, outline=OUTLINE)
    if level == 1:
        rect(img, 12, 15, 16, 24, '#6f4024', outline=OUTLINE)
        for x in (17, 22):
            rect(img, x, 15, 1, 24, '#4f2c1e')
        line(img, (13, 18), (27, 24), '#a9683a', 2)
        for d in ((6, 14), (7, 15), (7, 16), (8, 17), (31, 28), (32, 29)):
            img.putpixel(d, col('#8a5030'))
    elif level == 2:
        rect(img, 11, 14, 18, 25, KEY_SHIRT, outline=OUTLINE)
        rect(img, 11, 26, 18, 3, KEY_TRIM)
        rect(img, 25, 27, 2, 3, '#ffd21f')
    else:
        rect(img, 7, 14, 26, 25, '#5fb0e4', outline=OUTLINE)
        rect(img, 19, 14, 2, 25, '#eef4f6', outline=OUTLINE)
        line(img, (9, 30), (15, 18), '#b9e3f3')
        rect(img, 3, 11, 34, 3, KEY_TRIM)
        for x in (4, 34):
            ell(img, x + 0.5, 34, 2.5, 4, '#2d6a38', outline=OUTLINE)
    return img


def lockers(level):
    img = rooms.lockers().convert('RGBA')
    rng = random.Random(71)
    if level == 1:                                            # damp, flaked paint and the famous leak
        for x0, y0 in ((24, 30), (286, 22), (352, 56), (150, 14)):
            for _ in range(9):
                ell(img, x0 + rng.randrange(-9, 10), y0 + rng.randrange(-5, 6), rng.randrange(2, 6),
                    rng.randrange(1, 4), rng.choice(['#9c805a', '#ac9c70']))
        for x0, y0 in ((296, 40), (372, 20), (30, 60)):
            line(img, (x0, y0), (x0 + 5, y0 + 9), '#6f5842')
            line(img, (x0 + 5, y0 + 9), (x0 + 2, y0 + 17), '#6f5842')
        box(img, 296, 100, 13, 12, '#85828e', hi='#c9c5bd')
        rect(img, 298, 101, 9, 2, '#5fb0e4')
        for y in (44, 66, 88):
            rect(img, 302, y, 1, 3, '#7cc6ea')
    else:
        rect(img, 0, 11, 480, 3, '#b9e3f3')
        rect(img, 370, 10, 2, 8, '#34313f')                   # the ceiling fan
        for a, b in (((354, 19), (370, 21)), ((388, 19), (372, 21))):
            line(img, a, b, OUTLINE, 3)
            line(img, a, b, '#c9c5bd')
        ell(img, 371, 20, 3, 3, '#6d6a7e', outline=OUTLINE)
    if level == 3:
        box(img, 300, 88, 74, 22, '#1a5189', hi='#5fb0e4', lo='#1b3644')     # the sofa
        box(img, 300, 80, 74, 13, '#1a5189', hi='#5fb0e4')
        for x in (296, 370):
            box(img, x, 90, 9, 20, '#1a5189', hi='#5fb0e4', lo='#1b3644')
        rect(img, 336, 82, 1, 22, '#1b3644')
        for x in (304, 366):
            rect(img, x, 110, 4, 3, '#4f2c1e', outline=OUTLINE)
        box(img, 6, 40, 40, 26, '#34313f', hi='#6d6a7e')                      # a television
        rect(img, 10, 44, 28, 18, '#3e8a3c', outline=OUTLINE)
        rect(img, 23, 44, 1, 18, '#b9e3f3')
        ell(img, 30, 52, 2, 2, '#f4f1dc')
        rect(img, 40, 46, 4, 2, '#dd3333')
    return img


# ---------------------------------------------------------------- the people of the works and the sponsors
def worker(kind, f):
    """A mason seen from the front: helmet, face, orange vest over a grey shirt, jeans and boots."""
    img = canvas(32, 32)
    skin = SKINS[2]
    bob = (0, 0, 1, 1, 0, 0)[f] if kind == 'hammer' else 0
    for x in (11, 17):                                       # legs and boots
        rect(img, x, 21, 4, 8, '#1a5189', outline=OUTLINE)
        box(img, x - 1, 28, 6, 3, '#6f4024', hi='#8a5030')
    box(img, 10, 13 + bob, 12, 10, '#d57f24', hi='#e98a45', lo='#b85e00')
    rect(img, 15, 14 + bob, 2, 8, '#9d99aa')                  # the shirt in the open vest
    rect(img, 10, 19 + bob, 12, 1, '#fbf4d8')
    box(img, 12, 6 + bob, 9, 8, skin[1], hi=skin[0], lo=skin[2])
    for x in (14, 18):
        rect(img, x, 9 + bob, 1, 2, OUTLINE)
    rect(img, 15, 12 + bob, 3, 1, '#4f2c1e')
    poly(img, [(11, 7 + bob), (12, 3 + bob), (15, 1 + bob), (18, 1 + bob), (21, 3 + bob), (22, 7 + bob)],
         '#ffd21f', outline=OUTLINE)
    rect(img, 9, 7 + bob, 15, 1, OUTLINE)
    rect(img, 16, 2 + bob, 1, 4, '#fbf4d8')

    def arm(points):
        for a_, b_ in zip(points, points[1:]):
            line(img, a_, b_, OUTLINE, 4)
        for a_, b_ in zip(points, points[1:]):
            line(img, a_, b_, '#9d99aa', 2)
        x, y = points[-1]
        box(img, x - 2, y - 2, 4, 4, skin[1], hi=skin[0])

    if kind == 'wave':
        arm([(10, 15), (7, 19), (8, 23)])
        x = (25, 27, 28, 27, 25, 24)[f]
        arm([(22, 15), (26, 13), (x, 6)])
    else:                                                    # the hammer goes up and comes down on a nail
        hand, head = (((24, 9), (27, 4)), ((25, 11), (29, 7)), ((26, 14), (30, 12)), ((26, 18), (28, 23)),
                      ((26, 18), (28, 23)), ((25, 12), (29, 8)))[f]
        arm([(10, 15), (8, 19), (11, 21)])
        line(img, hand, head, OUTLINE, 3)
        line(img, hand, head, '#c9854c')
        rect(img, head[0] - 2, head[1] - 2, 4, 4, '#b8ccd6', outline=OUTLINE)
        arm([(22, 15), (25, 17 if f in (3, 4) else 14), hand])
        if f in (3, 4):
            for dx, dy in ((-3, -1), (2, -3), (3, 1)):
                rect(img, head[0] + dx, head[1] + dy, 1, 1, '#fbf4d8')
    return img


def kid(tone, clip_, f):
    """An academy boy or girl: the match sprite in a 24 px cell, a size under the grown players."""
    skin, hair = ((0, 4), (1, 1), (2, 0), (3, 0))[tone - 1]
    big = man('run' if clip_ == 'run' else 'kick', 'side', f % (6 if clip_ == 'run' else 4), skin=skin, hair=hair)
    img = canvas(24, 24)
    bb = big.getbbox()
    part = big.crop(bb)
    part = part.resize((max(1, round(part.width * 0.84)), max(1, round(part.height * 0.84))), Image.NEAREST)
    img.alpha_composite(part, (max(0, (24 - part.width) // 2), max(0, 23 - part.height)))
    if clip_ == 'kick':
        x = (17, 17, 18, 20, 21, 21)[f]
        put(img, sprite('.ooo.\nofwfo\nofkfo\nofffo\n.ooo.', {'o': OUTLINE, 'f': '#f4f1dc', 'w': '#ffffff',
                                                            'k': '#34313f'}), x - 2, 18 - (0, 0, 0, 3, 7, 9)[f])
    return img


def sponsor(name):
    img = canvas(32, 16)
    bg, fg = {'bigode': ('#3e8a3c', '#f4f1dc'), 'soneca': ('#1a5189', '#b9e3f3'), 'boaviagem': ('#34313f', '#e2cd9c'),
              'parafuso': ('#f7c62f', '#34313f'), 'radioroca': ('#dd3333', '#fbf4d8'),
              'levedois': ('#f4f1dc', '#dd3333'), 'devagar': ('#d57f24', '#283a0b'), 'cida': ('#f7eec8', '#8a5030')}[name]
    box(img, 1, 1, 30, 14, bg)
    if name == 'bigode':
        for s in (-1, 1):
            ell(img, 16 + s * 5, 8, 5, 3, fg)
            ell(img, 16 + s * 10, 6, 2, 2, fg)
        rect(img, 15, 6, 2, 3, fg)
    elif name == 'soneca':
        ell(img, 10, 10, 7, 3, fg)
        for x, y, s in ((18, 7, 5), (25, 3, 3)):
            rect(img, x, y, s, 1, fg)
            rect(img, x, y + s - 1, s, 1, fg)
            line(img, (x + s - 1, y), (x, y + s - 1), fg)
    elif name == 'boaviagem':                                   # a coffin with wings, off on holiday
        for d in (-1, 1):
            poly(img, [(16 + d * 4, 6), (16 + d * 13, 3), (16 + d * 12, 6), (16 + d * 11, 6), (16 + d * 10, 8),
                       (16 + d * 8, 8), (16 + d * 7, 10), (16 + d * 4, 10)], '#f4f1dc')
        poly(img, [(14, 2), (18, 2), (20, 6), (18, 13), (14, 13), (12, 6)], fg, outline=OUTLINE)
        rect(img, 15, 4, 2, 7, bg)
        rect(img, 14, 6, 4, 2, bg)
    elif name == 'parafuso':
        rect(img, 5, 4, 6, 9, fg)
        rect(img, 11, 6, 15, 5, fg)
        for x in range(13, 26, 3):
            line(img, (x, 6), (x + 2, 10), bg)
        poly(img, [(26, 6), (29, 8.5), (26, 11)], fg)
    elif name == 'radioroca':
        box(img, 5, 6, 13, 8, fg)
        ell(img, 9, 10, 2, 2, bg)
        line(img, (8, 6), (5, 2), fg)
        for r in (4, 7):
            for a in range(-50, 51, 10):
                img.putpixel((int(20 + r * math.cos(math.radians(a))), int(8 + r * math.sin(math.radians(a)))), col(fg))
    elif name == 'levedois':
        for x in (4, 12):
            poly(img, [(x, 6), (x + 7, 6), (x + 8, 13), (x - 1, 13)], fg)
            line(img, (x + 2, 5), (x + 5, 3), fg)
        for j, row in enumerate(('####.', '....#', '...#.', '..#..', '.#...', '#....', '#####')):
            for i, c in enumerate(row):
                if c == '#':
                    img.putpixel((23 + i, 4 + j), col(fg))
    elif name == 'devagar':                                     # the tractor
        rect(img, 6, 3, 9, 2, fg)                                # cab roof and posts
        rect(img, 7, 5, 1, 4, fg)
        rect(img, 13, 5, 1, 4, fg)
        rect(img, 12, 8, 15, 4, fg)                              # bonnet
        rect(img, 21, 3, 2, 5, fg)                               # exhaust
        ell(img, 10, 10, 4.6, 4.6, fg)
        ell(img, 10, 10, 2, 2, bg)
        ell(img, 24, 12, 2.6, 2.6, fg)
        img.putpixel((24, 12), col(bg))
    else:
        for x, y, r in ((9, 9, 5), (19, 10, 4.5), (25, 7, 3.5)):
            ell(img, x, y, r, r * 0.85, '#d57f24', outline=fg)
            ell(img, x - 1, y - 1.5, r * 0.5, r * 0.3, '#f6d878')
    return img


def citizen(**changes):
    base = next(p for p in CAST if p['id'] == 'presi')
    return dict(dict(base, extras=[], mouth={}, pin=False), **changes)


def mayor():
    p = citizen(head='round', skin=2, hair=6, style=H.TUFTS, body='suit', moustache=H.moustache_handle, neck=6,
                broad=1, cloth=('#55505f', '#34313f', '#262134'))
    img = bust(p, 'happy')
    for i in range(16):                                       # the sash
        rect(img, 8 + i * 2, 47 - i, 4, 2, '#f7c62f' if i % 5 else '#3e8a3c')
    for x, y in ((36, 40), (43, 40)):                         # the big scissors
        ell(img, x, y + 3, 3.4, 3.4, '#dd3333', outline=OUTLINE)
        ell(img, x, y + 3, 1.4, 1.4, '#f4f1dc')
    for a, b in (((37, 40), (44, 24)), ((42, 40), (35, 24))):
        line(img, a, b, OUTLINE, 3)
        line(img, (a[0] + 1, a[1]), (b[0] + 1, b[1]), '#eef4f6')
    return img


def ribbon_frames():
    """The scissors close, the ribbon parts and falls."""
    out = []
    for f in range(6):
        img = canvas(96, 16)
        drop = (0, 0, 2, 5, 8, 9)[f]
        gap = (0, 0, 3, 8, 14, 18)[f]
        for s, x0, x1 in ((-1, 1, 48), (1, 48, 95)):
            if s < 0:
                pts = [(x0, 3), (x1 - gap, 3 + drop), (x1 - gap, 8 + drop), (x0, 8)]
            else:
                pts = [(x0 + gap, 3 + drop), (x1, 3), (x1, 8), (x0 + gap, 8 + drop)]
            poly(img, pts, '#dd3333', outline=OUTLINE)
            line(img, pts[0], pts[1], '#ff7a66')
        if f < 3:
            open_ = (5, 2, 0)[f]
            for s in (-1, 1):
                line(img, (48 - s * 3, 14), (48 + s * open_, 1), OUTLINE, 2)
                line(img, (48 - s * 3, 14), (48 + s * open_, 1), '#eef4f6')
                ell(img, 48 - s * 4, 13, 2.2, 2.2, '#f7c62f', outline=OUTLINE)
        else:
            for x, y in ((40, 2), (56, 1), (48, 10), (36, 12), (61, 11)):
                rect(img, x, y + f - 3, 2, 2, '#ffd21f')
        out.append(img)
    return out


def mother_frames():
    """Dona mãe with the cardboard: a heart and the number of her child."""
    p = citizen(head='heart', skin=2, hair=1, style=H.BOB, body='tee:wine', moustache=None, lashes=True,
                lip='#8c3f2c', neck=4, age=1, iris='#3f2218')
    out = []
    for f in range(4):
        img = canvas(48, 48)
        img.alpha_composite(bust(p, 'talk' if f % 2 else 'happy', bob=0), (0, -5 + (f % 2)))
        y = 30 - (0, 2, 3, 1)[f]
        box(img, 7, y, 34, 16, '#f7eec8', hi='#ffffff', lo='#c4a874')
        for cx in (17, 23):
            ell(img, cx, y + 6, 3.4, 3.2, '#dd3333')
        poly(img, [(14, y + 7), (26, y + 7), (20, y + 13)], '#dd3333')
        text(img, 30, y + 4, '!', '#9c1f2c')
        for x in (3, 39):
            box(img, x, y + 5, 7, 8, SKINS[2][1], hi=SKINS[2][0], lo=SKINS[2][2])
        out.append(img)
    return out


MINI = {
    'stands': """
...rrrrrrrr...
..rrrrrrrrrr..
..g........g..
..gywlrylwrg..
..gggggggggg..
.gwrylwrylwyg.
.gggggggggggg.
gylwrylwrylwrg
gggggggggggggg""",
    'pitch': """
eeeeeeeeeeeeee
ewwwwwwwwwwwwe
ewEEEEwwEEEEwe
ewwwEwEEwEwwwe
ewEwEwEEwEwEwe
ewwwEwEEwEwwwe
ewEEEEwwEEEEwe
ewwwwwwwwwwwwe
eeeeeeeeeeeeee""",
    'training': """
.gg........gg.
.gg........gg.
ggggGGGGGGgggg
ggggGGGGGGgggg
.gg........gg.
.gg........gg.
..............
......yy......
.....yyyy.....
....YYYYYY....""",
    'academy': """
.....ssss.....
.....ssss.....
.....SSSS.....
...rrrrrrrr...
..srrryyrrrs..
....rrrrrr....
....wwwwww....
....ww..ww....
....GG..GG.ww.
...........ww.""",
    'lockers': """
.gggggggggggg.
.gllllgglllg..
.glGGlgglGGlg.
.gllllgglllgg.
.glGGlgglGGlg.
.gllwlgglwllg.
.gllllggllllg.
.gllllggllllg.
.gggggggggggg.
..gg......gg..""",
    'homegrown': """
......rr......
....rrrrrr....
..rrrrrrrrrr..
rrrrrrrrrrrrrr
..wwwwwwwwww..
..wllwwwwllw..
..wllwBBwllw..
..wwwwBBwwww..
..wwwwBBwwww..""",
    'sponsor': """
.....yyyy.....
...yywwyyyy...
..ywyYYYYyyy..
..yyYyyyyYyy..
..yyyYYYyyyy..
..yyyyyyYyyy..
..yyYYYYyyyY..
...yyyyyyyY...
.....YYYY.....
..r.r....r.r..""",
}
PAINT = {'club/scene': club_scene, 'club/mayor': mayor, 'club/ribbon': ribbon_frames, 'club/mother': mother_frames,
         'club/level-pip': lambda: pip(True), 'club/level-pip-off': lambda: pip(False)}
for _n in manifest.LEVELS:
    PAINT[f'club/stadium-{_n}'] = lambda n=_n: stadium(n)
    PAINT[f'club/stadium-{_n}-night'] = lambda n=_n: stadium(n, True)
for _n, _f in ICONS48.items():
    PAINT[f'club/icon-{_n}'] = _f
    PAINT[f'club/icon-{_n}-locked'] = lambda f=_f: lock_over(f())
for _l in (1, 2, 3, 'work'):
    PAINT[f'club/stands-{_l}'] = lambda n=_l: layer_stands(n)
    PAINT[f'club/pitch-{_l}'] = lambda n=_l: layer_pitch(n)
    PAINT[f'club/training-{_l}'] = lambda n=_l: layer_training(n)
    PAINT[f'club/house-{_l}'] = lambda n=_l: layer_house(n)
    PAINT[f'club/door-{_l}'] = lambda n=_l: layer_door(n)
for _l in (1, 2, 3):
    PAINT[f'club/lockers-{_l}'] = lambda n=_l: lockers(n)
for _n in ('hammer', 'wave'):
    PAINT[f'club/worker-{_n}'] = lambda k=_n: [worker(k, f) for f in range(6)]
for _t in (1, 2, 3, 4):
    for _n in ('run', 'kick'):
        PAINT[f'club/kid-{_t}-{_n}'] = lambda t=_t, k=_n: [kid(t, k, f) for f in range(6)]
for _n in manifest.SPONSORS:
    PAINT[f'club/sponsor-{_n}'] = lambda n=_n: sponsor(n)
for _n, _a in MINI.items():
    PAINT[f'club/mini-{_n}'] = lambda a=_a: icon(16, a)
EXTRA = _name_layout()
