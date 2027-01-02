"""Shots 6 to 9: the ball crosses the years. It stays on the same spot while the world changes under it."""
import math
import random

import bg
import chars as Ch
import lib as L
from lib import C, OUT, cel, ellipse, fill, mix, poly, rect

W, H = L.W, L.H
BX, BY, BR = 276, 104, 34

SEPIA_KIT = dict(shirt=('#e8dcb8', '#cbb98c', '#99855c'), trim=('#7d4322', '#5c2f1a', '#3a1d14'),
                 shorts=('#6f5842', '#4f3c2c', '#33261c'), socks=('#6f5842', '#4f3c2c', '#33261c'))
RED_KIT = dict(shirt=('#dd4a4a', '#b02434', '#741428'), trim=('#fbf4d8', '#e8e4d8', '#b4b2c2'),
               shorts=('#fbf7ee', '#dcd8cc', '#a8a4b4'), socks=('#dd4a4a', '#b02434', '#741428'))
BLUE_KIT = dict(shirt=('#3a78d8', '#1a4ab0', '#0f2c74'), trim=('#ffd21f', '#d8a810', '#9c7408'),
                shorts=('#324b59', '#1b3644', '#0c1f29'), socks=('#3a78d8', '#1a4ab0', '#0f2c74'))

ERAS = {
    1: dict(kit=SEPIA_KIT, ball='leather', skin=1, hair='brown'),
    2: dict(kit=RED_KIT, ball='classic', skin=3, hair='black'),
    3: dict(kit=BLUE_KIT, ball='classic', skin=0, hair='blond'),
    4: dict(kit=Ch.HOME, ball='modern', skin=2, hair='black'),
}


def _runner(img, era, T, x, ground=266, s=15.5):
    e = ERAS[era]
    look = dict(skin=e['skin'], hair=e['hair'], style='short', kit=e['kit'])
    ph = L.on(int(T * 30), 2) / 30 * 2.0
    J = Ch.run_cycle(x, ground, s, ph, lean=.34, amp=1.05)
    L.blend(img, ellipse(x, ground, 30, 4), '#0a0814', .4)
    Ch.body(img, J, s, look, 'side', 'shout' if era == 4 else 'focus', gaze=(1, -1))
    for k in range(3):
        if (T * 4 + k / 3) % 1.0 < .5:
            bg.dust(img, x - 30, ground - 2, ((T * 4 + k / 3) % 1.0) * .5, 20,
                    {1: '#d8a878', 2: '#c8e0ff', 3: '#a8c070', 4: '#b8b0d8'}[era], 6, seed=k)


def _ball(img, era, T, t):
    by = BY + math.sin(T * 5.2) * 5
    for i in range(10):
        y = by - 30 + i * 7 + (i % 3)
        ln = 30 + (i * 37 + int(T * 30) * 53) % 70
        x1 = BX - BR - 6 - (i * 11) % 18
        fill(img, rect(x1 - ln, y, ln, 1 + (i % 4 == 0)), '#fff8e8')
    Ch.ball(img, BX, by, BR, (T * 1.3, T * 11), ERAS[era]['ball'], ang=0)
    return by


def _flash(img, t, color='#fff8e8', dur=.14):
    if t < dur:
        L.dither(img, rect(0, 0, W, H), color, (1 - t / dur) * .9)


# ------------------------------------------------------------------ 6. the village field, by day
def era1(t, f):
    T = 10.5 + t
    d = T * 190
    img = L.canvas()
    bg.sky(img, bg.DAY, 0, 150)
    bg.sun(img, 70, 40, 14)
    for i, (x, y) in enumerate(((140, 34), (330, 60), (470, 26))):
        bg.cloud(img, (x - d * .06) % 580 - 50, y, 1.0 - i * .15, '#fbf4e8', '#ffffff', '#c8dcec')
    bg.ridge(img, 140, 30, '#6a9f9e', 3, dx=d * .08, light='#a8d0b8', freq=.8)
    bg.ridge(img, 164, 18, '#4f8a55', 9, dx=d * .2, light='#88b860')
    # village, goal and people behind a wooden fence
    for i in range(12):
        x = (i * 97 - d * .45) % 900 - 60
        if i % 3 == 0:
            bg.house(img, x, 178, 30, 22, ('#f0c9a0', '#9ac4d8', '#f3e6c4', '#d8a0a8')[i % 4], '#b85a36')
        elif i % 3 == 1:
            bg.tree(img, x, 182, 16, '#2f5d35', '#77993a')
        else:
            bg.palm(img, x, 182, 44, '#2f5d35')
    x = (620 - d * .6) % 1100 - 100
    bg.goal_posts(img, x, 196, 74, 40, skew=6, post='#c9854c', net='#d8d4c8')
    L.gradient(img, 190, 212, ['#8ab048', '#6a9a3c'])
    rng = random.Random(2)
    for i in range(22):
        px = (i * 47 + rng.randrange(20) - d * .75) % 1040 - 40
        col = ('#dd4a4a', '#f3e6c4', '#3a78d8', '#f7c062', '#58771e')[i % 5]
        hop = int(abs(math.sin(T * 9 + i)) * 3)
        cel(img, rect(px, 192 - hop, 9, 14), col, mix(col, '#200818', .35), None, sd=2)
        cel(img, ellipse(px + 4.5, 187 - hop, 4.4), L.SKIN[i % 4][1], L.SKIN[i % 4][2], None, sd=1)
        fill(img, ellipse(px + 4.5, 184 - hop, 4.4, 2.4), '#2c2635' if i % 4 else '#a29dae')
    for i in range(30):
        x = (i * 38 - d * .85) % (38 * 30) - 30
        cel(img, rect(x, 192 - (i % 3), 5, 24), '#8a5030', '#4f2c1e', '#c9854c', sd=2)
    for y in (197, 207):
        cel(img, rect(-4, y, W + 8, 3), '#a9683a', '#6f4024', None, sd=1)
    bg.clay(img, 214, dx=d)
    _runner(img, 1, T, L.lerp(96, 150, t / 1.5))
    _ball(img, 1, T, t)
    # old-film warmth
    L.blend(img, rect(0, 0, W, H), '#c8822c', .14)
    L.dither(img, rect(0, 0, W, H) & (((L.xx * 7 + L.yy * 13 + f * 97) % 211) == 0), '#fbf4d8', 1.0)
    bg.vignette(img, .8, '#3a1c10')
    _flash(img, t)
    return img


# ------------------------------------------------------------------ 7. small stadium, night rain
def era2(t, f):
    T = 12.0 + t
    d = T * 190
    img = L.canvas()
    bg.sky(img, bg.RAIN, 0, 130)
    for i, (x, y) in enumerate(((80, 20), (250, 8), (420, 30))):
        bg.cloud(img, (x - d * .05) % 580 - 50, y, 1.8, '#202c48', '#2c3c60', '#151e34')
    bg.ridge(img, 118, 14, '#131c30', 12, dx=d * .1)
    for i in range(3):
        x = (i * 230 + 120 - d * .25) % 690 - 100
        bg.beam(img, x, 38, x + 30, 240, 90, '#a8c0ff', .07)
        bg.floodlight(img, x, 40, 100, True, 1.0)
    # covered stand: roof, crowd under umbrellas
    bg.stands(img, 106, 7, ['#b02434', '#e8e4d8', '#741428', '#34496a', '#243452'], T, dx=d * .4, seed=3,
              excite=.2, dim=('#16223a', .25))
    cel(img, rect(-10, 88, W + 20, 9), '#556b80', '#34496a', '#7f9aac', sd=3)
    for i in range(9):
        x = (i * 74 - d * .4) % 666 - 60
        fill(img, rect(x, 97, 3, 80), '#17121f')
    rng = random.Random(8)
    for i in range(16):
        x = (i * 53 - d * .4) % 848 - 50
        y = 112 + rng.randrange(44)
        col = ('#dd4a4a', '#2f78b0', '#f7c62f', '#58771e', '#8a4a7c')[i % 5]
        um = ellipse(x, y, 11, 7) & (L.yy < y + 1)
        cel(img, um, col, mix(col, '#0a0814', .4), mix(col, '#ffffff', .4), sd=2)
        fill(img, rect(x, y, 1, 7), '#c9c5bd')
    bg.boards(img, 168, 16, d * .6)
    bg.pitch(img, 184, dx=d, colors=('#2c6a44', '#245c3c'), tufts=True)
    # puddle reflections
    for i in range(3):
        x = (i * 190 - d) % 570 - 50
        L.blend(img, ellipse(x, 250 + i * 6, 34, 5), '#7f9aac', .45)
    _runner(img, 2, T, L.lerp(112, 166, t / 1.5))
    _ball(img, 2, T, t)
    bg.splashes(img, T, 186, 60)
    bg.rain(img, T, 300)
    if .62 < t < .7 or .74 < t < .78:       # lightning
        L.add(img, rect(0, 0, W, H), '#c8d8ff', .45)
    bg.vignette(img, 1.0)
    _flash(img, t, '#c8e0ff')
    return img


# ------------------------------------------------------------------ 8. hot afternoon, packed stands
def era3(t, f):
    T = 13.5 + t
    d = T * 190
    img = L.canvas()
    bg.sky(img, bg.HOT, 0, 120)
    bg.sun(img, 396, 42, 24)
    bg.ridge(img, 88, 12, '#b09a8a', 18, dx=d * .08, light='#d8b890')
    bg.stands(img, 66, 13, ['#1a4ab0', '#3a78d8', '#ffd21f', '#fbf4d8', '#b02434', '#1a4ab0', '#ffd21f'], T,
              dx=d * .35, seed=5, excite=.4, flags=7, flag_colors=('#1a4ab0', '#ffd21f'), rate=9)
    cel(img, rect(-10, 170, W + 20, 4), '#e2cd9c', '#c4a874', None, sd=1)
    bg.boards(img, 174, 15, d * .6, colors=('#b85a36', '#f7c062', '#2c6a62', '#fbf4d8', '#1a4ab0'))
    bg.pitch(img, 189, dx=d, colors=('#6a9a38', '#5c8a30'))
    # heat shimmer: rows of the far picture wobble
    for y in range(118, 188):
        s = int(round(math.sin(y * .55 + T * 16) * 1.35))
        if s:
            img[y] = __import__('numpy').roll(img[y], s, axis=0)
    rng = random.Random(3)
    for i in range(40):
        x = (rng.random() * W - d * .2) % W
        y = (rng.random() * H - T * 22) % H
        fill(img, rect(x, y, 2, 2), '#fff3c0')
    _runner(img, 3, T, L.lerp(104, 162, t / 1.5))
    _ball(img, 3, T, t)
    L.add(img, ellipse(396, 42, 150, 110), '#ff9a30', .1)
    L.add(img, ellipse(396, 42, 90, 70), '#ffb040', .1)
    _flash(img, t, '#ffe2a0')
    return img


# ------------------------------------------------------------------ 9. night arena, and the catch
def _flare(img, x, y, T, seed):
    rng = random.Random(seed)
    for i in range(34):
        age = (T * .9 + rng.random()) % 1.0
        px = x + math.sin(age * 7 + i) * 9 * age + (rng.random() - .5) * 20 * age
        py = y - age * 64
        L.dither(img, ellipse(px, py, 3 + age * 11), mix('#ff5a30', '#5c3c6a', age), .8 - age * .7)
    L.radial(img, x, y, 30, '#ff6030', .5, 4)
    fill(img, ellipse(x, y, 2.5), '#fff3c0')


def era4(t, f):
    T = 15.0 + t
    catch = .72
    held = t >= catch
    d = (15.0 + min(t, catch)) * 190
    img = L.canvas()
    bg.sky(img, bg.NIGHT, 0, 130)
    bg.stars(img, 40, T)
    for x in (40, 152, 330, 446):
        bg.floodlight(img, x, 30, 60, True, 1.2)
    bg.stands(img, 52, 15, ['#d9661c', '#f28c28', '#ebd999', '#d9661c', '#37576a', '#9c3d17'], T, dx=d * .3, seed=7,
              excite=.6, flags=8, rate=10, dim=('#1b2250', .18))
    for x, tx in ((40, 140), (152, 220), (330, 260), (446, 350)):
        bg.beam(img, x, 26, tx + math.sin(T * 2 + x) * 20, 260, 44, '#c8d0ff', .05)
    rng = random.Random(77)
    for i in range(26):     # camera flashes
        x, y, ph = rng.randrange(W), 58 + rng.randrange(106), rng.random()
        if (T * 2.3 + ph) % 1.0 < .06:
            L.lines(img, [(x - 3, y), (x + 3, y)], '#ffffff', 1)
            L.lines(img, [(x, y - 3), (x, y + 3)], '#ffffff', 1)
    _flare(img, (70 - d * .3) % 600 - 40, 150, T, 1)
    _flare(img, (400 - d * .3) % 600 - 40, 132, T, 2)
    bg.boards(img, 184, 13, d * .6, colors=('#0f2c74', '#7a1f4a', '#075a49', '#2c3070', '#7a3e00'))
    bg.pitch(img, 197, dx=d, colors=('#2f8a58', '#277a4e'))
    if not held:
        _runner(img, 4, T, L.lerp(110, 150, t))
        k = L.ease_in(L.prog(t, .4, catch))
        by = BY + math.sin(T * 5.2) * 5 * (1 - k)
        if k > 0:
            for s in (-1, 1):
                _catch_hand(img, s, k, BX, by)
        _ball(img, 4, T, t)
    else:
        age = t - catch
        squeeze = 1 + max(0, .16 - age) * 1.2
        L.blend(img, rect(0, 0, W, H), '#0a0814', min(.45, age * 3))
        for i in range(24):
            a = i * math.tau / 24
            r0 = 52 + (age * 150 if i % 2 else age * 90)
            L.lines(img, [(BX + math.cos(a) * r0, BY + math.sin(a) * r0),
                          (BX + math.cos(a) * (r0 + 22 * max(0, 1 - age * 4)), BY + math.sin(a) * (r0 + 22 * max(0, 1 - age * 4)))],
                    '#fff3c0', 2)
        Ch.ball(img, BX, BY, BR + max(0, .1 - age) * 50, ((15.0 + catch) * 1.3, (15.0 + catch) * 11), 'modern',
                squash=squeeze)
        for s in (-1, 1):
            _catch_hand(img, s, 1.0, BX, BY)
        if age < .2:
            img = L.offset(img, round(math.sin(age * 90) * 4 * (1 - age * 5)), round(math.cos(age * 70) * 3 * (1 - age * 5)))
        if age < .07:
            L.radial(img, BX, BY, 120, '#fff8e8', .6, 4)
    bg.vignette(img, .8)
    _flash(img, t, '#ffb060')
    return img


def _catch_hand(img, s, k, bx, by):
    """A hand coming from below to clasp the ball; s = -1 left, 1 right. The right one wears the ribbon."""
    wx = L.lerp(bx + s * 190, bx + s * 55, k)
    wy = L.lerp(by + 240, by + 47, k)
    ang = -math.pi / 2 - s * .62
    Ch.hand(img, (wx, wy), ang, 25, 2, up=(1, 1, 1, 1), thumb=True, mirror=s < 0, sleeve=Ch.COACH['shirt'],
            arm_len=7.5, ribbon=s > 0, t=k * 3, spread=.6)
