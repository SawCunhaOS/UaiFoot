"""E03: the tactics board with magnets and chalk, and the icons and props of docs/design/tactics.md."""
import math
import random

from PIL import Image

from .common import OUTLINE, canvas, col, paint
from .kit import box, clip, ell, icon, line, outlined, poly, put, rect, speckle, sprite
from .medals import INK, double

WHITE = '#ffffff'
CHALK, CHALK2 = '#eef4f6', '#b8ccd6'

# ---------------------------------------------------------------- the five ways of playing (white, 16 px)
STYLE_ART = {
    'touch': """
................
.......###......
......#####.....
.......###......
......#...#.....
.....#.....#....
.....#.....#....
....#.......#...
...#.........#..
.###.........###
#####.......####
#####.##.##.####
.###.........###
................""",
    'press': """
......####......
......####......
....########....
.....######.....
#.....####.....#
##.....##.....##
###..........###
####..####..####
###..######..###
##...######...##
#.....####.....#
................
################
################""",
    'counter': """
.........#####..
........#####...
.......#####....
......#####.....
.....#####......
....#########...
...#########....
.......####.....
......####......
.....###........
.....##.........
....##..........
....#...........""",
    'long': """
................
......####......
....###..###....
...##......##...
..##........##..
..#..........#..
.##..........#..
.#.........#####
.#..........###.
.............#..
.###............
#####...........
#####...........
.###............""",
    'wings': """
.##..........##.
####........####
######....######
#.##.#....#.##.#
..##........##..
..##...##...##..
..##..####..##..
..##..####..##..
..##...##...##..
..###......###..
...###....###...
....##....##....
................""",
}


def white_icon(name, big=False):
    rows = STYLE_ART[name].strip('\n').split('\n')
    g = [list(r.replace('#', 'W').ljust(16, '.')) for r in rows]
    if big:
        g = double(g)
    size = 32 if big else 16
    img = canvas(size, size)
    s = sprite('\n'.join(''.join(r) for r in g))
    s = s.crop(s.getbbox())
    img.alpha_composite(s, ((size - s.width) // 2, (size - s.height) // 2))
    return img


# ---------------------------------------------------------------- the seven temperaments, 12 px
PERSONA = {
    'leader': """
y...yy...y
yy..yy..yy
yyyyyyyyyy
yywyyyyyyy
yyyyyyyyyy
.YYYYYYYY.
.rrrrrrrr.
.YYYYYYYY.""",
    'hothead': """
....r.....
...rr.....
...rrr..r.
.r.rrrr.r.
.rrrryrrr.
rrryyyrrrr
rryyyyyrrr
rryywwyyrr
.ryywwyyr.
..rryyrr..""",
    'vain': """
..yyyy..w.
.ywwlly.ww
ywwllLLy..
ywlllLLy..
ywllLLLy..
.ylLLLy...
..yyyy....
...YY.....
...YY.....
...YY.....""",
    'homebody': """
....rr....
...rrrr.BB
..rrrrrrBB
.rrrrrrrr.
rrrrrrrrrr
.wwwwwwww.
.wllwwBBw.
.wllwwBBw.
.wwwwwBBw.""",
    'partygoer': """
....rr....
....rr....
....yy....
...yyll...
...yllly..
..yllllyy.
..llllyyy.
.llyyyylll
.yyyyllll.
rrrrrrrrrr""",
    'hardworker': """
.rr....rr.
rr.wwww.rr
..wwowww..
.wwwowwww.
.wwwooowww
.wwwwwwww.
..wwwwww..
...wwww...
..g....g..""",
    'quiet': """
.wwwwwwww.
wwwwwwwwww
wwwwwwwwww
wGGwGGwGGw
wGGwGGwGGw
wwwwwwwwww
.wwwwwwww.
..ww......
..w.......""",
}

PROMISE = {
    'open': """
.tttttttt.
.tGGGGGtt.
.tttttttt.
.tGGGGttt.
.ttttttt..
.tGGtreer.
.tttteeee.
.tttteeEe.
......e.e.""",
    'due': """
.bbbbbbbb.
..wwwwww..
..wrrrrw..
...wrrw...
....ww....
...wrww...
..wwrrww..
..wrrrrw..
.bbbbbbbb.""",
}

FOCUS = {
    'physical': """
..gg......gg..
.ggGG....ggGG.
.gGGG....gGGG.
.gGGGgggggGGG.
.gGGGGGGGGGGG.
.gGGG....gGGG.
.gGGG....gGGG.
..GG......GG..""",
    'tactical': """
.....gggg.....
..bbbGGGGbbb..
..bwwwwwwwwb..
..bwrwrwwwwb..
..bwwrwwLLwb..
..bwrwrLwwLb..
..bwwwwLwwLb..
..bwwwwwLLwb..
..bwEEEEwwwb..
..bwwwwwwwwb..
..bbbbbbbbbb..""",
    'rest': """
........llll..
..........l...
.........l....
........llll..
.yyyy.........
yyyy..........
yyy...........
yyy......ll...
yyyy......l...
yyyyy....ll...
.yyyyyyyyy....
...yyyyy......""",
}


# ---------------------------------------------------------------- duel arrows
def duel(lit):
    frames = []
    for f in range(3):
        img = canvas(24, 12)
        for i in range(3):
            x = 2 + i * 7
            c = '#556b80' if i == f else '#37576a'               # unlit: a faint glimmer still travels
            if lit:
                c = '#fbf4d8' if i == f else '#ffd21f' if (i - f) % 3 == 2 else '#d57f24'
            poly(img, [(x, 1), (x + 3, 1), (x + 8, 6), (x + 3, 11), (x, 11), (x + 5, 6)], c)
        frames.append(outlined(img))
    return frames


# ---------------------------------------------------------------- props of the changing room
def prop_board():
    img = canvas(64, 48)
    for a, b in (((14, 30), (6, 47)), ((50, 30), (58, 47)), ((32, 30), (32, 45))):
        line(img, a, b, OUTLINE, 3)
        line(img, (a[0] + 1, a[1]), (b[0] + 1, b[1]), '#a9683a')
    box(img, 4, 2, 56, 34, '#8a5030', hi='#c9854c', lo='#6f4024')
    rect(img, 7, 5, 50, 28, '#2d6a38', outline=OUTLINE)
    for a, b in (((32, 5), (32, 32)), ((7, 11), (15, 11)), ((15, 11), (15, 27)), ((7, 27), (15, 27)),
                 ((56, 11), (49, 11)), ((49, 11), (49, 27)), ((49, 27), (56, 27))):
        line(img, a, b, '#86b7a2')
    for a in range(20):
        img.putpixel((32 + int(round(6 * math.cos(a / 20 * math.tau))), 19 + int(round(6 * math.sin(a / 20 * math.tau)))),
                     col('#86b7a2'))
    for x, y in ((19, 9), (21, 18), (19, 27)):
        sprite_x(img, x, y, '#ffd21f')
    for x, y in ((40, 12), (43, 24)):
        box(img, x - 1, y - 1, 4, 4, '#dd3333')
    line(img, (24, 10), (37, 12), CHALK)
    line(img, (34, 9), (37, 12), CHALK)
    line(img, (34, 15), (37, 12), CHALK)
    rect(img, 12, 35, 40, 2, '#c9854c', outline=OUTLINE)
    rect(img, 38, 33, 8, 2, '#f4f1dc', outline=OUTLINE)
    return img


def sprite_x(img, x, y, c):
    for i in range(-1, 2):
        img.putpixel((x + i, y + i), col(c))
        img.putpixel((x + i, y - i), col(c))


def dumbbells():
    img = canvas(48, 24)
    for x, y, s in ((2, 3, 0), (18, 10, 1)):
        rect(img, x + 7, y + 4, 14, 3, '#b8ccd6', outline=OUTLINE)
        rect(img, x + 7, y + 4, 14, 1, '#eef4f6')
        for dx, w, h in ((1, 4, 11), (5, 3, 9), (20, 3, 9), (23, 4, 11)):
            box(img, x + dx, y + 5 - h // 2, w, h, '#4a4855', hi='#85828e', lo='#34313f')
    return img


def radio_snack():
    img = canvas(48, 24)
    line(img, (8, 8), (3, 1), OUTLINE, 2)
    box(img, 2, 8, 22, 15, '#9c1f2c', hi='#dd3333', lo='#8e0f24')
    ell(img, 9, 16, 5, 5, '#34313f', outline=OUTLINE)
    for i in range(3):
        line(img, (6, 13 + i * 3), (12, 13 + i * 3), '#6d6a7e')
    rect(img, 16, 11, 6, 3, '#f7eec8', outline=OUTLINE)
    ell(img, 19, 18, 2, 2, '#c9c5bd', outline=OUTLINE)
    # a sandwich on its paper
    poly(img, [(25, 22), (47, 22), (44, 19), (28, 19)], '#eef4f6', outline=OUTLINE)
    poly(img, [(28, 12), (36, 7), (45, 12), (45, 14), (28, 14)], '#dfa272', outline=OUTLINE)
    line(img, (31, 11), (36, 8), '#f6c9a0')
    rect(img, 27, 15, 20, 2, '#77993a', outline=OUTLINE)
    rect(img, 29, 17, 16, 1, '#dd3333')
    box(img, 28, 18, 18, 3, '#c9854c', hi='#dfa272')
    return img


# ---------------------------------------------------------------- the five postures
POSTURE = {  # ten dots on a 30 x 22 pitch, attack to the right
    'bus': [(4, 3), (4, 7), (4, 11), (4, 15), (4, 19), (8, 5), (8, 9), (8, 13), (8, 17), (12, 11)],
    'defensive': [(5, 3), (5, 8), (5, 14), (5, 19), (11, 4), (11, 9), (11, 13), (11, 18), (17, 8), (17, 14)],
    'balanced': [(6, 3), (6, 8), (6, 14), (6, 19), (14, 4), (14, 9), (14, 13), (14, 18), (22, 8), (22, 14)],
    'offensive': [(9, 5), (9, 11), (9, 17), (17, 3), (17, 8), (17, 14), (17, 19), (24, 5), (24, 11), (24, 17)],
    'allout': [(12, 11), (17, 6), (17, 16), (21, 3), (21, 11), (21, 19), (26, 4), (26, 8), (26, 14), (26, 18)],
}


def posture(name):
    img = canvas(32, 24)
    for x in range(32):
        for y in range(24):
            img.putpixel((x, y), col('#3e8a3c' if (x // 4) % 2 else '#377d37'))
    for a, b in (((0, 0), (31, 0)), ((0, 23), (31, 23)), ((0, 0), (0, 23)), ((31, 0), (31, 23))):
        line(img, a, b, OUTLINE)
    line(img, (16, 1), (16, 22), '#86b7a2')
    for x0, x1 in ((1, 4), (27, 30)):
        line(img, (x0, 7), (x1, 7), '#86b7a2')
        line(img, (x0, 16), (x1, 16), '#86b7a2')
    line(img, (4, 7), (4, 16), '#86b7a2')
    line(img, (27, 7), (27, 16), '#86b7a2')
    hot = {'bus': '#9ad3ee', 'defensive': '#b9e3f3', 'balanced': '#ffffff', 'offensive': '#ffd21f',
           'allout': '#ff7a66'}[name]
    for x, y in POSTURE[name]:
        rect(img, x, y, 3, 3, OUTLINE)
        rect(img, x, y, 2, 2, hot)
    return img


# ---------------------------------------------------------------- the big board
def chalk_line(img, pts, c=CHALK2, seed=3, thick=1):
    rng = random.Random(seed)
    for a, b in zip(pts, pts[1:]):
        for x, y in line(img, a, b, c, thick):
            if rng.random() < 0.12 and 0 <= x < img.width and 0 <= y < img.height:
                img.putpixel((x, y), col('#6a9f7e'))


def circle_pts(cx, cy, r, a0=0.0, a1=math.tau, n=40):
    return [(cx + r * math.cos(a0 + (a1 - a0) * i / n), cy + r * math.sin(a0 + (a1 - a0) * i / n)) for i in range(n + 1)]


def board():
    img = canvas(480, 270, '#6f4024')
    for y in range(0, 270, 30):                                       # the panelled wall behind
        rect(img, 0, y, 480, 1, '#4f2c1e')
        rect(img, 0, y + 1, 480, 1, '#8a5030')
    box(img, 8, 8, 396, 254, '#a9683a', hi='#c9854c', lo='#8a5030')
    rect(img, 15, 15, 382, 240, '#2d6a38', outline=OUTLINE)
    rng = random.Random(11)
    for _ in range(90):                                               # old chalk wiped badly
        x, y, w = rng.randrange(18, 380), rng.randrange(18, 250), rng.randrange(6, 24)
        speckle(img, {(x + i, y + j) for i in range(w) for j in range(3)}, '#2f5d35', 0.5)
    px, py, pw, ph = 20, 20, 372, 230
    x0, y0, x1, y1, mx, my = px + 4, py + 4, px + pw - 5, py + ph - 5, px + pw // 2, py + ph // 2
    chalk_line(img, [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)], seed=1)
    chalk_line(img, [(mx, y0), (mx, y1)], seed=2)
    chalk_line(img, circle_pts(mx, my, 32), seed=4)
    rect(img, mx - 1, my - 1, 3, 3, CHALK2)
    for side, x, s in ((0, x0, 1), (1, x1, -1)):
        chalk_line(img, [(x, my - 58), (x + s * 54, my - 58), (x + s * 54, my + 58), (x, my + 58)], seed=5 + side)
        chalk_line(img, [(x, my - 28), (x + s * 20, my - 28), (x + s * 20, my + 28), (x, my + 28)], seed=7 + side)
        rect(img, x + s * 38 - 1, my - 1, 3, 3, CHALK2)
        a = 0 if s > 0 else math.pi
        chalk_line(img, circle_pts(x + s * 38, my, 30, a - 1.0, a + 1.0, 16), seed=9 + side)
    for (x, y), (a0, a1) in (((x0, y0), (0, 1.57)), ((x1, y0), (1.57, 3.14)), ((x1, y1), (3.14, 4.71)),
                             ((x0, y1), (4.71, 6.28))):
        chalk_line(img, circle_pts(x, y, 7, a0, a1, 8))
    box(img, 408, 20, 56, 230, '#8a5030', hi='#c9854c', lo='#6f4024')                # the tray
    rect(img, 412, 24, 48, 222, '#4f2c1e', outline=OUTLINE)
    speckle(img, {(x, y) for x in range(412, 460) for y in range(24, 246)}, '#543020', 0.4)
    for x, y in ((404, 12), (9, 9), (397, 9), (9, 258), (397, 258)):
        ell(img, x + 1, y + 1, 2, 2, '#f7c62f', outline=OUTLINE)
    return img


def magnet(kind):
    img = canvas(18, 18)
    body, hi, lo = {'home': ('#c00000', '#ff0000', '#800000'), 'away': ('#eef4f6', '#ffffff', '#9d99aa'),
                    'keeper': ('#f7c62f', '#fbf4d8', '#d57f24')}[kind]
    ell(img, 9.5, 10, 7.6, 7.6, OUTLINE)
    ell(img, 9, 9, 7.4, 7.4, lo, outline=OUTLINE)
    ell(img, 8.6, 8.4, 6.4, 6.4, body)
    ell(img, 6.4, 6.0, 2.2, 1.8, hi)
    if kind == 'home':
        line(img, (4, 12), (12, 4), '#ffff00')
    return img


def magnet_ball():
    img = canvas(12, 12)
    ell(img, 6, 6, 4.6, 4.6, '#f4f1dc', outline=OUTLINE)
    rect(img, 5, 4, 3, 3, '#34313f')
    for p in ((3, 8), (9, 7), (8, 3)):
        img.putpixel(p, col('#55505f'))
    img.putpixel((3, 3), col('#ffffff'))
    return img


def ring():
    frames = []
    for f in range(4):
        img = canvas(26, 26)
        for i in range(48):
            if (i // 4 + f) % 2:
                continue
            a = (i + 0.5) / 48 * math.tau + f * math.tau / 48
            for r, c in ((11.2, '#ffd21f'), (10.2, '#ffd21f'), (12.2, OUTLINE)):
                img.putpixel((int(13 + r * math.cos(a)), int(13 + r * math.sin(a))), col(c))
        frames.append(img)
    return frames


def chalk_dot():
    img = canvas(4, 4)
    rect(img, 1, 0, 2, 4, CHALK)
    rect(img, 0, 1, 4, 2, CHALK)
    return img


def turned(i):
    img = canvas(16, 16)
    a = math.radians(22.5 * i)
    tip = (7.5 + 5.5 * math.cos(a), 7.5 + 5.5 * math.sin(a))
    for s in (-1, 1):
        b = a + math.pi + s * 0.65
        end = (tip[0] + 9 * math.cos(b), tip[1] + 9 * math.sin(b))
        line(img, (round(tip[0] - 0.5), round(tip[1] - 0.5)), (round(end[0] - 0.5), round(end[1] - 0.5)), CHALK, 2)
    return img


def chalk_x():
    img = canvas(16, 16)
    chalk_line(img, [(3, 3), (11, 11)], CHALK, 1, 2)
    chalk_line(img, [(11, 3), (3, 11)], CHALK, 2, 2)
    return img


def chalk_o():
    img = canvas(32, 32)
    chalk_line(img, circle_pts(15.5, 15.5, 12.5, -1.4, 5.2, 40), CHALK, 5, 2)
    return img


def arrow(kind):
    img = canvas(64, 32)
    if kind == 'curve':
        pts = [(4 + 52 * t, 16 - 40 * t * (1 - t) + 0 * t) for t in (i / 24 for i in range(25))]
    else:
        pts = [(4, 16), (56, 16)]
    if kind == 'dashed':
        for x in range(4, 52, 12):
            chalk_line(img, [(x, 15), (x + 7, 15)], CHALK, x, 2)
    else:
        chalk_line(img, [(x, y - 1) for x, y in pts], CHALK, 3, 2)
    a = math.atan2(pts[-1][1] - pts[-2][1], pts[-1][0] - pts[-2][0])
    tip = (pts[-1][0] + 2, pts[-1][1] - 1)
    for s in (-1, 1):
        b = a + math.pi + s * 0.6
        chalk_line(img, [tip, (tip[0] + 10 * math.cos(b), tip[1] + 10 * math.sin(b))], CHALK, 7, 2)
    return img


def eraser():
    img = canvas(40, 24)
    box(img, 3, 4, 34, 11, '#a9683a', hi='#c9854c', lo='#8a5030')
    rect(img, 12, 7, 16, 3, '#6f4024')
    box(img, 3, 15, 34, 6, '#4a4855', hi='#6d6a7e')
    speckle(img, {(x, y) for x in range(4, 36) for y in range(18, 21)}, CHALK2, 0.5)
    for p in ((6, 22), (14, 23), (29, 22)):
        img.putpixel(p, col(CHALK2))
    return img


def chalk_stick():
    img = canvas(24, 8)
    box(img, 2, 2, 20, 4, '#eef4f6', hi='#ffffff', lo='#b8ccd6')
    rect(img, 9, 2, 6, 4, '#dd3333')
    return img


PAINT = {'locker/board': board, 'locker/magnet-ball': magnet_ball, 'locker/magnet-ring': ring,
         'locker/chalk-dot': chalk_dot, 'locker/chalk-head': lambda: [turned(i) for i in range(16)],
         'locker/chalk-x': chalk_x, 'locker/chalk-o': chalk_o, 'locker/eraser': eraser,
         'locker/chalk-stick': chalk_stick, 'locker/prop-board': prop_board,
         'locker/prop-dumbbells': dumbbells, 'locker/prop-radio': radio_snack,
         'locker/duel-arrow-on': lambda: duel(True), 'locker/duel-arrow-off': lambda: duel(False)}
for _s in ('home', 'away', 'keeper'):
    PAINT[f'locker/magnet-{_s}'] = lambda k=_s: magnet(k)
for _n in ('straight', 'curve', 'dashed'):
    PAINT[f'locker/chalk-arrow-{_n}'] = lambda k=_n: arrow(k)
for _n in STYLE_ART:
    PAINT[f'locker/style-{_n}'] = lambda k=_n: white_icon(k)
    PAINT[f'locker/style-{_n}-big'] = lambda k=_n: white_icon(k, True)
for _n, _a in PERSONA.items():
    PAINT[f'locker/persona-{_n}'] = lambda a=_a: icon(12, a)
for _n, _a in PROMISE.items():
    PAINT[f'locker/promise-{_n}'] = lambda a=_a: icon(12, a)
for _n, _a in FOCUS.items():
    PAINT[f'locker/focus-{_n}'] = lambda a=_a: icon(16, a)
for _n in POSTURE:
    PAINT[f'locker/posture-{_n}'] = lambda k=_n: posture(k)
