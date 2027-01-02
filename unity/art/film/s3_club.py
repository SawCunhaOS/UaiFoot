"""Shots 10 to 14: the manager's week - clipboard, dressing room, a deal, the fans, training."""
import importlib.util
import math
import random
from functools import lru_cache

from PIL import Image

import bg
import chars as Ch
import lib as L
from lib import C, OUT, capsule, cel, chain, ellipse, fill, mix, poly, rect

W, H = L.W, L.H


def _wood(img, dx=0):
    L.gradient(img, 0, H, ['#a9683a', '#955a32', '#8a5030', '#7a4429'])
    for i in range(9):
        y = i * 34 - 8
        fill(img, rect(0, y, W, 2), '#4f2c1e')
        fill(img, rect(0, y + 2, W, 1), '#c9854c')
    rng = random.Random(3)
    for i in range(200):
        x, y = (rng.random() * 620 - dx) % 560 - 40, rng.random() * H
        fill(img, rect(x, y, 6 + rng.randrange(26), 1), '#6f4024' if i % 2 else '#b8754a')


def _progress_path(img, pts, k, color, width=3, dashed=False, head=False):
    """Draw the first fraction k of a polyline; returns the pen position."""
    segs = list(zip(pts, pts[1:]))
    lens = [math.dist(a, b) for a, b in segs]
    left = k * sum(lens)
    end = pts[0]
    done = 0.0
    for (a, b), ln in zip(segs, lens):
        if left <= 0:
            break
        u = min(1.0, left / ln)
        end = L.lerp2(a, b, u)
        if dashed:
            n = int(ln // 9) + 1
            for i in range(n):
                s0, s1 = i * 9 / ln, min((i * 9 + 5) / ln, u)
                if s1 > s0:
                    L.lines(img, [L.lerp2(a, b, s0), L.lerp2(a, b, s1)], color, width)
        else:
            L.lines(img, [a, end], color, width)
        left -= ln
        done += ln
    if head and k >= 1:
        a, b = segs[-1]
        ang = math.atan2(b[1] - a[1], b[0] - a[0])
        fill(img, poly([(b[0] + math.cos(ang) * 8, b[1] + math.sin(ang) * 8),
                        (b[0] + math.cos(ang + 2.4) * 9, b[1] + math.sin(ang + 2.4) * 9),
                        (b[0] + math.cos(ang - 2.4) * 9, b[1] + math.sin(ang - 2.4) * 9)]), color)
    return end


# ------------------------------------------------------------------ 10. clipboard
def board(t, f):
    img = L.canvas()
    pan = round(L.smooth(L.prog(t, 0, 2.0)) * 14)
    _wood(img, pan)

    def X(x):
        return x - pan + 8

    # shadow, board, paper, clip
    L.blend(img, rect(X(104), 20, 250, 270), '#2a1008', .45)
    cel(img, rect(X(96), 10, 250, 280), '#5c3424', '#3a1d14', '#8a5030', sd=6, ld=3, ow=2)
    paper = rect(X(108), 30, 226, 250)
    cel(img, paper, '#fbf4d8', '#d8cc9c', None, sd=4)
    for i in range(12):
        fill(img, rect(X(108), 44 + i * 20, 226, 1), '#e4dcbc')
    cel(img, rect(X(186), 2, 70, 34), '#b8ccd6', '#7f9aac', '#eef4f6', sd=5, ld=2, ow=2)
    cel(img, rect(X(198), 12, 46, 10), '#7f9aac', '#556b80', None, sd=2)
    ink = '#324b59'
    # pitch drawing
    for p in ([(X(122), 52), (X(320), 52), (X(320), 258), (X(122), 258), (X(122), 52)],
              [(X(122), 155), (X(320), 155)], [(X(176), 52), (X(176), 94), (X(266), 94), (X(266), 52)],
              [(X(176), 258), (X(176), 216), (X(266), 216), (X(266), 258)]):
        L.lines(img, p, '#a8a68c', 2)
    fill(img, ellipse(X(221), 155, 30) & ~ellipse(X(221), 155, 28), '#a8a68c')
    # our players (O) already placed, theirs (X) drawn one by one
    for x, y in ((158, 226), (221, 236), (284, 222), (150, 176), (198, 188), (250, 182), (292, 168), (170, 120), (272, 122)):
        ring = ellipse(X(x), y, 8) & ~ellipse(X(x), y, 5)
        fill(img, ring, '#d9661c')
    for i, (x, y) in enumerate(((196, 84), (246, 80), (220, 132), (150, 96), (294, 92))):
        k = L.prog(t, .05 + i * .11, .17 + i * .11)
        if k > 0:
            _progress_path(img, [(X(x - 6), y - 6), (X(x + 6), y + 6)], min(1, k * 2), ink, 3)
        if k > .5:
            _progress_path(img, [(X(x + 6), y - 6), (X(x - 6), y + 6)], min(1, k * 2 - 1), ink, 3)
    paths = [
        ([(X(198), 178), (X(194), 158), (X(206), 132), (X(196), 112)], .6, 1.0, False),
        ([(X(202), 108), (X(232), 104), (X(264), 112)], 1.0, 1.25, True),
        ([(X(292), 158), (X(300), 124), (X(282), 90), (X(248), 66)], 1.25, 1.6, False),
        ([(X(266), 116), (X(240), 90), (X(226), 62)], 1.6, 1.82, True),
    ]
    pen = (X(318), 300)
    for pts, a, b, dashed in paths:
        k = L.prog(t, a, b)
        if k > 0:
            pen = _progress_path(img, pts, k, '#b85e00', 3, dashed, head=True)
    if t < .6:
        i = min(4, int(max(0, t - .05) / .11))
        x, y = ((196, 84), (246, 80), (220, 132), (150, 96), (294, 92))[i]
        pen = (X(x) + math.sin(t * 60) * 5, y + math.cos(t * 47) * 5)
    elif t > 1.84:
        k = L.smooth(L.prog(t, 1.84, 2.0))
        pen = (L.lerp(X(226), X(330), k), L.lerp(62, 190, k))
        # the goal is circled: the plan
    if t > 1.7:
        k = L.prog(t, 1.7, 1.95)
        pts = [(X(221) + math.cos(a) * 30, 55 + math.sin(a) * 13) for a in [i * math.tau / 24 for i in range(int(25 * k) + 1)]]
        if len(pts) > 1:
            L.lines(img, pts, '#8e0f24', 3)
    # objects on the table
    cel(img, ellipse(X(52), 74, 36), '#fbf4d8', '#b4b2c2', None, sd=7)
    cel(img, ellipse(X(52), 74, 28), '#4f2c1e', '#3a1d14', '#8a5030', sd=4)
    fill(img, ellipse(X(42), 64, 6, 4), '#c9854c')
    for i in range(3):
        for j in range(12):
            L.dither(img, rect(X(38 + i * 12) + math.sin(j * .6 - t * 5 + i) * 4, 54 - j * 4, 3, 3), '#fff8e8', .6 - j * .045)
    cel(img, capsule((X(420), 60), (X(446), 66), 13, 10) | rect(X(404), 44, 26, 18), '#c9c5bd', '#85828e', '#eef4f6',
        sd=5, ld=2, ow=2)
    cel(img, ellipse(X(424), 62, 6), '#34313f', None, None)
    L.lines(img, [(X(448), 66), (X(462), 90), (X(440), 112), (X(470), 140), (X(500), 130)], '#dd3333', 3)
    cel(img, ellipse(X(416), 196, 32), '#b8ccd6', '#7f9aac', '#eef4f6', sd=5, ld=2, ow=2)
    cel(img, ellipse(X(416), 196, 25), '#fbf4d8', None, None)
    for i in range(12):
        a = i * math.tau / 12
        L.lines(img, [(X(416) + math.cos(a) * 20, 196 + math.sin(a) * 20), (X(416) + math.cos(a) * 24, 196 + math.sin(a) * 24)], OUT, 1)
    a = -math.pi / 2 + int(t * 8) / 8 * 2.4
    L.lines(img, [(X(416), 196), (X(416) + math.cos(a) * 20, 196 + math.sin(a) * 20)], '#dd3333', 2)
    cel(img, rect(X(410), 158, 12, 7), '#b8ccd6', '#7f9aac', None, sd=2)
    # the hand with the pencil
    hx, hy = pen[0] + 52, pen[1] + 40
    L.blend(img, ellipse(pen[0] + 60, pen[1] + 60, 52, 26, .6), '#3a2010', .25)
    Ch.hand(img, (pen[0] + 78, pen[1] + 60), math.pi + .62, 30, 2, up=(0, 0, 0, 0), thumb=False, arm_len=7,
            sleeve=Ch.COACH['shirt'], ribbon=True, t=t)
    pencil = capsule((pen[0] + 7, pen[1] - 1), (pen[0] + 62, pen[1] - 10), 0) if False else None
    top = (pen[0] + 74, pen[1] - 6)
    cel(img, capsule((pen[0] + 11, pen[1] + 5), top, 5), '#f7c62f', '#c89010', '#fff0a0', sd=3, ld=2)
    cel(img, poly([(pen[0], pen[1]), (pen[0] + 14, pen[1] + 2), (pen[0] + 10, pen[1] + 11)]), '#f0c9a0', '#c9854c', None, sd=2)
    fill(img, poly([(pen[0], pen[1]), (pen[0] + 5, pen[1] + 1), (pen[0] + 3, pen[1] + 4)]), OUT)
    cel(img, capsule((top[0] - 7, top[1] + 1), top, 5), '#e8899a', '#b05468', None, sd=3)
    Ch.hand(img, (pen[0] + 66, pen[1] + 46), math.pi + .75, 27, 2, up=(1, 0, 0, 0), thumb=True, arm_len=.4, spread=0)
    bg.vignette(img, .5, '#2a0c06')
    return img


# ------------------------------------------------------------------ 11. dressing room
def _shirt(img, cx, top, ang, number, kit=Ch.HOME, s=1.0):
    ca, sa = math.cos(ang), math.sin(ang)

    def P(x, y):
        return (cx + (x * ca - y * sa) * s, top + (x * sa + y * ca) * s)

    L.lines(img, [P(0, -2), P(0, 8), P(-16, 16)], '#b8ccd6', 2)
    L.lines(img, [P(0, 8), P(16, 16)], '#b8ccd6', 2)
    body = poly([P(-14, 12), P(-7, 16), P(0, 18), P(7, 16), P(14, 12), P(37, 22), P(47, 47), P(32, 53), P(26, 40),
                 P(27, 96), P(-27, 96), P(-26, 40), P(-32, 53), P(-47, 47), P(-37, 22)])
    base = kit['shirt']
    cel(img, body, base[1], base[2], base[0], sd=7, ld=3, ow=2)
    for x in (-1, 1):
        L.lines(img, [P(x * 46, 46), P(x * 31, 52)], kit['trim'][1], 5)
        L.lines(img, [P(x * 13, 12), P(x * 24, 18)], kit['trim'][0], 3)
    L.lines(img, [P(-26, 91), P(26, 91)], kit['trim'][1], 3)
    L.lines(img, [P(-6, 30), P(-12, 70), P(-10, 92)], base[2], 2)
    m = L.grow(L.text_mask(number, 20, 'jersey10'), 3 if s >= 1 else 2)
    px, py = P(0, 56)
    full = L.place(m, px - m.shape[1] / 2, py - m.shape[0] / 2)
    img[L.dilate(full) & ~full] = C(base[2])
    fill(img, full, kit['trim'][0])


def lockers(t, f):
    img = L.canvas()
    pan = L.smooth(L.prog(t, 0, 1.5)) * 78
    # tiles
    fill(img, rect(0, 0, W, 200), '#b9d4cc')
    off = int(pan * .6)
    for x in range(-(off % 20), W, 20):
        fill(img, rect(x, 0, 1, 200), '#90b0ac')
    for y in range(8, 200, 20):
        fill(img, rect(0, y, W, 1), '#90b0ac')
        for x in range(-(off % 20), W, 20):
            fill(img, rect(x + 2, y + 2, 6, 1), '#e4f2ec')
    fill(img, rect(0, 148, W, 13), '#2c6a62')
    # window light
    L.add(img, poly([(330 - pan, 0), (420 - pan, 0), (300 - pan, 200), (170 - pan, 200)]), '#fff0b0', .2)
    # floor
    L.gradient(img, 226, H, ['#8a8690', '#65626f', '#4a4855'])
    for x in range(-200, 760, 60):
        L.lines(img, [(x - pan, 226), (x - pan * 1.4 + (x - 240) * .5, H)], '#4a4855', 1)
    # hook rail
    cel(img, rect(-10, 36, W + 20, 11), '#a9683a', '#6f4024', '#d8924e', sd=3, ld=2, ow=2)
    nums = ['1', '4', '5', '10', '8', '9', '11']
    for i, n in enumerate(nums):
        x = 46 + i * 104 - pan * 1.5
        cel(img, rect(x - 3, 38, 6, 12), '#556b80', '#34313f', None, sd=2)
        ang = math.sin(t * 2.2 + i) * .012
        y = 48
        if n == '10':
            hang = L.ease_out(L.prog(t, .15, .55))
            if t < .55:
                x += (1 - hang) * 90
                y += (1 - hang) * 70
                ang = -(1 - hang) * .35
            else:
                ang = math.sin((t - .55) * 11) * .16 * math.exp(-(t - .55) * 2.2)
        if -60 < x < W + 60:
            L.blend(img, rect(x - 30, y + 24, 70, 84), '#1c3c40', .25)
            _shirt(img, x, y, ang, n)
        if n == '10' and t < .78:
            ret = L.ease_in(L.prog(t, .56, .78))
            Ch.hand(img, (x + 16 + ret * 120, y + 46 + ret * 120), -math.pi * .76, 24, 2, up=(0, 0, 0, 0), fist=True,
                    sleeve=Ch.COACH['shirt'], arm_len=9, ribbon=True, t=t)
    # bench with boots under it, towel, ball
    for x in range(-40, 700, 150):
        cel(img, rect(x - pan * 1.7, 198, 9, 44), '#556b80', '#34313f', '#7f9aac', sd=2)
    cel(img, rect(-10, 188, W + 20, 13), '#c9854c', '#8a5030', '#e8a868', sd=4, ld=2, ow=2)
    fill(img, rect(0, 194, W, 1), '#8a5030')
    for i in range(6):
        x = 30 + i * 108 - pan * 1.8
        Ch.boot(img, x, 230, 20, 0, 1, ow=2)
        Ch.boot(img, x + 30, 236, 20, -.05, 1, ow=2)
    tw = poly([(330 - pan * 1.7, 186), (378 - pan * 1.7, 186), (382 - pan * 1.7, 226), (360 - pan * 1.7, 220), (328 - pan * 1.7, 229)])
    cel(img, tw, '#fbf4d8', '#b4b2c2', None, sd=5)
    fill(img, rect(330 - pan * 1.7, 212, 50, 5) & tw, '#d9661c')
    Ch.ball(img, 452 - pan * 1.8, 236, 18, (.4, .8), 'modern')
    bg.vignette(img, .45, '#06181c')
    return img


# ------------------------------------------------------------------ 12. the deal
def deal(t, f):
    T = t
    img = L.canvas()
    _wood(img)
    L.blend(img, rect(0, 0, W, H), '#1a0a14', .25)
    contract = poly([(128, 150), (356, 140), (374, 280), (112, 284)])
    L.blend(img, L.shift(contract, 7, 7), '#1a0804', .45)
    cel(img, contract, '#fbf4d8', '#d8cc9c', None, sd=5, ow=2)
    for i in range(6):
        y = 168 + i * 13
        L.lines(img, [(146, y), (146 + (196 - (i * 37) % 70), y - 8)], '#a8a68c', 2)
    L.lines(img, [(150, 252), (250, 248)], '#324b59', 1)
    sig = [(156, 250), (166, 234), (170, 250), (180, 238), (186, 249), (198, 240), (206, 250), (222, 238), (244, 244)]
    _progress_path(img, sig, L.prog(T, .45, .95), '#1a5189', 2)
    fill(img, ellipse(322, 240, 22) & ~ellipse(322, 240, 19), '#8e0f24')
    fill(img, ellipse(322, 240, 12) & ~ellipse(322, 240, 10), '#8e0f24')
    cel(img, capsule((396, 234), (456, 176), 5), '#1a5189', '#0f2c54', '#4f8ad0', sd=3)
    # the hands meet on the beat and pump twice
    k = L.ease_out(L.prog(T, 0, .25))
    pump = math.sin((T - .25) * math.tau * 2.6) * 9 * max(0, 1 - (T - .25) * 1.2) if T > .25 else 0
    gap = (1 - k) * 190
    dy = pump
    sk_l, sk_r = L.SKIN[2], L.SKIN[0]
    cx, cy = 240, 100 + dy

    def arm(x0, y0, x1, y1, sleeve, sk, cuff=None):
        cel(img, capsule((x0, y0), (x1, y1), 42, 24), sk[1], sk[2], sk[0], sd=10, ld=4, ow=2)
        mid = L.lerp2((x0, y0), (x1, y1), .58)
        cel(img, capsule((x0, y0), mid, 52, 36), sleeve[1], sleeve[2], sleeve[0], sd=12, ld=4, ow=2)
        if cuff:
            q = L.lerp2((x0, y0), (x1, y1), .66)
            cel(img, capsule(mid, q, 31, 28), cuff, mix(cuff, '#201830', .3), None, sd=7, ow=2)

    lx, rx = cx - gap, cx + gap
    arm(lx - 280, cy - 20, lx - 58, cy + 2, Ch.COACH['shirt'], sk_l)
    arm(rx + 280, cy - 34, rx + 58, cy - 4, ('#5a5668', '#34313f', '#1d1a28'), sk_r, '#fbf4d8')
    # fingers of the left hand wrap behind, showing past the right hand
    for i in range(3):
        y = cy - 24 + i * 15
        cel(img, capsule((rx + 6, y - 2), (rx + 50, y + 4), 8, 7), sk_l[2], sk_l[3], None, sd=3, ow=2)
    # right palm
    cel(img, poly([(rx + 66, cy - 30), (rx + 22, cy - 34), (rx - 22, cy - 8), (rx - 24, cy + 24), (rx + 8, cy + 36),
                   (rx + 66, cy + 18)]), sk_r[1], sk_r[2], sk_r[0], sd=8, ld=3, ow=2)
    # left palm over it
    cel(img, poly([(lx - 66, cy - 24), (lx - 20, cy - 30), (lx + 16, cy - 14), (lx + 22, cy + 16), (lx - 8, cy + 34),
                   (lx - 66, cy + 24)]), sk_l[1], sk_l[2], sk_l[0], sd=8, ld=3, ow=2)
    # fingers of the right hand curl under the left one
    for i in range(4):
        x = lx - 44 + i * 16
        cel(img, chain([(x + 20, cy + 40 - i), (x + 2, cy + 36), (x - 4, cy + 18 + i)], [8.5, 8, 7]), sk_r[1], sk_r[2],
            sk_r[0], sd=4, ld=2, ow=2)
    # thumbs crossing on top
    cel(img, chain([(rx + 26, cy - 30), (cx - 4, cy - 40), (lx - 30, cy - 22)], [13, 10, 8]), sk_r[1], sk_r[2], sk_r[0],
        sd=5, ld=2, ow=2)
    cel(img, chain([(lx - 38, cy - 24), (lx - 8, cy - 30), (rx + 20, cy - 12)], [14, 10, 8]), sk_l[1], sk_l[2], sk_l[0],
        sd=5, ld=2, ow=2)
    Ch.fita(img, (lx - 70, cy + 1), (lx - 130, cy - 6), 27, T)
    if .25 <= T < .45:
        a_ = (T - .25) * 5
        for i in range(12):
            a = i * math.tau / 12 + .26
            r0, r1 = 88 + a_ * 40, 112 + a_ * 44
            L.lines(img, [(cx + math.cos(a) * r0, cy + math.sin(a) * r0 * .65),
                          (cx + math.cos(a) * r1, cy + math.sin(a) * r1 * .65)], '#fff3c0', 3)
    if .25 <= T < .45:
        img = L.offset(img, 0, round(math.sin((T - .25) * 80) * 4 * (1 - (T - .25) * 5)))
    bg.vignette(img, .6, '#1a0610')
    return img


# ------------------------------------------------------------------ 13. fans counting on their fingers
FANS = [
    dict(x=88, look=dict(skin=0, hair='gray', style='short', kit=Ch.HOME), at=0.0, up=(1, 0, 0, 0)),
    dict(x=240, look=dict(skin=3, hair='black', style='curly', kit=dict(Ch.HOME, shirt=('#fbf4d8', '#ebd999', '#c3aa55'),
                                                                        trim=('#f28c28', '#d9661c', '#9c3d17'))),
         at=0.5, up=(1, 1, 0, 0)),
    dict(x=392, look=dict(skin=1, hair='red', style='long', kit=Ch.HOME), at=1.0, up=(1, 1, 1, 0)),
]


def count(t, f):
    img = L.canvas()
    bg.sky(img, ['#5a8ed0', '#8ac0e4', '#c8dcd8'], 0, 70)
    bg.stands(img, 20, 13, ['#d9661c', '#f28c28', '#ebd999', '#37576a', '#9c3d17', '#fbf4d8'], t, seed=9, size=1.9,
              excite=.1, dim=('#141a38', .55), rate=5)
    L.radial(img, 240, 170, 260, '#ffc070', .16, 5, ry=150)
    for i, fan in enumerate(FANS):
        a = t - fan['at']
        up = a >= 0
        pop = L.back_out(L.prog(a, 0, .22)) if up else 0
        hop = -round(6 * max(0, math.sin(L.prog(a, 0, .22) * math.pi)))
        happy = t > 1.28
        if happy:
            hop = -round(abs(math.sin((t - 1.28) * 9 + i)) * 7)
        x = fan['x']
        s = 38
        J = Ch.pose((x, 310 + hop), s, hip=(0, -1.2), neck=(0, -3.5), head=(0.0, -4.55), sh_n=(-.95, -3.2),
                    el_n=(-1.45, -2.0), ha_n=(-.9, -1.2), sh_f=(.95, -3.2), el_f=(1.45, -2.0), ha_f=(.9, -1.2),
                    kn_n=(-.4, -.4), ft_n=(-.4, .6), kn_f=(.4, -.4), ft_f=(.4, .6))
        if up:
            J['el_n'] = (x - 1.6 * s, 310 + hop - 2.1 * s)
            J['ha_n'] = (x - 1.25 * s, 310 + hop - L.lerp(1.4, 3.2, pop) * s)
        expr = 'shout' if happy else ('smile' if up else 'calm')
        Ch.body(img, J, s, fan['look'], 'front', expr, gaze=(-.6 if up else 0, 0), t=t)
        if up and pop > .3:
            hx, hy = J['ha_n']
            Ch.hand(img, (hx, hy - 4), -math.pi / 2 - .06, 30, fan['look']['skin'], up=fan['up'], thumb=False,
                    arm_len=.5, spread=1.6)
            if 0 <= a < .3:
                for j in range(7):
                    ang = math.pi + j * math.pi / 6
                    L.lines(img, [(hx + math.cos(ang) * 50, hy - 46 + math.sin(ang) * 50),
                                  (hx + math.cos(ang) * 64, hy - 46 + math.sin(ang) * 64)], '#fff3c0', 2)
    bg.vignette(img, .4)
    return img


# ------------------------------------------------------------------ 14. training, with the game's own sprites
@lru_cache(maxsize=None)
def _art_preview():
    spec = importlib.util.spec_from_file_location('art_preview', L.ART / 'preview.py')
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


@lru_cache(maxsize=None)
def sprite_sheet(shirt, shorts, socks, skin=1, hair=0, trim='#ebd999'):
    pv = _art_preview()
    sh = pv.Sheet()
    sh.img = pv.recolor(sh.img, {'camisa': shirt, 'calcao': shorts, 'meiao': socks}, skin, hair, trim)
    return sh


def sprite(img, sheet, name, direction, i, x, y, scale=2, left=False, shadow=True):
    """Blit a game sprite with its feet at (x, y)."""
    if shadow:
        L.blend(img, ellipse(x, y, 9 * scale, 3 * scale), '#0a1c10', .38)
    fr = sheet.frame(name, direction, i, left)
    L.blit(img, fr, x - 16 * scale, y - 29 * scale, scale)


def training(t, f):
    img = L.canvas()
    d = L.smooth(L.prog(t, 0, 2.0)) * 60

    def X(x):
        return x - d

    stripe = (((L.xx + int(d)) // 48) % 2)
    img[stripe == 0] = C('#46963f')
    img[stripe == 1] = C('#3e8a3c')
    rng = random.Random(4)
    for i in range(900):
        x, y = (rng.random() * 600 - d) % 540 - 30, rng.random() * H
        fill(img, rect(x, y, 1, 2), '#377d37' if i % 2 else '#53a446')
    fill(img, rect(0, 52, W, 2), '#dfead2')
    fill(img, ellipse(X(270), 160, 74, 58) & ~ellipse(X(270), 160, 72, 56), '#dfead2')
    fill(img, rect(X(270), 52, 2, H), '#dfead2')
    # fence and grass on top
    fill(img, rect(0, 0, W, 38), '#2d6a38')
    for x in range(-int(d) % 24 - 24, W, 24):
        cel(img, rect(x, 12, 4, 30), '#a9683a', '#6f4024', None, sd=1)
    for y in (18, 30):
        cel(img, rect(-4, y, W + 8, 3), '#c9854c', '#8a5030', None, sd=1)
    mine = [sprite_sheet('#d9661c', '#1b3644', '#d9661c', sk, hr) for sk, hr in ((1, 0), (2, 2), (0, 3), (3, 0), (1, 1))]
    bib = sprite_sheet('#ffd21f', '#1b3644', '#ffd21f', 2, 0)
    # cones slalom with a dribbler
    for i in range(6):
        x = X(70 + i * 40)
        cel(img, poly([(x - 7, 118), (x, 100), (x + 7, 118)]) | rect(x - 10, 117, 21, 4), '#f28c28', '#b85e00', '#ffd070', sd=2)
        fill(img, rect(x - 4, 108, 8, 3), '#fbf4d8')
    rx = X(44 + t * 112)
    ry = 120 + math.sin((t * 112 - 26) / 40 * math.pi) * 22
    anim = int(L.on(f, 2) / 30 * 12)
    sprite(img, mine[0], 'run', 'side', anim, rx, ry + 2, 2)
    Ch.ball(img, rx + 24, ry - 5 + abs(math.sin(t * 13)) * -3, 6, (0, t * 16), 'modern')
    # rondo: three passers and a chaser
    pts = [(X(318), 130), (X(440), 168), (X(330), 226)]
    period = .5
    seg = int(t / period)
    k = (t % period) / period
    a, b = pts[seg % 3], pts[(seg + 1) % 3]
    bx, by = L.lerp(a[0], b[0], L.ease_out(k)), L.lerp(a[1], b[1], L.ease_out(k))
    for j, (px, py) in enumerate(pts):
        kicking = j == seg % 3 and k < .4
        left = px > X(370)
        if kicking:
            sprite(img, mine[1 + j], 'kick', 'side', min(3, int(k / .1)), px + (14 if left else -14), py + 8, 2, left)
        else:
            sprite(img, mine[1 + j], 'idle', 'side', int(t * 4 + j), px + (16 if left else -16), py + 8, 2, left)
    cx = X(362) + math.sin(t * 3.4) * 20
    cy = 186 + math.cos(t * 2.7) * 12
    sprite(img, bib, 'run', 'side', anim + 2, cx, cy, 2, math.cos(t * 3.4) < 0)
    Ch.ball(img, bx, by + 4 - math.sin(k * math.pi) * 9, 6, (t * 9, t * 14), 'modern')
    # keeper practice at the bottom left
    keeper = sprite_sheet('#86ad2c', '#26262e', '#86ad2c', 1, 1, '#26262e')
    bg.goal_posts(img, X(20), 262, 62, 40, skew=4, depth=-14)
    dive = min(4, max(0, int((t - .7) / .09)))
    sprite(img, keeper, 'gk_dive' if t > .7 else 'gk_idle', 'side', dive if t > .7 else int(t * 6), X(70) + dive * 9,
           258 - (10 if 0 < dive < 4 else 0), 2)
    sprite(img, mine[4], 'kick' if .55 < t < .95 else 'idle', 'side', int((t - .55) / .1) if .55 < t < .95 else int(t * 3),
           X(206), 252, 2, True)
    if t > .65:
        k = L.prog(t, .65, 1.15)
        Ch.ball(img, L.lerp(X(178), X(34), k), L.lerp(244, 222, k) - math.sin(k * math.pi) * 20, 6, (0, t * 18), 'modern')
    # the coach in the foreground, back turned, whistle cord and clipboard
    J = Ch.pose((X(474), 330), 25, hip=(0, -2.9), neck=(0, -5.0), head=(0, -5.9), sh_n=(-.95, -4.7), el_n=(-1.8, -3.7),
                ha_n=(-.75, -3.35), sh_f=(.95, -4.7), el_f=(1.5, -3.6), ha_f=(1.4, -2.5), kn_n=(-.55, -1.55),
                ft_n=(-.65, -.35), kn_f=(.55, -1.55), ft_f=(.65, -.35))
    Ch.body(img, J, 25, Ch.COACH_LOOK, 'back', t=t)
    return img
