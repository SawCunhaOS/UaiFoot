"""Vinheta: a player of the game juggles, kicks the ball at the screen and it becomes SawCunhaOS."""
import math
import random
from functools import lru_cache

import numpy as np

import bg
import chars as Ch
import lib as L
import player as PL            # art/player.py: the game's own sprite rig
from s3_club import _art_preview
from s6_finale import _star
from lib import C, OUT, ellipse, fill, mix, poly, rect

W, H = L.W, L.H
SCALE = 4
FEET = (240, 214)
KIT = {'camisa': '#d9661c', 'calcao': '#1b3644', 'meiao': '#d9661c'}
P = PL.P


def _img(frame):
    return np.array(_art_preview().recolor(frame.image(), KIT, 1, 0, '#ebd999'))


@lru_cache(maxsize=None)
def poses():
    """New juggling frames made with the same rig as the game's sprites."""
    stand_f = (P(13, 22), P(12, 25), 'flat')
    arms = dict(an=(P(10, 16), P(8, 18)), af=(P(20, 16), P(23, 17)))
    f = dict(
        ready=PL.side(ln=(P(16, 22), P(16, 25), 'flat'), lf=stand_f, **arms),
        foot=PL.side(neck=(15, 13), ln=(P(19, 22), P(23, 23), 'kick'), lf=stand_f, **arms),
        knee=PL.side(neck=(14, 13), ln=(P(21, 19), P(19, 23), 'down'), lf=stand_f,
                     an=(P(8, 15), P(6, 14)), af=(P(20, 15), P(23, 14))),
        head=PL.side(neck=(15, 12), head=(-1, 0), ln=(P(16, 22), P(16, 25), 'flat'), lf=stand_f,
                     an=(P(9, 15), P(7, 16)), af=(P(21, 15), P(24, 14))),
        dip=PL.side(neck=(15, 15), hip=(14, 21), ln=(P(18, 23), P(16, 25), 'flat'), lf=(P(15, 23), P(11, 25), 'flat'),
                    **dict(an=(P(10, 18), P(9, 20)), af=(P(19, 18), P(22, 19)))),
    )
    out = {k: _img(v) for k, v in f.items()}
    for i, v in enumerate(PL.kick_upright('down')):
        out[f'kick{i}'] = _img(v)
    for i, v in enumerate(PL.celebrate()):
        out[f'cel{i}'] = _img(v)
    return out


def _spot(img, k, t):
    """A cone of light and its pool on the floor."""
    cone = poly([(214, -10), (266, -10), (336, FEET[1] + 2), (144, FEET[1] + 2)])
    L.add(img, cone, '#6a7cb0', .17 * k)
    for rx, ry, a in ((112, 16, .14), (84, 12, .14), (56, 8, .14)):
        L.add(img, ellipse(FEET[0], FEET[1], rx, ry), '#c8b878', a * k)
    rng = random.Random(6)
    for i in range(40):
        x = 160 + rng.random() * 160 + math.sin(t * 2 + i) * 4
        y = (rng.random() * 210 - t * (6 + i % 5 * 3)) % 210
        if cone[int(y), int(min(W - 1, max(0, x)))]:
            L.dot(img, x, y, '#d8d4c8' if i % 3 else '#fff3c0')


# ball positions in sprite cells for each touch
def _cell(x, y):
    return (FEET[0] + (x - 16) * SCALE, FEET[1] + (y - 29) * SCALE)


TOUCHES = [(.40, _cell(25.5, 22), 'foot'), (.90, _cell(23.5, 17), 'knee'), (1.40, _cell(17.5, 0.5), 'head')]
KICK = 2.0
FRONT_BALL = _cell(19, 26)


def _juggle_ball(t):
    def arc(a, b, k, h):
        return (L.lerp(a[0], b[0], k), L.lerp(a[1], b[1], k) - 4 * k * (1 - k) * h)

    if t < TOUCHES[0][0]:
        k = L.prog(t, 0.0, TOUCHES[0][0])
        return (TOUCHES[0][1][0] + 6 * (1 - k), L.lerp(-20, TOUCHES[0][1][1], k * k))
    for (t0, a, _), (t1, b, _) in zip(TOUCHES, TOUCHES[1:]):
        if t < t1:
            return arc(a, b, L.prog(t, t0, t1), 40)
    return arc(TOUCHES[-1][1], FRONT_BALL, L.prog(t, TOUCHES[-1][0], KICK), 70)


@lru_cache(maxsize=None)
def lettering():
    """Mask of SawCunhaOS and the split between the name and the OS."""
    name = L.text_mask('SawCunha', 80, 'jersey10', spacing=2)
    full = L.text_mask('SawCunhaOS', 80, 'jersey10', spacing=2)
    x, y = (W - full.shape[1]) // 2, 96
    return full, x, y, x + name.shape[1] + 1


def _draw_lettering(img, shine=None):
    mask, x, y, split = lettering()
    m = L.place(mask, x, y)
    side = L.empty()
    for d in range(1, 5):
        side |= L.shift(m, d, d)
    body = m | side
    img[L.dilate(body, 3) & ~body] = C('#08222f')
    img[L.dilate(body, 1) & ~body] = C('#324b59')
    os_ = L.xx >= split
    fill(img, side & ~m & ~os_, '#7f6a34')
    fill(img, side & ~m & os_, '#7a3e00')
    fill(img, m & ~os_, '#ebd999')
    fill(img, m & os_, '#d9661c')
    low = m & (L.yy > y + mask.shape[0] * .62)
    L.dither(img, low & ~os_, '#c3aa55', .6)
    L.dither(img, low & os_, '#b85e00', .6)
    fill(img, m & ~L.shift(m, 0, 2) & ~os_, '#fbf4d8')
    fill(img, m & ~L.shift(m, 0, 2) & os_, '#f2a04c')
    if shine is not None:
        d = L.xx + (L.yy - y) * .7 - shine
        fill(img, m & (((d >= 0) & (d < 9)) | ((d >= 13) & (d < 16))), '#ffffff')


@lru_cache(maxsize=None)
def particles():
    mask, x, y, split = lettering()
    ys, xs = np.nonzero(mask[::3, ::3])
    rng = random.Random(21)
    out = []
    for py, px in zip(ys, xs):
        tx, ty = x + px * 3, y + py * 3
        a = rng.random() * math.tau
        r = math.sqrt(rng.random()) * 150
        sx, sy = 240 + math.cos(a) * r, 135 + math.sin(a) * r * .8
        bx, by = 240 + math.cos(a) * (r + 120), 135 + math.sin(a) * (r + 120) * .75
        colour = rng.choice(['#fbf7ee', '#fbf7ee', '#ebd999', '#34313f'])
        out.append((sx, sy, bx, by, tx, ty, colour, '#d9661c' if tx >= split else '#ebd999', rng.random()))
    return out


def sting(t, f):
    img = L.canvas()
    L.gradient(img, 0, H, ['#0c1f29', '#08222f', '#0c1f29'])
    poses_ = poses()
    if t < 2.42:
        k = L.smooth(L.prog(t, 0, .3))
        _spot(img, k, t)
        # which frame
        name = 'ready'
        for at, _, pose in TOUCHES:
            if -.07 <= t - at < .14:
                name = pose
            elif .14 <= t - at < .24:
                name = 'dip'
        if 1.7 <= t:
            name = 'kick0' if t < KICK - .1 else 'kick1' if t < KICK else 'kick2' if t < KICK + .12 else 'kick3'
        L.blend(img, ellipse(FEET[0], FEET[1], 30, 6), '#04101a', .5)
        if t > .06:
            L.blit(img, poses_[name], FEET[0] - 16 * SCALE, FEET[1] - 29 * SCALE, SCALE, alpha=L.prog(t, .06, .3))
        if t < KICK:
            bx, by = _juggle_ball(t)
            Ch.ball(img, bx, by, 12, (t * 7, t * 9), 'classic')
            for at, pos, _ in TOUCHES:
                a = t - at
                if 0 <= a < .1:
                    for j in range(8):
                        ang = j * math.tau / 8
                        L.lines(img, [(pos[0] + math.cos(ang) * 15, pos[1] + math.sin(ang) * 15),
                                      (pos[0] + math.cos(ang) * 22, pos[1] + math.sin(ang) * 22)], '#ffd21f', 2)
        else:
            # straight at the camera
            k = L.ease_in(L.prog(t, KICK, 2.42))
            bx = L.lerp(FRONT_BALL[0], 240, L.ease_out(L.prog(t, KICK, 2.4)))
            by = L.lerp(FRONT_BALL[1], 135, L.ease_out(L.prog(t, KICK, 2.4)))
            r = L.lerp(12, 300, k)
            bg.speed_lines(img, t, int(10 + 30 * k), '#6a7c9a', focus=(bx, by))
            Ch.ball(img, bx, by, r, (t * 6, t * 8), 'classic', ow=1 + int(k * 4))
            if 0 <= t - KICK < .08:
                burst = []
                for i in range(20):
                    a = i * math.tau / 20
                    rr = 60 if i % 2 else 22
                    burst.append((FRONT_BALL[0] + math.cos(a) * rr, FRONT_BALL[1] + math.sin(a) * rr))
                fill(img, poly(burst), '#fff3c0')
                Ch.ball(img, bx, by, 14, (t * 6, t * 8), 'classic')
        return img
    # ---- after the impact
    a = t - 2.42
    bg_k = L.prog(a, 0, .5)
    for r, al in ((210, .05), (150, .06), (95, .07)):
        L.add(img, ellipse(240, 124, r, r * .42), '#5a6aa8', al * bg_k)
    gather = L.prog(a, .08, .72)
    if a < .72:
        for sx, sy, bx, by, tx, ty, c0, c1, ph in particles():
            burst = L.ease_out(L.prog(a, 0, .22))
            x = L.lerp(sx, bx, burst * .6)
            y = L.lerp(sy, by, burst * .6)
            g = L.smooth(L.clamp((gather - ph * .25) / .75))
            swirl = math.sin(g * math.pi) * 34
            x = L.lerp(x, tx, g) + math.cos(ph * math.tau + g * 5) * swirl
            y = L.lerp(y, ty, g) + math.sin(ph * math.tau + g * 5) * swirl * .6
            size = 3 if g > .75 else 3 + int((1 - g) * 4 * ph)
            fill(img, rect(x, y, size, size), c1 if g > .7 else c0)
    else:
        shine = None
        if .95 < a < 1.5:
            shine = L.lerp(40, 470, (a - .95) / .55)
        _draw_lettering(img, shine)
        mask, x, y, split = lettering()
        # a little player runs in under the name and celebrates
        line_y = y + mask.shape[0] + 70
        k = L.ease_out(L.prog(a, .75, 1.15))
        fill(img, rect(240 - 120 * k, line_y, 240 * k, 2), '#58771e')
        if a > .9:
            order = (2, 3, 4, 5)
            fr = order[min(3, int((a - .9) * 9))] if a < 1.35 else (5, 3)[int(a * 5) % 2]
            hop = round(math.sin(L.prog(a, .9, 1.25) * math.pi) * 14)
            L.blit(img, poses_[f'cel{fr}'], 240 - 32, line_y - 58 - hop, 2)
        if a > .8:
            bx = L.lerp(500, x + mask.shape[1] + 22, L.ease_out(L.prog(a, .8, 1.3)))
            by = y + mask.shape[0] - 10 - abs(math.sin(L.prog(a, .8, 1.5) * math.pi * 2.5)) * 30 * (1 - L.prog(a, .8, 1.5))
            Ch.ball(img, bx, by, 10, (0, -L.prog(a, .8, 1.5) * 9), 'classic')
        for i, (sx, sy, born) in enumerate(((x + 6, y - 4, .8), (x + mask.shape[1] - 12, y + 6, 1.15),
                                            (x + mask.shape[1] * .45, y + mask.shape[0] + 6, 1.45))):
            g = a - born
            if 0 <= g < .34:
                _star(img, sx, sy, 2 + math.sin(g / .34 * math.pi) * 7, 1.0, '#fff3a8')
    if a < .3:
        L.blend(img, rect(0, 0, W, H), '#fbf7ee', (1 - a / .3))
    if a < .25:
        img = L.offset(img, round(math.sin(a * 90) * 7 * (1 - a * 4)), round(math.cos(a * 77) * 5 * (1 - a * 4)))
    return img
