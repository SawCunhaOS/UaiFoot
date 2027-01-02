"""Shots 24 to 26: the celebration, the raised fist and the logo over the title scene."""
import math
import random
from functools import lru_cache

import numpy as np
from PIL import Image

import bg
import chars as Ch
import lib as L
import s1_town
from s3_club import sprite, sprite_sheet
from lib import C, OUT, capsule, cel, chain, ellipse, fill, mix, poly, rect

W, H = L.W, L.H
RES = L.UNITY / 'Assets/UaiFoot/Resources'

# where the title screen must place Resources/UI16/logo.png (200x56, scale 2), in 480x270 art pixels
LOGO_S = 2
LOGO_X, LOGO_Y = 40, 14
CROWD_Y, PITCH_Y, GRASS_Y = 112, 168, 238
BALL_IN_LOGO = (151.5, 30.5, 15.5)    # centre and radius of the ball that is the second o (art/ui/logo.py)


def png(path):
    return np.array(Image.open(RES / path).convert('RGBA'))


# ------------------------------------------------------------------ the title scene
@lru_cache(maxsize=None)
def title_crowd(frame):
    """The game's own stands sprite (two frames of 56 px), red shirts swapped for the orange of the film."""
    a = png('Sprites/stands.png')[frame * 56:(frame + 1) * 56, :W].copy()
    for red, new in (((255, 0, 0), '#f28c28'), ((192, 0, 0), '#d9661c'), ((128, 0, 0), '#9c3d17')):
        m = (a[..., 0] == red[0]) & (a[..., 1] == red[1]) & (a[..., 2] == red[2])
        a[m, :3] = C(new)
    return a


def title_backdrop(frame=0):
    """Sky (UI16/sky) + crowd (Sprites/stands) + mown stripes + UI16/grass-band. No logo."""
    img = L.canvas('#46963f')
    for x in range(0, W, 40):
        fill(img, rect(x, PITCH_Y, 40, H - PITCH_Y), '#3e8a3c' if (x // 40) % 2 else '#46963f')
    L.blit(img, png('UI16/sky.png'), 0, 0)
    L.blit(img, title_crowd(frame), 0, CROWD_Y)
    L.blit(img, png('UI16/grass-band.png'), 0, GRASS_Y)
    return img


# ------------------------------------------------------------------ 24. the celebration the owner loves
KITS = [(1, 0), (2, 3), (0, 2), (3, 0), (1, 1)]


def _letter(ch):
    return L.text_mask(ch, 110, 'jersey10')


def _big_letter(img, mask, x, y, color='#ebd999', depth=5):
    m = L.place(mask, x, y)
    side = L.empty()
    for d in range(1, depth + 1):
        side |= L.shift(m, d, d)
    body = m | side
    img[L.dilate(body, 3) & ~body] = C('#08222f')
    img[L.dilate(body, 1) & ~body] = C('#1b3644')
    fill(img, side & ~m, '#b85e00')
    fill(img, m, color)
    fill(img, m & ~L.shift(m, 0, 3), '#fbf4d8')
    low = m & (L.yy > y + mask.shape[0] * .62)
    L.dither(img, low, '#c3aa55', .55)
    fill(img, m & ~L.shift(m, 0, -3), '#d57f24')


def _star(img, x, y, r, spin, color='#ffd21f'):
    pts = []
    for i in range(10):
        a = -math.pi / 2 + i * math.pi / 5
        rr = r if i % 2 == 0 else r * .46
        pts.append((x + math.cos(a) * rr * spin, y + math.sin(a) * rr))
    m = poly(pts)
    img[L.dilate(m, 2) & ~m] = C('#08222f')
    fill(img, m, color)
    fill(img, m & ~L.shift(m, 2, 2), '#fff3a8')
    fill(img, m & ~L.shift(m, -2, -2), '#b85e00')


def party(t, f):
    T = 35.0 + t
    img = L.canvas()
    bg.sky(img, bg.NIGHT, 0, 50)
    bg.stands(img, 8, 14, ['#d9661c', '#f28c28', '#ebd999', '#d9661c', '#f28c28', '#fbf4d8', '#37576a'], T, seed=29,
              excite=.9, flags=8, rate=12, size=1.7, dim=('#141a3c', .38))
    L.blend(img, ellipse(240, 70, 210, 66), '#0a0e28', .34)
    for i in range(4):
        x = 60 + i * 120
        bg.beam(img, x, -10, x + math.sin(T * 4 + i * 2) * 90, 180, 34, '#c8d0ff', .08)
    # the goal banner of the match screen
    band_y = 162
    fill(img, rect(0, band_y, W, H - band_y), '#d9661c')
    for x in range(-40, W + 40, 44):
        fill(img, poly([(x + t * 60 % 44, band_y), (x + 20 + t * 60 % 44, band_y), (x - 26 + t * 60 % 44, H),
                        (x - 46 + t * 60 % 44, H)]), '#c85a14')
    checker = ((L.xx // 3 + L.yy // 3) % 2) == 0
    for y0, h in ((band_y - 6, 10), (H - 14, 8)):
        strip = rect(0, y0, W, h)
        fill(img, strip, '#fbf4d8')
        fill(img, strip & checker, '#08222f')
    fill(img, rect(0, band_y - 8, W, 2), '#08222f')
    sheets = [sprite_sheet('#d9661c', '#1b3644', '#d9661c', sk, hr) for sk, hr in KITS]
    order = (2, 3, 4, 5, 1, 0)
    for i, x in enumerate((48, 144, 240, 336, 432)):
        # slide in from below one after the other, then jump out of step
        k = L.back_out(L.prog(t, i * .06, .3 + i * .06))
        fr = order[(int(T * 9) + i * 2) % 6]
        hop = max(0.0, math.sin((T * 2.0 + i * .23) * math.tau)) * 12
        y = 250 + (1 - k) * 130 - (hop if i != 2 else hop * 1.4)
        L.blend(img, ellipse(x, 251, 30 - hop, 5), '#5c2f00', .45)
        sprite(img, sheets[i], 'celebrate', 'side', fr, x, y, 3, left=i > 2, shadow=False)
    # GOL! letter by letter
    letters = [(c, _letter(c)) for c in 'GOL!']
    total = sum(m.shape[1] for _, m in letters) + 12 * 3
    x = (W - total) // 2
    for i, (ch, m) in enumerate(letters):
        born = i * .25
        if t >= born:
            a = t - born
            k = L.prog(a, 0, .16)
            y = L.lerp(-90, 38, L.ease_in(k))
            if k >= 1:
                y = 38 - abs(math.sin(min(1, (a - .16) / .22) * math.pi)) * 9
                if t > 1.1:
                    y += round(math.sin(T * 9 - i * 1.1) * 3)
            _big_letter(img, m, x, y)
            if .16 <= a < .28:
                bg.dust(img, x + m.shape[1] / 2, 38 + m.shape[0] + 4, a - .16, 34, '#fbf4d8', 12, seed=i)
        x += m.shape[1] + 12
    for s, sx in ((-1, (W - total) // 2 - 34), (1, (W + total) // 2 + 34)):
        if t > .8:
            r = 24 * L.back_out(L.prog(t, .8, 1.05))
            _star(img, sx, 74, r, abs(math.cos((t - .8) * 5)) * .85 + .15)
    bg.confetti(img, T, 170, seed=7, fall=52)
    bg.confetti(img, t, 90, seed=23, fall=30, burst=(240, 90, t))
    if t < .75:
        amp = (1 - t / .75) * 5
        img = L.offset(img, round(math.sin(t * 83) * amp), round(math.cos(t * 67) * amp))
    if t < .12:
        L.blend(img, rect(0, 0, W, H), '#fff8e8', 1 - t / .12)
    return img


# ------------------------------------------------------------------ 25. the same gesture, years apart
def _fist_man(img, look, t, rise, T):
    s = 44
    x, ground = 224, 462 - rise
    J = Ch.pose((x, ground), s, hip=(0, -2.9), neck=(0, -5.0), head=(-.05, -5.98),
                sh_n=(-1.0, -4.7), el_n=(-1.75, -3.6), ha_n=(-1.5, -2.6),
                sh_f=(1.0, -4.7), el_f=(2.2, -4.9), ha_f=(2.05, -6.25),
                kn_n=(-.5, -1.55), ft_n=(-.55, -.4), kn_f=(.5, -1.55), ft_f=(.55, -.4))
    before = img.copy()
    Ch.body(img, J, s, look, 'back', t=T)
    hx, hy = J['ha_f']
    Ch.hand(img, (hx, hy + 6), -math.pi / 2 - .05, 21, look['skin'], up=(0, 0, 0, 0), fist=True, arm_len=.6, ribbon=True,
            t=T)
    return (img != before).any(2), (hx, hy - 22)


def fist(t, f):
    T = 37.0 + t
    cut = .42
    img = L.canvas()
    push = L.ease_out(L.prog(t, 0, 1.0))
    if t < cut:      # the kid, at dawn, before the wall
        bg.sky(img, bg.DAWN, -30, 200)
        bg.sun(img, 96, 132, 20)
        bg.ridge(img, 166, 24, '#6a4a7a', 3, light='#d0676a', freq=.8)
        bg.ridge(img, 192, 14, '#2f5a48', 5, light='#6a8a4a', freq=.7)
        bg.church(img, 78, 196, 1.0)
        for x, wall in ((30, '#f0c9a0'), (122, '#9ac4d8'), (410, '#f7c062'), (444, '#d8a0a8')):
            bg.house(img, x, 206, 28, 20, wall, '#b85a36')
        bg.clay(img, 204)
        look = dict(Ch.KID_LOOK)
        rise = L.back_out(L.prog(t, 0, .2)) * 14
        m, (hx, hy) = _fist_man(img, look, t, rise, T)
        L.blend(img, m & (~L.shift(m, 0, 3) | ~L.shift(m, -3, 0)), '#ffd8a0', .6)
        L.blend(img, rect(0, 0, W, H), '#c8702c', .1)
        bg.vignette(img, .9, '#2a0c20')
    else:            # the coach, same place, same fist
        a = t - cut
        bg.sky(img, bg.NIGHT, 0, 60)
        bg.stands(img, 40, 15, ['#d9661c', '#f28c28', '#ebd999', '#d9661c', '#f28c28', '#fbf4d8'], T, seed=31,
                  excite=.95, flags=7, rate=12, size=1.8, dim=('#141a3c', .64))
        for i, x in enumerate((50, 180, 300, 430)):
            bg.floodlight(img, x, 20, 30, True, 1.3)
            bg.beam(img, x, 12, 240 + math.sin(T * 5 + i * 2) * 130, 260, 44, '#c8d0ff', .07)
        rise = L.back_out(L.prog(a, 0, .25)) * 22
        m, (hx, hy) = _fist_man(img, Ch.COACH_LOOK, t, rise, T)
        L.blend(img, m & (~L.shift(m, 0, 3) | ~L.shift(m, -3, 0) | ~L.shift(m, 3, 0)), '#ffe8b0', .65)
        bg.confetti(img, T, 110, seed=41, fall=60)
        bg.vignette(img, .7)
    # burst of lines from the fist on both sides of the cut
    for start in (.06, cut + .04):
        a = t - start
        if 0 <= a < .22:
            for j in range(9):
                ang = math.pi * 1.0 + j * math.pi / 8
                r0, r1 = 34 + a * 120, 52 + a * 190
                L.lines(img, [(hx + math.cos(ang) * r0, hy + 20 + math.sin(ang) * r0),
                              (hx + math.cos(ang) * r1, hy + 20 + math.sin(ang) * r1)], '#fff3c0', 3)
    if cut <= t < cut + .12:
        L.blend(img, rect(0, 0, W, H), '#fff8e8', 1 - (t - cut) / .12)
    return img


# ------------------------------------------------------------------ 26. UaiFoot
@lru_cache(maxsize=None)
def logo_without_ball():
    a = png('UI16/logo.png').copy()
    cx, cy, r = BALL_IN_LOGO
    yy_, xx_ = np.mgrid[0:a.shape[0], 0:a.shape[1]]
    inside = (xx_ + .5 - cx) ** 2 + (yy_ + .5 - cy) ** 2 <= (r + .3) ** 2
    a[inside] = (27, 54, 68, 255)      # an empty slate socket waiting for the ball
    a[(xx_ + .5 - cx) ** 2 + (yy_ + .5 - cy) ** 2 <= (r - 4) ** 2] = (12, 31, 41, 255)
    return a


def logo(t, f):
    """t from 38.0. Lettering lands at .25, the ball at .5, then it holds; the last frames are the title scene."""
    land, ball_in = .25, .5
    cheer = t < 2.9
    img = title_backdrop(1 if cheer and t >= ball_in and int(t * 5) % 2 else 0)
    S = LOGO_S
    bx, by, br = LOGO_X + BALL_IN_LOGO[0] * S, LOGO_Y + BALL_IN_LOGO[1] * S, BALL_IN_LOGO[2] * S
    if t < land:
        k = L.ease_in(t / land)
        y = L.lerp(-130, LOGO_Y, k)
        for g in (2, 1):     # smear behind the fall
            L.blit(img, logo_without_ball(), LOGO_X, y - g * 40 * k, S, alpha=.45 / g)
        L.blit(img, logo_without_ball(), LOGO_X, y, S)
    elif t < ball_in:
        bounce = round(math.sin(min(1, (t - land) / .12) * math.pi) * 4)
        L.blit(img, logo_without_ball(), LOGO_X, LOGO_Y - bounce, S)
        k = L.prog(t, land + .02, ball_in)
        x = L.lerp(436, bx, k)
        y = L.lerp(244, by, k) - math.sin(k * math.pi) * 40
        r = L.lerp(72, br, L.ease_out(k))
        for i in range(3):
            kk = max(0, k - (i + 1) * .09)
            L.dither(img, ellipse(L.lerp(436, bx, kk), L.lerp(244, by, kk) - math.sin(kk * math.pi) * 40,
                                  L.lerp(72, br, L.ease_out(kk)) * .8), '#fbf7ee', .4 - i * .1)
        Ch.ball(img, x, y, r, (t * 9, t * 13), 'classic')
    else:
        a = t - ball_in
        L.blit(img, png('UI16/logo.png'), LOGO_X, LOGO_Y, S)
        if 1.0 <= a < 1.67:     # the shine of the UI's own strip
            k = int((a - 1.0) * 12)
            strip = png('UI16/logo-shine.png')
            L.blit(img, strip[:, k * 200:(k + 1) * 200], LOGO_X, LOGO_Y, S)
        if a < .45:
            rad = 34 + a * 520
            ring = ellipse(bx, by, rad, rad * .62) & ~ellipse(bx, by, rad - 7 + a * 8, rad * .62 - 7 + a * 8)
            L.dither(img, ring, '#fff8e8', 1 - a / .45)
            for i in range(10):
                ang = i * math.tau / 10 + .2
                r0, r1 = 40 + a * 170, 60 + a * 270
                L.lines(img, [(bx + math.cos(ang) * r0, by + math.sin(ang) * r0),
                              (bx + math.cos(ang) * r1, by + math.sin(ang) * r1)], '#ffd21f', 2)
        # sparkles on the letters
        for i, (sx, sy, born) in enumerate(((LOGO_X + 16, LOGO_Y + 16, .35), (LOGO_X + 380, LOGO_Y + 24, .6),
                                            (LOGO_X + 192, LOGO_Y + 8, 2.0), (LOGO_X + 280, LOGO_Y + 100, 2.35))):
            g = a - born
            if 0 <= g < .36:
                r = round(math.sin(g / .36 * math.pi) * 11)
                fill(img, rect(sx - r, sy, r * 2 + 1, 1) | rect(sx, sy - r, 1, r * 2 + 1), '#ffffff')
                fill(img, rect(sx - 1, sy - 1, 3, 3), '#fff3a8')
        _falling_confetti(img, a, bx, by)
    for hit, amp in ((land, 5), (ball_in, 7)):
        a = t - hit
        if 0 <= a < .22:
            img = L.offset(img, round(math.sin(a * 95) * amp * (1 - a / .22)), round(math.cos(a * 80) * amp * (1 - a / .22)))
        if 0 <= a < .6 and hit == land:
            for i in range(5):
                bg.dust(img, LOGO_X + 28 + i * 86, LOGO_Y + 104, a, 40, '#fbf7ee', 14, seed=i)
    if ball_in <= t < ball_in + .1:
        L.blend(img, rect(0, 0, W, H), '#fff8e8', .7 * (1 - (t - ball_in) / .1))
    return img


def _falling_confetti(img, a, bx, by):
    """One burst that falls out of the frame, so the last picture is clean."""
    rng = random.Random(19)
    for i in range(130):
        ang = rng.random() * math.tau
        v = 90 + rng.random() * 300
        ph = rng.random() * 6.3
        grav = 52 + rng.random() * 50
        x = bx + math.cos(ang) * v * (1 - math.exp(-a * 2.4)) / 1.3 + math.sin(a * 5 + ph) * 5
        y = by + math.sin(ang) * v * (1 - math.exp(-a * 2.4)) / 3.2 + grav * a * a * .9 + a * 14
        if -4 < x < W + 4 and -4 < y < H:
            flip = math.sin(a * 14 + ph)
            fill(img, rect(x, y, 1 + int(abs(flip) * 2.4), 2), bg.CONFETTI[i % len(bg.CONFETTI)])
