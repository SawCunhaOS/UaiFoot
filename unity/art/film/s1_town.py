"""Shots 1 to 5: dawn over the town, the radio, the kid and the wall, the eyes and the strike."""
import math
import random

import numpy as np

import bg
import chars as Ch
import lib as L
from lib import C, OUT, capsule, cel, chain, ellipse, fill, mix, poly, rect

W, H = L.W, L.H


# ------------------------------------------------------------------ 1. dawn
def _bird(img, x, y, t, ph):
    flap = math.sin(t * 11 + ph)
    d = 2 + flap * 2.4
    L.lines(img, [(x - 5, y - d), (x - 2, y - d * .2), (x, y + 1), (x + 2, y - d * .2), (x + 5, y - d)], '#2c1c3c', 1)


def _rooster(img, x, y, crow):
    body = '#2c1c3c'
    lift = -3 if crow else 0
    m = ellipse(x, y - 8, 8, 6) | poly([(x - 5, y - 10), (x - 16, y - 20), (x - 12, y - 8), (x - 17, y - 11), (x - 10, y - 5)])
    m |= capsule((x + 4, y - 10), (x + 8, y - 17 + lift), 3.4, 2.6) | ellipse(x + 9, y - 18 + lift, 3.4)
    fill(img, m, body)
    fill(img, ellipse(x + 8.5, y - 22 + lift, 2.4, 1.8), '#dd3333')
    fill(img, poly([(x + 12, y - 19 + lift), (x + 16, y - 20 + lift * 2), (x + 12, y - 17 + lift)]), '#f7c62f')
    if crow:
        fill(img, poly([(x + 12, y - 16 + lift), (x + 16, y - 15 + lift), (x + 12, y - 15 + lift)]), '#f7c62f')
    L.lines(img, [(x - 1, y - 3), (x - 1, y)], '#f7a62f', 1)
    L.lines(img, [(x + 3, y - 3), (x + 3, y)], '#f7a62f', 1)


def dawn(t, f):
    k = L.smooth(L.prog(t, .1, 3.5))
    cam = (1 - k) * -98             # layers start lower on screen: the camera looks at the sky
    img = L.canvas(bg.DAWN[0])

    def off(depth):
        return -cam * depth

    bg.sky(img, bg.DAWN, -40 - cam * .35, 196 - cam * .35)
    if k < .75:
        bg.stars(img, 90 - cam * .3, t)
    sy = L.lerp(176, 128, L.ease_out(L.prog(t, 0, 4))) + off(.45)
    bg.sun(img, 352, sy, 20, t)
    for i, (x, y, s) in enumerate(((60, 62, 1.0), (250, 40, .75), (430, 84, .9))):
        bg.cloud(img, (x + t * (5 + i * 2)) % 560 - 40, y + off(.4), s, '#c9607a', '#f29b58', '#8a4a7c')
    bg.ridge(img, 158 + off(.6), 30, '#6a4a7a', 3, light='#d0676a', freq=.8)
    bg.ridge(img, 178 + off(.72), 22, '#47486e', 8, light='#8a6a8c', freq=1.1)
    # town hill
    o = off(.86)
    top = bg.ridge(img, 196 + o, 14, '#2f5a48', 5, light='#6a8a4a', freq=.7)
    rng = random.Random(12)
    bg.church(img, 132, top[150] + 10, 1.0, lit=t > 1.2)
    houses = [(34, '#f0c9a0'), (62, '#9ac4d8'), (92, '#f3e6c4'), (180, '#d8a0a8'), (212, '#f7c062'), (246, '#a8d0a0'),
              (282, '#f3e6c4'), (316, '#9ac4d8')]
    for i, (x, wall) in enumerate(houses):
        h = 15 + rng.randrange(6)
        bg.house(img, x, top[min(W - 1, x + 10)] + 12 + rng.randrange(5), 22 + rng.randrange(8), h, wall, '#b85a36',
                 lit=rng.random() < .5 and t > .8 + i * .12)
    for x, y, s in ((14, 0, 11), (118, 10, 8), (270, 12, 9), (352, 6, 12), (420, 4, 10), (455, 10, 13)):
        bg.tree(img, x, top[x] + 12 + y, s, '#24483c', '#5a8a48')
    bg.palm(img, 392, top[392] + 14, 40, '#1f3c34')
    # morning mist between the hill and the pitch
    L.dither(img, rect(0, 207 + o, W, 10), '#f2b48a', .3)
    L.dither(img, rect(0, 211 + o, W, 6), '#ffd8a8', .35)
    # the clay pitch
    g = off(1.0)
    bg.clay(img, 214 + g)
    bg.goal_posts(img, 300, 246 + g, 88, 42, skew=7, post='#f3e0c0', net='#d9b8a0')
    # chalk lines of the pitch: touchline, halfway line and centre circle in perspective
    L.lines(img, [(-4, 227 + g), (484, 227 + g)], '#f3d8b0', 1)
    L.lines(img, [(236, 227 + g), (220, 270 + g)], '#f3d8b0', 1)
    ring = ellipse(228, 246 + g, 52, 12) & ~ellipse(228, 246 + g, 50, 10.6)
    fill(img, ring, '#f3d8b0')
    # fence and rooster in the foreground
    fy = 262 + off(1.12)
    for x in range(8, 150, 26):
        cel(img, rect(x, fy - 26 - (x % 3), 5, 44), '#6f4024', '#4f2c1e', '#a9683a', sd=2)
    for y in (fy - 20, fy - 8):
        cel(img, capsule((0, y + 2), (142, y - 1), 1.6), '#8a5030', '#4f2c1e', None, sd=1)
    # the child arrives on the pitch with the ball
    if t > 1.6:
        x = L.lerp(176, 232, L.prog(t, 1.6, 4.0))
        J = Ch.run_cycle(x, 252 + g, 6.6, L.on(f, 3) / 30 * 1.7, lean=.18, amp=.8)
        L.blend(img, ellipse(x, 252 + g, 10, 2), '#3a1420', .4)
        Ch.body(img, J, 6.6, Ch.KID_LOOK, 'side')
        Ch.ball(img, x + 13 + 3 * math.sin(t * 10), 249 + g - abs(math.sin(t * 5)) * 6, 4.2, (0, t * 8), 'leather')
    crow = 2.15 < t < 2.9
    _rooster(img, 86, fy - 29, crow)
    if crow:
        for i in range(3):
            a = -.9 + i * .45
            r0, r1 = 8 + (f % 6), 15 + (f % 6)
            bx, by = 104, fy - 52
            L.lines(img, [(bx + math.cos(a) * r0, by + math.sin(a) * r0), (bx + math.cos(a) * r1, by + math.sin(a) * r1)],
                    '#fff3c0', 1)
    for i in range(6):
        bx = -20 + t * (38 + i % 3 * 5) + i * 17 + (i % 2) * 9
        by = 60 + i * 7 - t * 6 + (i % 3) * 5 + off(.5)
        _bird(img, bx, by, L.on(f, 3) / 30, i * 1.3)
    if t < .5:
        L.blend(img, L.rect(0, 0, W, H), '#0a0814', 1 - t / .5)
    return img


# ------------------------------------------------------------------ 2. radio
def _plaster(img, t, ox=0, oy=0, light=True):
    img[:] = C('#d9a870')
    L.gradient(img, 0, H, ['#e8bd80', '#d9a870', '#c99460', '#b87f55'])
    rng = random.Random(31)
    for i in range(420):
        x, y = rng.randrange(-40, W + 40) + ox, rng.randrange(-30, H + 30) + oy
        fill(img, rect(x, y, 1 + rng.randrange(3), 1), '#b8804e' if i % 2 else '#f0cc94')
    # peeled plaster with bricks
    patch = ellipse(408 + ox, 42 + oy, 62, 34) | ellipse(448 + ox, 70 + oy, 40, 30) | ellipse(372 + ox, 30 + oy, 30, 18)
    fill(img, L.dilate(patch, 2), '#f3d8a8')
    fill(img, patch, '#8c3f2c')
    for row in range(-2, 14):
        y = row * 11 + oy
        for col in range(10, 22):
            x = col * 26 + (row % 2) * 13 + ox
            brick = rect(x, y, 24, 9) & patch
            fill(img, brick, '#b85a36')
            fill(img, brick & ~L.shift(brick, 0, 2), '#d8794a')
    if light:
        sweep = t * 6
        L.add(img, poly([(20 + sweep, 0), (120 + sweep, 0), (300 + sweep, H), (150 + sweep, H)]), '#fff0c0', .16)
        L.add(img, poly([(136 + sweep, 0), (158 + sweep, 0), (352 + sweep, H), (322 + sweep, H)]), '#fff0c0', .14)


def note(img, x, y, color, kind=0, s=1):
    x, y = int(x), int(y)
    head = ellipse(x, y, 3.4 * s, 2.5 * s, -.4)
    m = head | rect(x + 2 * s, y - 11 * s, max(1, s), 11 * s)
    if kind:
        head2 = ellipse(x + 9 * s, y - 2 * s, 3.4 * s, 2.5 * s, -.4)
        m |= head2 | rect(x + 11 * s, y - 13 * s, max(1, s), 11 * s) | poly(
            [(x + 2 * s, y - 11 * s), (x + 12 * s, y - 13 * s), (x + 12 * s, y - 10 * s), (x + 2 * s, y - 8 * s)])
    else:
        m |= poly([(x + 2 * s, y - 11 * s), (x + 7 * s, y - 7 * s), (x + 6 * s, y - 4 * s), (x + 2 * s, y - 8 * s)])
    img[L.dilate(m) & ~m] = C(OUT)
    fill(img, m, color)


def radio_shot(t, f):
    z = 1.0 + .16 * L.smooth(L.prog(t, 0, 2.0))
    img = L.canvas()
    _plaster(img, t)
    cx, cy = 226, 152

    def X(x):
        return cx + x * z

    def Y(y):
        return cy + y * z

    def S(v):
        return v * z

    beat = (t * 2) % 1.0
    thump = max(0, 1 - beat * 4) if t > .5 else 0
    # shelf
    cel(img, rect(X(-176), Y(70), S(352), S(13)), '#a9683a', '#6f4024', '#c9854c', sd=4)
    for x in (-140, 128):
        cel(img, poly([(X(x), Y(83)), (X(x + 12), Y(83)), (X(x), Y(112))]), '#8a5030', '#4f2c1e', None, sd=3)
    # crochet cloth hanging from the shelf
    cloth = rect(X(-118), Y(70), S(226), S(9))
    for i in range(12):
        cloth |= ellipse(X(-110 + i * 19), Y(79), S(10), S(10))
    cel(img, cloth, '#fbf4d8', '#d8cc9c', None, sd=2)
    for i in range(12):
        fill(img, ellipse(X(-110 + i * 19), Y(81), S(2.5)), '#c3aa55')
        fill(img, ellipse(X(-101 + i * 19), Y(75), S(1.5)), '#c3aa55')
    # the radio
    jump = -thump * 2
    body = rect(X(-96), Y(-42) + jump, S(192), S(112)) | rect(X(-102), Y(-34) + jump, S(204), S(96)) | \
        rect(X(-90), Y(-48) + jump, S(180), S(10))
    cel(img, body, '#a9683a', '#6f4024', '#d8924e', sd=int(S(7)), ld=3, ow=2)
    for i in range(6):
        L.lines(img, [(X(-92), Y(-30 + i * 17) + jump), (X(-60), Y(-33 + i * 17) + jump), (X(-20), Y(-29 + i * 17) + jump)],
                '#8a5030', 1)
    # antenna
    cel(img, capsule((X(70), Y(-48) + jump), (X(132), Y(-116) + jump), 1.4), '#b8ccd6', None, None)
    cel(img, ellipse(X(132), Y(-116) + jump, S(3)), '#dd3333', None, None)
    # speaker
    sp = ellipse(X(-36), Y(12) + jump, S(52 + thump * 2), S(50 + thump * 2))
    cel(img, sp, '#d8cc9c', None, None, ow=2)
    cel(img, ellipse(X(-36), Y(12) + jump, S(46 + thump * 3)), '#4f3a34', None, None)
    inner = ellipse(X(-36), Y(12) + jump, S(46 + thump * 3))
    grid = inner & (((L.xx % 5) < 2) & ((L.yy % 5) < 2))
    fill(img, grid, '#2a1c1c')
    cel(img, ellipse(X(-36), Y(12) + jump, S(15 + thump * 4)), '#6f5842', '#4a3a34', '#9c805a', sd=4, ow=1)
    cel(img, ellipse(X(-36), Y(12) + jump, S(5 + thump * 2)), '#c3aa55', None, None)
    # dial window and needle
    dial = rect(X(28), Y(-30) + jump, S(62), S(36))
    cel(img, dial, '#ffe8a8', '#e8b858', None, sd=3, ow=2)
    L.add(img, dial, '#ffb040', .12 + thump * .2)
    for i in range(12):
        fill(img, rect(X(32 + i * 4.8), Y(-24) + jump, 1, S(8 if i % 3 == 0 else 5)), '#6f4024')
    needle = 34 + 48 * (L.smooth(L.prog(t, 0, .7)) * .75 + .08 * math.sin(t * 23) * (t < .7))
    fill(img, rect(X(needle), Y(-27) + jump, 2, S(30)), '#dd3333')
    m = L.place(L.text_mask('AM', 10, 'jersey10'), X(52), Y(-10) + jump)
    fill(img, m, '#6f4024')
    for i, x in enumerate((42, 76)):
        cel(img, ellipse(X(x), Y(34) + jump, S(12)), '#34313f', '#17121f', '#6d6a7e', sd=3, ow=2)
        a = -2.2 + i + (.6 * L.prog(t, .1, .6) if i == 0 else 0)
        L.lines(img, [(X(x), Y(34) + jump), (X(x + math.cos(a) * 9), Y(34 + math.sin(a) * 9) + jump)], '#fbf4d8', 2)
    # coffee cup with steam and a small plate of cheese bread
    mug = rect(X(-160), Y(32), S(34), S(38))
    handle = ellipse(X(-124), Y(48), S(10), S(12)) & ~ellipse(X(-124), Y(48), S(5), S(7))
    cel(img, handle, '#fbf4d8', '#b4b2c2', None, sd=2)
    cel(img, mug, '#fbf4d8', '#b4b2c2', None, sd=6)
    fill(img, rect(X(-160), Y(44), S(34), S(8)), '#1a5189')
    fill(img, ellipse(X(-143), Y(34), S(15), S(3)), '#4f2c1e')
    for i in range(3):
        for j in range(16):
            y = Y(26) - j * 4
            x = X(-152 + i * 10) + math.sin(j * .55 - t * 5 + i * 2) * (2 + j * .3)
            L.dither(img, rect(x, y, 3, 3), '#fff8e8', max(0, .75 - j * .05))
    cel(img, ellipse(X(140), Y(68), S(32), S(7)), '#fbf4d8', '#b4b2c2', None, sd=2)
    for x, y, r in ((128, 58, 12), (152, 60, 11), (140, 46, 11)):
        cel(img, ellipse(X(x), Y(y), S(r), S(r * .85)), '#f0b858', '#c9854c', '#ffe0a0', sd=4, ld=2)
        for dx, dy in ((-3, -2), (4, 1), (0, 4)):
            fill(img, rect(X(x + dx), Y(y + dy), 2, 2), '#a9683a')
    # static then music notes
    if t < .7:
        rng = random.Random(f // 2)
        for i in range(46):
            a = rng.random() * math.tau
            r = S(58 + rng.random() * 30)
            fill(img, rect(X(-36) + math.cos(a) * r, Y(12) + math.sin(a) * r * .8, 3, 1), '#fff8e8')
    else:
        cols = ['#ffd21f', '#fbf4d8', '#f28c28', '#3fd0b0']
        for i in range(8):
            born = .7 + i * .22
            age = t - born
            if 0 < age < 1.4:
                side = -1 if i % 2 else 1
                x = X(-36) + side * S(40 + age * 70) + math.sin(age * 7 + i) * 7
                y = Y(-20) - S(age * 66 + (i % 3) * 5)
                note(img, x, y, cols[i % 4], i % 3 == 0, 2 if i % 2 == 0 else 1)
        for i in range(3):
            r = S(56 + ((t * 2 + i / 3) % 1.0) * 26)
            ring = ellipse(X(-36), Y(12), r, r * .95) & ~ellipse(X(-36), Y(12), r - 1.5, r * .95 - 1.5)
            L.dither(img, ring & (L.xx < X(-86)), '#fff8e8', 1 - ((t * 2 + i / 3) % 1.0))
    bg.vignette(img, .6, '#3a1c20')
    return img


# ------------------------------------------------------------------ 3. the wall
WALL_Y = 205
WALL_X = 330


def _wall_scene(img, t, dx):
    bg.sky(img, ['#5a8ed0', '#8ac0e4', '#c8dcd8', '#ffe2b0'], 0, 130)
    bg.ridge(img, 92, 16, '#6a8a8c', 14, dx=dx * .3, light='#9ab8a0')
    bg.ridge(img, 112, 10, '#3d6a4a', 21, dx=dx * .55, light='#6a9f5a')
    for x, y, w, wall in ((18, 120, 40, '#9ac4d8'), (70, 114, 34, '#f7c062'), (112, 122, 46, '#d8a0a8')):
        bg.house(img, x - dx * .6, y, w, 24, wall, '#b85a36')
    bg.palm(img, 178 - dx * .6, 128, 52, '#2f5d35')
    # low garden wall behind on the left
    cel(img, rect(-10, 120, 260, 40), '#c9a078', '#9c7058', None, sd=5)
    for x in range(0, 250, 22):
        fill(img, rect(x - dx * .7 % 22, 120, 1, 40), '#a87c5c')
    for i, (x, r) in enumerate(((8, 17), (40, 12), (116, 15), (146, 20), (176, 13), (214, 18), (240, 12))):
        m = (ellipse(x - dx * .75, 160, r, r * .8) | ellipse(x - dx * .75 + r * .7, 164, r * .7, r * .6)) & (L.yy < 166)
        cel(img, m, '#4f8a55', '#2f5d35', '#77993a', sd=5, ld=3, outline=None)
        for j in range(4):
            fill(img, rect(x - dx * .75 - r * .5 + j * r * .34, 150 + (j * 7 + i * 3) % 11, 3, 3),
                 '#e8486a' if (i + j) % 2 else '#ffd21f')
    # the painted wall
    x0 = 262 - dx
    wall = poly([(x0, 30), (W + 40, 18), (W + 40, WALL_Y), (x0, WALL_Y - 4)])
    cel(img, wall, '#f3e6c4', '#c4a874', None, sd=6, ow=2)
    cap = poly([(x0 - 4, 24), (W + 40, 12), (W + 40, 21), (x0 - 4, 33)])
    cel(img, cap, '#b85a36', '#8c3f2c', '#d8794a', sd=3)
    rng = random.Random(41)
    for i in range(260):
        x, y = x0 + 6 + rng.random() * 230, 40 + rng.random() * 160
        fill(img, rect(x, y, 2, 1) & wall, '#e2cd9c' if i % 3 else '#fff8e0')
    # painted blue skirting and a painted goal
    skirt = rect(x0, WALL_Y - 34, W, 30) & wall
    fill(img, skirt, '#2f78b0')
    fill(img, skirt & ~L.shift(skirt, 0, 2), '#7cc6ea')
    L.dither(img, skirt & (L.yy > WALL_Y - 16), '#1a5189', .5)
    for p0, p1 in (((x0 + 40, WALL_Y - 34), (x0 + 40, 74)), ((x0 + 40, 74), (x0 + 196, 70)), ((x0 + 196, 70), (x0 + 196, WALL_Y - 34))):
        L.lines(img, [p0, p1], '#dd3333', 5)
    # a chalk sun and a chalk trophy drawn by a child
    sx, sy = x0 + 160, 110
    fill(img, ellipse(sx, sy, 11) & ~ellipse(sx, sy, 9), '#f28c28')
    for i in range(8):
        a = i * math.tau / 8
        L.lines(img, [(sx + math.cos(a) * 14, sy + math.sin(a) * 14), (sx + math.cos(a) * 20, sy + math.sin(a) * 20)], '#f28c28', 1)
    tx, ty = x0 + 88, 108
    L.lines(img, [(tx - 10, ty - 12), (tx + 10, ty - 12), (tx + 7, ty + 1), (tx, ty + 6), (tx - 7, ty + 1), (tx - 10, ty - 12)], '#1a5189', 2)
    L.lines(img, [(tx, ty + 6), (tx, ty + 13), (tx - 7, ty + 15), (tx + 7, ty + 15)], '#1a5189', 2)
    # peeled corner
    peel = (ellipse(x0 + 214, 160, 22, 15) | ellipse(x0 + 232, 168, 18, 12)) & wall
    fill(img, peel, '#b85a36')
    for row in range(8):
        for col in range(8):
            br = rect(x0 + 180 + col * 13 + (row % 2) * 6, 144 + row * 6, 12, 5) & peel
            fill(img, br & ~L.shift(br, 0, 2), '#d8794a')
    bg.clay(img, WALL_Y - 4, dx=dx)
    L.blend(img, poly([(x0, WALL_Y - 4), (W, WALL_Y - 4), (W, WALL_Y + 6), (x0 + 14, WALL_Y + 6)]), '#3a1420', .3)
    # grass tufts
    rng = random.Random(5)
    for i in range(34):
        x = rng.random() * 620 - dx * 1.1
        y = WALL_Y + rng.random() * 60
        for j in range(-2, 3):
            L.lines(img, [(x + j, y), (x + j * 2, y - 4 - (j % 2) * 2)], '#6a8a34' if j % 2 else '#88a83c', 1)
    # radio on a stool, still playing
    stool = (44 - dx * 1.15, 232)
    for s in (-1, 1):
        cel(img, capsule((stool[0] + s * 14, stool[1] - 2), (stool[0] + s * 19, stool[1] + 26), 2.4), '#8a5030', '#4f2c1e', None, sd=1)
    cel(img, rect(stool[0] - 22, stool[1] - 6, 44, 7), '#a9683a', '#6f4024', '#c9854c', sd=2)
    rd = rect(stool[0] - 17, stool[1] - 28, 34, 22)
    cel(img, rd, '#a9683a', '#6f4024', '#d8924e', sd=3)
    cel(img, ellipse(stool[0] - 6, stool[1] - 17, 8), '#4a3a34', None, None)
    cel(img, rect(stool[0] + 5, stool[1] - 24, 9, 8), '#ffe8a8', None, None)
    L.lines(img, [(stool[0] + 12, stool[1] - 28), (stool[0] + 22, stool[1] - 46)], '#b8ccd6', 1)
    for i in range(3):
        age = (t * 1.1 + i / 3) % 1.0
        note(img, stool[0] - 10 + math.sin(age * 8 + i) * 5 + i * 9, stool[1] - 34 - age * 34,
             ['#ffd21f', '#fbf4d8', '#f28c28'][i], i == 1)


# foot contacts at 6.5, 7.5 and 8.5, wall hits in between
KICKS = [6.5, 7.5, 8.5]
KID_X, KID_S = 140, 23
HITS = [(7.0, (386, 124)), (8.0, (420, 150))]
_LEG = dict(
    ready=dict(lean=.14, legs=((.55, .9), (-.35, .7)), arms=((-.7, 1.0), (.8, 1.0)), lift=0.0, x=-14),
    up=dict(lean=.06, legs=((.25, .45), (-.2, .35)), arms=((-1.0, .8), (1.0, .8)), lift=.5, x=-10),
    wind=dict(lean=.38, legs=((-1.35, 1.9), (.38, .45)), arms=((1.6, .5), (-1.7, .3)), lift=0.0, x=0),
    hit=dict(lean=-.06, legs=((.85, .1), (-.1, .22)), arms=((-1.2, .6), (1.5, .5)), lift=.1, x=12),
    follow=dict(lean=-.42, legs=((2.05, .2), (-.18, .1)), arms=((-1.9, .3), (2.2, .3)), lift=.85, x=20),
    land=dict(lean=.28, legs=((.75, 1.25), (-.5, 1.15)), arms=((-1.1, .9), (1.1, .9)), lift=0.0, x=14),
    back_a=dict(lean=-.04, legs=((-.5, 1.5), (.35, .2)), arms=((.7, 1.2), (-.7, 1.2)), lift=.3, x=2),
    back_b=dict(lean=-.04, legs=((.35, .2), (-.5, 1.5)), arms=((-.7, 1.2), (.7, 1.2)), lift=.3, x=-8),
)


def _kid_args(t):
    P = _LEG
    frames = [(6.0, P['ready']), (6.12, P['up'])]
    for k in KICKS:
        frames += [(k - .25, P['ready']), (k - .11, P['wind']), (k, P['hit']), (k + .12, P['follow']),
                   (k + .24, P['follow']), (k + .36, P['land']), (k + .48, P['back_a']), (k + .6, P['back_b']),
                   (k + .68, P['up'])]
    frames = [fr for i, fr in enumerate(frames) if not frames[i + 1:] or fr[0] < min(x[0] for x in frames[i + 1:])]
    return Ch.track(t, frames)


def _kid(t):
    args = _kid_args(t)
    x = KID_X + args.pop('x')
    return Ch.fk(x, 240, KID_S, 1, **args), x


def _foot():
    J, _ = _kid(KICKS[0])
    return J['ft_n'][0] + 14, J['ft_n'][1]


FOOT = _foot()


def _ball_at(t):
    """Ball position of the rally, in scene time (t is absolute)."""
    def arc(a, b, k, h):
        return (L.lerp(a[0], b[0], k), L.lerp(a[1], b[1], k) - math.sin(k * math.pi) * h)

    ground = (282, 225)
    if t < 6.5:
        k = L.prog(t, 6.0, 6.5)
        return arc((290, 225), FOOT, k, 30), 1.0
    for kick, (hit_t, hit) in zip(KICKS, HITS + [(9.0, (400, 110))]):
        if kick <= t < hit_t:
            return arc(FOOT, hit, L.prog(t, kick, hit_t), 26), (1.3 if t - kick < .07 else 1.0)
        if hit_t <= t < kick + 1.0:
            k = L.prog(t, hit_t, kick + 1.0)
            if k < .55:   # off the wall, down to one bounce
                p = (L.lerp(hit[0], ground[0], k / .55), L.lerp(hit[1], ground[1], (k / .55) ** 2))
            else:
                p = arc(ground, FOOT, (k - .55) / .45, 34)
            return p, (1.6 if t - hit_t < .08 else .7 if abs(k - .55) < .05 else 1.0)
    return FOOT, 1.0


def wall(t, f):
    T = 6.0 + t
    dx = L.smooth(L.prog(T, 6.3, 8.5)) * 26
    img = L.canvas()
    _wall_scene(img, T, dx)
    # ball marks left on the wall
    for i, (ht, (hx, hy)) in enumerate(HITS):
        if T >= ht:
            mk = ellipse(hx - dx + 9, hy, 7, 8)
            L.dither(img, mk, '#b87450', .45)
        if 0 <= T - ht < .35:
            bg.dust(img, hx - dx + 8, hy + 4, T - ht, 18, '#fbf4d8', 16, seed=i + 5)
            if T - ht < .14:
                for j in range(7):
                    a = math.pi * .55 + j * .42
                    L.lines(img, [(hx - dx + math.cos(a) * 12, hy + math.sin(a) * 12),
                                  (hx - dx + math.cos(a) * 22, hy + math.sin(a) * 22)], '#dd3333', 2)
    (bx, by), sq = _ball_at(T)
    L.blend(img, ellipse(bx - dx, 240, 15, 3), '#3a1420', .4)
    at = L.on(f, 2) / 30 + 6.0
    J, x = _kid(at)
    expr = 'shout' if any(0 <= at - k < .3 for k in KICKS) else 'focus' if any(0 <= k - at < .3 for k in KICKS) else 'smile'
    L.blend(img, ellipse(x - dx, 240, 30, 4), '#3a1420', .4)
    for key, v in J.items():
        J[key] = (v[0] - dx, v[1]) if isinstance(v, tuple) else v
    Ch.body(img, J, KID_S, Ch.KID_LOOK, 'side', expr, t=at)
    for k in KICKS:      # the swing of the leg
        if 0 <= T - k < .14:
            for i, r in enumerate((44, 56, 68)):
                L.lines(img, [(FOOT[0] - dx - 14 - math.sin(a) * r, FOOT[1] - 40 + math.cos(a) * r * .8)
                              for a in (1.0, .6, .2, -.2)], '#fff8e8', 2 if i == 1 else 1)
    for i in (3, 2, 1):  # trail while the ball is fast
        (px, py), _ = _ball_at(T - i * .035)
        if math.hypot(px - bx, py - by) > 10 * i:
            L.dither(img, ellipse(px - dx, py, 14 - i * 2), '#fff8e8', .55 - i * .12)
    Ch.ball(img, bx - dx, by, 15, (0, T * 9), 'leather', squash=sq)
    for k in KICKS:
        if 0 <= T - k < .5:
            bg.dust(img, FOOT[0] - dx - 6, 238, T - k, 20, '#e8a878', 12, seed=int(k * 2))
        if 0 <= T - k < .07:
            for j in range(8):
                a = j * math.tau / 8 + .2
                L.lines(img, [(FOOT[0] - dx + math.cos(a) * 14, FOOT[1] + math.sin(a) * 14),
                              (FOOT[0] - dx + math.cos(a) * 23, FOOT[1] + math.sin(a) * 23)], '#fff8e8', 2)
    return img


# ------------------------------------------------------------------ 4. the eyes
def eyes(t, f):
    sk = L.SKIN[2]
    z = 1.0 + .1 * L.smooth(L.prog(t, 0, 1.0))
    img = L.canvas(sk[1])
    cx, cy = 232, 150

    def X(x):
        return cx + x * z

    def Y(y):
        return cy + y * z

    # warm side light and shading of the face
    L.blend(img, poly([(0, 0), (X(-214), 0), (X(-190), H), (0, H)]), sk[3], .8)
    L.dither(img, poly([(X(-214), 0), (X(-184), 0), (X(-160), H), (X(-190), H)]), sk[2], .6)
    fill(img, poly([(X(214), 0), (W, 0), (W, H), (X(196), H)]), '#ffd8a0')
    L.blend(img, poly([(X(190), 0), (W, 0), (W, H), (X(172), H)]), sk[0], .75)
    # nose
    nose = poly([(X(-6), Y(-14)), (X(6), Y(-14)), (X(18), Y(84)), (X(30), Y(100)), (X(18), Y(108)), (X(-22), Y(108)),
                 (X(-32), Y(98)), (X(-16), Y(82))])
    fill(img, poly([(X(-6), Y(-14)), (X(-22), Y(86)), (X(-36), Y(104)), (X(-18), Y(112)), (X(22), Y(112)),
                    (X(20), Y(106)), (X(-14), Y(98)), (X(-8), Y(60))]), sk[2])
    fill(img, ellipse(X(-16), Y(106), 8 * z, 3.5 * z), sk[3])
    fill(img, ellipse(X(14), Y(106), 8 * z, 3.5 * z), sk[3])
    L.lines(img, [(X(9), Y(6)), (X(16), Y(80))], sk[0], 4)
    L.blend(img, ellipse(X(-128), Y(72), 40 * z, 18 * z), '#c8485a', .2)
    L.blend(img, ellipse(X(132), Y(72), 40 * z, 18 * z), '#e05040', .2)
    L.dither(img, ellipse(X(-128), Y(72), 30 * z, 12 * z), '#c8505a', .18)
    L.dither(img, ellipse(X(132), Y(72), 30 * z, 12 * z), '#e06050', .2)
    # the blink opens the shot, then the eyes harden
    blink = 1.0
    if .28 < t < .4:
        blink = .08
    focus = L.smooth(L.prog(t, .6, .78))
    gaze = L.smooth(L.prog(t, .4, .55))
    for s in (-1, 1):
        ex, ey = X(s * 92), Y(18)
        ew, eh = 50 * z, 30 * z * blink * (1 - focus * .22)
        white = ellipse(ex, ey, ew, eh) | poly([(ex - ew * 1.02, ey), (ex - ew * .4, ey - eh), (ex + ew * .6, ey - eh * .9),
                                                (ex + ew * 1.06, ey - eh * .1), (ex + ew * .4, ey + eh * .8),
                                                (ex - ew * .5, ey + eh * .8)])
        if blink > .5:
            fill(img, L.dilate(white, 3), OUT)
            fill(img, white, '#fbf4e8')
            fill(img, white & ~L.shift(white, 0, 7), '#c9b4b8')
            ix = ex + (gaze * 12 - 6) + s * -3
            iris = ellipse(ix, ey + 1, 22 * z, 25 * z) & white
            fill(img, L.dilate(iris, 2) & white, OUT)
            fill(img, iris, '#6a3a1c')
            fill(img, iris & (L.yy > ey + 6), '#a8642c')
            L.dither(img, iris & (L.yy > ey + 13), '#e8a048', .6)
            fill(img, ellipse(ix, ey, 11 * z, 13 * z) & white, '#140a0c')
            # the ball, reflected
            Ch.ball(img, ix - 9 * z, ey - 9 * z, 6 * z, (0, t * 3), 'leather', ow=1)
            fill(img, ellipse(ix - 11 * z, ey - 12 * z, 2.5) & white, '#ffffff')
            fill(img, rect(ix + 9 * z, ey + 8 * z, 4, 4) & white, '#ffffff')
        top = ey - eh - 2
        L.lines(img, [(ex - ew * 1.12, ey + 2), (ex - ew * .45, top), (ex + ew * .5, top + 1), (ex + ew * 1.16, ey - 5)], OUT, 6)
        L.lines(img, [(ex - ew * .9, top - 11), (ex, top - 16), (ex + ew * .9, top - 11)], sk[3], 2)
        L.lines(img, [(ex - ew * .6, ey + eh + 8), (ex + ew * .6, ey + eh + 8)], sk[2], 2)
        lift_in = focus * 20 - (1 - focus) * L.smooth(L.prog(t, .4, .55)) * 9      # raised, then knit
        brow = poly([(ex - s * 56 * z, ey - 52 * z + lift_in), (ex - s * 8, ey - 62 * z), (ex + s * 54 * z, ey - 50 * z - focus * 3),
                     (ex + s * 52 * z, ey - 42 * z), (ex - s * 8, ey - 50 * z), (ex - s * 56 * z, ey - 40 * z + lift_in)])
        cel(img, brow, '#2c2635', '#17131f', '#4d4658', sd=3, ld=2, ow=1)
    # curls falling on the forehead
    sway = math.sin(t * 5) * 2
    for i, (x, y, r) in enumerate(((-232, -150, 60), (-170, -164, 52), (-112, -158, 44), (-60, -168, 50), (2, -160, 40),
                                   (58, -170, 52), (116, -160, 44), (176, -168, 56), (236, -150, 62), (-238, -92, 34),
                                   (-150, -130, 22), (150, -128, 20), (30, -132, 18), (-40, -126, 16))):
        m = ellipse(X(x) + sway * (i % 2), Y(y), r * z)
        cel(img, m, '#2c2635', '#17131f', '#4d4658', sd=int(r * .22), ld=max(2, int(r * .08)), ow=2)
        L.lines(img, [(X(x - r * .4), Y(y + r * .3)), (X(x - r * .1), Y(y + r * .1)), (X(x + r * .35), Y(y + r * .35))],
                '#4d4658', 2)
    # sweat drop
    dy = L.ease_in(L.prog(t, .1, 1.0)) * 74
    dr = (X(176), Y(-46 + dy))
    drop = ellipse(dr[0], dr[1], 6, 7) | poly([(dr[0] - 5, dr[1] - 3), (dr[0], dr[1] - 17), (dr[0] + 5, dr[1] - 3)])
    cel(img, drop, '#c8e8f8', '#7fb0d0', '#ffffff', sd=3, ld=2)
    # mouth edge, just showing at the bottom
    L.lines(img, [(X(-44), Y(132)), (X(0), Y(128 + 3 * (1 - focus))), (X(44), Y(132))], sk[3], 4)
    # the moment of decision: a glint in each eye
    g = t - .72
    if 0 <= g < .24:
        r = round(math.sin(g / .24 * math.pi) * 13)
        for s in (-1, 1):
            gx, gy = X(s * 92) + 13, Y(18) - 13
            fill(img, rect(gx - r, gy, r * 2 + 1, 2) | rect(gx, gy - r, 2, r * 2 + 1), '#ffffff')
    return img


# ------------------------------------------------------------------ 5. the strike
def _shoe(img, ax, ay, s, ang):
    """A worn canvas-and-leather shoe, big, with a frayed lace."""
    Ch.boot(img, ax, ay, s, ang, 1, ('#5a5668', '#34313f', '#1d1a28'), studs=True, ow=3)
    ca, sa = math.cos(ang), math.sin(ang)

    def P(x, y):
        return (ax + (x * ca - y * sa) * s, ay + (x * sa + y * ca) * s)

    patch = poly([P(.52, .14), P(.8, .18), P(.76, .36), P(.54, .34)])
    cel(img, patch, '#9c805a', '#6f5842', None, sd=3)
    for i in range(4):
        L.lines(img, [P(.54 + i * .07, .13), P(.55 + i * .07, .19)], '#e2cd9c', 1)
    L.lines(img, [P(.1, -.14), P(-.12, .06), P(-.08, .28)], '#d8d4c8', 3)


def strike(t, f):
    T = 9.5 + t
    hit = 10.0
    img = L.canvas()
    after = T - hit
    cam = L.ease_out(L.prog(T, hit, hit + .5)) * 40
    bg.sky(img, ['#8ac0e4', '#c8dcd8', '#ffe2b0', '#ffc888'], 0, 178)
    bg.ridge(img, 150, 20, '#6a8a8c', 14, dx=cam, light='#9ab8a0')
    bg.ridge(img, 170, 12, '#3d6a4a', 21, dx=cam * 1.6, light='#6a9f5a')
    bg.clay(img, 178, dx=cam * 4)
    rng = random.Random(6)
    for i in range(22):
        x = (rng.random() * 700 - cam * 5) % 520 - 20
        y = 196 + rng.random() * 70
        for j in range(-3, 4):
            L.lines(img, [(x + j * 2, y), (x + j * 4, y - 10 - (j % 2) * 5)], '#6a8a34' if j % 2 else '#88a83c', 2)
    bx, by = 292, 184
    sq = 1.0
    if after > 0:
        k = L.ease_in(L.prog(after, .07, .5))
        bx = 292 + k * 250
        by = 184 - k * 120
        sq = 1.0 if after > .2 else 1.25
    # the leg swings in
    wind = L.smooth(L.prog(t, 0, .22))
    swing = L.ease_in(L.prog(t, .26, .5))
    ang = L.lerp(.5, 1.05, wind) - swing * 1.15
    ax = L.lerp(120, 74, wind) + swing * 128
    ay = L.lerp(120, 82, wind) + swing * 78
    if after > 0:
        k = L.ease_out(L.prog(after, .07, .4))
        ax, ay, ang = 202 + k * 66, 160 - k * 44, -.1 - k * .45
    L.blend(img, ellipse(bx, 236, 48, 8), '#3a1420', .45)
    L.blend(img, ellipse(ax + 24, 238, 50, 7), '#3a1420', .3)
    leg_top = (ax - 90, ay - 150)
    Ch.limb(img, [leg_top, (ax - 6, ay - 12)], [36, 20], L.SKIN[2][:3], ow=3, sd=12)
    Ch.limb(img, [(ax - 22, ay - 48), (ax - 4, ay - 8)], [26, 22], ('#f3e6c4', '#d8cc9c', '#c4a874'), ow=2, sd=8)
    L.lines(img, [(ax - 40, ay - 44), (ax - 8, ay - 60)], '#dd3333', 5)
    _shoe(img, ax, ay, 66, ang)
    if after <= 0:
        Ch.ball(img, bx, by, 46, (0, .6), 'leather')
        if t > .36:
            for i in range(7):
                y = ay - 30 + i * 11
                L.lines(img, [(ax - 110 - i * 8 % 30, y - 34), (ax - 50, y - 8)], '#fff8e8', 1)
    else:
        Ch.ball(img, bx, by, 46 - min(12, after * 30), (0, .6 + after * 22), 'leather', squash=1 / sq if sq != 1 else 1.0,
                ang=-.45)
        for i in range(9):
            off_ = -36 + i * 9
            L.lines(img, [(bx - 70 - (i * 37) % 60 - 40, by + off_ + 40), (bx - 44, by + off_ + 8)], '#fff8e8', 1 + (i % 3 == 0))
    if 0 <= after:
        bg.dust(img, 274, 228, after, 90, '#e8a878', 34, seed=3, up=1.3)
        rng = random.Random(9)
        for i in range(26):
            a = rng.uniform(-2.9, .2)
            v = 90 + rng.random() * 200
            x = 272 + math.cos(a) * v * after * 1.5
            y = 214 + math.sin(a) * v * after + 260 * after * after
            fill(img, rect(x, y, 3 + i % 3, 3), '#8c3f2c' if i % 2 else '#d8794a')
    # impact frames
    if 0 <= after < .066:
        burst = []
        for i in range(28):
            a = i * math.tau / 28
            r = 250 if i % 2 else 74 + (i % 4) * 14
            burst.append((272 + math.cos(a) * r, 180 + math.sin(a) * r * .8))
        dark = L.canvas('#2c1a2c' if after < .033 else '#dd3333')
        fill(dark, poly(burst), '#fff3c0')
        black = L.canvas('#000000')
        Ch.limb(black, [(ax - 90, ay - 150), (ax - 6, ay - 12)], [36, 20], ('#ffffff',) * 3, ow=0, sd=1)
        _shoe(black, ax, ay, 66, ang)
        sil = black.sum(2) > 0
        fill(dark, L.dilate(sil, 2), '#fff3c0')
        fill(dark, sil, '#2c1a2c')
        Ch.ball(dark, bx + 6, by, 46, (0, .6), 'leather', squash=.75, ang=-.5)
        img = dark
    if 0 <= after < .3:
        amp = (1 - after / .3) * 7
        img = L.offset(img, round(math.sin(after * 95) * amp), round(math.cos(after * 77) * amp * .7))
    if after > .34:
        bg.speed_lines(img, T, 40, '#fff8e8')
    return img
