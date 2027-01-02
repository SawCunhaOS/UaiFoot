"""Away days: sky, clouds, mountains, hills, road and the land seen from above as layers that tile left to
right, the team bus and the plane."""
import math
import random

from extra.kit import box, ell, line, outlined, poly, put, rect, speckle

from .club import KEY_SHIRT, KEY_SHIRT2, KEY_TRIM, person, tree
from .common import HAIRS, OUTLINE, SKINS, canvas, col, rect_set


def wrapped(img, draw):
    """Paints what draw(layer, dx) puts down three times, so a shape over one edge comes in at the other."""
    for dx in (-img.width, 0, img.width):
        draw(img, dx)
    return img


def sky(dusk=False):
    img = canvas(480, 270)
    bands = (((0, '#1b3644'), (46, '#37576a'), (92, '#8c3f2c'), (130, '#d57f24'), (170, '#f7c62f')) if dusk else
             ((0, '#5fb0e4'), (60, '#7cc6ea'), (120, '#9ad3ee'), (180, '#b9e3f3')))
    for i, (y, c) in enumerate(bands):
        rect(img, 0, y, 480, 270 - y, c)
        if i:
            speckle(img, rect_set(0, y - 8, 480, 8), c, 0.5)
    if dusk:
        ell(img, 392, 176, 22, 22, '#ffd21f')
        rng = random.Random(8)
        for _ in range(50):
            img.putpixel((rng.randrange(480), rng.randrange(60)), col('#fbf4d8'))
    else:
        ell(img, 412, 40, 16, 16, '#ffd21f')
        ell(img, 408, 36, 7, 7, '#fbf4d8')
    return img


def clouds():
    img = canvas(480, 80)

    def draw(out, dx):
        for cx, cy, r in ((30, 24, 16), (180, 52, 12), (300, 18, 20), (430, 58, 14)):
            for ox, oy, k in ((-r * 0.9, 3, 0.65), (0, -3, 1.0), (r, 2, 0.7), (r * 1.6, 5, 0.45)):
                ell(out, cx + dx + ox, cy + oy, r * k, r * k * 0.55, '#eef4f6')
            ell(out, cx + dx - 3, cy - 6, r * 0.6, r * 0.3, '#ffffff')
    return wrapped(img, draw)


def mountains():
    """Snow peaks for the trip across the continent."""
    img = canvas(480, 112)
    peaks = ((20, 44, 70), (110, 14, 90), (190, 52, 60), (270, 4, 104), (360, 38, 80), (432, 24, 72))

    def back(out, dx):
        for x, top, half in ((70, 40, 80), (230, 46, 90), (320, 34, 70), (470, 52, 66)):
            poly(out, [(x + dx - half, 112), (x + dx, top), (x + dx + half, 112)], '#7f9aac')

    def front(out, dx):
        for x, top, half in peaks:
            x += dx
            poly(out, [(x - half, 112), (x, top), (x + half, 112)], '#556b80', outline=OUTLINE)
            poly(out, [(x, top), (x + half, 112), (x + half * 0.35, 112), (x + 4, top + 30)], '#4a4855')
            h = (112 - top) * 0.3
            w = half * 0.3
            poly(out, [(x, top), (x + w, top + h), (x + w * 0.4, top + h - 4), (x, top + h + 3),
                       (x - w * 0.5, top + h - 3), (x - w, top + h)], '#ffffff')
            poly(out, [(x, top), (x + w, top + h), (x + w * 0.4, top + h - 4), (x + 2, top + 8)], '#b8ccd6')
    wrapped(img, back)
    wrapped(img, front)
    rect(img, 0, 100, 480, 12, '#556b80')
    return img


def hills():
    img = canvas(480, 80)
    for x in range(480):
        far = int(26 + 11 * math.sin(x * math.tau * 3 / 480) + 5 * math.sin(x * math.tau * 7 / 480))
        near = int(52 + 7 * math.sin(x * math.tau * 4 / 480 + 2) + 3 * math.sin(x * math.tau * 11 / 480))
        rect(img, x, far, 1, 80 - far, '#6a9f7e')
        rect(img, x, near, 1, 80 - near, '#53a446')
        img.putpixel((x, far), col(OUTLINE))
        img.putpixel((x, near), col('#2d6a38'))
    for x, y, r in ((40, 66, 9), (58, 70, 7), (210, 62, 10), (352, 68, 8), (446, 64, 9)):
        tree(img, x, y, r)
    for x, wall in ((118, '#f7eec8'), (282, '#eef4f6')):           # two farm houses
        rect(img, x, 52, 26, 18, wall, outline=OUTLINE)
        poly(img, [(x - 3, 52), (x + 6, 42), (x + 22, 42), (x + 29, 52)], '#b85a36', outline=OUTLINE)
        rect(img, x + 4, 57, 6, 6, '#1a5189', outline=OUTLINE)
        rect(img, x + 16, 58, 6, 12, '#6f4024', outline=OUTLINE)
    return img


def road():
    img = canvas(480, 56)
    rect(img, 0, 0, 480, 10, '#53a446')
    for x in range(4, 480, 40):                                     # fence
        rect(img, x, 0, 3, 9, '#8a5030', outline=OUTLINE)
    rect(img, 0, 3, 480, 1, '#6f4024')
    rect(img, 0, 10, 480, 4, '#bd7f55')
    rect(img, 0, 14, 480, 34, '#55505f')
    rect(img, 0, 14, 480, 1, OUTLINE)
    rect(img, 0, 16, 480, 2, '#eef4f6')
    rect(img, 0, 44, 480, 2, '#eef4f6')
    for x in range(8, 480, 48):
        rect(img, x, 30, 24, 3, '#f7c62f')
    rect(img, 0, 48, 480, 8, '#bd7f55')
    rect(img, 0, 48, 480, 1, OUTLINE)
    rng = random.Random(5)
    for _ in range(120):
        rect(img, rng.randrange(478), rng.choice((rng.randrange(50, 55), rng.randrange(11, 13))), 2, 1, '#a9683a')
    return img


def ground_air():
    """Patchwork of farms and a river, seen from the plane."""
    img = canvas(480, 96, '#53a446')
    rng = random.Random(12)
    greens = ('#53a446', '#3e8a3c', '#6a9f7e', '#53a446', '#bd7f55', '#e2cd9c', '#46963f')
    y = 0
    for h in (14, 20, 26, 36):
        x = 0
        while x < 480:
            w = rng.choice((24, 32, 40, 48))
            w = min(w, 480 - x)
            rect(img, x, y, w, h, rng.choice(greens))
            rect(img, x, y, w, 1, '#2d6a38')
            rect(img, x, y, 1, h, '#2d6a38')
            x += w
        y += h

    def river(out, dx):
        pts = [(dx + x, int(44 + 18 * math.sin(x * math.tau * 2 / 480))) for x in range(0, 481, 8)]
        for a, b in zip(pts, pts[1:]):
            line(out, a, b, '#5fb0e4', 5)
    wrapped(img, river)
    for x, y in ((60, 20), (190, 70), (320, 12), (420, 78), (250, 40)):     # little towns
        for dx, dy in ((0, 0), (7, 2), (3, 7)):
            rect(img, x + dx, y + dy, 5, 4, '#f4f1dc', outline=OUTLINE)
            rect(img, x + dx, y + dy, 5, 2, '#b85a36')
    return img


def face_in_window(img, x, y, i, bob):
    skin = SKINS[(i * 3 + 1) % len(SKINS)][1]
    hair = HAIRS[(i * 5) % len(HAIRS)][1]
    ell(img, x, y + bob, 4, 4.5, skin, outline=OUTLINE)
    rect(img, x - 3, y - 4 + bob, 7, 3, hair)
    img.putpixel((x + 1, y + bob), col(OUTLINE))
    img.putpixel((x + 3, y + bob), col(OUTLINE))
    rect(img, x - 3, y + 5 + bob, 7, 2, KEY_SHIRT)


def wheel(img, x, y, f):
    ell(img, x, y, 10, 10, '#262134', outline=OUTLINE)
    ell(img, x, y, 5, 5, '#b8ccd6', outline=OUTLINE)
    a = f * math.pi / 8
    for k in range(4):
        t = a + k * math.pi / 2
        img.putpixel((int(x + 3 * math.cos(t)), int(y + 3 * math.sin(t))), col('#34313f'))
    rect(img, x - 1, y - 1, 2, 2, '#ffffff')


def bus():
    frames = []
    for f in range(4):
        img = canvas(160, 72)
        b = (0, 0, 1, 0)[f]
        box(img, 12, 8 + b, 138, 50, KEY_SHIRT, lo=KEY_SHIRT2)
        rect(img, 14, 10 + b, 134, 3, KEY_TRIM)
        rect(img, 22, 4 + b, 60, 5, '#eef4f6', outline=OUTLINE)        # roof box
        rect(img, 18, 16 + b, 104, 20, '#262134', outline=OUTLINE)
        for i in range(5):
            x = 20 + i * 20
            rect(img, x, 18 + b, 17, 16, '#9ad3ee')
            face_in_window(img, x + 8, 26 + b, i, (0, 1, 0, 0)[(f + i) % 4])
        poly(img, [(126, 16 + b), (146, 16 + b), (149, 36 + b), (126, 36 + b)], '#9ad3ee', outline=OUTLINE)
        face_in_window(img, 134, 26 + b, 9, 0)                          # the driver
        line(img, (139, 33 + b), (145, 28 + b), OUTLINE)
        line(img, (142, 18 + b), (147, 24 + b), '#eef4f6')
        rect(img, 12, 40 + b, 138, 5, '#f4f1dc')
        rect(img, 12, 46 + b, 138, 2, KEY_TRIM)
        rect(img, 146, 48 + b, 5, 5, '#fbf4d8', outline=OUTLINE)        # headlight
        rect(img, 10, 44 + b, 3, 8, '#dd3333', outline=OUTLINE)
        rect(img, 8, 56 + b, 146, 4, '#4a4855', outline=OUTLINE)
        for x in (40, 124):
            ell(img, x, 58 + b, 13, 12, OUTLINE)
            wheel(img, x, 58, f)
        for k, (x, r) in enumerate(((6, 2), (3, 3), (1, 2))):
            if (f + k) % 4 < 2:
                ell(img, x + 1, 58 - k * 3 - (f % 2), r, r, '#c9c5bd', outline=OUTLINE)
        frames.append(img)
    return frames


def plane():
    frames = []
    for f in range(4):
        img = canvas(144, 64)
        b = (0, -1, 0, 1)[f]
        poly(img, [(12, 28 + b), (6, 6 + b), (20, 6 + b), (38, 28 + b)], KEY_SHIRT, outline=OUTLINE)   # tail fin
        line(img, (11, 12 + b), (24, 12 + b), KEY_TRIM, 2)
        body = [(10, 28), (30, 24), (116, 24), (132, 29), (138, 36), (132, 42), (116, 46), (36, 46), (16, 38)]
        poly(img, [(x, y + b) for x, y in body], '#eef4f6', outline=OUTLINE)
        line(img, (34, 25 + b), (116, 25 + b), '#ffffff', 2)
        rect(img, 24, 39 + b, 106, 3, KEY_SHIRT)
        rect(img, 30, 43 + b, 90, 2, KEY_TRIM)
        for i in range(6):
            x = 44 + i * 12
            rect(img, x, 29 + b, 8, 9, '#9ad3ee', outline=OUTLINE)
            if i != (f + 2) % 6:
                ell(img, x + 4, 35 + b, 2.5, 3, SKINS[(i * 3) % len(SKINS)][1])
                rect(img, x + 2, 31 + b, 5, 2, HAIRS[(i * 5 + 1) % len(HAIRS)][1])
            else:                                                       # one of them waves
                ell(img, x + 3, 35 + b, 2.5, 3, SKINS[(i * 3) % len(SKINS)][1])
                rect(img, x + 6, 31 + b + f % 2, 2, 3, SKINS[(i * 3) % len(SKINS)][1])
        poly(img, [(120, 28 + b), (130, 30 + b), (133, 35 + b), (120, 35 + b)], '#1a5189', outline=OUTLINE)
        poly(img, [(62, 40 + b), (88, 40 + b), (66, 60 + b), (52, 60 + b)], '#b8ccd6', outline=OUTLINE)  # wing
        box(img, 62, 49 + b, 22, 9, '#c9c5bd', hi='#eef4f6', lo='#85828e')                               # engine
        rect(img, 83, 51 + b, 3, 5, '#34313f')
        poly(img, [(14, 36 + b), (2, 40 + b), (10, 40 + b), (28, 36 + b)], '#b8ccd6', outline=OUTLINE)
        for k in range(3):                                              # a puff left behind
            x = 44 - k * 14 - f * 3
            if x > 2:
                ell(img, x, 58 + b, 3 - k * 0.6, 2 - k * 0.4, '#eef4f6')
        frames.append(img)
    return frames


PAINT = {'travel/sky': sky, 'travel/sky-dusk': lambda: sky(True), 'travel/clouds': clouds,
         'travel/mountains': mountains, 'travel/hills': hills, 'travel/road': road, 'travel/ground-air': ground_air,
         'travel/bus': bus, 'travel/plane': plane}
