"""Champions of the state, of the national cup and of the continental cup: three stages, the captain
raising each trophy and the squad jumping behind."""
import math
import random

from extra import gallery
from extra.actors import front_person, hand
from extra.fig import SHIRT, SHORTS, SKIN, SOCKS, Pen
from extra.actors import recolour
from extra.kit import box, ell, line, outlined, poly, put, rect, speckle

from .club import (CROWD, KEY_SHIRT, KEY_SHIRT2, KEY_TRIM, bleacher, darken, floodlight, person, tree)
from .common import HAIRS, OUTLINE, SKINS, canvas, col, ellipse_set, rect_set
from .cup import PAINT as CUP_PAINT
from .training import man


def stars(img, n, h, seed):
    rng = random.Random(seed)
    for _ in range(n):
        img.putpixel((rng.randrange(480), rng.randrange(h)),
                     col(rng.choice(['#fbf4d8', '#b9e3f3', '#7cc6ea'])))


def crowd_wall(img, y0, rows, seed):
    """A packed stand wall to wall, seen from the pitch: heads, shirts and arms up."""
    rng = random.Random(seed)
    rect(img, 0, y0, 480, rows * 8 + 2, '#262134')
    for r in range(rows):
        y = y0 + r * 8
        rect(img, 0, y + 7, 480, 1, '#34313f')
        for x in range((r % 2) * 3 - 2, 480, 7):
            up = rng.random() < 0.35
            shirt = rng.choice([KEY_SHIRT, KEY_SHIRT, KEY_SHIRT2, KEY_TRIM, '#f4f1dc', '#6d6a7e'])
            skin = SKINS[rng.randrange(len(SKINS))][1]
            yy = y - (1 if up else 0)
            rect(img, x, yy + 4, 5, 4, shirt)
            rect(img, x + 1, yy + 1, 3, 3, skin)
            rect(img, x + 1, yy, 3, 1, HAIRS[rng.randrange(len(HAIRS))][1])
            if up:
                for ax in (x - 1, x + 5):
                    rect(img, ax, yy + 1, 1, 3, skin)
    for x in (116, 358):                                          # stairways
        rect(img, x, y0, 7, rows * 8 + 2, '#4a4855')
        for y in range(y0 + 2, y0 + rows * 8, 4):
            rect(img, x, y, 7, 1, '#6d6a7e')


def podium(img, deck, face, stripe, trim):
    """The champions' stage: the captain's feet are at y 232."""
    rect(img, 120, 232, 240, 5, deck, outline=OUTLINE)
    rect(img, 124, 237, 232, 27, face, outline=OUTLINE)
    for x in range(124, 356, 20):
        rect(img, x, 237, 10, 27, stripe)
    rect(img, 124, 238, 232, 2, trim)
    rect(img, 166, 242, 148, 16, trim, outline=OUTLINE)            # the blank plate for the champion's name
    rect(img, 168, 244, 144, 12, '#f7eec8')
    for x, h in ((104, 20), (360, 20)):
        rect(img, x, 264 - h, 16, h, face, outline=OUTLINE)
        rect(img, x, 264 - h, 16, 3, deck)


def pitch(img, y, a='#3e8a3c', b='#46963f'):
    rect(img, 0, y, 480, 270 - y, a)
    for x in range(0, 480, 48):
        rect(img, x, y, 24, 270 - y, b)
    rect(img, 0, y, 480, 1, OUTLINE)


def litter(img, seed, y0=180, n=300):
    rng = random.Random(seed)
    for _ in range(n):
        rect(img, rng.randrange(479), rng.randrange(y0, 269), rng.choice((1, 2)), 1,
             rng.choice([KEY_SHIRT, KEY_TRIM, '#f4f1dc', '#ffd21f']))


def banner(img, x, y, w, h):
    """A supporters' banner: stripes only, no words."""
    rect(img, x, y, w, h, KEY_SHIRT, outline=OUTLINE)
    rect(img, x, y + 2, w, 2, KEY_TRIM)
    rect(img, x, y + h - 4, w, 2, KEY_TRIM)


def arch(img, metal, x0=96, x1=384, y=30):
    for x in (x0, x1 - 8):
        rect(img, x, y, 8, 214 - y, metal, outline=OUTLINE)
        for j in range(y + 8, 208, 8):
            line(img, (x, j), (x + 7, j + 6), '#65626f')
    rect(img, x0, y, x1 - x0, 10, metal, outline=OUTLINE)
    for x in range(x0 + 2, x1 - 8, 9):
        line(img, (x, y + 1), (x + 7, y + 8), '#65626f')
    for x in range(x0 + 24, x1 - 20, 40):                          # spot lamps with their light
        rect(img, x, y + 10, 8, 6, '#34313f', outline=OUTLINE)
        rect(img, x + 2, y + 15, 4, 2, '#fbf4d8')


def stage_cup():
    img = canvas(480, 270, '#0c1f29')
    rect(img, 0, 40, 480, 30, '#1b3644')
    stars(img, 90, 40, 1)
    for x in (40, 440):
        floodlight(img, x, 40, 100, 3)
    crowd_wall(img, 74, 12, 5)
    for x, w in ((18, 70), (392, 70), (40, 44)):
        banner(img, x, 112 if w > 50 else 146, w, 13)
    rect(img, 0, 172, 480, 6, '#eef4f6', outline=OUTLINE)
    pitch(img, 178)
    litter(img, 2)
    arch(img, '#9d99aa')
    podium(img, '#c9c5bd', KEY_SHIRT2, KEY_SHIRT, KEY_TRIM)
    return img


def church(img, x, y):
    """The little church of an inland square: white front, two blue windows, one tower."""
    rect(img, x + 30, y - 78, 22, 78, '#eef4f6', outline=OUTLINE)
    poly(img, [(x + 28, y - 78), (x + 41, y - 96), (x + 54, y - 78)], '#b85a36', outline=OUTLINE)
    rect(img, x + 40, y - 106, 2, 10, OUTLINE)
    rect(img, x + 37, y - 103, 8, 2, OUTLINE)
    ell(img, x + 41, y - 66, 5, 6, '#1a5189', outline=OUTLINE)
    rect(img, x - 26, y - 46, 56, 46, '#ffffff', outline=OUTLINE)
    poly(img, [(x - 30, y - 46), (x + 2, y - 66), (x + 34, y - 46)], '#b85a36', outline=OUTLINE)
    ell(img, x + 2, y - 47, 5, 5, '#5fb0e4', outline=OUTLINE)
    ell(img, x + 2, y - 22, 9, 9, '#1a5189', outline=OUTLINE)
    rect(img, x - 7, y - 22, 18, 22, '#6f4024', outline=OUTLINE)
    rect(img, x + 1, y - 22, 1, 22, OUTLINE)
    for wx in (x - 20, x + 18):
        rect(img, wx, y - 34, 7, 12, '#1a5189', outline=OUTLINE)


def bandstand(img, x, y):
    rect(img, x - 34, y - 18, 68, 18, '#e2cd9c', outline=OUTLINE)
    rect(img, x - 36, y - 20, 72, 4, '#c4a874', outline=OUTLINE)
    for px_ in (x - 30, x - 11, x + 9, x + 28):
        rect(img, px_, y - 52, 3, 32, '#556b80', outline=OUTLINE)
    poly(img, [(x - 40, y - 52), (x - 12, y - 70), (x + 12, y - 70), (x + 40, y - 52)], '#b85a36', outline=OUTLINE)
    rect(img, x - 1, y - 78, 2, 8, OUTLINE)
    ell(img, x, y - 79, 3, 3, '#ffd21f', outline=OUTLINE)
    for px_ in range(x - 34, x + 34, 6):
        rect(img, px_, y - 30, 1, 10, '#556b80')
    rect(img, x - 34, y - 31, 68, 2, '#556b80')


def bunting(img, x0, y0, x1, y1, sag):
    n = 40
    last = (x0, y0)
    for i in range(1, n + 1):
        t = i / n
        p = (int(x0 + (x1 - x0) * t), int(y0 + (y1 - y0) * t + sag * math.sin(t * math.pi)))
        line(img, last, p, OUTLINE)
        if i % 2 and i < n:
            c = (KEY_SHIRT, KEY_TRIM, '#f4f1dc')[(i // 2) % 3]
            poly(img, [(p[0] - 4, p[1]), (p[0] + 4, p[1]), (p[0], p[1] + 9)], c, outline=OUTLINE)
        last = p


def stage_state():
    """Late afternoon on the town square: church, bandstand, bunting and the whole town."""
    img = canvas(480, 270, '#f0bb95')
    for y, c in ((0, '#7cc6ea'), (36, '#b9e3f3'), (66, '#f7eec8'), (92, '#f6d878')):
        rect(img, 0, y, 480, 200 - y, c)
        if y:
            speckle(img, rect_set(0, y - 5, 480, 5), c, 0.5)
    ell(img, 88, 96, 22, 22, '#ffd21f')
    for x in range(480):
        top = int(128 + 12 * math.sin(x / 61 + 1) + 5 * math.sin(x / 19))
        rect(img, x, top, 1, 190 - top, '#6a9f7e')
    for x, wall, roof in ((2, '#f7eec8', '#b85a36'), (40, '#9ad3ee', '#8c3f2c'), (78, '#f0bb95', '#b85a36'),
                          (300, '#e2cd9c', '#8c3f2c'), (340, '#dfead2', '#b85a36')):
        rect(img, x, 148, 36, 34, wall, outline=OUTLINE)
        poly(img, [(x - 2, 148), (x + 8, 136), (x + 30, 136), (x + 39, 148)], roof, outline=OUTLINE)
        rect(img, x + 6, 158, 9, 11, '#1a5189', outline=OUTLINE)
        rect(img, x + 21, 160, 9, 22, '#6f4024', outline=OUTLINE)
    church(img, 418, 182)
    bandstand(img, 60, 196)
    for x in (130, 372, 468):
        tree(img, x, 188, 13)
    rect(img, 0, 182, 480, 88, '#c9854c')
    for j, y in enumerate(range(186, 270, 8)):
        for x in range((j % 2) * 8 - 8, 480, 16):
            rect(img, x + 1, y, 14, 7, '#d8794a' if (x + y) % 5 == 0 else '#e2cd9c')
    for i in range(54):                                           # the town, two rows
        x = 6 + i * 9 if i < 27 else 10 + (i - 27) * 18
        if not 112 < x < 368:
            person(img, x, 214 + (i % 3) * 3 if i < 27 else 244 + (i % 2) * 5, i, flag=i % 6 == 2)
    bunting(img, 0, 14, 480, 10, 30)
    bunting(img, 0, 70, 176, 20, 14)
    bunting(img, 304, 20, 480, 62, 14)
    litter(img, 7, 190, 260)
    podium(img, '#c9854c', '#8a5030', '#a9683a', KEY_SHIRT)
    return img


def burst(img, cx, cy, r, c, seed):
    rng = random.Random(seed)
    for i in range(14):
        a = i / 14 * math.tau
        d = r * (0.8 + rng.random() * 0.35)
        line(img, (cx + math.cos(a) * d * 0.5, cy + math.sin(a) * d * 0.5),
             (cx + math.cos(a) * d * 0.85, cy + math.sin(a) * d * 0.85), c)
        rect(img, int(cx + math.cos(a) * d), int(cy + math.sin(a) * d), 2, 2, c)
    rect(img, cx - 1, cy - 1, 3, 3, '#fbf4d8')


def stage_continent():
    """The night of the continent: two tiers, fireworks and the condor over the stage."""
    img = canvas(480, 270, '#17121f')
    rect(img, 0, 30, 480, 30, '#262134')
    stars(img, 60, 36, 9)
    for cx, cy, r, c, k in ((56, 28, 22, '#ff7a66', 1), (420, 24, 24, '#ffd21f', 2), (130, 14, 14, '#7cc6ea', 3),
                            (356, 44, 14, '#53a446', 4)):
        burst(img, cx, cy, r, c, k)
    crowd_wall(img, 58, 5, 11)
    rect(img, 0, 100, 480, 10, '#556b80', outline=OUTLINE)
    rect(img, 0, 103, 480, 3, '#ffd21f')
    crowd_wall(img, 112, 8, 12)
    for x, w in ((14, 60), (406, 60)):
        banner(img, x, 128, w, 14)
    rect(img, 0, 176, 480, 6, '#1b3644', outline=OUTLINE)
    pitch(img, 182, '#2d6a38', '#3e8a3c')
    litter(img, 12)
    arch(img, '#d57f24', y=26)
    emblem = crest()
    img.alpha_composite(emblem, (208, 30))
    podium(img, '#ffd21f', '#1b3644', '#1a5189', '#f7c62f')
    return img


def crest():
    """The invented continental cup's badge: a condor with open wings over two snowy peaks."""
    img = canvas(64, 64)
    shield = [(6, 6), (58, 6), (58, 36), (46, 52), (32, 61), (18, 52), (6, 36)]
    poly(img, shield, '#ffd21f', outline=OUTLINE)
    poly(img, [(9, 9), (55, 9), (55, 35), (44, 50), (32, 57), (20, 50), (9, 35)], '#1a5189', outline=OUTLINE)
    poly(img, [(11, 40), (22, 30), (28, 38), (39, 27), (53, 41), (44, 50), (32, 56), (20, 50)], '#556b80')
    poly(img, [(18, 34), (22, 30), (26, 35), (23, 34), (21, 36)], '#eef4f6')
    poly(img, [(34, 32), (39, 27), (45, 33), (41, 32), (39, 35), (37, 32)], '#eef4f6')
    wing = [(28, 22), (20, 16), (10, 12), (12, 17), (9, 18), (13, 21), (10, 23), (16, 25), (14, 28), (22, 27),
            (28, 30)]
    for pts in (wing, [(63 - x, y) for x, y in wing]):
        poly(img, pts, '#34313f', outline=OUTLINE)
    for pts in ([(14, 18), (22, 20), (26, 24), (18, 23)], [(49, 18), (41, 20), (37, 24), (45, 23)]):
        poly(img, pts, '#eef4f6')
    poly(img, [(28, 20), (35, 20), (36, 32), (34, 38), (29, 38), (27, 32)], '#262134', outline=OUTLINE)
    ell(img, 31.5, 21.5, 5, 2.5, '#ffffff', outline=OUTLINE)          # the white ruff
    ell(img, 31.5, 16.5, 3.5, 3.5, '#d8794a', outline=OUTLINE)
    poly(img, [(34, 15), (38, 18), (34, 19)], '#ffd21f', outline=OUTLINE)
    rect(img, 32, 15, 1, 1, OUTLINE)
    for x in (28, 34):
        rect(img, x, 39, 2, 3, '#f7c62f')
    for x in (20, 32, 44):                                            # three stars over the shield
        poly(img, [(x, 0), (x + 1.5, 3), (x + 4, 3.5), (x + 2, 5.5), (x + 3, 8), (x, 6.5), (x - 3, 8), (x - 2, 5.5),
                   (x - 4, 3.5), (x - 1.5, 3)], '#fbf4d8', outline=OUTLINE)
    return img


def crest_icon():
    img = canvas(16, 16)
    poly(img, [(1, 1), (15, 1), (15, 9), (8, 15), (1, 9)], '#1a5189', outline=OUTLINE)
    rect(img, 1, 1, 14, 2, '#ffd21f')
    for pts in ([(7, 6), (2, 4), (3, 8), (7, 9)], [(9, 6), (14, 4), (13, 8), (9, 9)]):
        poly(img, pts, '#262134')
    rect(img, 7, 5, 2, 7, '#262134')
    rect(img, 7, 7, 2, 1, '#ffffff')
    rect(img, 7, 4, 2, 2, '#d8794a')
    rect(img, 4, 6, 2, 1, '#eef4f6')
    rect(img, 10, 6, 2, 1, '#eef4f6')
    return img


# ---------------------------------------------------------------- the captain raises it
def trophy(kind):
    if kind == 'state':
        return CUP_PAINT['cup/jar']()
    return gallery.PAINT[f"gallery/trophy-{'copa-nacional' if kind == 'cup' else 'continental'}"]()


def lift(kind):
    prize = trophy(kind)
    low = prize.getbbox()[3]                 # the row just under its base
    frames = []
    k = 1.3
    for f in range(8):
        pump = (0, -1, -3, -4, -3, -1, 0, 1)[f]
        sway = (0, 1, 2, 1, 0, -1, -2, -1)[f]
        skin = 2
        wrists = [(s * 11 + sway, -76 + pump) for s in (-1, 1)]
        arms = tuple(((s * 22, -58 + pump // 2), wrists[i], (0, -1), None) for i, s in enumerate((-1, 1)))
        body = front_person((160, 176), (80, 170), k, coat=None, kit=True, skin=skin, hair=1,
                            face='yell' if f in (2, 3, 4) else 'joy', arms=arms, hands=False,
                            dy=max(0, pump) * 0.8, head_dy=0)
        base_y = int(170 + (-76 + pump - 3) * k)
        put(body, prize, 80 + round(sway * k) - prize.width // 2, base_y - low + 2)
        pen = Pen((160, 176), (80, 170))
        for i, s in enumerate((-1, 1)):
            hand(pen, (wrists[i][0] * k, wrists[i][1] * k), (0, -1), 'fist', -s, 0.95 * k)
        body.alpha_composite(recolour(pen.img, {SKIN: SKINS[skin]}))
        recolour(body, {SHORTS: ('#ffffff', '#eef4f6', '#b8ccd6'), SOCKS: SHIRT})   # only the shirt is keyed
        frames.append(body)
    return frames


def squad():
    frames = []
    cast = (('jump', 'down'), ('clap', 'down'), ('jump', 'down'), ('clap', 'down'), ('jump', 'down'),
            ('clap', 'down'), ('jump', 'down'))
    for f in range(6):
        img = canvas(240, 48)
        for i, (clip_, way) in enumerate(cast):
            put(img, man(clip_, way, f + i * 2, who=i, flip=i % 2 == 1), 4 + i * 33, 14 + (i % 2) * 2)
        frames.append(img)
    return frames


PAINT = {'ceremony/stage-cup': stage_cup, 'ceremony/stage-state': stage_state,
         'ceremony/stage-continent': stage_continent, 'ceremony/squad': squad,
         'continent/crest': crest, 'continent/icon': crest_icon}
for _k in ('cup', 'state', 'continent'):
    PAINT[f'ceremony/lift-{_k}'] = lambda k=_k: lift(k)
