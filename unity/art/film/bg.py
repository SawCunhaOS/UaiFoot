"""Backgrounds: skies, hills, the small town, pitches, stands with crowd, lights and weather."""
import math
import random
from functools import lru_cache

import numpy as np

import lib as L
from lib import C, OUT, capsule, cel, ellipse, fill, mix, poly, rect

W, H = L.W, L.H

DAWN = ['#232452', '#4a3770', '#8a4a7c', '#d0676a', '#f29b58', '#ffd07a', '#ffeaa8']
DAY = ['#4d9fd8', '#5fb0e4', '#7cc6ea', '#9ad3ee', '#b9e3f3', '#dcf1f4']
RAIN = ['#0d1424', '#16223a', '#243452', '#34496a']
HOT = ['#5aa6d6', '#8cc4dc', '#c9dccb', '#ffe2a0', '#ffc06a']
NIGHT = ['#070a1c', '#0e1430', '#1b2250', '#2c3070', '#4a3c80']


def sky(img, colors, y0=0, y1=H):
    L.gradient(img, y0, y1, colors)


def stars(img, y1, t, seed=4, n=90):
    rng = random.Random(seed)
    for _ in range(n):
        x, y, ph = rng.randrange(W), rng.randrange(int(y1)), rng.random() * 6.3
        v = math.sin(t * 3 + ph)
        if v > -.3:
            L.dot(img, x, y, '#fff6c9' if v > .6 else '#a9a6d0')


def cloud(img, x, y, s, body, light, shade):
    m = ellipse(x, y, 22 * s, 8 * s) | ellipse(x - 16 * s, y + 3 * s, 14 * s, 6 * s) | \
        ellipse(x + 18 * s, y + 3 * s, 16 * s, 6 * s) | ellipse(x + 5 * s, y - 5 * s, 13 * s, 8 * s)
    m &= L.yy < y + 6 * s
    fill(img, m, body)
    fill(img, m & ~L.shift(m, 0, 2), light)
    fill(img, m & ~L.shift(m, 0, -2), shade)


def ridge(img, base, amp, color, seed, dx=0, light=None, freq=1.0, bottom=H):
    """A hill silhouette made of three sines; dx scrolls it."""
    rng = random.Random(seed)
    ph = [rng.random() * 6.3 for _ in range(3)]
    x = (np.arange(W) + dx) * freq
    y = base - amp * (.55 * np.sin(x / 61.0 + ph[0]) + .3 * np.sin(x / 29.0 + ph[1]) + .15 * np.sin(x / 13.0 + ph[2]))
    y = np.round(y)
    m = (L.yy >= y[None, :]) & (L.yy < bottom)
    fill(img, m, color)
    if light is not None:
        fill(img, m & ~L.shift(m, 0, 2), light)
    return y


def sun(img, cx, cy, r, t=0.0):
    for k, a in ((3.4, .07), (2.4, .1), (1.7, .16)):
        L.add(img, ellipse(cx, cy, r * k), '#ffb060', a)
    fill(img, ellipse(cx, cy, r), '#ffe08a')
    fill(img, ellipse(cx - 1, cy - 2, r * .72), '#fff3c0')


def palm(img, x, y, h, color):
    L.lines(img, [(x, y), (x + 2, y - h * .5), (x + 1, y - h)], color, 2)
    for a in (-2.9, -2.3, -1.6, -.9, -.2, .4):
        tip = (x + 1 + math.cos(a) * h * .5, y - h + math.sin(a) * h * .28 + h * .12 * abs(math.cos(a)))
        mid = (x + 1 + math.cos(a) * h * .28, y - h + math.sin(a) * h * .24 - 2)
        L.lines(img, [(x + 1, y - h), mid, tip], color, 2)


def tree(img, x, y, s, dark, light):
    fill(img, rect(x - s * .12, y - s, s * .24, s), '#3a2418')
    m = ellipse(x, y - s * 1.35, s * .8, s * .65) | ellipse(x - s * .55, y - s, s * .5, s * .42) | \
        ellipse(x + s * .55, y - s * 1.05, s * .52, s * .44)
    fill(img, m, dark)
    fill(img, m & ~L.shift(m, -2, 2), light)


def house(img, x, y, w, h, wall, roof, lit=False):
    body = rect(x, y - h, w, h)
    cel(img, body, wall, mix(wall, '#3a1c30', .35), None, sd=3, ldir=(-1, -1))
    rf = poly([(x - 2, y - h), (x + w * .5, y - h - w * .34), (x + w + 1, y - h)])
    cel(img, rf, roof, mix(roof, '#30101c', .35), mix(roof, '#ffd0a0', .35), sd=2)
    door = rect(x + w * .58, y - h * .62, max(3, w * .2), h * .62)
    cel(img, door, '#5a3424', None, None)
    win = rect(x + w * .16, y - h * .68, max(3, w * .22), max(3, h * .32))
    cel(img, win, '#ffd870' if lit else '#33415c', None, None)


def church(img, x, y, s=1.0, lit=False):
    wall = '#f3e0c0'
    tower = rect(x, y - 44 * s, 13 * s, 44 * s)
    cel(img, tower, wall, '#b08878', None, sd=3)
    nave = rect(x + 13 * s, y - 24 * s, 24 * s, 24 * s)
    cel(img, nave, wall, '#b08878', None, sd=3)
    cel(img, poly([(x - 2, y - 44 * s), (x + 6.5 * s, y - 58 * s), (x + 13 * s + 2, y - 44 * s)]), '#b85a36',
        '#7c3428', None, sd=2)
    cel(img, poly([(x + 12 * s, y - 24 * s), (x + 25 * s, y - 35 * s), (x + 39 * s, y - 24 * s)]), '#b85a36',
        '#7c3428', None, sd=2)
    L.lines(img, [(x + 6.5 * s, y - 66 * s), (x + 6.5 * s, y - 58 * s)], OUT, 1)
    L.lines(img, [(x + 4 * s, y - 63 * s), (x + 9 * s, y - 63 * s)], OUT, 1)
    cel(img, ellipse(x + 6.5 * s, y - 36 * s, 2.8 * s), '#ffd870' if lit else '#33415c', None, None)
    cel(img, rect(x + 21 * s, y - 13 * s, 8 * s, 13 * s) | ellipse(x + 25 * s, y - 13 * s, 4 * s), '#5a3424', None,
        None)


def goal_posts(img, x, y, w, h, skew=0, post='#efe6d2', depth=12, net='#c9c5d8', bulge=None, wave=0.0):
    """Simple goal seen from the front-side. bulge=(x, y, amount) stretches the net."""
    step = max(4, w // 12)
    for i in range(0, w + 1, step):
        pts = []
        for j in range(0, 11):
            k = j / 10
            px, py = x + i + skew * (1 - k) + depth * .5, y - h + h * k - depth * (1 - k) * .4
            if bulge:
                d = math.hypot(px - bulge[0], py - bulge[1])
                f = math.exp(-(d / 26.0) ** 2) * bulge[2]
                px += (bulge[0] - px) * f * .012
                py += (bulge[1] - py) * f * .012
            pts.append((px, py))
        L.lines(img, pts, net, 1)
    for j in range(0, int(h), step):
        L.lines(img, [(x + skew + depth * .5, y - h + j - depth * .2), (x + w + skew + depth * .5, y - h + j - depth * .2)],
                net, 1)
    for p0, p1 in (((x, y), (x + skew, y - h)), ((x + w, y), (x + w + skew, y - h)),
                   ((x + skew, y - h), (x + w + skew, y - h))):
        cel(img, capsule(p0, p1, 2.0), post, '#a8a0a8', None, sd=1)


def pitch(img, y0, dx=0, colors=('#46963f', '#3e8a3c'), band=46, lines=True, vanishing=240, tufts=True):
    """Side-view pitch with mown bands in perspective from y0 down."""
    yy_, xx_ = L.yy[int(y0):], L.xx[int(y0):]
    depth = (yy_ - y0 + 26).astype(float)
    u = (xx_ - vanishing) * (90.0 / depth) + dx
    stripe = (np.floor(u / band).astype(int) % 2)
    pal = np.stack([C(colors[0]), C(colors[1])])
    img[int(y0):] = pal[stripe]
    if tufts:
        rng = random.Random(11)
        dark = mix(colors[1], '#0c2a14', .3)
        light = mix(colors[0], '#d0f080', .18)
        for i in range(520):
            wy = rng.random() ** 1.6
            y = int(y0 + 3 + wy * (H - y0 - 6))
            x = int((rng.random() * 900 - dx * (.4 + wy)) % (W + 20)) - 10
            ln = 1 + int(wy * 3)
            fill(img, rect(x, y - ln, 1, ln), dark if i % 3 else light)
    if lines:
        fill(img, rect(0, y0 + 10, W, 1), '#dfead2')


def clay(img, y0, dx=0):
    """Bare earth pitch of a small town."""
    L.gradient(img, y0, H, ['#c67650', '#b8623c', '#a95434', '#93442e'])
    rng = random.Random(23)
    for i in range(760):
        wy = rng.random() ** 1.4
        y = int(y0 + 2 + wy * (H - y0 - 4))
        x = int((rng.random() * 1000 - dx * (.4 + wy)) % (W + 20)) - 10
        w = 1 + int(wy * 4 * rng.random())
        fill(img, rect(x, y, w, 1 + (wy > .7)), ('#d98a5c', '#8c3f2c', '#d0805a', '#7a3426')[i % 4])


# ------------------------------------------------------------------ crowd
SKINS = ['#f1c095', '#d39a6e', '#a66f49', '#7c4e36', '#5a3828']
HAIRS = ['#1d1824', '#4a2c1c', '#c89a48', '#8a8698', '#1d1824', '#7c3420']


@lru_cache(maxsize=None)
def crowd_strip(width, rows, shirts, seed=1, size=1.0, up=0.0, flags=0, flag_colors=('#d9661c', '#fbf4d8'), phase=0):
    """RGBA picture of stands full of people. up = fraction with raised arms. phase shifts who is up."""
    rng = random.Random(seed)
    rh, pw = int(round(9 * size)), int(round(8 * size))
    h = rows * rh + int(12 * size) + (26 if flags else 0)
    out = np.zeros((h, width, 4), np.uint8)
    top = 26 if flags else 0

    def put(x0, y0, w, hh, col):
        xa, ya = max(0, x0), max(0, y0)
        xb, yb = min(width, x0 + w), min(h, y0 + hh)
        if xb > xa and yb > ya:
            out[ya:yb, xa:xb, :3] = C(col)
            out[ya:yb, xa:xb, 3] = 255

    s = size
    for r in range(rows):
        y = top + r * rh
        put(0, y + int(8 * s), width, int(4 * s) + 1, '#262134' if r % 2 else '#312b42')
        x = -pw // 2 + (r % 2) * pw // 2
        while x < width:
            shirt = rng.choice(shirts)
            skin = rng.choice(SKINS)
            hair = rng.choice(HAIRS)
            roll = rng.random()
            hop = 0
            raised = ((roll + phase * .5) % 1.0) < up
            if raised:
                hop = -int(2 * s)
            jitter = rng.randrange(0, max(2, int(2 * s)))
            yy0 = y + jitter + hop
            shade = mix(shirt, '#17121f', .35)
            put(x, yy0 + int(5 * s), int(7 * s), int(5 * s), shirt)
            put(x, yy0 + int(5 * s), max(1, int(2 * s)), int(5 * s), shade)
            put(x + int(1 * s), yy0 + int(1 * s), int(5 * s), int(4 * s), skin)
            put(x + int(1 * s), yy0, int(5 * s), max(1, int(2 * s)), hair)
            if s >= 1.5:
                put(x + int(2 * s), yy0 + int(2.4 * s), max(1, int(s * .7)), max(1, int(s * .8)), '#17121f')
                put(x + int(4 * s), yy0 + int(2.4 * s), max(1, int(s * .7)), max(1, int(s * .8)), '#17121f')
                if raised:
                    put(x + int(2.4 * s), yy0 + int(3.8 * s), max(1, int(2 * s)), max(1, int(s)), '#5a1420')
            if raised:
                for side in (0, 1):
                    ax = x - int(1 * s) if side == 0 else x + int(7 * s)
                    put(ax, yy0 - int(1 * s), max(1, int(1.4 * s)), int(6 * s), shirt)
                    put(ax, yy0 - int(3 * s), max(1, int(1.4 * s)), int(2 * s), skin)
            x += pw + rng.randrange(0, 2)
    if flags:
        for i in range(flags):
            fx = int((i + .5) * width / flags) + rng.randrange(-14, 14)
            fy = top + rng.randrange(0, max(1, rows * rh // 2))
            col = flag_colors[i % len(flag_colors)]
            other = flag_colors[(i + 1) % len(flag_colors)]
            put(fx, fy - 24, 1, 32, '#c9c5bd')
            for k in range(20):
                wob = int(round(math.sin(k * .5 + phase * 2.2 + i) * 2))
                put(fx + 1 + k, fy - 24 + wob, 1, 12, col)
                put(fx + 1 + k, fy - 20 + wob, 1, 4, other)
    return out


def stands(img, y, rows, shirts, t, dx=0, excite=0.0, seed=1, size=1.0, flags=0, flag_colors=('#d9661c', '#fbf4d8'),
           dim=None, rate=7.0):
    """Crowd whose top row starts at y; excite = how many jump."""
    width = W + 160
    phase = int(t * rate) % 4
    strip = crowd_strip(width, rows, tuple(shirts), seed, size, round(excite, 1), flags, tuple(flag_colors), phase)
    top = y - (26 if flags else 0)
    x = -80 - (dx % 80 if dx else 0)
    L.blit(img, strip, x, top, tint=dim)


def boards(img, y, h, dx=0, colors=('#5c4a7a', '#8a6a2c', '#2c6a62', '#7a7884', '#2c4a7a')):
    """Advertising boards with abstract shapes only."""
    w = 66
    for i in range(-1, W // w + 3):
        x = i * w - int(dx) % (w * len(colors))
        for k in range(len(colors)):
            xx0 = x + k * w
            if xx0 > W or xx0 + w < 0:
                continue
            col = colors[(i + k) % len(colors)]
            fill(img, rect(xx0, y, w - 1, h), col)
            fill(img, rect(xx0, y, w - 1, 1), mix(col, '#ffffff', .35))
            fill(img, rect(xx0 + w - 1, y, 1, h), OUT)
            kind = (i + k) % 3
            if kind == 0:
                fill(img, ellipse(xx0 + 10, y + h / 2, h * .28), '#f4f1dc')
                for j in range(4):
                    fill(img, rect(xx0 + 20 + j * 9, y + h // 2 - 2, 6, 4), '#d8d4c8')
            elif kind == 1:
                for j in range(5):
                    fill(img, poly([(xx0 + 8 + j * 10, y + h - 3), (xx0 + 12 + j * 10, y + 3),
                                    (xx0 + 16 + j * 10, y + h - 3)]), '#f4f1dc')
            else:
                fill(img, rect(xx0 + 8, y + 3, 46, 2), '#f4f1dc')
                fill(img, rect(xx0 + 14, y + h - 5, 34, 2), '#d8d4c8')


def floodlight(img, x, y, h, on=True, glow=1.0, pole='#17121f'):
    fill(img, rect(x - 1, y, 3, h), pole)
    head = rect(x - 15, y - 13, 31, 17)
    cel(img, head, '#2c2a3c', None, None)
    for j in range(2):
        for i in range(4):
            cel_col = '#fff9d8' if on else '#55506a'
            fill(img, rect(x - 13 + i * 7, y - 11 + j * 7, 5, 5), cel_col)
    if on and glow > 0:
        L.radial(img, x, y - 5, 46, '#b8b0ff', .22 * glow, 4, ry=34)


def beam(img, x, y, tx, ty, spread, color='#c8d0ff', a=.08):
    L.add(img, poly([(x - 10, y), (x + 10, y), (tx + spread, ty), (tx - spread, ty)]), color, a)


def rain(img, t, n=260, seed=9, slant=.34, length=11, color='#a8c8f0'):
    rng = random.Random(seed)
    for i in range(n):
        speed = 330 + rng.random() * 150
        x = (rng.random() * (W + 120) - t * speed * slant) % (W + 120) - 20
        y = (rng.random() * H + t * speed) % (H + 20) - 10
        ln = length if i % 3 else length // 2
        L.lines(img, [(x, y), (x - ln * slant, y + ln)], color if i % 3 else '#6a86b8', 1)


def splashes(img, t, y0, n=36, seed=3):
    rng = random.Random(seed)
    for i in range(n):
        ph = (t * 7 + rng.random()) % 1.0
        x = (rng.random() * W + int(t * 7 + i) * 37) % W
        y = y0 + 12 + rng.random() * (H - y0 - 14)
        if ph < .5:
            r = 1 + ph * 6
            L.dot(img, x - r, y - 1, '#c8e0ff')
            L.dot(img, x + r, y - 1, '#c8e0ff')
            L.dot(img, x, y - r * .6, '#e8f4ff')


def dust(img, x, y, age, spread=22, color='#e0b088', n=14, seed=2, up=1.0):
    """Puff born at (x, y); age in seconds."""
    if age < 0 or age > .8:
        return
    rng = random.Random(seed)
    for i in range(n):
        a = rng.random() * math.pi
        sp = spread * (.4 + rng.random())
        px = x + math.cos(a) * sp * L.ease_out(min(1, age * 1.6))
        py = y - math.sin(a) * sp * .45 * up * L.ease_out(min(1, age * 1.6)) + age * age * 14
        r = max(0, (1 - age / .8)) * (2 + rng.random() * 3)
        if r >= .8:
            L.dither(img, ellipse(px, py, r), color, .85 if age < .35 else .5)


CONFETTI = ['#ffd21f', '#f28c28', '#fbf4d8', '#3fd0b0', '#e8486a', '#6ab0f0']


def confetti(img, t, n=150, seed=5, fall=46, burst=None, colors=CONFETTI):
    rng = random.Random(seed)
    for i in range(n):
        col = colors[i % len(colors)]
        ph = rng.random() * 6.3
        sp = fall * (.6 + rng.random() * .8)
        x0, y0 = rng.random() * W, rng.random() * (H + 40)
        x = (x0 + math.sin(t * 4 + ph) * 9) % W
        y = (y0 + t * sp) % (H + 40) - 20
        if burst:
            bx, by, age = burst
            a = rng.random() * math.tau
            v = 60 + rng.random() * 250
            x = bx + math.cos(a) * v * (1 - math.exp(-age * 2.2)) / 1.4
            y = by + math.sin(a) * v * (1 - math.exp(-age * 2.2)) / 2.0 + age * age * 34
        flip = math.sin(t * 13 + ph)
        w = 1 + int(abs(flip) * 2.4)
        fill(img, rect(x, y, w, 2 if flip > 0 else 3), col if flip > -.3 else mix(col, '#17121f', .3))


def speed_lines(img, t, n=26, color='#fbf7ee', horizontal=True, focus=None, seed=8):
    rng = random.Random(seed + int(t * 15))
    for i in range(n):
        if focus:
            a = rng.random() * math.tau
            r0 = 120 + rng.random() * 90
            p0 = (focus[0] + math.cos(a) * r0, focus[1] + math.sin(a) * r0 * .6)
            p1 = (focus[0] + math.cos(a) * 340, focus[1] + math.sin(a) * 210)
            L.lines(img, [p0, p1], color, 1 + (i % 3 == 0))
        else:
            y = rng.random() * H
            x = rng.random() * W
            ln = 24 + rng.random() * 70
            fill(img, rect(x, y, ln, 1), color)


def vignette(img, strength=.55, color='#0a0814'):
    dx = (L.xx - W / 2) / (W / 2)
    dy = (L.yy - H / 2) / (H / 2)
    d = np.sqrt(dx * dx + dy * dy)
    # ordered dithering instead of visible rings
    amount = np.clip((d - .82) / .6, 0, 1)
    step = np.floor(amount * 4 + L.BAYER_FULL) / 4
    for k in (1, 2, 3, 4):
        L.blend(img, np.isclose(step, k / 4) if k < 4 else step >= 1, color, strength * .55 * k / 4)
