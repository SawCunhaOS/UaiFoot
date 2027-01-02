"""Shots 19 to 23: pass, dribble, the strike in slow motion, the keeper and the net."""
import math
import random

import bg
import chars as Ch
import lib as L
from lib import C, OUT, capsule, cel, chain, ellipse, fill, mix, poly, rect

W, H = L.W, L.H

HERO = dict(skin=2, hair='black', style='short', kit=Ch.HOME)
MID = dict(skin=0, hair='blond', style='short', kit=Ch.HOME)
BACK = dict(skin=1, hair='brown', style='curly_short', kit=Ch.AWAY)
BACK2 = dict(skin=3, hair='black', style='short', kit=Ch.AWAY)


def match_bg(img, T, dx, horizon=140, excite=.4, dim=0.0, rows=11, grass=('#3f9656', '#35854a')):
    bg.sky(img, bg.NIGHT, 0, 60)
    for x in (60, 250, 440, 630, 820):
        sx = x - dx * .3
        if -30 < sx < W + 30:
            bg.floodlight(img, sx, 20, 40, True, 1.0)
    bg.stands(img, horizon - rows * 9 - 14, rows, ['#d9661c', '#f28c28', '#ebd999', '#d9661c', '#37576a', '#127765'],
              T, dx=dx * .5, seed=17, excite=excite, flags=5, rate=9, dim=('#141a38', .2 + dim))
    bg.boards(img, horizon - 13, 13, dx * .8, colors=('#0f2c74', '#7a1f4a', '#075a49', '#2c3070', '#7a3e00'))
    bg.pitch(img, horizon, dx=dx * 1.3, colors=grass, band=52)


def _man(img, J, s, look, expr='focus', ground=None, x=None, face=1, t=0.0):
    if ground:
        L.blend(img, ellipse(x, ground, s * 1.9, s * .3), '#06140c', .4)
    Ch.body(img, J, s, look, 'side', expr, face=face, t=t)


# ------------------------------------------------------------------ 19. the pass
def passing(t, f):
    T = 30.0 + t
    cam = L.smooth(L.prog(t, .2, 1.0)) * 210
    img = L.canvas()
    match_bg(img, T, cam, 132, dim=.2)
    at = L.on(f, 2) / 30 - 1.0 + 1.0
    at = L.on(int(round(t * 30)), 2) / 30
    kick = .25
    # the midfielder
    mx, mg = 118 - cam, 252
    stand = dict(lean=.2, legs=((.35, .3), (-.4, .5)), arms=((-.6, .9), (.7, .8)))
    wind = dict(lean=.12, legs=((-1.0, 1.5), (.25, .3)), arms=((1.1, .7), (-1.0, .5)))
    hit = dict(lean=-.05, legs=((.7, .15), (.02, .2)), arms=((-1.0, .6), (1.2, .6)))
    end = dict(lean=-.12, legs=((1.35, .25), (-.1, .12)), arms=((-1.3, .6), (1.5, .6)))
    args = Ch.track(at, [(0, stand), (kick - .1, wind), (kick, hit), (kick + .14, end), (1.0, stand)])
    # a marker arriving too late
    px = L.lerp(262, 212, L.ease_out(L.prog(t, 0, .6))) - cam
    J = Ch.run_cycle(px, 230, 17, at * 2.2, face=-1, lean=.3, amp=.7) if t < .35 else \
        Ch.fk(px, 230, 17, -1, lean=-.05, legs=((1.0, .2), (-.5, .4)), arms=((-1.2, .5), (1.1, .5)))
    _man(img, J, 17, BACK, 'focus', 230, px, -1, T)
    J = Ch.fk(mx, mg, 21, 1, **args)
    _man(img, J, 21, MID, 'focus', mg, mx, 1, T)
    # ball: carried, struck, travels to the winger
    wx = L.lerp(330, 470, L.ease_in(L.prog(t, 0, 1.0))) - cam
    if t < kick:
        bx, by = 157 - cam + math.sin(t * 20) * 2, 242
    else:
        k = L.ease_out(L.prog(t, kick, .96))
        bx = L.lerp(157, wx + cam - 24, k) - cam
        by = 242 - math.sin(min(1, k * 1.15) * math.pi) * 16
    J = Ch.run_cycle(wx, 246, 19.5, at * 2.1 + .3, lean=.3)
    _man(img, J, 19.5, HERO, 'focus', 246, wx, 1, T)
    L.blend(img, ellipse(bx, 252, 12, 3), '#06140c', .4)
    if kick < t < .9:
        for i in range(5):
            fill(img, rect(bx - 60 - i * 9, by - 5 + i * 3, 46 - i * 5, 1), '#eef8ff')
    Ch.ball(img, bx, by, 11, (0, T * 14), 'modern')
    if 0 <= t - kick < .3:
        bg.dust(img, 154 - cam, 250, t - kick, 20, '#a8d080', 10)
    if 0 <= t - kick < .07:
        for j in range(8):
            a = j * math.tau / 8 + .3
            L.lines(img, [(157 - cam + math.cos(a) * 15, 242 + math.sin(a) * 15),
                          (157 - cam + math.cos(a) * 27, 242 + math.sin(a) * 27)], '#fff8e8', 2)
    bg.vignette(img, .5)
    return img


# ------------------------------------------------------------------ 20. the dribble
def dribble(t, f):
    T = 31.0 + t
    img = L.canvas()
    cam = t * 130 + L.smooth(L.prog(t, .5, 1.0)) * 50
    match_bg(img, T, cam + 210, 130, excite=.5, dim=.2)
    at = L.on(int(round(t * 30)), 2) / 30
    s = 25
    run = lambda ph, **kw: Ch.run_cycle(0, 0, s, ph, **kw)
    # hero: runs in, sells the feint, explodes past the other side
    hx = Ch.track(at, [(0, dict(x=96.0)), (.34, dict(x=192.0)), (.52, dict(x=196.0)), (1.0, dict(x=388.0))])['x']
    ground = 250
    feint = dict(lean=-.28, legs=((.95, .4), (-.5, .9)), arms=((-1.4, .5), (1.3, .6)))
    burst = dict(lean=.55, legs=((-.6, 1.4), (.9, .5)), arms=((1.2, 1.2), (-1.1, 1.2)))
    if at < .3:
        J = Ch.run_cycle(hx, ground, s, at * 2.4, lean=.28)
    elif at < .56:
        J = Ch.fk(hx, ground, s, 1, **Ch.track(at, [(.3, dict(lean=.2, legs=((.4, .4), (-.4, .6)),
                                                            arms=((-.6, 1.0), (.6, 1.0)))),
                                                    (.44, feint), (.56, burst)]))
    else:
        J = Ch.run_cycle(hx, ground, s, at * 2.8, lean=.45, amp=1.1)
    # defender: lunges the wrong way and goes down
    dx_ = 292 - (cam - 30) * .5
    stance = dict(lean=.25, legs=((.55, .6), (-.6, .7)), arms=((-.9, .5), (.9, .5)))
    lunge = dict(lean=.5, legs=((1.15, .25), (-.9, 1.0)), arms=((1.2, .4), (1.7, .3)))
    fall = dict(lean=1.25, legs=((.2, 1.4), (-1.0, 1.1)), arms=((1.7, .3), (2.2, .2)))
    dargs = Ch.track(at, [(0, stance), (.4, stance), (.56, lunge), (.85, fall)])
    D = Ch.fk(dx_, 242, 24, -1, **dargs)
    behind = at >= .52
    L.blend(img, ellipse(dx_, 242, 42, 6), '#06140c', .4)
    Ch.body(img, D, 24, BACK2, 'side', 'shout' if at > .6 else 'focus', face=-1, t=T)
    # ball path
    if t < .3:
        bx, by = hx + 40 + abs(math.sin(t * 15)) * 10, 250
    elif t < .5:
        k = L.prog(t, .3, .5)
        bx, by = hx + L.lerp(45, 66, k), 250 - math.sin(k * math.pi) * 5
    elif t < .72:   # slipped between the defender's legs
        k = L.ease_out(L.prog(t, .5, .72))
        bx, by = L.lerp(262, 378, k), 250
    else:
        bx, by = max(378, hx + 48), 249
    L.blend(img, ellipse(bx, 260, 14, 3), '#06140c', .4)
    if behind:
        Ch.ball(img, bx, by, 12, (0, T * 15), 'modern')
    L.blend(img, ellipse(hx, ground + 6, 42, 6), '#06140c', .4)
    Ch.body(img, J, s, HERO, 'side', 'focus', t=T)
    if not behind:
        Ch.ball(img, bx, by, 12, (0, T * 15), 'modern')
    if .5 <= t < .85:
        bg.dust(img, hx - 40, 248, t - .5, 40, '#b8e090', 16)
        for i in range(8):
            y = 150 + i * 12
            fill(img, rect(hx - 120 - i * 7 % 40, y, 60, 1), '#eef8ff')
    if t > .7:
        k = (t - .7)
        for i in range(3):
            a = t * 12 + i * math.tau / 3
            x, y = D['head'][0] + math.cos(a) * 24, D['head'][1] - 22 + math.sin(a) * 6
            L.lines(img, [(x - 3, y), (x + 3, y)], '#ffd21f', 2)
            L.lines(img, [(x, y - 3), (x, y + 3)], '#ffd21f', 2)
    bg.vignette(img, .5)
    return img


# ------------------------------------------------------------------ 21. slow motion: eyes, then boot
def shot(t, f):
    T = 32.0 + t
    img = L.canvas()
    if t < .42:
        k = t / .42
        bg.sky(img, ['#0a0c20', '#141838', '#262a58'], 0, H)
        rng = random.Random(5)
        for i in range(60):
            x, y = (rng.random() * 560 - t * 26) % 520 - 20, rng.random() * H
            L.blend(img, ellipse(x, y, 4 + rng.random() * 12), ('#d9661c', '#ebd999', '#37576a', '#c8d0ff')[i % 4],
                    .22 + rng.random() * .2)
        hx, hy, r = 214 + k * 22, 140, 104
        shoulders = poly([(hx - 190, H), (hx - 112, 230), (hx - 34, 214), (hx + 60, 236), (hx + 96, H)])
        cel(img, shoulders, Ch.HOME['shirt'][1], Ch.HOME['shirt'][2], Ch.HOME['shirt'][0], sd=18, ld=6, ow=3,
            ldir=(1, -1))
        cel(img, capsule((hx - 16, hy + 50), (hx - 38, hy + 108), 44, 52), L.SKIN[2][1], L.SKIN[2][2], None, sd=16, ow=3)
        L.lines(img, [(hx - 86, 236), (hx - 38, 252), (hx + 22, 238)], Ch.HOME['trim'][0], 9)
        Ch.head(img, hx, hy, r, HERO, 'side', 'focus', gaze=(1, .2))
        # drops of sweat flying back slowly, breath in front
        for i in range(5):
            x = hx - 60 - i * 26 - t * 40
            y = hy - 84 + i * i * 7 + t * 24
            drop = ellipse(x, y, 4, 5) | poly([(x - 3, y - 2), (x + 7, y - 9), (x + 3, y + 1)])
            cel(img, drop, '#c8e8f8', '#7fb0d0', '#ffffff', sd=2, ld=1)
        for i in range(5):
            L.dither(img, ellipse(hx + 132 + i * 13 + t * 46, hy + 62 - i * 3 + math.sin(i) * 7, 7 + i * 3), '#e8eeff',
                     .45 - i * .07)
        bg.vignette(img, 1.0)
        return img
    a = t - .42          # the boot, contact at a = .33
    hit = .33
    match_bg(img, 32.0 + a * .2, 0, 150, excite=.1, dim=.35, rows=13)
    L.blend(img, rect(0, 0, W, H), '#0a0c22', .25)
    wind = L.prog(a, 0, hit)
    sw = wind ** 1.6
    ang = L.lerp(1.1, -.05, sw)
    ax, ay = L.lerp(70, 196, sw), L.lerp(66, 184, sw)
    bx, by, sq = 302, 208, 1.0
    if a > hit:
        k = a - hit
        ax, ay, ang = 196 + k * 150, 184 - k * 90, -.05 - k * 1.4
        sq = 1.0 + max(0, .18 - k) * 2.4
        bx, by = 302 + max(0, k - .08) * 520, 208 - max(0, k - .08) * 330
    L.blend(img, ellipse(302, 256, 54, 8), '#06140c', .5)
    Ch.limb(img, [(ax - 74, ay - 150), (ax - 4, ay - 10)], [34, 19], L.SKIN[2][:3], ow=3, sd=12)
    Ch.limb(img, [(ax - 34, ay - 70), (ax - 4, ay - 6)], [28, 23], Ch.HOME['socks'], ow=3, sd=10)
    L.lines(img, [(ax - 58, ay - 58), (ax - 10, ay - 82)], Ch.HOME['trim'][0], 7)
    Ch.boot(img, ax, ay, 66, ang, 1, ('#fbf4d8', '#e0dcc8', '#a8a4b4'), ow=3)
    ca, sa = math.cos(ang), math.sin(ang)
    L.lines(img, [(ax - 18 * ca - 8 * sa, ay - 18 * sa + 8 * ca), (ax + 40 * ca - 22 * sa, ay + 40 * sa + 22 * ca)], '#d9661c', 7)
    # ghost trail of the swing
    if a < hit:
        for i in range(6):
            L.lines(img, [(ax - 96 - i * 11, ay - 62 + i * 8), (ax - 48 - i * 5, ay + 4 + i * 5)], '#c8d0ff', 1)
    Ch.ball(img, bx, by, 48, (0, .5 + max(0, a - hit) * 9), 'modern', squash=1 / sq, ang=-.5)
    if a > hit:
        k = a - hit
        for i in range(16):
            ang_ = i * math.tau / 16
            r0 = 60 + k * 500
            L.lines(img, [(302 + math.cos(ang_) * r0, 208 + math.sin(ang_) * r0 * .8),
                          (302 + math.cos(ang_) * (r0 + 40), 208 + math.sin(ang_) * (r0 + 40) * .8)], '#eef8ff', 3)
        rng = random.Random(4)
        for i in range(30):
            an = rng.uniform(-3.0, .1)
            v = 120 + rng.random() * 260
            x, y = 300 + math.cos(an) * v * k, 238 + math.sin(an) * v * k * .7
            fill(img, rect(x, y, 3, 3), '#88c860' if i % 2 else '#c8f090')
        if k < .066:
            flat = L.canvas('#1b1e48')
            burst = []
            for i in range(30):
                an = i * math.tau / 30
                rr = 300 if i % 2 else 78 + (i % 4) * 14
                burst.append((290 + math.cos(an) * rr, 206 + math.sin(an) * rr * .8))
            fill(flat, poly(burst), '#eef8ff')
            black = L.canvas('#000000')
            Ch.limb(black, [(ax - 74, ay - 150), (ax - 4, ay - 10)], [34, 19], ('#ffffff',) * 3, ow=0, sd=1)
            Ch.boot(black, ax, ay, 66, ang, 1, ('#ffffff',) * 3, ow=1)
            sil = black.sum(2) > 0
            fill(flat, L.dilate(sil, 2), '#eef8ff')
            fill(flat, sil, '#1b1e48')
            Ch.ball(flat, bx, by, 48, (0, .5), 'modern', squash=1 / sq, ang=-.5)
            img = flat
        if k < .25:
            img = L.offset(img, round(math.sin(k * 100) * 6 * (1 - k * 4)), round(math.cos(k * 83) * 4 * (1 - k * 4)))
    bg.vignette(img, .9)
    return img


# ------------------------------------------------------------------ 22. the flight
def _path(k, gx):
    e = k * .85 + .15 * L.ease_out(k)
    return L.lerp(20, gx + 34, e), 200 - math.sin(e * math.pi * .62) * 142 + e * 8


def flight(t, f):
    T = 33.0 + t
    img = L.canvas()
    cam = L.smooth(L.prog(t, 0, 1.0)) * 54
    match_bg(img, 33.0 + t * .15, 500 + cam, 150, excite=.0, dim=.15)
    # the whole stadium holds its breath: everything behind the action dims
    L.blend(img, rect(0, 0, W, H), '#06081a', .34 * L.prog(t, 0, .35))
    gx = 318 - cam
    top = 52
    # goal seen three-quarters: posts, bar and net
    net = '#9ca0c8'
    for i in range(0, 15):
        y = top + i * 14
        L.lines(img, [(gx, y), (gx + 74, y + 18 - i * 2.5), (W + 40, y + 16 - i * 2.5)], net, 1)
    for i in range(0, 15):
        x = gx + i * 14
        L.lines(img, [(x, top + min(i * 3, 18)), (x, 248 - min(i * 3, 18))], net, 1)
    cel(img, capsule((gx, top), (gx + 74, top + 18), 3) | capsule((gx + 74, top + 18), (W + 40, top + 16), 3),
        '#c9c5d8', '#85828e', None, sd=2)
    # keeper: crouch, take off, full stretch just under the ball
    d = L.smooth(L.prog(t, .18, .9))
    s = 25
    kx = L.lerp(gx - 8, gx - 62, d)
    ky = L.lerp(214, 146, math.sin(d * math.pi * .64))
    L.blend(img, ellipse(kx, 254, 46 - d * 16, 6), '#04060e', .5)
    keeper = dict(skin=1, hair='red', style='short', kit=Ch.KEEPER)
    if d < .06:
        J = Ch.fk(gx - 8, 252, s, -1, lean=.35, legs=((.7, 1.0), (-.5, 1.1)), arms=((.6, 1.0), (1.1, .8)))
        Ch.body(img, J, s, keeper, 'side', 'focus', face=-1, t=T)
    else:
        a = d * .98
        ux, uy = -math.sin(a), -math.cos(a)        # body axis, head first toward the ball
        px, py = -uy, ux

        def P(along, across=0.0):
            return (kx + (ux * along + px * across) * s, ky + (uy * along + py * across) * s)

        J = dict(hip=P(-1.0), neck=P(1.0), head=P(1.9, .15), sh_n=P(.75, .45), el_n=P(1.75, 1.15), ha_n=P(2.9, 1.0),
                 sh_f=P(.8, -.45), el_f=P(1.9, -.7), ha_f=P(3.05, -.45), hp_n=P(-1.05, .22), kn_n=P(-2.15, .72),
                 ft_n=P(-3.3, .55), hp_f=P(-1.05, -.22), kn_f=P(-2.3, -.3), ft_f=P(-3.5, -.62), ba_n=.7, ba_f=.7)
        Ch.body(img, J, s, keeper, 'side', 'shout' if t > .5 else 'focus', face=-1, t=T)
        for arm in ('ha_f', 'ha_n'):
            x, y = J[arm]
            cel(img, ellipse(x, y, s * .38, s * .34), '#fbf4d8', '#b4b2c2', '#ffffff', sd=3)
    # the ball and its trail of after-images
    k = L.prog(t, 0, 1.0)
    bx, by = _path(k, gx)
    for i in range(8, 0, -1):
        x, y = _path(max(0, k - i * .032), gx)
        L.add(img, ellipse(x, y, 17 - i * 1.5), '#a8c8ff', .34 - i * .035)
    for i in range(5):
        x, y = _path(max(0, k - .1 - i * .015), gx)
        x2, y2 = _path(max(0, k - .3 - i * .02), gx)
        L.lines(img, [(x, y - 10 + i * 5), (x2, y2 - 10 + i * 5)], '#eef8ff', 1)
    Ch.ball(img, bx, by, 18, (T * 2, T * 5), 'modern')
    # the posts in front
    cel(img, capsule((gx, top), (gx, 254), 5), '#fbf4d8', '#a8a4b4', '#ffffff', sd=4, ld=2, ow=2)
    cel(img, capsule((gx, top), (W + 40, top - 5), 5), '#fbf4d8', '#a8a4b4', '#ffffff', sd=4, ld=2, ow=2)
    bg.vignette(img, .9)
    return img


# ------------------------------------------------------------------ 23. the net
def net(t, f):
    T = 34.0 + t
    img = L.canvas()
    match_bg(img, T, 700, 190, excite=.95, rows=15, grass=('#46a860', '#3a9652'))
    L.blend(img, rect(0, 0, W, H), '#10143a', .2)
    hit = (322, 112)
    push = math.exp(-t * 2.6) * (1 + .35 * math.cos(t * 24))
    amt = L.ease_out(L.prog(t, 0, .09)) * push

    def warp(x, y):
        dx, dy = x - hit[0], y - hit[1]
        d = math.hypot(dx, dy)
        g = math.exp(-(d / 92.0) ** 2) * amt
        wave = math.sin(d / 15.0 - t * 26) * math.exp(-t * 3) * 3
        return (x + 74 * g - dx * .34 * g + wave * .5, y - 20 * g - dy * .34 * g + wave)

    step = 22
    for ix in range(-1, W // step + 3):
        L.lines(img, [warp(ix * step, y) for y in range(-10, H + 20, 9)], '#eceaf8', 1)
    for iy in range(-1, H // step + 3):
        L.lines(img, [warp(x, iy * step) for x in range(-10, W + 20, 9)], '#eceaf8', 1)
    # the ball in the pocket of the net, then dropping
    k = L.ease_out(L.prog(t, 0, .09))
    bx = L.lerp(150, hit[0] + 34, k) - L.smooth(L.prog(t, .18, .9)) * 44
    by = L.lerp(146, hit[1] - 8, k) + L.ease_in(L.prog(t, .3, .85)) * 122 - abs(math.sin(L.prog(t, .85, 1.0) * math.pi)) * 14
    if t < .2:
        for i in range(9):
            fill(img, rect(bx - 150 - i * 13 % 60, by - 30 + i * 7, 96, 2 if i % 3 == 0 else 1), '#fff8e8')
    Ch.ball(img, bx, by, 31, (T * 3, T * (9 - t * 6)), 'modern', squash=1.0 if t > .16 else .82)
    # post and bar up close
    cel(img, capsule((444, -20), (444, H + 20), 13), '#fbf4d8', '#a8a4b4', '#ffffff', sd=9, ld=4, ow=3)
    cel(img, capsule((-20, 14), (444, 14), 11), '#fbf4d8', '#a8a4b4', '#ffffff', sd=7, ld=3, ow=3)
    if t < .06:
        burst = []
        for i in range(32):
            a = i * math.tau / 32
            r = 330 if i % 2 else 80 + (i % 4) * 16
            burst.append((hit[0] + math.cos(a) * r, hit[1] + math.sin(a) * r * .8))
        fill(img, poly(burst), '#fff8e8')
        Ch.ball(img, bx, by, 34, (T * 3, T * 9), 'modern', squash=.72)
    elif t < .12:
        lum = img.astype(int).sum(2)
        inv = L.canvas('#d9661c')
        fill(inv, lum > 420, '#fff8e8')
        fill(inv, lum < 180, '#2c1a2c')
        img = inv
    if .12 <= t < .45:
        bg.speed_lines(img, T, 30, '#fff3c0', focus=(bx, by))
    if t > .12:
        bg.confetti(img, t, 150, seed=11, fall=30, burst=(hit[0], hit[1], t - .12))
    if t < .6:
        amp = (1 - t / .6) * 9
        img = L.offset(img, round(math.sin(t * 93) * amp), round(math.cos(t * 71) * amp * .8))
    return img
