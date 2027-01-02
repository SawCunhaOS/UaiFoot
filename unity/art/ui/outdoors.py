"""Sky with the hills of Minas, clouds, floodlight and the grass the squad stands on."""
import math
import random

from draw import TRIM, blob, dither, gradient, speckle
from pix import art, box, canvas, hline, line, outline, put, rect, stamp, vline


def hill(x, base, waves):
    """Skyline row of a hill chain that repeats every 480 pixels."""
    return round(base + sum(a * math.sin(2 * math.pi * k * x / 480 + p) for a, k, p in waves))


def palm(img, x, y):
    stamp(img, [
        '.JJ...JJ.',
        'J.JJ.JJ.J',
        '..JJJJJ..',
        '.JJ.3.JJ.',
        'J...3...J',
        '....3....',
        '....3....',
        '....3....',
    ], x, y)


def ipe(img, x, y):
    """Yellow ipe in bloom, the tree of a Brazilian winter."""
    stamp(img, [
        '...ccc....',
        '.cccfccc..',
        'cfccccccc.',
        'ccccfcccc.',
        '.cccccfc..',
        '...c3c....',
        '....3.....',
        '...33.....',
    ], x, y)


def church(img, x, y):
    stamp(img, [
        '....3........',
        '...333.......',
        '....3........',
        '...777.......',
        '..77777......',
        '..fmfmf.7....',
        '..ffbff777777',
        '..fffff888888',
        '..fbfbfffffff',
        '..fffffbfbfbf',
        '..ff3ffffffff',
        '..ff3ffffffff',
    ], x, y)


def house(img, x, y, wall='m'):
    stamp(img, ['..7777..', '.777777.', '88888888', '.wwwwww.', '.wbww3w.', '.wwww3w.'], x, y,
          colors={'w': wall})


def sky():
    img = canvas(480, 120)
    gradient(img, 0, 0, 480, 120, [(0, 'A'), (22, 'B'), (52, 'C'), (76, 'D'), (100, 'E')], soft=8)
    far = [(9, 2, 0.6), (5, 3, 2.1), (2, 7, 1.0)]
    mid = [(7, 3, 3.4), (4, 5, 0.3), (2, 11, 2.0)]
    near = [(4, 2, 4.4), (3, 7, 1.7), (1, 17, 0.5)]
    for x in range(480):
        top = hill(x, 82, far)
        for y in range(top, 120):
            put(img, x, y, 'F')
    for x in range(480):
        top = hill(x, 95, mid)
        put(img, x, top, 'F' if dither(x, 0, 0.5) else 'G')
        for y in range(top + 1, 120):
            put(img, x, y, 'G')
    church(img, 74, hill(80, 95, mid) - 10)
    for x, w in ((96, 'f'), (106, 'c'), (300, 'f'), (309, '0'), (321, 'm')):
        house(img, x, hill(x + 4, 95, mid) - 3, w)
    for x in range(480):
        top = hill(x, 106, near)
        put(img, x, top, 'G')
        for y in range(top + 1, 120):
            put(img, x, y, 'H' if y - top < 5 or dither(x, y, 0.4) else 'I')
    rng = random.Random(11)
    for x in range(4, 470, 11):
        x += rng.randrange(6)
        y = hill(x, 106, near)
        if rng.random() < 0.6:
            blob(img, x, y + 2, 3 + rng.randrange(3), 3, 'I')
            blob(img, x - 1, y + 1, 2, 2, 'H')
    for x in (40, 228, 392):
        ipe(img, x, hill(x + 5, 106, near) - 5)
    for x in (150, 163, 440):
        palm(img, x, hill(x + 4, 106, near) - 6)
    return img


def cloud(w, h, puffs):
    img = canvas(w, h)
    for cx, cy, rx, ry in puffs:
        blob(img, cx, cy, rx, ry, 'f')
    px = img.load()
    for y in range(h):          # flat shaded belly
        for x in range(w):
            if px[x, y][3] and y >= h - 2:
                put(img, x, y, None)
    for y in range(h - 1, -1, -1):
        for x in range(w):
            if px[x, y][3]:
                below = 0
                while y + below + 1 < h and px[x, y + below + 1][3]:
                    below += 1
                if below < 2:
                    put(img, x, y, 'D')
                elif below < 4 and dither(x, y, 0.5):
                    put(img, x, y, '9')
    return img


def cloud_1():
    return cloud(48, 16, [(10, 11, 9, 5), (20, 8, 9, 7), (31, 9, 9, 6), (40, 12, 7, 4), (24, 12, 18, 4)])


def cloud_2():
    return cloud(32, 12, [(8, 8, 7, 4), (17, 6, 7, 5), (25, 9, 6, 3), (16, 9, 13, 3)])


def lights():
    """Floodlight mast: a bank of twelve lamps on a lattice pole."""
    img = canvas(32, 80)
    for y in range(22, 80):
        put(img, 13, y, 'v')
        put(img, 18, y, 'x')
        put(img, 12, y, 'z')
        put(img, 19, y, 'z')
    for y in range(22, 76, 8):
        line(img, (14, y), (17, y + 7), 'u')
        line(img, (17, y), (14, y + 7), 'w')
        hline(img, 14, y, 4, 't')
    rect(img, 10, 76, 12, 4, 'u')
    box(img, 10, 76, 12, 5, outline='z')
    rect(img, 1, 1, 30, 21, 'x')
    box(img, 1, 1, 30, 21, outline='z', notch=True)
    hline(img, 2, 2, 28, 'u')
    for row in range(3):
        for col in range(4):
            x, y = 3 + col * 7, 4 + row * 6
            rect(img, x, y, 5, 4, 'f')
            put(img, x, y, '9')
            put(img, x + 4, y + 3, 'c')
            hline(img, x + 1, y + 3, 3, '0')
    return img


def dither_h():
    img = canvas(16, 4)
    for y in range(4):
        for x in range(16):
            if (x // 2 + y // 2) % 2 == 0:
                img.putpixel((x, y), (255, 255, 255, 255))
    return img


def dither_v():
    return dither_h().transpose(5)      # transpose: 4x16


def grass_band():
    """Mowed stripes with the touch line near the bottom; repeats every 480 pixels."""
    img = canvas(480, 32)
    for x in range(480):
        s = (x // 40) % 2
        for y in range(32):
            put(img, x, y, 'gh'[s])
    rng = random.Random(5)
    for _ in range(760):
        x, y = rng.randrange(480), rng.randrange(1, 30)
        s = (x // 40) % 2
        if rng.random() < 0.6:
            put(img, x, y, 'ik'[0] if s else 'h')
            put(img, x, y + 1, 'i' if s else 'h')
        else:
            put(img, x, y, 'j' if not s else 'g')
    for x in range(480):        # ragged top edge
        put(img, x, 0, 'j' if (x * 7) % 5 < 2 else 'g')
    rect(img, 0, 25, 480, 2, 'l')
    hline(img, 0, 27, 480, 'i')
    rect(img, 0, 29, 480, 3, 'k')
    speckle(img, 0, 29, 480, 3, ['i'], 160, seed=9)
    for x in range(13, 470, 57):        # tufts
        stamp(img, ['j...j', '.j.j.', '.iji.'], x, 14 + (x * 3) % 7)
    return img
