"""The screens around the game: save lockers, loading, first visit tips, credits, empty and error states and
the video review."""
import math
import random

from PIL import Image

import player
from extra import heads
from extra.actors import hand, recolour, tortoise_walk
from extra.body import arm, leg, shorts, torso
from extra.fig import HAIR, SHIRT, SHORTS, SKIN, SOCKS, TRIM, Pen, capsule, scale2x
from extra.kit import box, ell, line, outlined, poly, put, rect, speckle
from season import trophies
from season.animals import tortoise

from . import manifest
from .ceremony import church, crowd_wall, pitch
from .club import KEY_SHIRT, KEY_TRIM, bleacher, floodlight, tree
from .common import HAIRS, OUTLINE, SKINS, canvas, col, edge, ellipse_set, paint, rect_set
from .training import man

SLATE = ('#85828e', '#6d6a7e', '#55505f', '#4a4855', '#34313f')


# ---------------------------------------------------------------- save slots: lockers
def wall():
    img = canvas(480, 270, '#37576a')
    for y in range(0, 210, 14):
        rect(img, 0, y, 480, 1, '#1b3644')
        for x in range((y // 14 % 2) * 14, 480, 28):
            rect(img, x, y, 1, 14, '#1b3644')
    rect(img, 0, 16, 480, 8, KEY_SHIRT, outline=OUTLINE)
    rect(img, 0, 19, 480, 2, KEY_TRIM)
    for x in (112, 240, 368):                                     # ceiling lamps
        box(img, x - 14, 0, 28, 6, '#eef4f6')
        speckle(img, {(a, b) for b in range(26, 52) for a in range(x - 14 - (b - 26), x + 14 + (b - 26))},
                '#556b80', 0.25)
    rect(img, 0, 210, 480, 60, '#c9c5bd')
    rect(img, 0, 210, 480, 2, OUTLINE)
    for x in range(0, 480, 32):
        rect(img, x, 212, 1, 58, '#85828e')
    for y in (232, 252):
        rect(img, 0, y, 480, 1, '#85828e')
    for x0, x1 in ((8, 56), (424, 472)):                          # benches at the sides
        rect(img, x0, 196, x1 - x0, 8, '#c9854c', outline=OUTLINE)
        for x in (x0 + 4, x1 - 8):
            rect(img, x, 204, 4, 26, '#6f4024', outline=OUTLINE)
    ell(img, 30, 188, 8, 8, '#f4f1dc', outline=OUTLINE)
    rect(img, 28, 186, 4, 4, '#34313f')
    rect(img, 436, 188, 22, 8, KEY_SHIRT, outline=OUTLINE)        # a folded towel
    rect(img, 436, 190, 22, 2, KEY_TRIM)
    return img


def frame_of(img, metal=('#b8ccd6', '#556b80')):
    box(img, 2, 2, 108, 172, metal[1], hi=metal[0], lo='#37576a')
    for x in (8, 96):
        rect(img, x, 174, 8, 2, OUTLINE)


def tags(img, paper='#f7eec8'):
    rect(img, 22, 25, 68, 14, '#d57f24', outline=OUTLINE)
    rect(img, 24, 26, 64, 12, '#f7eec8')
    rect(img, 22, 106, 68, 44, paper, outline=OUTLINE)
    ell(img, 56, 106, 3, 3, '#dd3333', outline=OUTLINE)


def door(img, x0, x1, skew=0):
    body = [(x0, 14), (x1, 14 + skew), (x1, 168 - skew), (x0, 168)]
    poly(img, body, '#7f9aac', outline=OUTLINE)
    line(img, (x0 + 2, 16), (x0 + 2, 165), '#b8ccd6', 2)
    return body


def vents(img):
    for y in range(48, 72, 5):
        rect(img, 38, y, 36, 2, '#37576a')
        rect(img, 38, y + 2, 36, 1, '#b8ccd6')


def inside(img, used):
    rect(img, 10, 14, 92, 154, '#1b3644', outline=OUTLINE)
    rect(img, 10, 14, 6, 154, '#0c1f29')
    rect(img, 10, 40, 92, 4, '#556b80', outline=OUTLINE)          # the shelf
    rect(img, 16, 52, 80, 3, '#85828e', outline=OUTLINE)          # the rail
    if used:
        line(img, (56, 55), (56, 60), '#b8ccd6')
        poly(img, [(42, 60), (50, 60), (56, 65), (62, 60), (70, 60), (82, 72), (74, 80), (72, 76), (72, 104),
                   (40, 104), (40, 76), (38, 80), (30, 72)], KEY_SHIRT, outline=OUTLINE)
        line(img, (50, 61), (56, 66), KEY_TRIM)
        line(img, (62, 61), (56, 66), KEY_TRIM)
        rect(img, 40, 92, 32, 3, KEY_TRIM)
        for x in (28, 62):                                        # the boots on the floor
            poly(img, [(x, 154), (x + 10, 154), (x + 11, 160), (x + 22, 161), (x + 22, 166), (x, 166)], '#34313f',
                 outline=OUTLINE)
            rect(img, x + 2, 156, 6, 1, '#eef4f6')
        ell(img, 88, 158, 8, 8, '#f4f1dc', outline=OUTLINE)
        rect(img, 86, 156, 4, 4, '#34313f')
    else:
        line(img, (56, 55), (56, 62), '#b8ccd6')                  # an empty hanger
        line(img, (56, 62), (40, 72), '#b8ccd6')
        line(img, (56, 62), (72, 72), '#b8ccd6')
        line(img, (40, 72), (72, 72), '#b8ccd6')
        for x, y in ((18, 20), (19, 21), (20, 22), (21, 23), (22, 24), (24, 20), (23, 21), (21, 22), (20, 25)):
            img.putpixel((x, y), col('#9d99aa'))                  # a cobweb
        speckle(img, rect_set(16, 160, 80, 6), '#556b80', 0.3)


def locker(kind):
    img = canvas(112, 176)
    frame_of(img)
    if kind == 'empty':
        inside(img, False)
        poly(img, [(2, 12), (10, 16), (10, 166), (2, 172)], '#7f9aac', outline=OUTLINE)
        tags(img, '#c9c5bd')
        rect(img, 52, 120, 8, 20, '#85828e')                      # a plus on the blank card: a new career
        rect(img, 46, 126, 20, 8, '#85828e')
        return img
    door(img, 10, 102)
    vents(img)
    tags(img)
    box(img, 90, 88, 7, 14, '#c9c5bd', hi='#ffffff', lo='#85828e')
    if kind == 'used':
        poly(img, [(46, 76), (66, 76), (66, 88), (56, 98), (46, 88)], KEY_SHIRT, outline=OUTLINE)
        rect(img, 48, 80, 17, 3, KEY_TRIM)
        ell(img, 56, 88, 3.5, 3.5, '#f4f1dc', outline=OUTLINE)
        return img
    for a, b in (((20, 78), (40, 92)), ((40, 92), (34, 100)), ((70, 156), (92, 134))):          # dents
        line(img, a, b, '#37576a', 2)
        line(img, (a[0] + 2, a[1] - 1), (b[0] + 2, b[1] - 1), '#b8ccd6')
    for pts in (((14, 66), (98, 96)), ((14, 96), (98, 66))):       # taped shut
        line(img, pts[0], pts[1], '#f6d878', 7)
        line(img, (pts[0][0], pts[0][1] + 6), (pts[1][0], pts[1][1] + 6), '#c3aa55')
    tags(img)
    poly(img, [(56, 152), (66, 168), (46, 168)], '#ffd21f', outline=OUTLINE)
    rect(img, 55, 157, 2, 6, OUTLINE)
    rect(img, 55, 165, 2, 2, OUTLINE)
    return img


def locker_open():
    frames = [locker('used')]
    for right, skew in ((84, 5), (52, 9), (26, 12)):
        img = canvas(112, 176)
        frame_of(img)
        inside(img, True)
        door(img, 10, right, skew)
        frames.append(img)
    img = canvas(112, 176)
    frame_of(img)
    inside(img, True)
    poly(img, [(2, 12), (10, 16), (10, 166), (2, 172)], '#7f9aac', outline=OUTLINE)
    frames.append(img)
    return frames


def focus_ring():
    img = canvas(24, 24)
    rect(img, 0, 0, 24, 24, '#ffd21f', outline=None)
    rect(img, 1, 1, 22, 22, '#fbf4d8')
    rect(img, 3, 3, 18, 18, OUTLINE)
    for x in range(4, 20):
        for y in range(4, 20):
            img.putpixel((x, y), (0, 0, 0, 0))
    for p in ((0, 0), (23, 0), (0, 23), (23, 23)):
        img.putpixel(p, (0, 0, 0, 0))
    return img


# ---------------------------------------------------------------- loading
def loading_bg():
    img = canvas(480, 270, '#9ad3ee')
    for y, c in ((0, '#5fb0e4'), (40, '#7cc6ea'), (84, '#9ad3ee')):
        rect(img, 0, y, 480, 160 - y, c)
        if y:
            speckle(img, rect_set(0, y - 5, 480, 5), c, 0.5)
    for cx, cy, r in ((70, 36, 16), (300, 22, 12), (420, 52, 18)):
        for ox, k in ((-r, 0.65), (0, 1.0), (r, 0.7)):
            ell(img, cx + ox, cy + (1 - k) * 8, r * k, r * k * 0.55, '#ffffff')
    for x in range(480):
        top = int(112 + 9 * math.sin(x / 47) + 4 * math.sin(x / 15))
        rect(img, x, top, 1, 170 - top, '#6a9f7e')
    bleacher(img, 150, 330, 122, 4, False, 61, roof='#b85a36')
    for x in (132, 344):
        floodlight(img, x, 96, 160, 1)
    for x, r in ((24, 13), (52, 9), (434, 11), (462, 14)):
        tree(img, x, 162, r)
    pitch(img, 158, '#53a446', '#46963f')
    rect(img, 0, 184, 480, 18, '#bd7f55')                          # the path Ventania walks
    rect(img, 0, 183, 480, 1, '#8a5030')
    rect(img, 0, 202, 480, 1, '#8a5030')
    rng = random.Random(6)
    for _ in range(90):
        rect(img, rng.randrange(478), rng.randrange(186, 201), 2, 1, '#a9683a')
    rect(img, 132, 226, 216, 5, '#1b3644', outline=OUTLINE)        # the track the ball rolls along
    rect(img, 134, 228, 212, 1, '#f4f1dc')
    box(img, 78, 236, 324, 28, '#f7eec8', lo='#e2cd9c')            # Tião's sentence
    return img


def flag():
    img = canvas(24, 40)
    rect(img, 3, 2, 2, 38, '#eef4f6', outline=OUTLINE)
    for j in range(4):
        for i in range(4):
            rect(img, 6 + i * 4, 3 + j * 4, 4, 4, '#f4f1dc' if (i + j) % 2 else '#34313f')
    paint(img, edge(rect_set(6, 3, 16, 16)) - rect_set(3, 2, 2, 38), OUTLINE)
    return img


# ---------------------------------------------------------------- tips
def card():
    img = canvas(64, 64)
    box(img, 1, 1, 62, 62, '#f7eec8', lo='#e2cd9c')
    rect(img, 3, 3, 58, 17, '#8e0f24')
    rect(img, 3, 20, 58, 1, '#f7c62f')
    rect(img, 3, 21, 58, 1, OUTLINE)
    for x, y in ((5, 5), (57, 5)):
        rect(img, x, y, 2, 2, '#f7c62f')
    return img


def pin():
    img = canvas(16, 16)
    ell(img, 8, 6, 5, 5, '#dd3333', outline=OUTLINE)
    rect(img, 6, 4, 2, 2, '#ff7a66')
    rect(img, 7, 11, 2, 4, '#b8ccd6', outline=OUTLINE)
    return img


def shadow(img, cx, y, rx):
    ell(img, cx, y, rx, 3, '#9c805a')


def shirt_at(img, x, y, c=KEY_SHIRT, trim=KEY_TRIM):
    """A 22x22 football shirt."""
    poly(img, [(x + 5, y), (x + 9, y), (x + 11, y + 2), (x + 13, y), (x + 17, y), (x + 22, y + 6), (x + 18, y + 10),
               (x + 17, y + 8), (x + 17, y + 22), (x + 5, y + 22), (x + 5, y + 8), (x + 4, y + 10), (x, y + 6)], c,
         outline=OUTLINE)
    rect(img, x + 5, y + 13, 13, 3, trim)


def ball_at(img, x, y, r):
    ell(img, x, y, r, r, '#f4f1dc', outline=OUTLINE)
    k = max(1, r // 2)
    poly(img, [(x, y - k), (x + k, y - 0.2 * k), (x + 0.6 * k, y + k), (x - 0.6 * k, y + k), (x - k, y - 0.2 * k)],
         '#34313f')


def trophy_at(img, x, y, which):
    put(img, which, x - which.width // 2, y - which.getbbox()[3])


def tip_pic(name):
    img = canvas(96, 64)
    if name == 'home':
        rect(img, 10, 14, 40, 40, '#f4f1dc', outline=OUTLINE)          # the calendar
        rect(img, 10, 14, 40, 10, '#dd3333')
        for j in range(3):
            for i in range(4):
                rect(img, 14 + i * 9, 29 + j * 8, 6, 5, '#e2cd9c')
        rect(img, 32, 37, 6, 5, '#53a446')
        ball_at(img, 68, 40, 14)
        shadow(img, 68, 57, 15)
    elif name == 'squad':
        rect(img, 6, 4, 84, 56, '#3e8a3c', outline=OUTLINE)
        rect(img, 48, 4, 1, 56, '#f4f1dc')
        ell(img, 48, 32, 9, 9, '#f4f1dc')
        ell(img, 48, 32, 8, 8, '#3e8a3c')
        for x, y in ((12, 22), (32, 6), (32, 36), (58, 20)):
            shirt_at(img, x, y)
    elif name == 'locker':
        put(img, locker('used').resize((38, 60), Image.NEAREST), 12, 2)
        shirt_at(img, 60, 20)
        shadow(img, 71, 56, 14)
    elif name == 'match':
        for x in (10, 78):
            rect(img, x, 10, 4, 46, '#f4f1dc', outline=OUTLINE)
        rect(img, 10, 10, 72, 4, '#f4f1dc', outline=OUTLINE)
        for x in range(18, 78, 8):
            rect(img, x, 15, 1, 40, '#b8ccd6')
        for y in range(22, 56, 8):
            rect(img, 15, y, 62, 1, '#b8ccd6')
        ball_at(img, 62, 26, 9)
        for k, x in enumerate((36, 42, 48)):
            rect(img, x - 8, 34 - k * 3, 8, 2, '#ffd21f')
    elif name == 'market':
        box(img, 14, 22, 48, 34, '#a9683a', hi='#c9854c', lo='#6f4024')
        rect(img, 28, 14, 20, 9, '#6f4024', outline=OUTLINE)
        for y in range(18, 23):
            for x in range(32, 44):
                img.putpixel((x, y), (0, 0, 0, 0))
        rect(img, 31, 22, 14, 1, OUTLINE)
        rect(img, 31, 17, 14, 1, OUTLINE)
        for x in (22, 52):
            rect(img, x, 22, 3, 34, '#4f2c1e')
        for i, (x, y) in enumerate(((68, 48), (72, 40), (68, 32), (80, 48))):
            ell(img, x + 2, y + 4, 8, 5, '#f7c62f', outline=OUTLINE)
            rect(img, x - 1, y + 2, 4, 1, '#fbf4d8')
    elif name == 'cup':
        trophy_at(img, 48, 60, trophies.serie_a())
        for s in (-1, 1):
            x = 48 + s * 40
            for y in (14, 44):
                rect(img, x - 6, y, 12, 8, '#f4f1dc', outline=OUTLINE)
            line(img, (x - s * 7, 18), (x - s * 14, 18), OUTLINE)
            line(img, (x - s * 14, 18), (x - s * 14, 48), OUTLINE)
            line(img, (x - s * 7, 48), (x - s * 14, 48), OUTLINE)
            line(img, (x - s * 14, 33), (x - s * 20, 33), OUTLINE)
    elif name == 'club':
        bleacher(img, 8, 88, 20, 3, False, 77)
        poly(img, [(4, 20), (16, 8), (80, 8), (92, 20)], KEY_SHIRT, outline=OUTLINE)
        rect(img, 6, 47, 84, 12, '#3e8a3c', outline=OUTLINE)
        rect(img, 47, 47, 1, 12, '#f4f1dc')
        ell(img, 48, 53, 10, 4, '#f4f1dc')
        ell(img, 48, 53, 9, 3, '#3e8a3c')
    else:
        rect(img, 6, 52, 84, 5, '#a9683a', outline=OUTLINE)
        for x, t in ((22, trophies.serie_b()), (48, trophies.serie_a()), (74, trophies.serie_c())):
            trophy_at(img, x, 52, t)
    return img


# ---------------------------------------------------------------- credits: the cast walks behind
HEAD_KEY = {'o': OUTLINE, 'w': '#ffffff', 'g': '#c9c6d2', 'G': '#9d99aa', 'r': '#dd3333', 'R': '#9c1f2c',
            'b': '#1a5189', 'B': '#1b3644', 'l': '#77993a', 'L': '#58771e', 't': '#5fb0e4', 'y': '#ffd21f',
            'e': '#241a2c'}
# 11 x 11, facing right. h H hair and s S skin are swapped for the person's ramps; the neck is at column 5.
WALK_HEADS = {
    'tiao': ["...bbbbb...", "..bbwbbbb..", ".BBBBBBBbbb", ".ggssssss..", ".gsSsssess.", ".gsSsssesss",
             "..ssssssss.", "..sssgggg..", "...sssss...", "....sS.....", "..........."],
    'cida': ["...RRRR....", "..RRwRRRR..", ".RRRRwRRRR.", "RRRRRRssgg.", "RRgsSssess.", ".RgsSssesss",
             "..ysssssss.", "..ssssssRs.", "...ssssss..", "....sS.....", "..........."],
    'pacheco': ["...hhhh....", "..hhhhhhh..", ".hhhhhhhHH.", ".HHHsssss..", ".HHSsoooo..", ".HsSsoesoss",
                "..ssssooss.", "..sssssss..", "...sssss...", "....sS.....", "..........."],
    'presi': ["...hhhhh...", "..hwhhhhhh.", ".hhhhhhhhh.", ".HHHHssss..", ".HHSsssess.", ".HsSsssesss",
              "..ssssssss.", "..sssseeee.", "...ssssss..", "....sS.....", "..........."],
    'ze': ["...llll....", "..llllll...", "..LLLLLL...", "LLLLLLLLLL.", ".gsSsssess.", ".gsSsssesss",
           "..ssssssss.", "..sGsGsGs..", "...sssss...", "....sS.....", "..........."],
    'juca': ["...hhhh....", "..hhhhhhh..", ".rrrrrrrrr.", "rRhhsssss..", "RhhSsssess.", ".hsSsssesss",
             "..hssssss..", "..hhhhhwhh.", "...hhhhhh..", "....hh.....", "..........."],
    'katia': ["...hhhhh...", "..httthhhh.", ".hthhhhhhh.", "htthhsssss.", "htttSsssess", "httthssesss",
              "hhhhssssss.", "hhhsssssr..", "hhHsssss...", ".hh.sS.....", "..........."],
    'lourdes': [".ggg.......", "gGGgggg....", "gGggggggg..", ".gggggssg..", ".ggsSoooo..", ".gsSsoesoss",
                "..ysssooss.", "..ssssssr..", "...sssss...", "....sS.....", "..........."],
    'bia': [".hhh...hhh.", "hhhhh.hhhhh", "hhhhhhhhhhh", ".hhhhhhhhh.", ".HHssssssh.", "..Ssssessh.",
            "..sssssess.", "..ssssssss.", "...ssssws..", "....ssss...", "..........."],
    'prefeito': ["...........", "...sssss...", "..sssssss..", ".hhhssssss.", ".HHSsssess.", ".HsSsssesss",
                 "..sssssssh.", "..ssshhhhhh", "...ssssssh.", "....sS.....", "..........."],
}
# skin, hair, shirt ramp (None keeps the club keys), trousers ramp, size
WHITE3 = ('#ffffff', '#eef4f6', '#b8ccd6')
WALK_LOOKS = {
    'tiao': (5, 6, None, ('#65626f', '#4a4855', '#34313f'), 1.0),
    'cida': (2, 6, ('#9c1f2c', '#8e0f24', '#4f2c1e'), ('#f4f1dc', '#c9c5bd', '#85828e'), 1.0),
    'pacheco': (0, 1, ('#85828e', '#6d6a7e', '#4a4855'), ('#65626f', '#4a4855', '#34313f'), 1.0),
    'presi': (0, 0, ('#5fb0e4', '#1a5189', '#1b3644'), ('#37576a', '#1b3644', '#0c1f29'), 1.0),
    'ze': (3, 6, ('#53a446', '#77993a', '#58771e'), ('#65626f', '#4a4855', '#34313f'), 1.0),
    'juca': (1, 1, None, ('#37576a', '#1a5189', '#1b3644'), 1.0),
    'katia': (1, 5, ('#5fb0e4', '#556b80', '#37576a'), ('#4a4855', '#34313f', '#262134'), 1.0),
    'lourdes': (4, 6, ('#9c1f2c', '#8e0f24', '#4f2c1e'), ('#6d6a7e', '#55505f', '#34313f'), 1.0),
    'bia': (2, 0, None, ('#eef4f6', '#b8ccd6', '#85828e'), 0.78),
    'prefeito': (0, 1, ('#4a4855', '#34313f', '#262134'), ('#4a4855', '#34313f', '#262134'), 1.0),
}


def _walk_poses(y, k):
    """The six steps of the match sheet's walk, shrunk towards the ground for a child."""
    def P(x, h):
        return (round(16 + (x - 16) * k), round(26 - (26 - h) * k))

    def leg_(knee, ankle, kind):
        return P(*knee), P(*ankle), kind

    fwd = leg_((18, 22), (20, 24), 'up')
    back = leg_((14, 22), (11, 24), 'down')
    load_ = leg_((18, 22), (17, 25), 'flat')
    trail = leg_((13, 22), (9, 23), 'down')
    stand = leg_((16, 22), (15, 25), 'flat')
    swing = leg_((20, 21), (12, 22), 'down')
    rows = (
        (13, fwd, back, ((12, 16), (11, 19)), ((20, 16), (22, 18))),
        (14, load_, trail, ((12, 17), (12, 20)), ((20, 17), (21, 20))),
        (12, stand, swing, ((14, 15), (14, 18)), ((18, 15), (19, 18))),
        (13, back, fwd, ((18, 16), (20, 18)), ((15, 16), (13, 18))),
        (14, trail, load_, ((17, 17), (19, 20)), ((15, 17), (14, 20))),
        (12, swing, stand, ((15, 15), (16, 18)), ((17, 15), (17, 18))),
    )
    for y, ln, lf, an, af in rows:
        yield dict(neck=P(16, y), hip=P(15, y + 6), ln=ln, lf=lf, an=tuple(P(*p) for p in an),
                   af=tuple(P(*p) for p in af))


def walker(name):
    if name == 'player':
        return [man('walk', 'side', i, who=4) for i in range(6)]
    skin, hair, shirt, trousers, k = WALK_LOOKS[name]
    skin_ramp, hair_ramp = tuple(SKINS[skin]), tuple(HAIRS[hair])
    saved = player.THIGH, player.SHIN, player.SLEEVE
    player.THIGH = player.SHIN = [(1.0, 'shorts')]               # grown ups wear long trousers
    player.SLEEVE = [(0.85, 'shirt'), (1.0, 'skin')]
    frames = []
    try:
        for pose in _walk_poses(0, k):
            img = player.side(face=[], **pose).image()
            table = {SKIN: skin_ramp, SHORTS: trousers, SOCKS: trousers}
            if shirt:
                table[SHIRT] = shirt
                table[TRIM] = (shirt[0], shirt[1], shirt[2])
            recolour(img, table)
            rows = WALK_HEADS[name]
            head = canvas(13, 13)
            inks = dict(HEAD_KEY, h=hair_ramp[0], H=hair_ramp[1], s=skin_ramp[0], S=skin_ramp[1])
            for j, row in enumerate(rows):
                for i, ch in enumerate(row):
                    if ch != '.':
                        head.putpixel((i + 1, j + 1), col(inks[ch]))
            head = outlined(head)
            put(img, head, pose['neck'][0] - 5, pose['neck'][1] - 9)
            if name == 'prefeito':                              # the sash of office, across the jacket
                x, y = pose['neck']
                for i, c in enumerate(('#53a446', '#53a446', '#ffd21f', '#ffd21f', '#53a446')):
                    img.putpixel((x - 2 + i, y + 1 + i), col(c))
                    img.putpixel((x - 2 + i, y + 2 + i), col(c))
            frames.append(img)
    finally:
        player.THIGH, player.SHIN, player.SLEEVE = saved
    return frames


def credits_bg():
    img = canvas(480, 270, '#1b3644')
    rng = random.Random(3)
    for _ in range(140):
        img.putpixel((rng.randrange(480), rng.randrange(150)), col(rng.choice(['#fbf4d8', '#7cc6ea', '#556b80'])))
    ell(img, 434, 34, 14, 14, '#fbf4d8')
    ell(img, 440, 30, 11, 11, '#1b3644')
    for x in range(480):
        top = int(184 + 8 * math.sin(x / 41) + 4 * math.sin(x / 13))
        rect(img, x, top, 1, 230 - top, '#0c1f29')
    church(img, 56, 206)
    for x in (24, 456):
        floodlight(img, x, 96, 214, 2)
    rect(img, 0, 206, 480, 64, '#2d6a38')
    for x in range(0, 480, 48):
        rect(img, x, 206, 24, 64, '#3e8a3c')
    for x in range(6, 480, 16):                                    # the fence behind the walk
        rect(img, x, 214, 3, 24, '#a9683a', outline=OUTLINE)
    rect(img, 0, 220, 480, 3, '#8a5030')
    rect(img, 0, 246, 480, 16, '#bd7f55')
    rect(img, 0, 246, 480, 1, OUTLINE)
    return img


# ---------------------------------------------------------------- empty states
def big_tortoise(step=0, shut=False):
    return scale2x(scale2x(tortoise(step=step, shut=shut)))


def empty(name):
    img = canvas(96, 72)
    shadow(img, 48, 66, 36)
    if name == 'cup-draw':
        for x, y in ((36, 22), (52, 18), (62, 27), (45, 27)):
            ell(img, x, y, 8, 8, '#f4f1dc', outline=OUTLINE)
            rect(img, x - 2, y - 3, 4, 2, '#dd3333')
        poly(img, [(24, 30), (72, 30), (80, 52), (74, 66), (22, 66), (16, 52)], '#c4a874', outline=OUTLINE)
        poly(img, [(64, 32), (72, 30), (80, 52), (74, 66), (66, 64), (72, 50)], '#9c805a')
        line(img, (24, 36), (72, 36), '#6f4024', 2)
        ell(img, 80, 63, 7, 5, '#f4f1dc', outline=OUTLINE)          # one got out
    elif name == 'academy':
        for x in (12, 80):
            rect(img, x, 12, 3, 54, '#f4f1dc', outline=OUTLINE)
        rect(img, 12, 12, 71, 3, '#f4f1dc', outline=OUTLINE)
        for x in range(20, 80, 9):
            rect(img, x, 16, 1, 48, '#b8ccd6')
        for y in range(24, 64, 9):
            rect(img, 16, y, 63, 1, '#b8ccd6')
        put(img, scale2x(tortoise(step=1)), 24, 32)
    elif name == 'sponsor':
        poly(img, [(14, 20), (24, 14), (30, 18), (36, 14), (46, 20), (52, 32), (44, 36), (42, 32), (42, 64),
                   (18, 64), (18, 32), (16, 36), (8, 32)], '#ffffff', outline=OUTLINE)
        rect(img, 18, 60, 24, 4, '#b8ccd6')
        poly(img, [(54, 44), (88, 44), (88, 66), (54, 66)], '#c9854c', outline=OUTLINE)
        rect(img, 56, 46, 30, 6, '#4f2c1e')
        poly(img, [(54, 44), (48, 34), (64, 36), (68, 44)], '#a9683a', outline=OUTLINE)
        poly(img, [(88, 44), (94, 34), (80, 36), (74, 44)], '#a9683a', outline=OUTLINE)
    elif name == 'promises':
        rect(img, 14, 14, 58, 50, '#ffffff', outline=OUTLINE)
        rect(img, 14, 14, 58, 7, '#1a5189')
        for y in range(28, 62, 7):
            rect(img, 20, y, 46, 1, '#b8ccd6')
        for x in range(20, 70, 8):
            ell(img, x, 14, 2, 3, '#85828e', outline=OUTLINE)
        poly(img, [(68, 58), (86, 26), (92, 30), (74, 62)], '#ffd21f', outline=OUTLINE)
        poly(img, [(68, 58), (74, 62), (66, 67)], '#f0bb95', outline=OUTLINE)
        poly(img, [(86, 26), (89, 21), (95, 25), (92, 30)], '#dd3333', outline=OUTLINE)
    elif name == 'season-end':
        box(img, 10, 10, 72, 52, '#a9683a', hi='#c9854c', lo='#6f4024')
        rect(img, 15, 15, 62, 42, '#3e8a3c', outline=OUTLINE)
        rect(img, 45, 15, 1, 42, '#f4f1dc')
        ell(img, 46, 36, 8, 8, '#f4f1dc')
        ell(img, 46, 36, 7, 7, '#3e8a3c')
        speckle(img, ellipse_set(60, 44, 14, 8), '#b8ccd6', 0.4)  # wiped clean
        box(img, 66, 54, 24, 11, '#1a5189', hi='#5fb0e4', lo='#1b3644')
        rect(img, 66, 62, 24, 3, '#e2cd9c')
    elif name == 'market-none':
        poly(img, [(10, 40), (58, 40), (58, 66), (10, 66)], '#a9683a', outline=OUTLINE)
        rect(img, 13, 43, 42, 10, '#4f2c1e')
        poly(img, [(10, 40), (14, 14), (62, 14), (58, 40)], '#c9854c', outline=OUTLINE)
        rect(img, 18, 19, 38, 16, '#e2cd9c', outline=OUTLINE)
        ell(img, 70, 32, 16, 16, '#d57f24', outline=OUTLINE)
        ell(img, 70, 32, 12, 12, '#b9e3f3', outline=OUTLINE)
        line(img, (63, 27), (67, 23), '#ffffff', 2)
        line(img, (80, 44), (90, 58), OUTLINE, 5)
        line(img, (81, 45), (89, 57), '#a9683a', 3)
    else:                                                          # the window is shut
        rect(img, 14, 8, 68, 58, '#556b80', outline=OUTLINE)
        for y in range(18, 66, 6):
            rect(img, 16, y, 64, 1, '#37576a')
            rect(img, 16, y + 1, 64, 1, '#7f9aac')
        rect(img, 10, 6, 76, 10, KEY_SHIRT, outline=OUTLINE)
        rect(img, 10, 10, 76, 2, KEY_TRIM)
        for d in (0, 1):
            ell(img, 48, 46, 7 - d, 8 - d, '#c9c5bd', outline=None)
        ell(img, 48, 46, 4, 5, '#556b80', outline=OUTLINE)
        box(img, 38, 46, 20, 16, '#f7c62f', hi='#fbf4d8', lo='#d57f24')
        rect(img, 46, 50, 4, 8, OUTLINE)
    return img


def error():
    img = canvas(128, 96)
    shadow(img, 56, 88, 50)
    rect(img, 90, 44, 4, 44, '#8a5030', outline=OUTLINE)
    box(img, 62, 14, 60, 38, '#f7eec8', lo='#e2cd9c')
    for x, y in ((65, 17), (117, 17)):
        rect(img, x, y, 2, 2, '#a9683a')
    beast = big_tortoise(step=1, shut=True)
    put(img, beast, 4, 20)
    ell(img, 82, 68, 5, 4, '#77993a', outline=OUTLINE)            # the paw on the stick
    for x, y in ((14, 24), (13, 26), (13, 27)):                   # a drop of sweat
        img.putpixel((x + 66, y + 20), col('#5fb0e4'))
    return img


# ---------------------------------------------------------------- the video review
def monitor():
    img = canvas(480, 270, '#17121f')
    rect(img, 0, 24, 480, 20, '#262134')
    crowd_wall(img, 30, 12, 31)
    rect(img, 0, 128, 480, 14, '#1b3644', outline=OUTLINE)        # hoardings
    for x in range(6, 480, 60):
        rect(img, x, 131, 34, 8, KEY_SHIRT)
        rect(img, x, 134, 34, 2, KEY_TRIM)
    pitch(img, 142)
    rect(img, 0, 150, 480, 2, '#f4f1dc')
    for x in (300, 344):                                           # the stand of the screen
        rect(img, x, 164, 6, 72, '#6d6a7e', outline=OUTLINE)
        rect(img, x - 10, 232, 26, 5, '#4a4855', outline=OUTLINE)
    box(img, 224, 52, 192, 115, '#4a4855', hi='#6d6a7e', lo='#262134')
    rect(img, 232, 60, 176, 99, '#262134', outline=OUTLINE)
    box(img, 218, 38, 204, 12, '#eef4f6', hi='#ffffff', lo='#b8ccd6')       # the sun hood
    ell(img, 412, 163, 2, 2, '#dd3333')
    # the referee from behind, one hand to the ear
    k = 1.75
    pen = Pen((100, 150), (50, 146))

    def P(x, y):
        return x * k, y * k

    for s in (-1, 1):
        leg(pen, P(s * 5, -29), P(s * 7.5, -16), P(s * 8.5, -3), k, toe=(s * 0.4, 1))
    shorts(pen, P(0, -52), P(0, -29), [(P(s * 5, -29), P(s * 7.5, -16)) for s in (-1, 1)], k)
    torso(pen, P(0, -52), P(0, -29), k, back=True)
    pen.part(capsule(P(0, -52), P(0, -60), 4.4 * k), SKIN)
    pen.stamp(heads.picture(heads.BACK), P(0, -61))
    arm(pen, P(-11, -49), P(-16, -37), P(-15, -26), k)
    hand(pen, P(-15, -26), (0, 1), 'fist', 1, 0.8 * k)
    arm(pen, P(11, -49), P(20, -46), P(8.5, -57), k)                    # listening to the booth
    hand(pen, P(8.5, -57), (-0.7, -0.7), 'fist', -1, 0.7 * k)
    yellow = ('#ffd21f', '#f7c62f', '#d57f24')
    black = ('#4a4855', '#34313f', '#262134')
    ref = recolour(pen.img, {SHIRT: yellow, TRIM: black, SHORTS: black, SOCKS: black, SKIN: SKINS[2],
                             HAIR: HAIRS[1]})
    ell(img, 150, 248, 34, 6, '#2d6a38')
    put(img, ref, 100, 102)
    return img


def screen():
    """The replay on the monitor: the ball crossing the line, then the line drawn over it."""
    frames = []
    for f in range(6):
        img = canvas(176, 99, '#3e8a3c')
        for x in range(0, 176, 32):
            rect(img, x, 0, 16, 99, '#46963f')
        line(img, (120, 0), (142, 98), '#f4f1dc', 2)               # the goal line
        for y in (14, 66):
            rect(img, 120 + y * 22 // 98, y - 12, 34, 2, '#f4f1dc')
            rect(img, 154 + y * 22 // 98, y - 12, 2, 20, '#f4f1dc')
        keeper = man('idle', 'side', 0, who=2, flip=True, shirt=('#ffd21f', '#f7c62f', '#d57f24'))
        put(img, keeper, 130, 34 + (f % 2))
        put(img, man('run', 'side', f, who=6), 44 + f * 5, 46)
        put(img, man('run', 'side', f + 2, who=8, shirt=('#5fb0e4', '#1a5189', '#1b3644')), 30 + f * 5, 16)
        bx = (78, 94, 110, 126, 142, 142)[f]
        ball_at(img, bx, 66 - (0, 4, 7, 6, 3, 3)[f], 5)
        if f >= 4:
            line(img, (132, 30), (146, 92), '#ffd21f', 1 + (f % 2))
        box(img, 4, 4, 22, 10, '#17121f')
        poly(img, [(9, 6), (16, 9), (9, 12)], '#f4f1dc' if f % 2 else '#dd3333')
        frames.append(img)
    return frames


PAINT = {'slots/wall': wall, 'slots/locker-empty': lambda: locker('empty'), 'slots/locker-used': lambda: locker('used'),
         'slots/locker-damaged': lambda: locker('damaged'), 'slots/locker-open': locker_open,
         'slots/locker-focus': focus_ring, 'loading/bg': loading_bg, 'loading/ventania': tortoise_walk,
         'loading/flag': flag, 'tips/card': card, 'tips/pin': pin, 'credits/bg': credits_bg,
         'credits/walk-ventania': tortoise_walk, 'empty/error': error, 'video/monitor': monitor,
         'video/screen': screen}
for _n in manifest.TIPS:
    PAINT[f'tips/pic-{_n}'] = lambda n=_n: tip_pic(n)
for _n in manifest.WALKERS:
    PAINT[f'credits/walk-{_n}'] = lambda n=_n: walker(n)
for _n in manifest.EMPTY:
    PAINT[f'empty/{_n}'] = lambda n=_n: empty(n)
