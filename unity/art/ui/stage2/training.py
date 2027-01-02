"""The training ground and its five activities, played by the match players (art/player.py)."""
import math
import random

from PIL import Image

from extra.actors import recolour
from extra.fig import HAIR, SHIRT, SHORTS, SKIN, SOCKS, TRIM
from extra.kit import box, ell, icon, line, outlined, poly, put, rect, speckle
from player import CLIPS

from .common import HAIRS, OUTLINE, SKINS, canvas, col, paint

BUILD = {(n, d): fn for n, d, _, _, fn in CLIPS}
_cache = {}
WHITE_KIT = ('#ffffff', '#eef4f6', '#b8ccd6')
BIB = ('#e98a45', '#d57f24', '#b85e00')


def man(clip, direction, i, who=0, bib=False, flip=False, shirt=None, skin=None, hair=None):
    """Frame i of a match clip: this player's skin and hair, the club's shirt (or a bib), white shorts."""
    frames = _cache.get((clip, direction))
    if frames is None:
        frames = _cache[(clip, direction)] = [f.image() for f in BUILD[(clip, direction)]()]
    skin = (who * 5 + 1) % len(SKINS) if skin is None else skin
    hair = (who * 3) % len(HAIRS) if hair is None else hair
    table = {SKIN: tuple(SKINS[skin]), HAIR: tuple(HAIRS[hair]),
             SHORTS: WHITE_KIT, SOCKS: WHITE_KIT}
    if bib:
        table[SHIRT] = BIB
        table[TRIM] = ('#fbf4d8', '#ebd999', '#c3aa55')
    if shirt:
        table[SHIRT] = shirt
        table[TRIM] = WHITE_KIT
    img = recolour(frames[i % len(frames)].copy(), table)
    return img.transpose(Image.FLIP_LEFT_RIGHT) if flip else img


def stand(img, sprite, x, y, shadow=True):
    """Feet at (x, y)."""
    if shadow:
        ell(img, x, y + 1, 8, 2.4, '#2d6a38')
    put(img, sprite, x - 16, y - 28)


def ball(img, x, y, r=3):
    ell(img, x, y, r, r, '#f4f1dc', outline=OUTLINE)
    rect(img, x - 1, y - 1, 2, 2, '#55505f')


def cone(img, x, y):
    poly(img, [(x - 4, y), (x - 1, y - 8), (x + 1, y - 8), (x + 4, y)], '#d57f24', outline=OUTLINE)
    rect(img, x - 2, y - 5, 5, 2, '#f4f1dc')
    rect(img, x - 5, y, 11, 2, '#b85e00', outline=OUTLINE)


def goal(img, x0, y0, w, h):
    for x in range(x0 + 5, x0 + w - 2, 6):
        line(img, (x, y0 + 3), (x, y0 + h - 6), '#b8ccd6')
    for y in range(y0 + 7, y0 + h - 5, 6):
        line(img, (x0 + 3, y), (x0 + w - 3, y), '#b8ccd6')
    for a, b in (((x0, y0), (x0 + w, y0)), ((x0, y0), (x0, y0 + h)), ((x0 + w, y0), (x0 + w, y0 + h))):
        line(img, (a[0] - 1, a[1] - 1), (b[0] - 1, b[1] - 1), OUTLINE, 4)
        line(img, a, b, '#f4f1dc', 2)


def target(img, x, y, hit):
    for r, c in ((8, '#dd3333'), (5, '#f4f1dc'), (2.5, '#dd3333')):
        ell(img, x, y, r, r, '#ffd21f' if hit and r == 5 else c, outline=OUTLINE if r == 8 else None)
    if hit:
        for a in range(8):
            t = a / 8 * math.tau
            line(img, (x + 10 * math.cos(t), y + 10 * math.sin(t)), (x + 14 * math.cos(t), y + 14 * math.sin(t)),
                 '#fbf4d8')


def arc(a, b, t, lift):
    return a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t - lift * 4 * t * (1 - t)


# ---------------------------------------------------------------- the five activities (240 x 135, clear around)
def finishing():
    """Two strikers take turns at the corners of the goal; the keeper dives."""
    out = []
    for f in range(8):
        img = canvas(240, 135)
        goal(img, 150, 22, 80, 66)
        target(img, 162, 34, f == 3)
        target(img, 218, 34, f == 7)
        dive = (0, 1, 2, 3, 4, 2, 1, 0)[f]
        stand(img, man('gk_dive' if f in (2, 3, 4) else 'gk_idle', 'side', dive, who=7, flip=True,
                       shirt=('#86e3bd', '#53a446', '#2d6a38')), 192 + (f in (2, 3, 4)) * 8, 90)
        for who, x, y, start in ((0, 62, 112, 0), (2, 40, 88, 4)):
            p = (f - start) % 8
            if p < 4:
                stand(img, man('kick', 'side', p, who=who), x, y)
            else:
                stand(img, man('idle', 'side', p // 2, who=who), x, y)
        stand(img, man('idle', 'side', f // 2, who=4), 14, 118)
        for i in range(3):
            ball(img, 24 + i * 8, 122 - (i % 2) * 3)
        for start, frm, to in ((0, (74, 108), (162, 34)), (4, (52, 84), (218, 34))):
            p = (f - start) % 8
            if p < 2:
                ball(img, frm[0], frm[1])
            elif p <= 3:
                x, y = arc(frm, to, (p - 1) / 2, 8)
                ball(img, int(x), int(y))
                for k in range(3):
                    sx, sy = arc(frm, to, max(0, (p - 1) / 2 - 0.08 * (k + 1)), 8)
                    rect(img, sx, sy, 2, 2, '#eef4f6')
        out.append(img)
    return out


RING = [(120, 44), (178, 62), (180, 106), (120, 124), (60, 106), (62, 62)]
ORDER = [0, 2, 4, 1, 3, 5, 2, 4]


def passing():
    """The ring keeps the ball from the one in the middle."""
    out = []
    for f in range(8):
        img = canvas(240, 135)
        a, b = RING[ORDER[f]], RING[ORDER[(f + 1) % 8]]
        bx, by = arc(a, b, 0.5, 0)
        faces = [('down', False), ('side', True), ('side', True), ('up', False), ('side', False), ('side', False)]
        for i, ((x, y), (d, flip)) in sorted(enumerate(zip(RING, faces)), key=lambda p: p[1][0][1]):
            if i == ORDER[f]:
                stand(img, man('kick', d, 2, who=i, flip=flip), x, y)
            elif i == ORDER[(f + 1) % 8]:
                stand(img, man('idle', d, 1, who=i, flip=flip), x, y)
            else:
                stand(img, man('idle', d, (f + i) // 2, who=i, flip=flip), x, y)
        chase = (120 + (bx - 120) * 0.45, 84 + (by - 84) * 0.45)
        stand(img, man('run', 'side', f, who=6, bib=True, flip=bx < chase[0]), int(chase[0]), int(chase[1]) + 8)
        ball(img, int(bx), int(by) - 2)
        out.append(img)
    return out


def physical():
    """Slalom between the cones, hurdles, and the fitness man with the watch."""
    out = []
    for f in range(8):
        img = canvas(240, 135)
        for i in range(6):                                       # agility ladder
            rect(img, 20 + i * 14, 24, 2, 16, '#ffd21f')
        for y in (24, 39):
            rect(img, 20, y, 72, 2, '#ffd21f')
        stand(img, man('run', 'side', f, who=1), 24 + f * 9, 38)
        for x in (132, 176):                                     # hurdles
            rect(img, x, 40, 2, 10, '#f4f1dc', outline=OUTLINE)
            rect(img, x + 16, 40, 2, 10, '#f4f1dc', outline=OUTLINE)
            rect(img, x, 39, 18, 3, '#dd3333', outline=OUTLINE)
        lift = (0, 6, 12, 14, 12, 6, 0, 0)[f]
        stand(img, man('jump', 'down', (0, 1, 2, 3, 4, 5, 0, 0)[f], who=3), 141, 54 - lift, shadow=False)
        stand(img, man('run', 'side', f + 2, who=5), 196 + f * 4 - 16, 54)
        cones = [(40 + i * 30, 96 + (i % 2) * 2) for i in range(6)]
        for x, y in cones:
            cone(img, x, y)
        for who, off in ((0, 0.0), (2, 0.5)):
            t = (f / 8 + off) % 1.0
            x = 20 + t * 200
            y = 96 + 14 * math.sin((x - 40) / 30 * math.pi + math.pi / 2)
            stand(img, man('run', 'side', f + who, who=who), int(x), int(y) + 4)
        stand(img, man('talk', 'down', f // 2, who=9, shirt=('#6d6a7e', '#4a4855', '#34313f')), 220, 122)
        box(img, 230, 106, 7, 8, '#f4f1dc')
        line(img, (233, 110), (233 + 2 * math.cos(f / 8 * math.tau), 110 + 2 * math.sin(f / 8 * math.tau)), OUTLINE)
        out.append(img)
    return out


def setpiece():
    """The wall jumps, the ball bends over it into the corner."""
    out = []
    for f in range(8):
        img = canvas(240, 135)
        goal(img, 154, 20, 78, 58)
        dive = (0, 0, 0, 1, 2, 3, 4, 4)[f]
        stand(img, man('gk_dive' if f >= 3 else 'gk_idle', 'side', dive, who=7, flip=True,
                       shirt=('#86e3bd', '#53a446', '#2d6a38')), 192 - (f >= 4) * 8, 80)
        jump = (0, 0, 1, 3, 4, 1, 0, 0)[f]
        for i in range(4):
            lift = (0, 0, 2, 7, 5, 1, 0, 0)[f]
            stand(img, man('jump', 'down', jump if f in (2, 3, 4, 5) else 0, who=i + 2, bib=True), 108 + i * 13,
                  100 - lift, shadow=False)
            ell(img, 108 + i * 13, 101, 7, 2, '#2d6a38') if lift else None
        taker = (0, 1, 2, 3, 3, 3, 0, 0)[f]
        stand(img, man('kick', 'side', taker, who=0), 50 + min(f, 2) * 4, 122)
        stand(img, man('idle', 'side', f // 2, who=1), 26, 106)
        start, end = (68, 118), (166, 30)
        if f < 2:
            ball(img, *start)
        else:
            t = min(1.0, (f - 2) / 4)
            x, y = arc(start, end, t, 22)
            y += 5 if f == 7 else 0                           # it drops inside the net
            ball(img, int(x), int(y))
            for k in range(1, 5):
                if t - 0.07 * k > 0:
                    sx, sy = arc(start, end, t - 0.07 * k, 22)
                    rect(img, sx, sy, 2, 2, '#eef4f6')
        out.append(img)
    return out


def lying(img, x, y, who, kick):
    """A player face down on the massage table, head on a towel to the left."""
    skin = SKINS[(who * 5 + 1) % len(SKINS)]
    hair = HAIRS[(who * 3) % len(HAIRS)]
    box(img, x + 12, y - 8, 20, 9, '#c00000', hi='#ff0000', lo='#800000')
    box(img, x + 31, y - 7, 12, 8, '#eef4f6', hi='#ffffff', lo='#b8ccd6')
    rect(img, x + 42, y - 5, 16, 5, skin[1], outline=OUTLINE)
    rect(img, x + 56, y - 5 - kick, 7, 5, '#eef4f6', outline=OUTLINE)
    ell(img, x + 6, y - 7, 7, 6.5, skin[1], outline=OUTLINE)
    ell(img, x + 6, y - 10, 7, 4.5, hair[1])
    ell(img, x + 4, y - 11, 3, 2, hair[0])
    rect(img, x + 3, y - 5, 3, 1, OUTLINE)                    # eyes shut with pleasure
    rect(img, x + 14, y - 2, 12, 4, skin[1], outline=OUTLINE)


def rest():
    """The massage table, the bench in the shade and the water."""
    out = []
    for f in range(8):
        img = canvas(240, 135)
        # the physio behind the table
        stand(img, man('clap', 'down', f, who=8, shirt=('#ffffff', '#eef4f6', '#b8ccd6')), 92, 80, shadow=False)
        rect(img, 52, 82, 82, 7, '#f4f1dc', outline=OUTLINE)
        rect(img, 52, 86, 82, 3, '#c9c6d2')
        for x in (58, 126):
            rect(img, x, 89, 3, 18, '#6d6a7e', outline=OUTLINE)
        box(img, 56, 76, 18, 7, '#7cc6ea', hi='#b9e3f3')
        lying(img, 60, 82, 2, (0, 0, 1, 2, 1, 0, 0, 0)[f])
        for x in (76, 104):                                   # the hands that knead
            up = (f + x // 28) % 2 * 2
            ell(img, x + (f % 2) * 3, 73 + up, 3.5, 3, '#dfa272', outline=OUTLINE)
        # bench
        for x in (160, 219):
            rect(img, x, 72, 3, 28, '#6f4024', outline=OUTLINE)
        rect(img, 156, 72, 70, 4, '#a9683a', outline=OUTLINE)
        rect(img, 156, 98, 70, 5, '#c9854c', outline=OUTLINE)
        for x in (160, 219):
            rect(img, x, 103, 3, 9, '#6f4024', outline=OUTLINE)
        stand(img, man('sit', 'down', f // 4, who=4), 174, 108, shadow=False)
        stand(img, man('sit', 'down', (f + 4) // 4 + (f == 2), who=1), 207, 108, shadow=False)
        # water cooler and its bubble
        box(img, 24, 84, 16, 22, '#eef4f6', hi='#ffffff', lo='#b8ccd6')
        box(img, 25, 68, 14, 16, '#7cc6ea', hi='#b9e3f3', lo='#5fb0e4')
        ell(img, 32, 80 - f % 6 * 2, 1.5, 1.5, '#ffffff')
        rect(img, 30, 92, 4, 3, '#1a5189')
        for i in range(3):                                    # Z's drifting up from the table
            k = (f + i * 3) % 8
            x, y = 58 - i * 2 + k, 62 - k * 4
            if y > 20:
                s = 3 + k // 3
                for a, b in (((x, y), (x + s, y)), ((x + s, y), (x, y + s)), ((x, y + s), (x + s, y + s))):
                    line(img, (a[0] + 1, a[1] + 1), (b[0] + 1, b[1] + 1), OUTLINE)
                    line(img, a, b, '#fbf4d8')
        out.append(img)
    return out


# ---------------------------------------------------------------- the ground the four slots sit on
def ground():
    img = canvas(480, 270, '#377d37')
    rect(img, 0, 0, 480, 30, '#9ad3ee')
    for cx, cy, r in ((70, 12, 10), (84, 9, 13), (98, 13, 9), (330, 14, 9), (344, 11, 12)):
        ell(img, cx, cy, r, r * 0.55, '#ffffff')
    for x in range(480):
        top = int(22 + 5 * math.sin(x / 37) + 3 * math.sin(x / 13))
        rect(img, x, top, 1, 40 - top, '#6a9f7e')
    # shed and fence
    box(img, 398, 8, 68, 30, '#c4a874', hi='#e2cd9c', lo='#9c805a')
    poly(img, [(392, 10), (432, -2), (472, 10)], '#b85a36', outline=OUTLINE)
    rect(img, 424, 20, 13, 18, '#6f4024', outline=OUTLINE)
    rect(img, 404, 17, 12, 10, '#5fb0e4', outline=OUTLINE)
    for x in range(2, 480, 14):
        rect(img, x, 26, 3, 14, '#a9683a', outline=OUTLINE)
    for y in (29, 35):
        rect(img, 0, y, 480, 2, '#c9854c')
    for i, y in enumerate(range(40, 270, 22)):
        rect(img, 0, y, 480, 22, '#3e8a3c' if i % 2 else '#377d37')
    rect(img, 0, 40, 480, 2, '#2d6a38')
    chalk = '#b9e3f3'
    for a, b in (((6, 46), (474, 46)), ((6, 264), (474, 264)), ((6, 46), (6, 264)), ((474, 46), (474, 264)),
                 ((240, 46), (240, 264))):
        line(img, a, b, chalk)
    for i in range(72):
        t = i / 72 * math.tau
        rect(img, 240 + 34 * math.cos(t), 155 + 34 * math.sin(t), 1, 1, chalk)
    rng = random.Random(9)
    for _ in range(500):
        x, y = rng.randrange(480), rng.randrange(42, 270)
        rect(img, x, y, 1, 2, rng.choice(['#46963f', '#2d6a38']))
    return img


# ---------------------------------------------------------------- icons
ICONS = {
    'finishing': """
..........................
..wwwwwwwwwwwwwwwwwwww....
..wggggggggggggggggggw....
..wg....g....g....gggw....
..wg...rrrr..g....g.gw....
..wg..rrwwrr.g....g.gw....
..wg..rwwwwr.g..wwwwgw....
..wg..rwwwwr.g.wwoowww....
..wg..rrwwrr.g.woooowg....
..wg...rrrr..g.wwoowww....
..wg....g....g..wwwwgw....
..w.................gw....
..w..................w....""",
    'passing': """
.........rrrr.........
.........rrrr.........
.......y..rr..y.......
......y........y......
.....y..........y.....
....y............y....
..rrr.....ww.....rrr..
..rrr....woow....rrr..
..rrr....woow....rrr..
..........ww..........
....y............y....
.....y..........y.....
......y........y......
.......y..rr..y.......
.........rrrr.........
.........rrrr.........""",
    'physical': """
......................
........ll............
.......llll...........
........ll............
....lllllllll.........
...l...llll..l........
.......llll...........
......ll..ll..........
.....ll....ll.........
....ll......ll........
......................
...y......y......y....
..yyy....yyy....yyy...
..yYy....yYy....yYy...
.YYYYY..YYYYY..YYYYY..""",
    'setpiece': """
...............wwww...
.............y.woow...
..........yy...woow...
........y.......ww....
......y...............
.....y..rr..rr..rr....
....y...rr..rr..rr....
....y..rrrrrrrrrrrr...
...y...rrrrrrrrrrrr...
...y...rrrrrrrrrrrr...
.ww....ll..ll..ll.....
woow...ll..ll..ll.....
woow...ll..ll..ll.....
.ww...................""",
    'rest': """
..............llll....
................l.....
...............l......
..............llll....
.........lll..........
..........l...........
.........lll..........
......................
..ss..................
.ssss..rrrrrwwww......
.sssswrrrrrrwwwwssss..
wwwwwwwwwwwwwwwwwwwwww
wwwwwwwwwwwwwwwwwwwwww
..gg..............gg..
..gg..............gg..""",
}

PAINT = {'training/ground': ground, 'training/finishing': finishing, 'training/passing': passing,
         'training/physical': physical, 'training/setpiece': setpiece, 'training/rest': rest}
for _n, _a in ICONS.items():
    PAINT[f'training/icon-{_n}'] = lambda a=_a: icon(32, a)
