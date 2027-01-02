"""E05: the cup draw and the bracket, with the pieces docs/design/cups.md asks for."""
import math
import random

from extra.kit import box, clip, ell, icon, line, outlined, poly, put, rect, speckle, text
from season import hair as H
from season.bust import bust
from season.people48 import CAST

from .common import OUTLINE, SKINS, canvas, col, ellipse_set, paint, rect_set

RED, RED_HI, RED_LO, RED_DEEP = '#9c1f2c', '#dd3333', '#8e0f24', '#5c2f00'
GOLD, GOLD_HI, GOLD_LO = '#f7c62f', '#fbf4d8', '#d57f24'
GLASS = '#b9e3f3'


# ---------------------------------------------------------------- balls
def lottery_ball(img, x, y, r, band='#dd3333'):
    m = ell(img, x, y, r, r, '#f4f1dc', outline=OUTLINE)
    paint(img, clip(img, {p for p in m if abs(p[1] + 0.5 - y) < max(1.2, r * 0.22)}), band)
    paint(img, clip(img, m - ellipse_set(x - 1, y - 1, r, r)), '#c9c6d2')
    ell(img, x - r * 0.4, y - r * 0.45, r * 0.22, r * 0.18, '#ffffff')


def ball_piece():
    img = canvas(20, 20)
    lottery_ball(img, 10, 10, 8.5)
    return img


def ball_open():
    """The two halves apart, the slip showing."""
    img = canvas(32, 24)
    rect(img, 9, 6, 14, 11, '#fbf6dc', outline=OUTLINE)
    for j in (9, 12):
        rect(img, 11, j, 10, 1, '#55505f')
    for cx, s in ((7, -1), (25, 1)):
        m = ellipse_set(cx, 14, 6.5, 8.5)
        half = {p for p in m if (p[0] - cx) * s > -1}
        paint(img, clip(img, {q for p in half for q in ((p[0] + 1, p[1]), (p[0] - 1, p[1]), (p[0], p[1] + 1),
                                                        (p[0], p[1] - 1)) if q not in half}), OUTLINE)
        paint(img, clip(img, half), '#f4f1dc')
        paint(img, clip(img, {p for p in half if abs(p[1] - 14) < 2}), '#dd3333')
    return img


def slip():
    img = canvas(48, 20)
    box(img, 2, 3, 44, 14, '#fbf6dc', hi='#ffffff', lo='#d8cc9c')
    for x in (3, 41):
        rect(img, x, 4, 4, 12, '#ebd999')
    return img


# ---------------------------------------------------------------- the bowl and the hand
def bowl_balls(f):
    rng = random.Random(17)
    out = []
    for i in range(16):
        bx = 56 + rng.uniform(-34, 34)
        by = 50 + rng.uniform(-6, 12) - (i % 3) * 7
        if f is not None:
            bx += 9 * math.sin(f / 6 * math.tau + i * 2.4)
            by += 7 * math.cos(f / 6 * math.tau + i * 1.7) - 4
        out.append((min(92, max(20, bx)), min(57, max(24, by)), ('#dd3333', '#1a5189', '#3e8a3c', '#d57f24')[i % 4]))
    return sorted(out, key=lambda b: b[1])


def bowl(f=None):
    img = canvas(112, 72)
    glass = {p for p in ellipse_set(56, 26, 50, 38) if p[1] >= 18}
    paint(img, clip(img, glass), '#5fb0e4')
    paint(img, clip(img, glass & ellipse_set(54, 22, 46, 36)), '#9ad3ee')
    for x, y, band in bowl_balls(f):
        lottery_ball(img, x, y, 7.2, band)
    edge_ = {p for p in glass if any(q not in glass for q in ((p[0] + 1, p[1]), (p[0] - 1, p[1]), (p[0], p[1] + 1)))}
    paint(img, clip(img, edge_), '#eef4f6')
    for p in list(edge_):
        for q in ((p[0] + 1, p[1]), (p[0] - 1, p[1]), (p[0], p[1] + 1)):
            if q not in glass and 0 <= q[0] < 112 and 0 <= q[1] < 72:
                img.putpixel(q, col(OUTLINE))
    ell(img, 56, 18, 50, 7, OUTLINE)
    ell(img, 56, 18, 49, 6, '#eef4f6')
    inside = ellipse_set(56, 18, 45, 4)
    paint(img, inside, '#5fb0e4')
    for x, y, band in bowl_balls(f):
        if y < 32:
            lottery_ball(img, x, y, 7.2, band)
    for a, b in (((16, 30), (24, 48)), ((19, 28), (23, 36))):
        line(img, a, b, '#ffffff')
    box(img, 40, 63, 32, 5, GOLD, hi=GOLD_HI, lo=GOLD_LO)
    box(img, 28, 67, 56, 5, GOLD, hi=GOLD_HI, lo=GOLD_LO, outline=None)
    rect(img, 28, 71, 56, 1, OUTLINE)
    return img


def hand_frames():
    """The sleeve comes down, feels about, and lifts one ball."""
    out = []
    skin = SKINS[1]
    for f, (y, closed, holds) in enumerate(((70, False, False), (96, False, False), (120, False, False),
                                            (126, True, False), (122, True, True), (100, True, True),
                                            (78, True, True), (74, True, True))):
        img = canvas(96, 144)
        dx = (0, 0, -3, 3, 0, 0, 0, 0)[f]
        x = 48 + dx
        box(img, x - 13, -2, 26, y - 38, '#262134', hi='#4d4658', lo='#17121f')
        rect(img, x - 13, y - 42, 26, 6, '#f4f1dc', outline=OUTLINE)
        ell(img, x - 7, y - 39, 2, 2, GOLD)
        if holds:
            lottery_ball(img, x, y + 5, 10)
        box(img, x - 12, y - 36, 24, 22, skin[1], hi=skin[0], lo=skin[2])
        spread = 0 if closed else 3
        for i, ln in enumerate((20, 24, 23, 18)):
            fx = x - 12 + i * 6 + (i - 1.5) * spread * 0.7
            ln = ln - (8 if closed and not holds else 0) - (4 if holds else 0)
            box(img, int(fx), y - 16, 6, ln, skin[1], hi=skin[0], lo=skin[2])
            rect(img, int(fx) + 1, y - 16 + ln - 5, 4, 3, '#f0bb95')
        thumb = [(x - 12, y - 30), (x - 20 - spread, y - 14), (x - 16 - spread + (6 if closed else 0), y - 4),
                 (x - 8, y - 18)]
        poly(img, thumb, skin[1], outline=OUTLINE)
        out.append(img)
    return out


# ---------------------------------------------------------------- the stage and its curtain
def drape(img, x0, x1, y0, y1, fold=14):
    rect(img, x0, y0, x1 - x0, y1 - y0, RED)
    for x in range(x0, x1):
        t = ((x - x0) % fold) / fold
        c = RED_HI if 0.22 < t < 0.42 else RED_LO if t > 0.72 or t < 0.08 else RED
        rect(img, x, y0, 1, y1 - y0, c)


def valance(img, w, h):
    drape(img, 0, w, 0, h)
    for x in range(0, w, w // 10):
        ell(img, x + w // 20, h, w // 20, h * 0.45, RED)
        for a in range(0, 181, 4):
            px = x + w // 20 + (w // 20) * math.cos(math.radians(a))
            py = h + h * 0.45 * math.sin(math.radians(a))
            if 0 <= px < w and py < img.height:
                rect(img, px, py, 1, 2, GOLD)


def curtain_frames():
    out = []
    for f in range(8):
        img = canvas(240, 135)
        t = f / 7
        t = t * t * (3 - 2 * t)
        half = int(round(120 - (120 - 24) * t))
        if half > 0:
            fold = max(6, int(14 - 8 * t))
            drape(img, 0, half, 0, 135, fold)
            drape(img, 240 - half, 240, 0, 135, fold)
            for x in (half - 3, 240 - half):
                rect(img, x, 0, 3, 135, GOLD_LO)
                rect(img, x + 1, 0, 1, 135, GOLD)
            if t > 0.9:                                       # tied back
                for x in (0, 240 - half):
                    rect(img, x, 82, half, 6, GOLD, outline=OUTLINE)
        valance(img, 240, 12)
        out.append(img)
    return out


def plaque(img, x, y, w, h):
    box(img, x - 5, y - 5, w + 10, h + 10, GOLD, hi=GOLD_HI, lo=GOLD_LO)
    box(img, x, y, w, h, '#f7eec8', hi='#e2cd9c')


def stage():
    img = canvas(480, 270, '#1b3644')
    for x in range(0, 480, 40):
        rect(img, x, 0, 20, 200, '#0c1f29')
    for x in (96, 240, 384):                                  # light from above
        cone = {(i, j) for j in range(10, 190) for i in range(int(x - 12 - j * 0.28), int(x + 12 + j * 0.28))}
        speckle(img, cone, '#324b59', 0.35)
        box(img, x - 10, 16, 20, 9, '#4a4855', hi='#85828e')
        rect(img, x - 7, 25, 14, 3, GOLD_HI)
    # the big cup sign
    box(img, 194, 30, 92, 22, '#262134', hi='#4d4658')
    for i in range(14):
        ell(img, 200 + i * 6.2, 33, 1.3, 1.3, GOLD if i % 2 else GOLD_HI)
        ell(img, 200 + i * 6.2, 49, 1.3, 1.3, GOLD_HI if i % 2 else GOLD)
    text(img, 226, 38, 'COPA', GOLD)
    plaque(img, 40, 96, 140, 20)
    plaque(img, 300, 96, 140, 20)
    for i, (x, c) in enumerate(((110, '#dd3333'), (370, '#1a5189'))):       # home and away shields
        poly(img, [(x - 22, 128), (x + 22, 128), (x + 22, 156), (x, 174), (x - 22, 156)], '#37576a', outline=OUTLINE)
        poly(img, [(x - 17, 133), (x + 17, 133), (x + 17, 154), (x, 167), (x - 17, 154)], c)
        lottery_ball(img, x, 148, 9, GOLD_LO)
    plaque(img, 216, 60, 48, 20)
    # floor boards and the draped table under the bowl
    rect(img, 0, 206, 480, 64, '#6f4024')
    for y in range(214, 270, 10):
        rect(img, 0, y, 480, 1, '#4f2c1e')
    rect(img, 0, 204, 480, 3, '#a9683a', outline=OUTLINE)
    rect(img, 152, 190, 176, 8, '#c9854c', outline=OUTLINE)
    drape(img, 158, 322, 198, 238, 18)
    rect(img, 158, 230, 164, 3, GOLD)
    for x in range(160, 322, 6):
        rect(img, x, 238, 2, 4, GOLD_LO)
    drape(img, 0, 22, 0, 250)
    drape(img, 458, 480, 0, 250)
    valance(img, 480, 14)
    return img


# ---------------------------------------------------------------- the bracket
def slot(kind):
    img = canvas(24, 20)
    face, rim = {'': ('#f7eec8', '#9c805a'), 'user': ('#fbf4d8', '#b85e00'), 'winner': ('#f6d878', '#d57f24'),
                 'empty': ('#37576a', '#556b80')}[kind]
    box(img, 1, 1, 22, 18, rim)
    rect(img, 3, 3, 18, 14, face)
    if kind == 'user':
        rect(img, 2, 2, 3, 16, '#b85e00')
    if kind == 'winner':
        rect(img, 3, 3, 18, 2, '#fbf4d8')
    return img


def seg(w, h, cells, colour='#ebd999'):
    img = canvas(w, h)
    for x, y in cells:
        img.putpixel((x, y), col(colour))
    return img


def corner(name):
    h = [(x, y) for x in (range(3, 6) if name[1] == 'l' else range(0, 3)) for y in (2, 3)]
    v = [(x, y) for x in (2, 3) for y in (range(3, 6) if name[0] == 't' else range(0, 3))]
    return seg(6, 6, h + v)


def join(side):
    cells = [(x, y) for x in (2, 3) for y in range(6)]
    cells += [(x, y) for x in (range(0, 3) if side == 'left' else range(3, 6)) for y in (2, 3)]
    return seg(6, 6, cells)


def final_plate():
    img = canvas(96, 40)
    box(img, 1, 5, 94, 34, GOLD, hi=GOLD_HI, lo=GOLD_LO)
    box(img, 5, 9, 86, 26, '#262134', hi='#4d4658')
    text(img, 34, 19, 'FINAL', GOLD_HI)
    for x in (10, 72):
        cup_glyph(img, x, 14, 14)
    return img


def cup_glyph(img, x, y, s):
    poly(img, [(x, y), (x + s, y), (x + s - 3, y + s // 2), (x + s // 2, y + s // 2 + 2), (x + 3, y + s // 2)], GOLD,
         outline=OUTLINE)
    rect(img, x + s // 2 - 1, y + s // 2 + 2, 3, s // 4, GOLD_LO)
    rect(img, x + s // 4, y + s - 2, s // 2 + 1, 3, GOLD, outline=OUTLINE)
    rect(img, x + 2, y + 1, 2, s // 3, GOLD_HI)


# ---------------------------------------------------------------- cups.md: globe, lady, table, night
def globe_frames():
    """The wire drum on its stand turning, the little balls tumbling."""
    out = []
    for f in range(8):
        img = canvas(48, 48)
        ell(img, 24, 20, 17, 17, '#1b3644', outline=OUTLINE)
        for i in range(9):
            a = f / 8 * math.tau + i * 2.1
            x = 24 + 9 * math.sin(a) * (0.5 + (i % 3) * 0.3)
            y = 28 - abs(6 * math.cos(a + i)) - (i % 2) * 3
            ell(img, x, y, 3, 3, '#f4f1dc', outline=OUTLINE)
            rect(img, x - 2, y, 4, 1, ('#dd3333', '#1a5189', '#3e8a3c')[i % 3])
        for k in range(3):                                     # meridians sweeping round
            w = 17 * math.cos(((f / 8) + k / 3) * math.pi)
            for a in range(0, 360, 5):
                x, y = 24 + w * math.cos(math.radians(a)), 20 + 16.5 * math.sin(math.radians(a))
                if math.cos(math.radians(a)) > 0:
                    img.putpixel((int(x), int(y)), col(GOLD))
        for a in range(0, 360, 3):
            x, y = 24 + 17 * math.cos(math.radians(a)), 20 + 17 * math.sin(math.radians(a))
            rect(img, x - 0.5, y - 0.5, 2, 2, GOLD if a < 180 else GOLD_HI)
        rect(img, 5, 19, 38, 2, GOLD_LO)
        for s in (-1, 1):
            line(img, (24 + s * 18, 20), (24 + s * 14, 44), OUTLINE, 3)
            line(img, (24 + s * 18, 20), (24 + s * 14, 44), '#a9683a', 2)
        box(img, 7, 43, 35, 4, '#a9683a', hi='#c9854c')
        a = f / 8 * math.tau                                   # the crank
        line(img, (43, 20), (43 + 3 * math.cos(a), 20 + 5 * math.sin(a)), '#b8ccd6', 2)
        ell(img, 43 + 3 * math.cos(a), 20 + 5 * math.sin(a), 2, 2, '#dd3333', outline=OUTLINE)
        out.append(img)
    return out


def ball_mini_frames():
    out = []
    for f in range(6):
        img = canvas(16, 16)
        gap = (0, 0, 1, 3, 4, 5)[f]
        shake = (0, 1, -1, 0, 0, 0)[f]
        if not gap:
            lottery_ball(img, 8 + shake, 8, 6)
        else:
            if gap > 2:
                rect(img, 5, 5, 6, 6, '#fbf6dc', outline=OUTLINE)
                rect(img, 6, 7, 4, 1, '#55505f')
            for s in (-1, 1):
                cy = 8 + s * gap
                half = {p for p in ellipse_set(8, cy - s * 0, 6, 5) if (p[1] - cy) * s > 0}
                paint(img, clip(img, {(x, y - s) for x, y in half} - half), OUTLINE)
                paint(img, clip(img, half), '#f4f1dc')
                paint(img, clip(img, {p for p in half if abs(p[1] - cy) < 2}), '#dd3333')
        out.append(img)
    return out


def lady(show, f):
    base = next(p for p in CAST if p['id'] == 'presi')
    p = dict(base, head='oval', skin=3, hair=0, style=H.PONY, body='suit', moustache=None, extras=[], mouth={},
             pin=False, age=0, lashes=True, lip='#8e0f24', neck=4, nose='small', cloth=('#5fb0e4', '#1a5189', '#1b3644'),
             tie=('#f7c62f', '#d57f24'))
    img = canvas(48, 48)
    if not show:
        img.alpha_composite(bust(p, 'talk' if f == 2 else 'happy', blink=f == 3), (0, 0), (0, 0) if f != 1 else (0, 1))
        return img
    img.alpha_composite(bust(p, 'talk' if f < 2 else 'happy'), (-4 if f > 0 else 0, 0))
    y = (40, 32, 24, 22)[f]
    rect(img, 28, y, 19, 13, '#fbf6dc', outline=OUTLINE)
    poly(img, [(33, y + 2), (42, y + 2), (42, y + 7), (37, y + 11), (33, y + 7)], '#dd3333', outline=OUTLINE)
    skin = SKINS[3]
    box(img, 38, y + 10, 7, 7, skin[1], hi=skin[0], lo=skin[2])
    poly(img, [(40, y + 16), (46, y + 15), (47, 48), (39, 48)], '#1a5189', outline=OUTLINE)
    return img


def table():
    img = canvas(280, 60)
    poly(img, [(14, 6), (266, 6), (278, 18), (2, 18)], '#c9854c', outline=OUTLINE)
    rect(img, 2, 18, 276, 4, '#a9683a', outline=OUTLINE)
    drape(img, 6, 274, 23, 56, 20)
    rect(img, 6, 47, 268, 3, GOLD)
    for x in range(8, 274, 7):
        rect(img, x, 56, 2, 4, GOLD_LO)
    box(img, 122, 26, 36, 20, GOLD, hi=GOLD_HI, lo=GOLD_LO)
    box(img, 126, 28, 28, 17, '#262134', hi='#4d4658')
    cup_glyph(img, 133, 29, 14)
    return img


def night_sky():
    img = canvas(480, 120)
    for y, c in ((0, '#0c1f29'), (40, '#1b3644'), (82, '#262134'), (104, '#37576a')):
        rect(img, 0, y, 480, 120 - y, c)
        if y:
            speckle(img, rect_set(0, y - 6, 480, 6), c, 0.45)
    rng = random.Random(8)
    for _ in range(130):
        img.putpixel((rng.randrange(480), rng.randrange(90)), col(rng.choice(['#eef4f6', '#b9e3f3', '#7f9aac',
                                                                             '#fbf4d8'])))
    for x, y in ((60, 20), (210, 12), (300, 44), (430, 26)):
        rect(img, x - 2, y, 5, 1, '#fbf4d8')
        rect(img, x, y - 2, 1, 5, '#fbf4d8')
    ell(img, 396, 30, 11, 11, '#fbf4d8')
    for cx, cy, r in ((392, 27, 2), (401, 34, 3), (397, 22, 1.5)):
        ell(img, cx, cy, r, r, '#e2cd9c')
    return img


def floodlight_frames():
    out = []
    for f in range(2):
        img = canvas(32, 64)
        for s in (-1, 1):
            line(img, (16 + s * 7, 63), (16 + s * 2, 20), OUTLINE, 2)
        for y in range(26, 60, 9):
            line(img, (11, y), (20, y + 6), '#6d6a7e')
        box(img, 3, 5, 26, 16, '#4a4855', hi='#85828e')
        for i in range(4):
            for j in range(2):
                rect(img, 5 + i * 6, 7 + j * 6, 4, 4, '#fbf4d8' if (i + j + f) % 2 else '#eef4f6')
                rect(img, 6 + i * 6, 8 + j * 6, 2, 2, '#ffffff')
        rays = ((2, 2, 0, 0), (16, 3, 16, 0), (29, 2, 31, 0), (1, 13, 0, 13), (30, 13, 31, 13), (2, 23, 0, 26),
                (29, 23, 31, 26))
        for i, (x0, y0, x1, y1) in enumerate(rays):
            if f or i % 2 == 0:
                line(img, (x0, y0), (x1, y1), '#f6d878')
        out.append(img)
    return out


def confetti_frames():
    rng = random.Random(23)
    bits = [(rng.randrange(120), rng.randrange(80), rng.choice(['#dd3333', '#ffd21f', '#5fb0e4', '#f4f1dc',
                                                               '#53a446']), rng.randrange(8)) for _ in range(70)]
    out = []
    for f in range(8):
        img = canvas(120, 80)
        for x, y, c, phase in bits:
            yy = (y + f * 10) % 80                              # one full fall per loop
            xx = int(x + 3 * math.sin((f + phase) / 8 * math.tau)) % 118
            flat = (f + phase) % 4 < 2
            rect(img, xx, min(77, yy), 3 if flat else 2, 2 if flat else 3, c)
        out.append(img)
    return out


def line8(kind):
    cells = []
    if kind == 'straight':
        cells = [(x, y) for x in range(8) for y in (3, 4)]
    elif kind == 'corner':
        cells = [(x, y) for x in range(0, 5) for y in (3, 4)] + [(x, y) for x in (3, 4) for y in range(3, 8)]
    else:
        cells = [(x, y) for x in range(0, 5) for y in (3, 4)] + [(x, y) for x in (3, 4) for y in range(8)]
    return seg(8, 8, cells)


def banner(word, face, lit, dark):
    img = canvas(192, 24)
    poly(img, [(1, 2), (191, 2), (182, 12), (191, 22), (1, 22), (10, 12)], face, outline=OUTLINE)
    rect(img, 4, 3, 184, 2, lit)
    rect(img, 4, 20, 184, 2, dark)
    big = canvas(96, 9)
    w = text(big, 1, 1, word, '#fbf4d8')
    big = big.crop((0, 0, w + 2, 9))
    shadow = big.copy()
    paint(shadow, {(x, y) for x in range(shadow.width) for y in range(9) if shadow.getpixel((x, y))[3]}, OUTLINE)
    from PIL import Image
    for pic, off in ((shadow, 1), (big, 0)):
        pic = pic.resize((pic.width * 2, pic.height * 2), Image.NEAREST)
        if pic.width > 168:
            pic = pic.resize((168, 18), Image.NEAREST)
        img.alpha_composite(pic, ((192 - pic.width) // 2 + off, 3 + off))
    return img


def jar():
    """The state cup is a dented enamel jug."""
    img = canvas(48, 64)
    for a in range(-80, 81, 3):
        x, y = 34 + 11 * math.cos(math.radians(a)), 30 + 14 * math.sin(math.radians(a))
        rect(img, x - 1, y - 1, 5, 5, OUTLINE)
    for a in range(-80, 81, 3):
        x, y = 34 + 11 * math.cos(math.radians(a)), 30 + 14 * math.sin(math.radians(a))
        rect(img, x, y, 3, 3, '#b8ccd6')
    body = [(12, 12), (34, 12), (33, 20), (38, 34), (36, 48), (30, 52), (16, 52), (9, 44), (10, 30), (15, 20)]
    m = poly(img, body, '#eef4f6', outline=OUTLINE)
    paint(img, {p for p in m if p[0] > 28 + (p[1] > 30) * 2}, '#b8ccd6')
    paint(img, {p for p in m if p[0] > 34}, '#7f9aac')
    paint(img, {p for p in m if 13 <= p[0] <= 15 and 24 <= p[1] <= 44}, '#ffffff')
    poly(img, [(6, 8), (13, 12), (13, 18)], '#eef4f6', outline=OUTLINE)
    rect(img, 10, 9, 26, 5, '#1a5189', outline=OUTLINE)
    rect(img, 12, 35, 25, 6, '#dd3333')
    rect(img, 12, 37, 25, 2, '#ffd21f')
    ell(img, 27, 27, 5, 4, '#9d99aa')                           # the dent, and the chips in the enamel
    line(img, (23, 25), (27, 29), '#6d6a7e')
    line(img, (27, 29), (31, 27), '#ffffff')
    for x, y in ((17, 46), (32, 44), (20, 20)):
        rect(img, x, y, 3, 2, '#34313f')
    rect(img, 19, 53, 8, 4, '#b8ccd6', outline=OUTLINE)
    box(img, 10, 57, 28, 6, '#a9683a', hi='#c9854c', lo='#6f4024')
    rect(img, 18, 59, 12, 2, GOLD)
    return img


ICONS = {
    'cup': """
..yyyyyyyyyy..
yyywyyyyyyyyyy
y.ywyyyyyyyy.y
y.ywyyyyyyyy.y
.yyyyyyyyyyyy.
....yyyyyy....
......YY......
......YY......
....yyyyyy....
...YYYYYYYY...""",
    'state': """
...LLLLLLL....
..wwwwwwww....
.wwwwwwwwwwww.
...wwwwwwww.w.
..wwwwwwwwwww.
..rrrrrrrrrw..
..wwwwwwwwwg..
..wwwwwwwwg...
...wwwwwwg....
..bbbbbbbbb...""",
    'draw': """
....yyyyyy....
..yyLLwwLLyy..
.yLLwwrrLLLLy.
.yLLwrrwLwwLy.
.yLLLwwLwrrwy.
..yLwwLLwwwy..
...yyyyyyyy...
....bb..bb....
...bbbbbbbb...""",
    'step': """
..........eeee
.........eeeee
........ee.eee
.......ee..e.e
......ee......
.....ee..wwww.
.........wwww.
.....wwwwgggg.
.....wwwwgggg.
.wwwwggggGGGG.
.wwwwggggGGGG.""",
}

PAINT = {'cup/stage': stage, 'cup/curtain': curtain_frames, 'cup/bowl': bowl,
         'cup/bowl-mix': lambda: [bowl(f) for f in range(6)], 'cup/ball': ball_piece, 'cup/ball-open': ball_open,
         'cup/slip': slip, 'cup/hand': hand_frames, 'cup/bracket-slot': lambda: slot(''),
         'cup/bracket-line-h': lambda: seg(8, 2, [(x, y) for x in range(8) for y in range(2)]),
         'cup/bracket-line-v': lambda: seg(2, 8, [(x, y) for x in range(2) for y in range(8)]),
         'cup/bracket-final': final_plate, 'cup/globe': globe_frames, 'cup/ball-mini': ball_mini_frames,
         'cup/lady-idle': lambda: [lady(False, f) for f in range(4)],
         'cup/lady-show': lambda: [lady(True, f) for f in range(4)], 'cup/table': table, 'cup/night-sky': night_sky,
         'cup/floodlight': floodlight_frames, 'cup/confetti': confetti_frames,
         'cup/banner-through': lambda: banner('CLASSIFICADO', '#3e8a3c', '#53a446', '#2d6a38'),
         'cup/banner-out': lambda: banner('FIM DA LINHA', '#9c1f2c', '#dd3333', '#8e0f24'), 'cup/jar': jar}
for _k in ('user', 'winner', 'empty'):
    PAINT[f'cup/bracket-slot-{_k}'] = lambda k=_k: slot(k)
for _n in ('tl', 'tr', 'bl', 'br'):
    PAINT[f'cup/bracket-corner-{_n}'] = lambda n=_n: corner(n)
for _n in ('left', 'right'):
    PAINT[f'cup/bracket-join-{_n}'] = lambda n=_n: join(n)
for _n in ('straight', 'corner', 'join'):
    PAINT[f'cup/line-{_n}'] = lambda n=_n: line8(n)
for _n, _a in ICONS.items():
    PAINT[f'cup/icon-{_n}'] = lambda a=_a: icon(16, a)
