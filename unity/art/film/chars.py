"""Hand-built characters for the film shots: heads, mid-size bodies, hands, boots and the ball."""
import math

import numpy as np

import lib as L
from lib import C, OUT, capsule, cel, chain, ellipse, fill, mix, poly

# ---------------------------------------------------------------- looks
def tones(light, mid, dark):
    return (light, mid, dark)


HOME = dict(shirt=('#f28c28', '#d9661c', '#9c3d17'), trim=('#fbf4d8', '#ebd999', '#c3aa55'),
            shorts=('#324b59', '#1b3644', '#0c1f29'), socks=('#f28c28', '#d9661c', '#9c3d17'))
AWAY = dict(shirt=('#2f9c8a', '#127765', '#075245'), trim=('#fbf4d8', '#e8e4d8', '#b4b2c2'),
            shorts=('#fbf7ee', '#dcd8cc', '#a8a4b4'), socks=('#2f9c8a', '#127765', '#075245'))
KEEPER = dict(shirt=('#b6d94a', '#86ad2c', '#58771e'), trim=('#3a3a44', '#26262e', '#17121f'),
              shorts=('#3a3a44', '#26262e', '#17121f'), socks=('#b6d94a', '#86ad2c', '#58771e'))
COACH = dict(shirt=('#37576a', '#25404f', '#142c38'), trim=('#d9943a', '#b85e00', '#7a3e00'),
             shorts=('#2c4250', '#1b303c', '#0f2029'), socks=('#2c4250', '#1b303c', '#0f2029'))
KID = dict(shirt=('#fff1b8', '#ebd999', '#c3aa55'), trim=('#d57f24', '#b85e00', '#7f4100'),
           shorts=('#77993a', '#58771e', '#3a5011'), socks=None)
BOOT = ('#6d6a7e', '#34313f', '#1d1a28')
FITA = ('#ff8a1e', '#1f9e55')   # the wrist ribbon that ties the kid to the coach

PERSON = dict(skin=1, hair='black', style='short', kit=HOME)
KID_LOOK = dict(skin=2, hair='black', style='curly', kit=KID, fita=True, studs=False)
COACH_LOOK = dict(skin=2, hair='black', style='curly_short', kit=COACH, fita=True)


# ---------------------------------------------------------------- heads
def hair_mask(cx, cy, r, style, view, t=0.0):
    m = L.empty()
    sway = math.sin(t * 9) * 0.06 * r
    if style in ('curly', 'curly_short'):
        big = 1.0 if style == 'curly' else 0.8
        if view == 'side':
            spots = [(-0.1, -0.85, .5), (0.35, -0.82, .42), (0.68, -0.6, .3), (-0.55, -0.65, .5),
                     (-0.85, -0.2, .48), (-0.8, 0.28, .38), (-0.3, -0.5, .6), (0.05, -0.75, .55)]
        elif view == 'front':
            spots = [(-0.65, -0.55, .45), (0.65, -0.55, .45), (-0.3, -0.85, .45), (0.3, -0.85, .45),
                     (0.0, -0.95, .42), (-0.85, -0.15, .34), (0.85, -0.15, .34), (0.0, -0.7, .45)]
        else:
            spots = [(-0.65, -0.5, .5), (0.65, -0.5, .5), (-0.3, -0.8, .5), (0.3, -0.8, .5), (0.0, -0.9, .45),
                     (-0.75, 0.05, .42), (0.75, 0.05, .42), (0.0, -0.2, .9), (-0.4, 0.3, .42), (0.4, 0.3, .42),
                     (0.0, 0.4, .4)]
        for x, y, s in spots:
            m |= ellipse(cx + x * r + sway * (y < -0.6), cy + y * r, s * r * big)
    elif style == 'short':
        if view == 'side':
            m = poly([(cx - .95 * r, cy + .35 * r), (cx - 1.08 * r, cy - .35 * r), (cx - .6 * r, cy - 1.0 * r),
                      (cx + .2 * r, cy - 1.18 * r), (cx + .85 * r, cy - .85 * r), (cx + .95 * r, cy - .5 * r),
                      (cx + .35 * r, cy - .55 * r), (cx + .05 * r, cy - .3 * r), (cx - .25 * r, cy - .25 * r),
                      (cx - .4 * r, cy + .3 * r)])
        elif view == 'front':
            m = (ellipse(cx, cy - .35 * r, .95 * r, .8 * r) & (L.yy < cy - .45 * r)) \
                | capsule((cx - .8 * r, cy - .45 * r), (cx - .82 * r, cy + .05 * r), .14 * r) \
                | capsule((cx + .8 * r, cy - .45 * r), (cx + .82 * r, cy + .05 * r), .14 * r)
        else:
            m = ellipse(cx, cy - .15 * r, .98 * r, 1.0 * r) & (L.yy < cy + .55 * r)
    elif style == 'long':
        if view == 'side':
            m = poly([(cx + .95 * r, cy - .45 * r), (cx + .5 * r, cy - 1.12 * r), (cx - .45 * r, cy - 1.15 * r),
                      (cx - 1.1 * r, cy - .4 * r), (cx - 1.2 * r - sway, cy + .5 * r),
                      (cx - 1.75 * r - sway * 2, cy + 1.25 * r), (cx - .85 * r, cy + 1.05 * r),
                      (cx - .35 * r, cy + .25 * r), (cx - .1 * r, cy - .45 * r), (cx + .45 * r, cy - .55 * r)])
        elif view == 'front':
            m = (ellipse(cx, cy - .2 * r, 1.08 * r, 1.0 * r) & (L.yy < cy - .4 * r)) \
                | capsule((cx - .82 * r, cy - .4 * r), (cx - .95 * r - sway, cy + 1.0 * r), .28 * r, .2 * r) \
                | capsule((cx + .82 * r, cy - .4 * r), (cx + .95 * r - sway, cy + 1.0 * r), .28 * r, .2 * r)
        else:
            m = ellipse(cx, cy - .1 * r, 1.05 * r, 1.05 * r) | poly(
                [(cx - 1.0 * r, cy), (cx + 1.0 * r, cy), (cx + .85 * r + sway, cy + 1.4 * r),
                 (cx - .85 * r + sway, cy + 1.4 * r)])
    elif style == 'bald':
        pass
    return m


def _eye(img, x, y, r, expr, look=(0, 0), side=False):
    """Eye centred at x,y for a head of radius r."""
    w = max(1.5, r * (0.14 if side else 0.19))
    h = max(2.0, r * 0.17)
    if expr == 'closed':
        L.lines(img, [(x - w, y), (x, y + max(1, r * .06)), (x + w, y)], OUT, max(1, int(r / 14)))
        return
    if expr in ('smile', 'shout'):
        L.lines(img, [(x - w, y + h * .35), (x, y - h * .35), (x + w, y + h * .35)], OUT, max(1, int(r / 11)))
        return
    if r < 12:
        fill(img, L.rect(x - 1, y - 1, 2, 3), OUT)
        return
    narrow = 0.62 if expr == 'focus' else 1.0
    white = ellipse(x, y, w, h * narrow)
    img[L.dilate(white) & ~white] = C(OUT)
    fill(img, white, WHITE_EYE)
    iris = ellipse(x + look[0] * w * .35, y + look[1] * h * .3, w * .62, h * .85) & white
    fill(img, iris, '#4a2a1c')
    pupil = ellipse(x + look[0] * w * .35, y + look[1] * h * .3, w * .32, h * .5) & white
    fill(img, pupil, OUT)
    if r >= 16:
        L.dot(img, x + look[0] * w * .35 - w * .35, y - h * .45, '#ffffff', 2 if r >= 30 else 1)
    L.lines(img, [(x - w - 1, y - h * narrow * .75), (x, y - h * narrow - 1), (x + w + 1, y - h * narrow * .7)],
            OUT, max(1, int(r / 13)))


WHITE_EYE = '#fbf7ee'


def head(img, cx, cy, r, look, view='side', expr='calm', flip=False, gaze=(1, 0), t=0.0, tilt=0.0):
    """Head of radius r centred at cx, cy. view: side (faces right unless flip), front, back."""
    if flip and view == 'side':
        tmp = img[:, ::-1].copy()
        head(tmp, L.W - cx, cy, r, look, view, expr, False, gaze, t, tilt)
        img[:] = tmp[:, ::-1]
        return
    sk = SKIN = L.SKIN[look['skin']]
    hair = L.HAIR[look['hair']]
    style = look['style']
    hm = hair_mask(cx, cy, r, style, view, t)
    if style == 'long' and view == 'front':
        back = ellipse(cx, cy + .2 * r, 1.15 * r, 1.3 * r) & (L.yy > cy - .4 * r)
        cel(img, back, hair[2], None, None)
    if view == 'side':
        face = ellipse(cx - .05 * r, cy - .05 * r, .93 * r, .95 * r) | poly(
            [(cx + .1 * r, cy - .9 * r), (cx + .72 * r, cy - .62 * r), (cx + .88 * r, cy - .2 * r),
             (cx + .86 * r, cy + .02 * r), (cx + 1.1 * r, cy + .24 * r), (cx + 1.06 * r, cy + .34 * r),
             (cx + .88 * r, cy + .38 * r), (cx + .92 * r, cy + .52 * r), (cx + .83 * r, cy + .6 * r),
             (cx + .84 * r, cy + .84 * r), (cx + .66 * r, cy + 1.0 * r), (cx + .3 * r, cy + .98 * r),
             (cx - .25 * r, cy + .7 * r), (cx - .4 * r, cy)])
        cel(img, face, sk[1], sk[2], sk[0] if r >= 14 else None, sd=max(1, int(r * .16)), ld=max(1, int(r * .08)),
            ldir=(1, -1), ow=1 if r < 30 else 2)
        # blush and nose
        if r >= 20:
            L.dither(img, ellipse(cx + .55 * r, cy + .3 * r, .2 * r, .12 * r), '#d9664e', .35)
        # mouth
        mx, my = cx + .74 * r, cy + .62 * r
        if expr == 'shout':
            mouth = poly([(cx + .9 * r, cy + .47 * r), (cx + .5 * r, cy + .55 * r), (cx + .62 * r, cy + .88 * r),
                          (cx + .86 * r, cy + .82 * r)])
            cel(img, mouth, '#5a1420', None, None)
            fill(img, mouth & ellipse(cx + .68 * r, cy + .88 * r, .18 * r, .14 * r), '#c8485a')
        elif expr == 'smile':
            L.lines(img, [(mx - .22 * r, my - .03 * r), (mx, my + .08 * r), (cx + .9 * r, cy + .52 * r)], OUT,
                    max(1, int(r / 14)))
        elif expr == 'blow':
            cel(img, ellipse(cx + .9 * r, cy + .55 * r, .1 * r, .1 * r), '#5a1420', None, None)
        else:
            L.lines(img, [(mx - .08 * r, my), (cx + .9 * r, cy + .57 * r)], sk[3], max(1, int(r / 16)))
        _eye(img, cx + .54 * r, cy - .04 * r, r, expr, gaze, side=True)
        brow_y = cy - (.34 if expr not in ('focus', 'shout') else .28) * r
        tip = .08 * r if expr == 'focus' else -.08 * r if expr == 'shout' else 0
        L.lines(img, [(cx + .34 * r, brow_y - tip * .5), (cx + .58 * r, brow_y - .05 * r),
                      (cx + .82 * r, brow_y + tip)], hair[2], max(1, int(r / 9)))
        cel(img, hm, hair[1], hair[2], hair[0], sd=max(1, int(r * .18)), ld=max(1, int(r * .1)), ldir=(1, -1))
        if r >= 10:
            ear = ellipse(cx - .18 * r, cy + .16 * r, .19 * r, .25 * r)
            cel(img, ear, sk[1], sk[2], None, sd=max(1, int(r * .08)))
            if r >= 18:
                L.lines(img, [(cx - .18 * r, cy + .05 * r), (cx - .12 * r, cy + .18 * r),
                              (cx - .2 * r, cy + .26 * r)], sk[3], 1)
    elif view == 'front':
        for s in (-1, 1):
            cel(img, ellipse(cx + s * .86 * r, cy + .12 * r, .18 * r, .24 * r), sk[1], sk[2], None)
        face = ellipse(cx, cy - .08 * r, .88 * r, .96 * r) | poly(
            [(cx - .82 * r, cy + .1 * r), (cx - .5 * r, cy + .82 * r), (cx - .18 * r, cy + 1.02 * r),
             (cx + .18 * r, cy + 1.02 * r), (cx + .5 * r, cy + .82 * r), (cx + .82 * r, cy + .1 * r)])
        cel(img, face, sk[1], sk[2], sk[0], sd=max(1, int(r * .15)), ld=max(1, int(r * .08)),
            ow=1 if r < 30 else 2)
        if r >= 20:
            for s in (-1, 1):
                L.dither(img, ellipse(cx + s * .5 * r, cy + .38 * r, .2 * r, .12 * r), '#d9664e', .4)
        L.lines(img, [(cx + .02 * r, cy + .05 * r), (cx + .12 * r, cy + .32 * r), (cx - .04 * r, cy + .35 * r)],
                sk[2], max(1, int(r / 14)))
        my = cy + .62 * r
        if expr == 'shout':
            mouth = poly([(cx - .36 * r, my - .12 * r), (cx + .36 * r, my - .12 * r), (cx + .2 * r, my + .26 * r),
                          (cx - .2 * r, my + .26 * r)])
            cel(img, mouth, '#5a1420', None, None)
            fill(img, mouth & L.rect(cx - .3 * r, my - .12 * r, .6 * r, .1 * r), '#fbf7ee')
            fill(img, mouth & ellipse(cx, my + .26 * r, .2 * r, .14 * r), '#c8485a')
        elif expr == 'smile':
            mouth = poly([(cx - .3 * r, my - .06 * r), (cx + .3 * r, my - .06 * r), (cx + .14 * r, my + .14 * r),
                          (cx - .14 * r, my + .14 * r)])
            cel(img, mouth, '#fbf7ee', None, None)
        else:
            L.lines(img, [(cx - .18 * r, my), (cx + .18 * r, my)], sk[3], max(1, int(r / 14)))
        for s in (-1, 1):
            _eye(img, cx + s * .38 * r, cy - .04 * r, r, expr, gaze)
            lift = {'focus': .1, 'shout': -.1, 'wow': -.14}.get(expr, 0) * r
            L.lines(img, [(cx + s * .18 * r, cy - .32 * r + lift), (cx + s * .38 * r, cy - .38 * r),
                          (cx + s * .6 * r, cy - .34 * r - lift * .4)], hair[2], max(1, int(r / 9)))
        cel(img, hm, hair[1], hair[2], hair[0], sd=max(1, int(r * .16)), ld=max(1, int(r * .1)))
    else:  # back
        for s in (-1, 1):
            cel(img, ellipse(cx + s * .9 * r, cy + .18 * r, .17 * r, .24 * r), sk[1], sk[2], None)
        skull = ellipse(cx, cy, .92 * r, r)
        cel(img, skull, hair[1] if style != 'bald' else sk[1], None, None)
        cel(img, hm, hair[1], hair[2], hair[0], sd=max(2, int(r * .22)), ld=max(1, int(r * .1)))
    if style == 'short' and r >= 40:
        ys, xs = np.nonzero(hm)
        if len(ys):
            rng = np.random.RandomState(3)
            for i in rng.choice(len(ys), int(r * .5), replace=False):
                x, y = xs[i], ys[i]
                L.lines(img, [(x, y), (x + r * .07, y - r * .05), (x + r * .16, y - r * .04)],
                        hair[0] if i % 2 else hair[2], 2)
    if style in ('curly', 'curly_short') and r >= 16:
        rng = np.random.RandomState(7)
        spots = rng.rand(int(r * 1.6), 2)
        ys, xs = np.nonzero(hm)
        if len(ys):
            for u, v in spots:
                i = int(u * len(ys))
                x, y = xs[i], ys[i]
                L.lines(img, [(x - 1, y), (x, y - 1), (x + 2, y)], hair[0] if v > .6 else hair[2], 1)


# ---------------------------------------------------------------- boots, hands
def boot(img, ax, ay, s, ang=0.0, face=1, colors=BOOT, studs=True, ow=1):
    """Boot hanging from the ankle (ax, ay). s = length unit. ang in radians, positive tips the toe down."""
    ca, sa = math.cos(ang), math.sin(ang)

    def P(x, y):
        return (ax + face * (x * ca - y * sa) * s, ay + (x * sa + y * ca) * s)

    body = poly([P(-.38, -.22), P(.18, -.24), P(.42, .04), P(.92, .16), P(1.08, .34), P(1.02, .48),
                 P(-.4, .48), P(-.48, .18)])
    cel(img, body, colors[1], colors[2], colors[0], sd=max(1, int(s * .12)), ld=max(1, int(s * .06)),
        ldir=(face, -1), ow=ow)
    L.lines(img, [P(-.42, .38), P(1.05, .38)], '#d8d4c8', max(1, int(s * .08)))
    for i in range(3):
        L.lines(img, [P(.12 + i * .16, -.12 + i * .07), P(.28 + i * .16, -.16 + i * .1)], '#d8d4c8',
                max(1, int(s * .06)))
    if studs and s >= 8:
        for x in (-.28, .12, .58, .9):
            cel(img, poly([P(x - .08, .5), P(x + .08, .5), P(x + .05, .66), P(x - .05, .66)]), '#c3c0d0', '#6d6a7e',
                None, sd=1, ow=1)


def limb(img, pts, radii, colors, ow=1, far=False, sd=None, split=None, split_colors=None):
    """Arm or leg along joints; split=(t, colours) repaints the part after a fraction of the chain."""
    m = chain(pts, radii)
    base, shade, light = (colors[1], colors[2], colors[0]) if not far else (colors[2], mix(colors[2], OUT, .35), None)
    sd = sd or max(1, int(max(radii) * .6))
    cel(img, m, base, shade, light, sd=sd, ld=max(1, sd // 2), ow=ow)
    return m


def fita(img, wrist, elbow, r, t=0.0):
    """Two-colour ribbon tied around the wrist, ends fluttering."""
    dx, dy = wrist[0] - elbow[0], wrist[1] - elbow[1]
    n = math.hypot(dx, dy) or 1
    dx, dy = dx / n, dy / n
    px, py = -dy, dx
    w = max(1.0, r * .32)
    for k, col in enumerate(FITA):
        c = (wrist[0] - dx * (r * .35 + k * w * 1.4), wrist[1] - dy * (r * .35 + k * w * 1.4))
        L.lines(img, [(c[0] - px * r * 1.02, c[1] - py * r * 1.02), (c[0] + px * r * 1.02, c[1] + py * r * 1.02)], col,
                max(1, int(w * 1.4)))
    knot = (wrist[0] - dx * r * .6 + px * r, wrist[1] - dy * r * .6 + py * r)
    for k, col in enumerate(FITA):
        sway = math.sin(t * 11 + k * 2) * r * .4
        L.lines(img, [knot, (knot[0] + r * .3 * k + sway * .5, knot[1] + r * .8),
                      (knot[0] + r * .7 * k + sway, knot[1] + r * 1.7)], col, max(1, int(w)))


def _cuff(img, a, b, k, half, s, colors, far):
    """A flat band across a sleeve or sock (a rounded segment here reads as a ball joint)."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    n = math.hypot(dx, dy) or 1
    px, py = -dy / n * half, dx / n * half
    x, y = L.lerp(a[0], b[0], k), L.lerp(a[1], b[1], k)
    L.lines(img, [(x - px, y - py), (x + px, y + py)], colors[2] if far else colors[1], max(1, int(s * .11)))


# ---------------------------------------------------------------- mid-size body
def body(img, J, s, look, view='side', expr='calm', face=1, gaze=(1, 0), t=0.0, ball_hook=None, number=False):
    """J: joints in screen pixels: head, neck, hip, sh_n/sh_f (or sh_l/sh_r), el_*, ha_*, kn_*, ft_*.
    s: head radius. In side view n is the near limb; in front/back view n is the screen left."""
    sk = L.SKIN[look['skin']]
    kit = look['kit']
    ow = 1
    skin3 = (sk[0], sk[1], sk[2])
    side = view == 'side'
    dfar = side

    def arm(k, far):
        sh, el, ha = J['sh_' + k], J['el_' + k], J['ha_' + k]
        limb(img, [el, ha], [s * .26, s * .2], skin3, ow, far)
        mid = L.lerp2(sh, el, .62)
        limb(img, [el, L.lerp2(sh, el, .45)], [s * .27, s * .3], skin3, 0, far)
        limb(img, [sh, mid], [s * .44, s * .33], kit['shirt'], ow, far)
        _cuff(img, sh, el, .58, s * .31, s, kit['trim'], far)
        hand = ellipse(ha[0], ha[1], s * .28, s * .28)
        hand |= capsule(ha, (ha[0] + (ha[0] - el[0]) * .22, ha[1] + (ha[1] - el[1]) * .22), s * .24, s * .14)
        cel(img, hand, sk[1] if not far else sk[2], sk[2] if not far else sk[3], None, sd=max(1, int(s * .1)))
        if look.get('fita') and k == 'f' and view == 'back':
            fita(img, ha, el, s * .24, t)
        if look.get('fita') and k == 'n' and view != 'back':
            fita(img, ha, el, s * .24, t)

    def leg(k, far):
        hp = J['hp_' + k]
        kn, ft = J['kn_' + k], J['ft_' + k]
        limb(img, [hp, kn], [s * .44, s * .31], skin3, ow, far)
        limb(img, [kn, ft], [s * .3, s * .21], skin3, ow, far)
        if kit['socks']:
            top = L.lerp2(kn, ft, .34)
            limb(img, [top, ft], [s * .3, s * .23], kit['socks'], ow, far)
            _cuff(img, kn, ft, .39, s * .28, s, kit['trim'], far)
        limb(img, [hp, L.lerp2(hp, kn, .62)], [s * .54, s * .44], kit['shorts'], ow, far)
        ang = J.get('ba_' + k)
        if ang is None:
            ang = 0.0
        if side:
            boot(img, ft[0], ft[1], s * .72, ang, face, BOOT if not far else (BOOT[1], BOOT[2], BOOT[2]),
                 studs=s >= 14 and look.get('studs', True))
        else:
            shoe = ellipse(ft[0], ft[1] + s * .22, s * .4, s * .3) | ellipse(ft[0], ft[1] + s * .02, s * .28, s * .3)
            cel(img, shoe, BOOT[1], BOOT[2], BOOT[0], sd=max(1, int(s * .1)))
            L.lines(img, [(ft[0] - s * .36, ft[1] + s * .38), (ft[0] + s * .36, ft[1] + s * .38)], '#d8d4c8', 1)

    def torso():
        neck, hip = J['neck'], J['hip']
        vx, vy = hip[0] - neck[0], hip[1] - neck[1]
        n = math.hypot(vx, vy) or 1
        ux, uy = vx / n, vy / n
        px, py = uy, -ux       # to the screen right when upright
        top, bot = (s * .68, s * .6) if side else (s * 1.16, s * .82)

        def q(d, w):
            return (neck[0] + ux * d + px * w, neck[1] + uy * d + py * w)

        pts = [q(-s * .06, -top * .45), q(s * .18, -top), q(s * .6, -top * .98), q(n * .62, -bot * .9),
               q(n + s * .05, -bot), q(n + s * .05, bot), q(n * .62, bot * .9), q(s * .6, top * .98),
               q(s * .18, top), q(-s * .06, top * .45)]
        cel(img, poly(pts), kit['shirt'][1], kit['shirt'][2], kit['shirt'][0], sd=max(1, int(s * .24)),
            ld=max(1, int(s * .12)), ow=ow)
        short = poly([q(n - s * .22, -bot), q(n - s * .22, bot), q(n + s * .45, bot * 1.02), q(n + s * .45, -bot * 1.02)])
        cel(img, short, kit['shorts'][1], kit['shorts'][2], kit['shorts'][0], sd=max(1, int(s * .18)), ow=ow)
        L.lines(img, [q(n - s * .2, -bot + 1), q(n - s * .2, bot - 1)], kit['trim'][1], max(1, int(s * .1)))
        if view != 'back':
            L.lines(img, [q(-s * .04, -s * .34), q(s * .28, 0), q(-s * .04, s * .34)], kit['trim'][0],
                    max(2, int(s * .14)))
        else:
            L.lines(img, [q(-s * .02, -s * .42), q(s * .14, 0), q(-s * .02, s * .42)], kit['trim'][1],
                    max(2, int(s * .16)))
            if number:
                nm = L.grow(L.text_mask('10', 10, 'jersey15'), max(1, int(s / 11)))
                m = L.place(nm, neck[0] - nm.shape[1] / 2, neck[1] + s * .55)
                img[L.dilate(m) & ~m] = C(kit['shirt'][2])
                fill(img, m, kit['trim'][0])

    J.setdefault('hp_n', (J['hip'][0] - (0 if side else s * .42), J['hip'][1] + s * .12))
    J.setdefault('hp_f', (J['hip'][0] + (0 if side else s * .42), J['hip'][1] + s * .12))
    if side:
        arm('f', True)
        leg('f', True)
        torso()
        leg('n', False)
        cel(img, capsule(J['neck'], J['head'], s * .3), sk[2], sk[3], None, sd=max(1, int(s * .15)))
        head(img, J['head'][0], J['head'][1], s, look, 'side', expr, face < 0, gaze, t)
        arm('n', False)
    else:
        leg('n', False)
        leg('f', False)
        torso()
        cel(img, capsule(J['neck'], J['head'], s * .34), sk[2], sk[3], None, sd=max(1, int(s * .15)))
        arm('n', False)
        arm('f', False)
        head(img, J['head'][0], J['head'][1], s, look, view, expr, False, gaze, t)
    return J


def pose(origin, s, face=1, **joints):
    """Joints given in head-radius units from origin (the ground point), y up is negative."""
    return {k: ((origin[0] + face * v[0] * s, origin[1] + v[1] * s) if isinstance(v, tuple) else v)
            for k, v in joints.items()}


def blend_pose(a, b, k):
    return {key: (L.lerp2(a[key], b[key], k) if isinstance(a[key], tuple) else L.lerp(a[key], b[key], k))
            for key in a}


def pose_at(t, track):
    """track: [(time, pose)] - poses interpolated with easing."""
    if t <= track[0][0]:
        return dict(track[0][1])
    for (t0, a), (t1, b) in zip(track, track[1:]):
        if t <= t1:
            return blend_pose(a, b, L.smooth((t - t0) / (t1 - t0)))
    return dict(track[-1][1])


# ---------------------------------------------------------------- the ball
def _ico():
    p = (1 + 5 ** .5) / 2
    v = []
    for a in (-1, 1):
        for b in (-p, p):
            v += [(0, a, b), (a, b, 0), (b, 0, a)]
    v = np.array(v, float)
    return v / np.linalg.norm(v, axis=1)[:, None]


ICO = _ico()


def ball(img, cx, cy, r, spin=(0.0, 0.0), kind='classic', ow=None, light=(-.5, -.65, .57), squash=1.0, ang=0.0):
    """Rolling ball drawn in three tones. spin = rotation around x and y."""
    if r < 1:
        return
    rx, ry = r / math.sqrt(squash), r * math.sqrt(squash)
    m = ellipse(cx, cy, rx, ry, ang)
    ys, xs = np.nonzero(m)
    if not len(ys):
        return
    ow = ow or (1 if r < 24 else 2 if r < 70 else 3)
    img[L.dilate(m, ow) & ~m] = C(OUT)
    nx = (xs + .5 - cx) / rx
    ny = (ys + .5 - cy) / ry
    nz = np.sqrt(np.clip(1 - nx * nx - ny * ny, 0, 1))
    n = np.stack([nx, ny, nz], 1)
    a, b = spin
    ca, sa, cb, sb = math.cos(a), math.sin(a), math.cos(b), math.sin(b)
    Rx = np.array([[1, 0, 0], [0, ca, -sa], [0, sa, ca]])
    Ry = np.array([[cb, 0, sb], [0, 1, 0], [-sb, 0, cb]])
    p = n @ (Rx @ Ry)
    lv = np.array(light) / np.linalg.norm(light)
    lum = n @ lv
    tone = np.where(lum > .72, 0, np.where(lum > .18, 1, np.where(lum > -.2, 2, 3)))
    if kind == 'leather':
        base = ['#d99a5b', '#b06a34', '#7d4322', '#532a1a']
        col = np.stack([C(c) for c in base])[tone]
        ax = np.abs(p)
        big = ax.argmax(1)
        other = np.stack([p[:, 1], p[:, 2], p[:, 0]], 1)[np.arange(len(p)), big]
        srt = np.sort(ax, 1)
        seam = (srt[:, 2] - srt[:, 1] < max(.035, 1.4 / r)) | (np.abs(np.abs(other) - .2) < max(.022, .8 / r))
        col[seam] = C('#3a1d14')
        if r >= 10:
            front = (p[:, 2] > .5)
            lace = front & (np.abs(p[:, 0]) < max(.03, .9 / r)) & (np.abs(p[:, 1]) < .42)
            cross = front & (np.abs(p[:, 0]) < .14) & (np.abs(((p[:, 1] + 2) % .17) - .085) < max(.02, .7 / r)) & (
                    np.abs(p[:, 1]) < .4)
            col[lace | cross] = C('#f2dfb0')
    else:
        base = ['#ffffff', '#ecE9e0', '#b9b6c8', '#807c98']
        dark = ['#55506a', '#34313f', '#241f30', '#17121f']
        col = np.stack([C(c) for c in base])[tone]
        d = p @ ICO.T
        srt = np.sort(d, 1)
        top1, top2 = srt[:, -1], srt[:, -2]
        if kind == 'classic':
            patch = top1 > .925
            col[patch] = np.stack([C(c) for c in dark])[tone[patch]]
            seam = (top1 - top2 < max(.012, .55 / r)) & ~patch & (r >= 9)
            col[seam] = C('#8a86a0')
        else:  # modern
            orange = ['#ffb24a', '#f2781e', '#b44a14', '#7a2d10']
            teal = ['#3fd0b0', '#129a80', '#0a6858', '#07443c']
            swirl = (top1 - top2 > .02) & (top1 > .86) & (top1 < .955)
            col[swirl] = np.stack([C(c) for c in orange])[tone[swirl]]
            core = top1 >= .968
            col[core] = np.stack([C(c) for c in teal])[tone[core]]
            seam = (top1 - top2 < max(.012, .55 / r)) & (r >= 9)
            col[seam] = C('#a29dae')
    img[ys, xs] = col
    if r >= 8:
        hl = ellipse(cx - rx * .42, cy - ry * .48, rx * .18, ry * .12, -.7) & m
        L.dither(img, hl, '#ffffff', .75)


# ---------------------------------------------------------------- forward kinematics
def fk(x, ground, s, face=1, lean=0.0, legs=((0, 0), (0, 0)), arms=((0, 0), (0, 0)), lift=0.0, hip_x=0.0,
       nod=0.0, head_dy=0.0):
    """Side-view joints from angles (radians). 0 hangs down, positive swings forward.
    legs/arms: (near, far) as (root angle, bend)."""
    def leg(a, b):
        kn = (math.sin(a) * 1.35, math.cos(a) * 1.35)
        ft = (kn[0] + math.sin(a - b) * 1.3, kn[1] + math.cos(a - b) * 1.3)
        return kn, ft

    ln, lf = leg(*legs[0]), leg(*legs[1])
    drop = max(ln[1][1], lf[1][1]) + .38     # boot under the ankle
    hx, hy = x + face * hip_x * s, ground - drop * s - lift * s

    def P(px, py):
        return (hx + face * px * s, hy + py * s)

    J = {'hip': P(0, 0)}
    nx, ny = math.sin(lean) * 2.05, -math.cos(lean) * 2.05
    J['neck'] = P(nx, ny)
    J['head'] = P(nx + math.sin(lean * .6 + nod) * .95, ny - math.cos(lean * .6 + nod) * .95 + head_dy)
    for k, (kn, ft), hpx in (('n', ln, -.08), ('f', lf, .12)):
        J['hp_' + k] = P(hpx, .1)
        J['kn_' + k] = P(hpx + kn[0], .1 + kn[1])
        J['ft_' + k] = P(hpx + ft[0], .1 + ft[1])
        a, b = legs[0 if k == 'n' else 1]
        J['ba_' + k] = max(-.5, min(1.3, -(a - b) * .75))
    for k, (a, b), sx in (('n', arms[0], -.12), ('f', arms[1], .3)):
        sh = (nx * .86 + sx, ny * .86)
        el = (sh[0] + math.sin(a) * 1.12, sh[1] + math.cos(a) * 1.12)
        ha = (el[0] + math.sin(a + b) * 1.05, el[1] + math.cos(a + b) * 1.05)
        J['sh_' + k], J['el_' + k], J['ha_' + k] = P(*sh), P(*el), P(*ha)
    return J


def run_cycle(x, ground, s, ph, face=1, lean=.24, amp=1.0):
    """ph in turns."""
    a = ph * math.tau
    def leg(a):
        return (math.sin(a) * .85 * amp + .12, (max(0.0, math.cos(a)) ** 1.0) * 1.7 * amp + .18)
    arm_n = (-math.sin(a) * .9 * amp, 1.35)
    arm_f = (math.sin(a) * .9 * amp, 1.35)
    return fk(x, ground, s, face, lean, (leg(a), leg(a + math.pi)), (arm_n, arm_f),
              lift=max(0.0, -math.cos(2 * a)) * .28)


def mix_joints(a, b, k):
    return {key: (L.lerp2(a[key], b[key], k) if isinstance(a[key], tuple) else L.lerp(a[key], b[key], k))
            for key in a}


def track(t, frames):
    """frames: [(time, dict for fk)] -> interpolated keyword arguments."""
    if t <= frames[0][0]:
        return dict(frames[0][1])
    for (t0, a), (t1, b) in zip(frames, frames[1:]):
        if t <= t1:
            k = L.smooth((t - t0) / (t1 - t0))

            def f(u, v):
                if isinstance(u, tuple):
                    return tuple(f(i, j) for i, j in zip(u, v))
                return L.lerp(u, v, k)
            return {key: f(a[key], b[key]) for key in a}
    return dict(frames[-1][1])


# ---------------------------------------------------------------- big hands
def hand(img, wrist, ang, s, skin=1, up=(1, 1, 1, 1), thumb=True, fist=False, mirror=False, sleeve=None,
         arm_len=3.0, ribbon=False, t=0.0, spread=1.0):
    """Close-up hand. Local x runs from wrist to fingertips, y across (negative = thumb side)."""
    sk = L.SKIN[skin]
    ca, sa = math.cos(ang), math.sin(ang)
    my = -1 if mirror else 1

    def P(x, y):
        y *= my
        return (wrist[0] + (x * ca - y * sa) * s, wrist[1] + (x * sa + y * ca) * s)

    ow = 1 if s < 22 else 2
    sd = max(2, int(s * .16))
    ld = (-1, -1)
    arm = capsule(P(-arm_len, 0), P(.05, 0), s * .62, s * .46)
    cel(img, arm, sk[1], sk[2], sk[0], sd=sd * 2, ld=sd // 2 + 1, ow=ow, ldir=ld)
    if sleeve:
        sl = capsule(P(-arm_len, 0), P(-1.1, 0), s * .82, s * .66)
        cel(img, sl, sleeve[1], sleeve[2], sleeve[0], sd=sd * 2, ow=ow)
        L.lines(img, [P(-1.12, -.66), P(-1.02, 0), P(-1.12, .66)], mix(sleeve[1], '#000000', .35), max(2, int(s * .16)))
    palm = poly([P(-.1, -.46), P(.55, -.66), P(1.18, -.66), P(1.32, -.2), P(1.28, .55), P(.8, .64), P(-.1, .46)])
    cel(img, palm, sk[1], sk[2], sk[0], sd=sd, ld=max(1, sd // 2), ow=ow)
    lengths = (1.05, 1.18, 1.1, .86)
    for i in range(3, -1, -1):
        y = -.48 + i * .33
        if up[i] and not fist:
            tip = (1.15 + lengths[i], y * (1 + .22 * spread))
            m = chain([P(1.05, y), P((1.15 + tip[0]) / 2, (y + tip[1]) / 2), P(*tip)], [s * .19, s * .17, s * .15])
            cel(img, m, sk[1], sk[2], sk[0], sd=sd, ld=max(1, sd // 2), ow=ow)
            nail = ellipse(*P(tip[0] - .06, tip[1]), s * .09, s * .09)
            fill(img, nail, mix(sk[0], '#ffd8d0', .5))
        else:
            m = capsule(P(1.12, y), P(1.46, y), s * .19, s * .2)
            cel(img, m, sk[1], sk[2], sk[0], sd=sd, ld=max(1, sd // 2), ow=ow)
            back = capsule(P(1.5, y), P(1.05, y + .05), s * .16, s * .14)
            cel(img, back, sk[2], sk[3], sk[1], sd=max(1, sd // 2), ow=ow)
    if thumb:
        if fist:
            m = chain([P(.2, -.46), P(.85, -.72), P(1.38, -.34)], [s * .28, s * .22, s * .17])
        else:
            m = chain([P(.2, -.46), P(.75, -.95), P(1.28, -1.18)], [s * .3, s * .21, s * .16])
        cel(img, m, sk[1], sk[2], sk[0], sd=sd, ld=max(1, sd // 2), ow=ow)
    if ribbon:
        fita(img, P(.3, 0), P(-1, 0), s * .5, t)
    return P
