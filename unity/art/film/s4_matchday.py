"""Shots 15 to 18: the tunnel, the studs, the coach walking into the light, the whistle."""
import math
import random

import numpy as np

import bg
import chars as Ch
import lib as L
from lib import C, OUT, capsule, cel, chain, ellipse, fill, mix, poly, rect

W, H = L.W, L.H


def _stadium_view(img, T, horizon, crowd_rows=9, excite=.5, lights=True, size=1.0):
    """The night stadium as seen from the mouth of the tunnel."""
    bg.sky(img, bg.NIGHT, 0, horizon - crowd_rows * 9 * size + 30)
    top = int(horizon - crowd_rows * 9 * size - 8 * size)
    if lights:
        for x in (52, 160, 320, 428):
            bg.floodlight(img, x, max(18, top - 14), horizon - top, True, 1.3)
    bg.stands(img, top, crowd_rows, ['#d9661c', '#f28c28', '#ebd999', '#d9661c', '#37576a', '#fbf4d8'], T,
              seed=13, excite=excite, flags=7, rate=10, size=size)
    bg.boards(img, horizon - 2, 12, T * 24)
    bg.pitch(img, horizon + 10, colors=('#46a05a', '#378a4a'))


def _tunnel(img, z, T):
    """One-point perspective tunnel; z scales the opening at the far end."""
    cx, cy = 240, 112
    hw, hh = 62 * z, 52 * z
    x0, x1, y0, y1 = cx - hw, cx + hw, cy - hh * .8, cy + hh
    view = L.canvas()
    _stadium_view(view, T, int(cy + 14 * z), crowd_rows=7, excite=.4, lights=False)
    opening = rect(x0, y0, x1 - x0, y1 - y0)
    img[:] = C('#1a1826')
    left = poly([(0, -40), (x0, y0), (x0, y1), (0, H + 40)])
    right = poly([(W, -40), (x1, y0), (x1, y1), (W, H + 40)])
    ceil = poly([(0, -40), (W, -40), (x1, y0), (x0, y0)])
    floor = poly([(x0, y1), (x1, y1), (W + 60, H), (-60, H)])
    fill(img, ceil, '#211f30')
    fill(img, left, '#2e2b40')
    fill(img, right, '#37334a')
    fill(img, floor, '#3c3a4a')
    # ribs, receding in depth rings that slide toward the camera
    for i in range(7):
        k = ((i + T * 1.2) % 7) / 7
        k = k * k
        ax0, ax1 = L.lerp(x0, -40, k), L.lerp(x1, W + 40, k)
        ay0, ay1 = L.lerp(y0, -60, k), L.lerp(y1, H + 60, k)
        w = 1 + int(k * 9)
        col = mix('#55506a', '#1a1826', min(1, k * 1.4))
        for p0, p1 in (((ax0, ay0), (ax0, ay1)), ((ax1, ay0), (ax1, ay1)), ((ax0, ay0), (ax1, ay0))):
            L.lines(img, [p0, p1], col, w)
        if i % 2 == 0:
            lx = (ax0 + ax1) / 2
            lamp = rect(lx - 3 - k * 26, ay0 + w / 2, 6 + k * 52, 2 + k * 7)
            fill(img, lamp, '#fff3c0')
            L.radial(img, lx, ay0 + 6, 14 + k * 70, '#c89850', .22, 3, ry=8 + k * 30)
    # club stripe on the walls and floor lines
    for side, x_near, x_far in ((-1, -10, x0), (1, W + 10, x1)):
        fill(img, poly([(x_near, 150), (x_far, cy + 6 * z), (x_far, cy + 14 * z), (x_near, 188)]), '#9c3d17')
        fill(img, poly([(x_near, 188), (x_far, cy + 14 * z), (x_far, cy + 17 * z), (x_near, 198)]), '#c3aa55')
    for fx in (-.9, -.35, .35, .9):
        L.lines(img, [(cx + fx * hw, y1), (cx + fx * 520, H)], '#2a2838', 2)
    img[opening] = view[opening]
    fill(img, L.dilate(opening, 3) & ~opening, '#0f0d18')
    # the light spilling in
    for k, a in ((1.0, .1), (.66, .09), (.4, .09)):
        L.add(img, poly([(x0, y0), (x1, y0), (x1 + 210 * k, H), (x0 - 210 * k, H)]) & ~opening, '#d8c0a0', a)
    return x0, x1, y0, y1


def _walker(img, x, ground, s, T, ph, look, number=False):
    """A player walking away from the camera."""
    step = math.sin((T * 1.6 + ph) * math.tau)
    bob = -abs(step) * .18
    lift_l, lift_r = max(0, step) * .45, max(0, -step) * .45
    J = Ch.pose((x, ground + bob * s), s, hip=(0, -2.9), neck=(step * .05, -5.0), head=(step * .06, -5.95),
                sh_n=(-.95, -4.7), el_n=(-1.35, -3.6 + step * .2), ha_n=(-1.4, -2.55 + step * .4),
                sh_f=(.95, -4.7), el_f=(1.35, -3.6 - step * .2), ha_f=(1.4, -2.55 - step * .4),
                kn_n=(-.5, -1.55 - lift_l * .5), ft_n=(-.55, -.4 - lift_l), kn_f=(.5, -1.55 - lift_r * .5),
                ft_f=(.55, -.4 - lift_r))
    L.blend(img, ellipse(x, ground + .05 * s, s * 1.2, s * .22), '#08060e', .5)
    before = img.copy()
    Ch.body(img, J, s, look, 'back', t=T, number=number)
    # shade the silhouette and rim it with the light ahead
    m = (img != before).any(2)
    L.blend(img, m, '#14122a', .42)
    rim = m & ~L.shift(m, 0, 2)
    L.blend(img, rim, '#ffe8b0', .6)


def tunnel(t, f):
    T = 24.0 + t
    z = L.lerp(1.0, 1.34, t / 2.0)
    img = L.canvas()
    _tunnel(img, z, T)
    at = L.on(f, 2) / 30
    away = t / 2.0
    crew = [(-34, 178, 9.5, .15, 1), (38, 180, 9.5, .65, 3), (-88, 236, 17, .4, 2), (94, 240, 17, .9, 0),
            (0, 286, 27, 0.0, 1)]
    hairs = ('black', 'brown', 'blond', 'black', 'black')
    styles = ('short', 'curly_short', 'short', 'curly_short', 'short')
    for i, (dx, ground, s, ph, skin) in enumerate(crew):
        k = 1 - .16 * away
        look = dict(skin=skin, hair=hairs[i], style=styles[i], kit=Ch.HOME)
        x = 240 + dx * (1 - .12 * away)
        g = 112 + (ground - 112) * (1 - .1 * away)
        _walker(img, x, g, s * k, at, ph, look, number=i == 4)
    bg.vignette(img, .9)
    return img


# ------------------------------------------------------------------ 16. studs
def _stepper(img, x, floor, s, phase_t, far=False, sock=('#f28c28', '#d9661c', '#9c3d17')):
    """One leg stepping: lifted, then slammed down at phase_t = 0 (period 0.5 s)."""
    p = phase_t % .5
    if p < .24:       # planted after the strike
        lift = 0.0
    else:
        k = (p - .24) / .26
        lift = math.sin(min(1, k * 1.18) * math.pi * .62) if k < .85 else (1 - k) / .15 * .9
    ax, ay = x - lift * s * .5, floor - s * .66 - lift * s * .95
    ang = lift * .55
    knee = (ax - s * .25 + lift * s * .5, ay - s * 2.2)
    cols = sock
    if far:
        cols = tuple(mix(c, '#14122a', .55) for c in sock)
    skin = L.SKIN[1]
    hip = (knee[0] - s * .7, knee[1] - s * 2.6)
    Ch.limb(img, [hip, knee], [s * .62, s * .44], skin[:3], ow=2, sd=int(s * .18))
    shorts = ('#324b59', '#1b3644', '#0c1f29') if not far else ('#1b2230', '#141a28', '#0e1220')
    Ch.limb(img, [hip, L.lerp2(hip, knee, .74)], [s * .8, s * .64], shorts, ow=2, sd=int(s * .2))
    Ch.limb(img, [knee, (ax, ay - s * .05)], [s * .48, s * .27], cols, ow=2, sd=int(s * .16))
    L.lines(img, [(knee[0] - s * .46, knee[1] + s * .22), (knee[0] + s * .46, knee[1] + s * .24)],
            '#fbf4d8' if not far else '#6a6478', max(2, int(s * .12)))
    boot_cols = Ch.BOOT if not far else ('#34313f', '#1d1a28', '#17121f')
    Ch.boot(img, ax, ay, s, ang, 1, boot_cols, ow=2)
    return ax, ay, p


def studs(t, f):
    T = 26.0 + t
    img = L.canvas()
    L.gradient(img, 0, 178, ['#181624', '#221f32', '#2e2b40'])
    for x in range(-20, W + 60, 90):
        fill(img, rect(x - int(t * 26), 0, 5, 178), '#141220')
    fill(img, rect(0, 96, W, 14), '#5c2a1c')
    fill(img, rect(0, 110, W, 4), '#6f6448')
    # daylight at the right end
    L.add(img, poly([(W, 20), (W, H), (250, H)]), '#e8c890', .18)
    L.add(img, poly([(W, 80), (W, H), (370, H)]), '#fff0c0', .18)
    L.gradient(img, 178, H, ['#3a3848', '#55505f', '#65626f'])
    rng = random.Random(15)
    for i in range(420):
        x, y = (rng.random() * 620 - t * 60) % 540 - 30, 182 + rng.random() * 88
        fill(img, rect(x, y, 2 + i % 3, 1), '#85828e' if i % 2 else '#34313f')
    L.lines(img, [(0, 178), (W, 178)], '#17121f', 2)
    # far legs, then near
    for x, ph in ((66, .12), (124, .37), (350, .06), (414, .31)):
        _stepper(img, x, 196, 26, T + ph, far=True)
    for i, (x, ph) in enumerate(((176, 0.0), (318, .25))):
        ax, ay, p = _stepper(img, x, 250, 54, T - ph)
        if p < .2:
            L.blend(img, ellipse(ax + 14, 251, 52, 6), '#08060e', .3)
            bg.dust(img, ax + 20, 248, p, 62, '#c9c5bd', 18, seed=i + 2, up=.8)
        if p < .07:
            for j in range(9):
                a = math.pi + j * math.pi / 8
                L.lines(img, [(ax + 14 + math.cos(a) * 58, 249 + math.sin(a) * 20),
                              (ax + 14 + math.cos(a) * 84, 249 + math.sin(a) * 34)], '#fff3c0', 2)
    p = t % .25
    if p < .1:
        img = L.offset(img, 0, round((1 - p / .1) * 4) * (1 if int(p * 60) % 2 == 0 else -1))
    bg.vignette(img, .8)
    return img


# ------------------------------------------------------------------ 17. into the light
def _coach_back(img, x, ground, s, T, walk, raise_k=0.0):
    step = math.sin(T * 1.4 * math.tau) * walk
    bob = -abs(step) * .12
    J = Ch.pose((x, ground + bob * s), s, hip=(0, -2.9), neck=(step * .04, -5.0), head=(step * .05, -5.98),
                sh_n=(-1.0, -4.7), el_n=(-1.5, -3.6 + step * .15), ha_n=(-1.55, -2.55 + step * .25),
                sh_f=(1.0, -4.7), el_f=(L.lerp(1.62, 2.25, raise_k), L.lerp(-3.7 - step * .15, -4.55, raise_k)),
                ha_f=(L.lerp(1.72, 2.2, raise_k), L.lerp(-2.65 - step * .25, -5.9, raise_k)),
                kn_n=(-.5, -1.55), ft_n=(-.55, -.4), kn_f=(.5, -1.55), ft_f=(.55, -.4))
    before = img.copy()
    Ch.body(img, J, s, Ch.COACH_LOOK, 'back', t=T)
    if raise_k > .4:   # the fist closes
        hx, hy = J['ha_f']
        Ch.hand(img, (hx, hy + s * .1), -math.pi / 2 - .1, s * .46, 2, up=(0, 0, 0, 0), fist=True, arm_len=.5,
                ribbon=True, t=T)
    m = (img != before).any(2)
    return J, m


def light(t, f):
    T = 27.0 + t
    flash_at = 1.0
    img = L.canvas()
    if t < flash_at:
        k = L.ease_in(t / flash_at)
        z = 1.5 + k * 2.4
        x0, x1, y0, y1 = _tunnel(img, z, T)
        glare = rect(x0, y0, x1 - x0, y1 - y0)
        L.blend(img, glare, '#fff8e8', .35 + .65 * k)
        for r, a in ((1.9, .12), (1.45, .16), (1.12, .22)):
            L.add(img, ellipse(240, 112 + 10 * z, 62 * z * r, 52 * z * r), '#fff0c0', a * (.4 + k))
        J, m = _coach_back(img, 240, 456 - t * 20, 50 - t * 5, T, 1.0)
        L.blend(img, m, '#0e0c1e', .55)
        L.blend(img, m & (~L.shift(m, 0, 3) | ~L.shift(m, 3, 0) | ~L.shift(m, -3, 0)), '#fff0c0', .4 + .5 * k)
        if t > flash_at - .1:
            L.blend(img, rect(0, 0, W, H), '#fff8e8', (t - flash_at + .1) / .1)
        return img
    a = t - flash_at
    settle = L.ease_out(L.prog(a, 0, 1.0))
    horizon = int(L.lerp(188, 170, settle))
    _stadium_view(img, T, horizon, crowd_rows=14, excite=.9, lights=True, size=1.0)
    for i, x in enumerate((70, 190, 300, 420)):
        bg.beam(img, x, 24, 240 + (x - 240) * .3 + math.sin(T * 3 + i) * 30, 250, 40, '#c8d0ff', .06)
    bg.confetti(img, a + .6, 130, seed=3, fall=40)
    J, m = _coach_back(img, 240, L.lerp(452, 430, settle), L.lerp(45, 40, settle), T, 1 - settle,
                       L.smooth(L.prog(a, .25, .6)))
    L.blend(img, m, '#14122a', .25)
    L.blend(img, m & (~L.shift(m, 0, 2) | ~L.shift(m, 2, 0) | ~L.shift(m, -2, 0)), '#ffe8b0', .65)
    if a < .45:
        L.blend(img, rect(0, 0, W, H), '#fff8e8', (1 - a / .45) ** 1.5)
    bg.vignette(img, .5)
    return img


# ------------------------------------------------------------------ 18. the whistle
def whistle(t, f):
    T = 29.0 + t
    blow = .25
    img = L.canvas()
    push = L.smooth(L.prog(t, 0, 1.0))
    bg.sky(img, ['#0a1830', '#10264a', '#1c3a5c'], 0, H)
    bg.stands(img, 40, 22, ['#37576a', '#25404f', '#9c3d17', '#c3aa55', '#25404f'], T, seed=21, size=1.6,
              excite=.2, dim=('#081428', .55), rate=4)
    rng = random.Random(3)
    for i in range(22):
        x, y, r = rng.randrange(W), rng.randrange(8, 120), 3 + rng.randrange(7)
        L.add(img, ellipse(x - push * 8, y, r), '#c8d8ff' if i % 3 else '#ffd890', .22)
    a = t - blow
    puff = L.smooth(L.prog(t, 0, blow))
    hx = 172 + push * 10
    hy = 128 - (puff * 4 if a < 0 else 4 - min(4, a * 30))
    r = 78
    sk = L.SKIN[1]
    # shoulders and collar of the referee
    shirt = poly([(hx - 140, H), (hx - 100, 226), (hx - 40, 196), (hx + 30, 204), (hx + 84, 232), (hx + 110, H)])
    cel(img, shirt, '#34313f', '#1d1a28', '#55506a', sd=14, ld=5, ow=3)
    cel(img, capsule((hx - 10, hy + 40), (hx - 18, hy + 88), 34, 38), sk[2], sk[3], sk[1], sd=10, ld=4, ow=2)
    for p0, p1 in (((hx - 46, 200), (hx - 14, 228)), ((hx + 30, 206), (hx - 14, 228))):
        L.lines(img, [p0, p1], '#ffd21f', 11)
    fill(img, poly([(hx - 104, 232), (hx - 84, 222), (hx - 90, H), (hx - 112, H)]), '#ffd21f')
    look = dict(skin=1, hair='gray', style='short', kit=Ch.HOME)
    expr = 'closed' if a >= 0 else 'focus'
    Ch.head(img, hx, hy, r, look, 'side', expr)
    for i in range(11):     # combed strands
        x0, y0 = hx - r * .95 + i * r * .13, hy - r * (.35 + .6 * math.sin((i + 1.5) / 13 * math.pi))
        L.lines(img, [(x0, y0), (x0 + r * .16, y0 - r * .12), (x0 + r * .34, y0 - r * .1)],
                L.HAIR['gray'][0] if i % 2 else L.HAIR['gray'][2], 2)
    # cheek full of air
    chk = (hx + .52 * r, hy + .48 * r)
    cr = 13 + puff * 9 - (min(1, max(0, a) / .7) * 11)
    cheek = ellipse(chk[0], chk[1], cr * 1.1, cr)
    fill(img, cheek, sk[1])
    L.lines(img, [(chk[0] - cr, chk[1] + cr * .3), (chk[0] - cr * .4, chk[1] + cr * .92), (chk[0] + cr * .5, chk[1] + cr * .88)], sk[3], 2)
    L.dither(img, ellipse(chk[0] - 2, chk[1] - 2, cr * .6, cr * .45), '#d9503c', .35)
    # the whistle
    wx, wy = hx + r * 1.0, hy + r * .56
    mouth = rect(wx - 8, wy - 7, 30, 15)
    cel(img, mouth, '#b8ccd6', '#7f9aac', '#eef4f6', sd=5, ld=2, ow=2)
    chamber = ellipse(wx + 36, wy + 5, 22, 20) | rect(wx + 18, wy - 8, 30, 14)
    cel(img, chamber, '#b8ccd6', '#556b80', '#eef4f6', sd=8, ld=3, ow=2)
    fill(img, ellipse(wx + 38, wy + 7, 7, 7), '#34313f')
    fill(img, rect(wx + 30, wy - 8, 12, 4), '#17121f')
    fill(img, ellipse(wx + 27, wy - 2, 4, 3), '#ffffff')
    L.lines(img, [(wx + 50, wy + 16), (wx + 60, wy + 46), (wx + 34, wy + 82), (wx - 10, wy + 96), (wx - 40, H)], '#dd3333', 4)
    # fingers holding it
    Ch.hand(img, (wx + 92, wy + 62), math.pi + .72, 30, 1, up=(1, 1, 0, 0), thumb=False, arm_len=8,
            sleeve=('#55506a', '#34313f', '#1d1a28'), spread=.2)
    if a >= 0:
        for i in range(5):
            age = (a * 2.2 + i / 5) % 1.0
            rad = 34 + age * 190
            ring = ellipse(wx + 36, wy - 4, rad, rad * .8) & ~ellipse(wx + 36, wy - 4, rad - 4 + age * 2, rad * .8 - 4 + age * 2)
            ang_ok = (L.xx - (wx + 36)) > np.abs(L.yy - (wy - 4)) * .55
            L.dither(img, ring & ang_ok, '#fff8e8', 1 - age * .85)
        for j, ang in enumerate((-1.15, -.75, -.35)):
            r0, r1 = 40 + (f % 4) * 2, 74 + (f % 4) * 3
            L.lines(img, [(wx + 36 + math.cos(ang) * r0, wy - 4 + math.sin(ang) * r0),
                          (wx + 36 + math.cos(ang) * r1, wy - 4 + math.sin(ang) * r1)], '#ffd21f', 4)
        if a < .35:
            img = L.offset(img, round(math.sin(a * 110) * 5 * (1 - a / .35)), round(math.cos(a * 90) * 3 * (1 - a / .35)))
    bg.vignette(img, .7)
    return img
