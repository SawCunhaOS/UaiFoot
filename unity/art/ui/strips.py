"""Animation strips, frames side by side. name -> (frames, fps, loop)."""
import math

import logo
from draw import BAYER, blob, dither
from pal import (DANGER, DEEP, FIELD, GREY_1, GREY_2, INK, IVORY, SIENNA, SIENNA_LIGHT, SIENNA_SHADE, SLATE,
                 SLATE_LIGHT, TAN, WARN, WHITE, ZEBRA, rgb)
from pix import art, box, canvas, hline, outline, poly, put, rect, vline


def score_flip():
    """The blank scoreboard plate turning over; the number is drawn by the interface."""
    def half(img, y, h, top):
        if h <= 0:
            return
        rect(img, 0, y, 20, h, ZEBRA if top else IVORY)
        hline(img, 1, y + 1, 18, FIELD)
        vline(img, 18, y + 1, h - 2, TAN)
        if h > 3:
            hline(img, 1, y + h - 2, 18, TAN)
        box(img, 0, y, 20, h, outline=INK, notch=True)

    frames = []
    # (upper leaf: top row and height, lower leaf height)
    for upper, lower, shade in (((0, 12), 12, None), ((5, 7), 12, DEEP), ((11, 2), 12, DEEP), (None, 12, DEEP)):
        img = canvas(20, 24)
        if shade:
            rect(img, 1, 1, 18, 11, shade)
            box(img, 0, 0, 20, 12, outline=INK, notch=True)
        if lower:
            half(img, 12, lower, False)
        if upper:
            half(img, upper[0], upper[1], True)
        else:                           # the leaf swings down over the lower half
            half(img, 12, 7, True)
        frames.append(img)
    return frames


def confetti():
    """A square of paper tumbling. White and grey, tinted by whoever throws it."""
    rows = [
        ['.ww.', 'wwww', 'wwgg', '.gg.'],
        ['....', 'wwww', 'gggg', '....'],
        ['w...', 'ww..', '.gg.', '..gg'],
        ['.wg.', '.wg.', '.wg.', '.wg.'],
        ['..ww', '.ww.', 'gg..', 'g...'],
        ['....', '.ww.', '.gg.', '....'],
    ]
    return [art(r, {'w': WHITE, 'g': GREY_2}) for r in rows]


def spark():
    rows = [
        ['.........', '.........', '.........', '....w....', '...www...', '....w....', '.........', '.........',
         '.........'],
        ['.........', '....y....', '....w....', '...www...', '.ywwwwwy.', '...www...', '....w....', '....y....',
         '.........'],
        ['....y....', '....w....', '..y.w.y..', '...y.y...', 'yww...wwy', '...y.y...', '..y.w.y..', '....w....',
         '....y....'],
        ['....y....', '.........', '..y...y..', '.........', 'y.......y', '.........', '..y...y..', '.........',
         '....y....'],
    ]
    return [art(r, {'w': WHITE, 'y': WARN}) for r in rows]


def star_spin():
    """The gold star of the best player, turning."""
    front = [
        '......lm......',
        '......lm......',
        '.....llmm.....',
        '.....llmm.....',
        'lllllllmmmmmmm',
        '.llllllmmmmmm.',
        '..lllllmmmmm..',
        '...llllmmmm...',
        '...llllmmmm...',
        '..llllmmmmmm..',
        '..llll..mmmm..',
        '..ll......mm..',
        '..............',
        '..............',
    ]
    frames = []
    for w, back in ((14, False), (10, False), (6, False), (2, True), (6, True), (10, True)):
        colors = {'l': SIENNA_LIGHT, 'm': SIENNA} if back else {'l': FIELD, 'm': WARN}
        img = canvas(16, 16)
        if w == 2:
            rect(img, 7, 2, 2, 12, SIENNA_LIGHT)
        else:
            face = art(front, colors).resize((w, 14), 0)
            img.paste(face, ((16 - w) // 2, 2), face)
        outline(img, INK)
        frames.append(img)
    return frames


def curtain():
    """Dotted curtain closing: each frame covers more of a 16x16 tile, the last one all of it."""
    frames = []
    for k in range(1, 9):
        img = canvas(16, 16)
        for y in range(16):
            for x in range(16):
                if BAYER[y % 4][x % 4] < 2 * k:
                    put(img, x, y, SLATE)
        frames.append(img)
    return frames


def icosahedron():
    p = (1 + 5 ** 0.5) / 2
    v = []
    for a in (-1, 1):
        for b in (-p, p):
            v += [(0, a, b), (a, b, 0), (b, 0, a)]
    n = math.sqrt(1 + p * p)
    return [(x / n, y / n, z / n) for x, y, z in v]


def ball_roll():
    """A ball rolling: patches on a sphere turned around one of their axes, so 8 frames loop."""
    verts = icosahedron()
    ax = verts[0] if verts[0][2] > 0 else tuple(-c for c in verts[0])

    def turn(v, t):
        d = sum(a * b for a, b in zip(ax, v))
        cross = (ax[1] * v[2] - ax[2] * v[1], ax[2] * v[0] - ax[0] * v[2], ax[0] * v[1] - ax[1] * v[0])
        return tuple(v[i] * math.cos(t) + cross[i] * math.sin(t) + ax[i] * d * (1 - math.cos(t)) for i in range(3))

    frames = []
    for k in range(8):
        pts = [turn(v, math.radians(72 * k / 8)) for v in verts]
        img = canvas(16, 16)
        for j in range(16):
            for i in range(16):
                x, y = (i + 0.5 - 8) / 7.0, (j + 0.5 - 8) / 7.0
                rr = x * x + y * y
                if rr > 1:
                    continue
                s = (x, y, math.sqrt(1 - rr))
                near = max(sum(a * b for a, b in zip(s, p)) for p in pts)
                light = -0.5 * x - 0.6 * y + 0.62 * s[2]
                if near > 0.915:
                    c = SLATE if light > 0.35 else INK
                else:
                    c = WHITE if light > 0.8 else FIELD if light > 0.35 else TAN if light < 0 else IVORY
                put(img, i, j, c)
        outline(img, INK)
        frames.append(img)
    return frames


def card(face, light, shade):
    """The referee's card turning to the camera and settling."""
    back = [SLATE, SLATE_LIGHT, DEEP]
    front = [face, light, shade]
    frames = []
    # (width, colours, lift)
    for w, colors, lift, glint in ((12, back, 2, False), (7, back, 1, False), (2, front, 0, False),
                                   (8, front, 0, False), (14, front, 0, True), (12, front, 1, False)):
        img = canvas(16, 24)
        x, y, h = (16 - w) // 2, 2 + lift, 19
        rect(img, x, y, w, h, colors[0])
        if w > 2:
            hline(img, x + 1, y + 1, w - 2, colors[1])
            vline(img, x + 1, y + 1, h - 2, colors[1])
            hline(img, x + 1, y + h - 2, w - 2, colors[2])
            vline(img, x + w - 2, y + 1, h - 2, colors[2])
        if colors is back and w > 4:
            for j in range(4, h - 4):
                for i in range(3, w - 3):
                    if (i + j) % 3 == 0:
                        put(img, x + i, y + j, SLATE_LIGHT)
        if glint:
            for i in range(5):
                put(img, x + 3 + i, y + 8 - i, WHITE)
                put(img, x + 3 + i, y + 11 - i, WHITE)
        outline(img, INK)
        frames.append(img)
    return frames


def dust():
    """A puff from a boot or a landing."""
    frames = []
    for puffs, level in (([(6, 6, 2, 1.6)], 1.0), ([(4.5, 5.5, 2.4, 2), (7.5, 5.5, 2.4, 2)], 1.0),
                         ([(3, 5, 2.8, 2.4), (6.5, 4, 2.6, 2.4), (9.5, 5.5, 2.4, 2)], 1.0),
                         ([(2.5, 4, 2.6, 2.4), (6.5, 3, 2.4, 2), (10, 4.5, 2.2, 2)], 0.6),
                         ([(2, 3, 2, 1.8), (6, 1.8, 1.6, 1.4), (10.5, 3, 1.8, 1.6)], 0.35)):
        img = canvas(12, 8)
        for cx, cy, rx, ry in puffs:
            blob(img, cx, cy, rx, ry, '#f7eec8')
        for y in range(8):
            for x in range(12):
                if img.getpixel((x, y))[3]:
                    if not dither(x, y, level):
                        put(img, x, y, None)
                    elif y >= 6:
                        put(img, x, y, TAN)
        frames.append(img)
    return frames


def all_strips():
    return {
        'score-flip': (score_flip(), 14, False),
        'confetti': (confetti(), 12, True),
        'spark': (spark(), 12, False),
        'star-spin': (star_spin(), 10, True),
        'curtain': (curtain(), 24, False),
        'ball-roll': (ball_roll(), 12, True),
        'card-yellow': (card(WARN, FIELD, SIENNA_LIGHT), 8, False),
        'card-red': (card('#dd3333', '#ff7a66', DANGER), 8, False),
        'dust': (dust(), 12, False),
        'logo-shine': (logo.shine_frames(), 12, False),
    }
