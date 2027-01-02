"""The places where the game happens off the pitch: tunnel, changing room, coach's office.
Small Brazilian stadium: painted walls, club pennants without words, radio, water, the ball sack.
Shirt and trim key colours mark whatever belongs to the club."""
import math
import random

import logo as lettering
import outdoors
from draw import (SHIRT, TRIM, ball_bag, ball_prop, blob, boot_pair, bottle, clay_filter, cloth, dither,
                  dither_rect, hanging_shirt, pennant, radio, speckle, wall_clock)
from pix import art, box, canvas, col, hline, line, poly, put, rect, stamp, vline

# ---------------------------------------------------------------- tunnel
MOUTH = (150, 70, 330, 184)       # the opening to the pitch


def L(u, v):
    """Left wall: u 0 at the screen edge, 1 at the mouth; v 0 ceiling, 1 floor."""
    top, bottom = u * MOUTH[1], 270 - u * (270 - MOUTH[3])
    return (u * MOUTH[0], top + v * (bottom - top))


def R(u, v):
    x, y = L(u, v)
    return (480 - x, y)


def quad(img, side, u0, u1, v0, v1, c):
    poly(img, [side(u0, v0), side(u1, v0), side(u1, v1), side(u0, v1)], c)


def framed(img, side, u0, u1, v0, v1, c, edge='z'):
    quad(img, side, u0, u1, v0, v1, c)
    pts = [tuple(map(int, side(u, v))) for u, v in ((u0, v0), (u1, v0), (u1, v1), (u0, v1))]
    for a, b in zip(pts, pts[1:] + pts[:1]):
        line(img, a, b, edge)


def outside(img):
    x0, y0, x1, y1 = MOUTH
    sky = outdoors.sky().crop((60, 52, 240, 120))
    img.paste(sky, (x0, y0))
    for x, y, c in ((170, 78, outdoors.cloud_2()), (262, 74, outdoors.cloud_2())):
        img.paste(c, (x, y), c)
    # floodlight far away
    for x in (178, 300):
        vline(img, x, 88, 24, 'v')
        box(img, x - 6, 80, 13, 9, fill='x', outline='z')
        for i in range(4):
            for j in range(2):
                put(img, x - 4 + i * 3, 82 + j * 3, 'f')
    # stands: rows of supporters, many in the club colour
    rng = random.Random(21)
    rect(img, x0, 108, x1 - x0, 26, 'w')
    for row, y in enumerate(range(108, 132, 4)):
        hline(img, x0, y + 3, x1 - x0, 'x')
        for x in range(x0 + (row % 2) * 2, x1, 4):
            shirt = rng.choice([SHIRT[0], SHIRT[1], SHIRT[1], SHIRT[0], 'f', 's', 'c', 'x'])
            skin = rng.choice(['1', '2', '3', '4', '1'])
            rect(img, x, y + 1, 3, 2, shirt)
            put(img, x + 1, y, skin)
    hline(img, x0, 107, x1 - x0, 'z')
    hline(img, x0, 106, x1 - x0, 's')
    # wall, rail and boards with invented shapes
    rect(img, x0, 132, x1 - x0, 11, 'z')
    for i, x in enumerate(range(x0 - 8, x1, 34)):
        c = ['8', 'b', '4', 'J', 'w'][i % 5]
        rect(img, x + 1, 133, 32, 8, c)
        blob(img, x + 8, 137, 3, 3, 'f')
        for k in range(4):
            rect(img, x + 15 + k * 4, 136, 2, 2, 's')
    # pitch in perspective: stripes get taller towards the camera
    rect(img, x0, 143, x1 - x0, y1 - 143, 'g')
    y, h, s = 143, 3, 0
    while y < y1:
        rect(img, x0, y, x1 - x0, h, 'gh'[s])
        y, h, s = y + h, h + 2, 1 - s
    speckle(img, x0, 150, x1 - x0, y1 - 150, ['i', 'j'], 230, seed=4)
    hline(img, x0, 146, x1 - x0, 'l')
    for a in range(0, 360, 2):          # centre circle
        put(img, int(240 + 52 * math.cos(math.radians(a))), int(164 + 11 * math.sin(math.radians(a))), 'l')
    hline(img, x0, 164, x1 - x0, 'l')
    ball_prop(img, 237, 161)


def wall(img, side, mirrored):
    """Plaster above, club paint below, darker the further from the daylight."""
    quad(img, side, 0, 1, 0, 1, 'o')
    for u0, u1, plaster, paint in ((0.0, 0.30, 'p', SHIRT[2]), (0.30, 0.68, 'o', SHIRT[2]),
                                   (0.68, 0.92, 'n', SHIRT[1]), (0.92, 1.0, 'm', SHIRT[0])):
        quad(img, side, u0, u1, 0, 0.64, plaster)
        quad(img, side, u0, u1, 0.64, 1, paint)
    quad(img, side, 0, 1, 0.622, 0.638, TRIM[0])
    quad(img, side, 0, 1, 0.638, 0.646, TRIM[2])
    quad(img, side, 0, 1, 0.668, 0.682, 'f')
    quad(img, side, 0, 1, 0.95, 1.0, 'y')
    # dithered steps between the light bands
    for u, plaster in ((0.30, 'p'), (0.68, 'o'), (0.92, 'n')):
        for k in range(1, 9):
            ua = u + (k - 1) * 0.007
            for j in range(0, 140):
                x, y = side(ua, 0.615 * j / 139)
                if dither(int(x), int(y), (9 - k) / 10):
                    put(img, int(x), int(y), plaster)
    # brick joints showing through the paint
    for i, v in enumerate((0.74, 0.815, 0.89)):
        line(img, tuple(map(int, side(0, v))), tuple(map(int, side(1, v))), SHIRT[2])


def tunnel():
    img = canvas(480, 270)
    rect(img, 0, 0, 480, 270, 'x')
    x0, y0, x1, y1 = MOUTH
    outside(img)
    # ceiling: concrete with beams
    poly(img, [(0, 0), (480, 0), (x1, y0), (x0, y0)], 'v')
    for a, b, c in ((0.0, 0.35, 'w'), (0.35, 0.7, 'v'), (0.7, 1.0, 'u')):
        poly(img, [L(a, 0), R(a, 0), R(b, 0), L(b, 0)], c)
    for u in (0.12, 0.34, 0.55, 0.74, 0.9):
        t = 0.035 * (1.2 - u)
        poly(img, [L(u, 0), R(u, 0), R(u + t, 0), L(u + t, 0)], 'x')
        (ax, ay), (bx, _) = L(u + t, 0), R(u + t, 0)
        hline(img, int(ax), int(ay), int(bx - ax), 'u')
    # lamps along the ceiling
    for u, w, h in ((0.15, 40, 5), (0.46, 24, 4)):
        y = int(u * y0)
        dither_rect(img, 240 - w // 2 - 2, y + h + 1, w + 4, 2, 'u', 0.5)
        box(img, 240 - w // 2 - 2, y - 2, w + 4, h + 3, fill='x', outline='z')
        rect(img, 240 - w // 2, y + 1, w, h - 2, 'f')
        for x in range(240 - w // 2 + 6, 240 + w // 2, 8):
            vline(img, x, y + 1, h - 2, '0')
    # floor
    poly(img, [(0, 270), (x0, y1), (x1, y1), (480, 270)], 'u')
    poly(img, [(0, 270), (x0, y1), (x0 + 26, y1), (70, 270)], 'v')
    poly(img, [(480, 270), (x1, y1), (x1 - 26, y1), (410, 270)], 'v')
    # daylight on the floor
    poly(img, [(x0 + 26, y1), (x1 - 26, y1), (350, 226), (130, 226)], 't')
    poly(img, [(x0 + 40, y1), (x1 - 40, y1), (300, 204), (180, 204)], 's')
    speckle(img, 0, y1, 480, 270 - y1, ['v', 't'], 900, seed=8, only={col('u'), col('t')})
    # rubber mat with club edges
    poly(img, [(134, 270), (205, y1), (275, y1), (346, 270)], TRIM[2])
    poly(img, [(138, 270), (207, y1), (273, y1), (342, 270)], SHIRT[2])
    poly(img, [(156, 270), (214, y1), (266, y1), (324, 270)], 'x')
    for y in (190, 197, 206, 217, 230, 246, 263):
        t = (y - y1) / 86
        hline(img, int(214 - 58 * t) + 1, y, int(52 + 116 * t) - 2, 'w')
    for side in (0, 1):
        wall(img, (L, R)[side], side == 1)
    # corners
    for a, b in (((0, 0), (x0, y0)), ((480, 0), (x1, y0)), ((0, 269), (x0, y1)), ((479, 269), (x1, y1))):
        line(img, a, b, 'z')
    # the mouth: concrete frame, daylight edge and a blank sign for the UI to write on
    rect(img, x0 - 7, y0 - 7, x1 - x0 + 14, 7, 's')
    rect(img, x0 - 7, y0, 7, y1 - y0, 't')
    rect(img, x1, y0, 7, y1 - y0, 't')
    vline(img, x0 - 2, y0, y1 - y0, '9')
    vline(img, x1 + 1, y0, y1 - y0, '9')
    hline(img, x0 - 7, y0 - 2, x1 - x0 + 14, '9')
    box(img, x0 - 8, y0 - 8, x1 - x0 + 16, y1 - y0 + 9, outline='z')
    box(img, x0 - 1, y0 - 1, x1 - x0 + 2, y1 - y0 + 2, outline='z')
    for x in (x0 - 6, x1 + 1):          # hazard paint at the foot of the frame
        for y in range(y1 - 24, y1):
            for i in range(5):
                put(img, x + i, y, 'c' if (i + y) // 4 % 2 else 'x')
    rect(img, x0 - 7, y1, x1 - x0 + 14, 5, 's')
    hline(img, x0 - 7, y1, x1 - x0 + 14, '9')
    box(img, x0 - 8, y1 - 1, x1 - x0 + 16, 7, outline='z')
    box(img, 186, 42, 108, 22, fill=SHIRT[1], outline='z', notch=True)
    box(img, 189, 45, 102, 16, fill='f', outline='z')
    hline(img, 190, 59, 100, 'n')
    for x in (192, 286):
        put(img, x, 52, 'v')
    for x in (200, 279):
        vline(img, x, 30, 12, 'z')

    # left wall: pennants on a string, dressing room door, radio on a shelf
    line(img, (6, 44), (128, 85), 'z')
    pennant(img, 14, 47)
    pennant(img, 46, 58, field=TRIM[0], band=SHIRT[1])
    pennant(img, 78, 69)
    framed(img, L, 0.52, 0.76, 0.24, 0.955, '3')
    quad(img, L, 0.545, 0.735, 0.27, 0.955, '2')
    quad(img, L, 0.57, 0.71, 0.32, 0.47, '3')
    quad(img, L, 0.57, 0.71, 0.74, 0.9, '3')
    framed(img, L, 0.58, 0.70, 0.50, 0.57, 'f')
    hx, hy = map(int, L(0.72, 0.66))
    rect(img, hx - 3, hy, 4, 3, 'c')
    rect(img, 12, 142, 40, 4, '2')
    hline(img, 12, 142, 40, '1')
    box(img, 12, 142, 40, 5, outline='z')
    line(img, (18, 147), (24, 153), 'z')
    line(img, (46, 147), (40, 153), 'z')
    radio(img, 19, 124)
    # right wall: clock, extinguisher, a plaque with a ball, bench with water and towel
    wall_clock(img, 437, 92, 13)
    framed(img, R, 0.50, 0.74, 0.22, 0.52, '3')
    framed(img, R, 0.525, 0.715, 0.25, 0.49, 'f')
    crest_shape = [(0.56, 0.28), (0.68, 0.28), (0.68, 0.40), (0.62, 0.47), (0.56, 0.40)]
    poly(img, [R(u, v) for u, v in crest_shape], SHIRT[1])
    poly(img, [R(u, v) for u, v in ((0.56, 0.33), (0.68, 0.33), (0.68, 0.36), (0.56, 0.36))], TRIM[0])
    for (ua, va), (ub, vb) in zip(crest_shape, crest_shape[1:] + crest_shape[:1]):
        line(img, tuple(map(int, R(ua, va))), tuple(map(int, R(ub, vb))), 'z')
    ball_prop(img, int(R(0.62, 0.40)[0]) - 3, int(R(0.62, 0.40)[1]) - 2)
    stamp(img, ['..zzz...', '...z.zz.', '..zzz..z', '.zdddz.z', 'zddddez.', 'zdfddez.', 'zdfddez.', 'zdfddez.',
                'zdddeez.', 'zdddeez.', 'zdddeez.', 'zdddeez.', 'zdddeez.', 'zdddeez.', '.zeeez..', '..zzz...'],
          346, 138)
    # bench against the right wall
    poly(img, [(362, 206), (480, 244), (480, 252), (362, 211)], '3')
    poly(img, [(372, 202), (480, 232), (480, 244), (362, 206)], '1')
    line(img, (372, 202), (479, 232), 'z')
    line(img, (362, 206), (479, 244), 'z')
    line(img, (362, 211), (479, 252), 'z')
    line(img, (362, 206), (372, 202), 'z')
    for x, y, h in ((370, 212, 14), (420, 229, 20), (466, 244, 24)):
        rect(img, x, y, 5, h, '4')
        box(img, x - 1, y, 7, h + 1, outline='z')
    bottle(img, 392, 196)
    bottle(img, 401, 198)
    bottle(img, 410, 201)
    cloth(img, 442, 222)
    # floor things
    ball_bag(img, 38, 226)
    ball_prop(img, 82, 248)
    ball_prop(img, 30, 256)
    return img


# ---------------------------------------------------------------- changing room
def tiles(img, x, y, w, h, face, grout, size=10):
    rect(img, x, y, w, h, face)
    for j in range(y, y + h, size):
        hline(img, x, j, w, grout)
    for i in range(x, x + w, size):
        vline(img, i, y, h, grout)


def stall(img, x, number):
    """One open wooden locker, 46x88, starting at row 14."""
    rect(img, x, 14, 46, 90, '3')
    box(img, x, 14, 46, 90, outline='z')
    rect(img, x + 3, 17, 40, 70, '4')
    rect(img, x + 3, 17, 40, 2, '5')
    vline(img, x + 3, 17, 70, '5')
    vline(img, x + 1, 15, 88, '2')
    vline(img, x + 44, 15, 88, '4')
    hline(img, x + 1, 15, 44, '1')
    # top shelf
    rect(img, x + 3, 31, 40, 3, '2')
    hline(img, x + 3, 31, 40, '1')
    hline(img, x + 3, 34, 40, 'z')
    vline(img, x + 8, 37, 5, 'a')
    hline(img, x + 5, 37, 36, '0')
    hanging_shirt(img, x + 12, 37)
    rect(img, x + 14, 22, 18, 7, 'f')          # blank name tag
    box(img, x + 14, 22, 18, 8, outline='z')
    hline(img, x + 17, 25, 12, 'v')
    if number % 3 == 0:
        bottle(img, x + 35, 18)
    elif number % 3 == 1:
        ball_prop(img, x + 35, 24)
    else:
        box(img, x + 33, 24, 10, 7, fill=SHIRT[1], outline='z')
        hline(img, x + 34, 27, 8, TRIM[0])
    if number % 3 == 1:
        cloth(img, x + 2, 32)


def window(img, x, y, w, h):
    rect(img, x, y, w, h, '3')
    box(img, x, y, w, h, outline='z')
    view = outdoors.sky().crop((50, 120 - (h - 8), 50 + w - 8, 120))
    img.paste(view, (x + 4, y + 4))
    box(img, x + 3, y + 3, w - 6, h - 6, outline='z')
    vline(img, x + w // 2, y + 4, h - 8, '2')
    vline(img, x + w // 2 + 1, y + 4, h - 8, '4')
    for i in range(6):                          # glint
        put(img, x + 8 + i, y + 12 - i, '9')
        put(img, x + 11 + i, y + 12 - i, '9')
    rect(img, x - 3, y + h, w + 6, 3, '2')
    box(img, x - 3, y + h, w + 6, 4, outline='z')


def lockers():
    img = canvas(480, 120)
    tiles(img, 0, 0, 480, 104, 'm', 'n')
    rect(img, 0, 0, 480, 7, SHIRT[1])
    hline(img, 0, 6, 480, SHIRT[2])
    rect(img, 0, 7, 480, 3, TRIM[0])
    hline(img, 0, 10, 480, 'o')
    tiles(img, 0, 78, 480, 26, 'n', 'o')
    # floor tiles
    rect(img, 0, 104, 480, 16, 't')
    hline(img, 0, 104, 480, 'w')
    hline(img, 0, 105, 480, 'u')
    hline(img, 0, 112, 480, 'u')
    for x in range(-8, 496, 24):
        line(img, (x + 8, 105), (x + 4, 112), 'u')
        line(img, (x + 4, 112), (x - 2, 119), 'u')
    speckle(img, 0, 106, 480, 14, ['s', 'u'], 420, seed=3)

    for n, x in enumerate((52, 100, 148, 196, 244)):
        stall(img, x, n)
    for n, x in enumerate((384, 432)):
        stall(img, x, n + 5)
    # bench along every locker
    for x0, x1 in ((48, 294), (380, 480)):
        rect(img, x0, 87, x1 - x0, 4, '1')
        rect(img, x0, 91, x1 - x0, 3, '3')
        hline(img, x0, 86, x1 - x0, 'z')
        hline(img, x0, 94, x1 - x0, 'z')
        vline(img, x0, 87, 7, 'z')
        vline(img, x1 - 1, 87, 7, 'z')
        for x in range(x0 + 6, x1 - 4, 48):
            rect(img, x, 95, 4, 14, '4')
            box(img, x - 1, 94, 6, 16, outline='z')
    for x in (60, 164, 262, 400):
        boot_pair(img, x, 103)
    for x in (92, 99, 236, 456):
        bottle(img, x, 74)
    cloth(img, 186, 86)
    radio(img, 128, 69)
    # window to the hills, pennants and the clock between the two groups
    window(img, 306, 30, 62, 46)
    pennant(img, 298, 11, field=SHIRT[1])
    pennant(img, 362, 11, field=TRIM[0], band=SHIRT[1])
    wall_clock(img, 337, 19, 8)
    ball_bag(img, 318, 84)
    ball_prop(img, 354, 104)
    # corner: the clay filter on a stool and a medical bag
    rect(img, 8, 84, 34, 4, '2')
    box(img, 8, 83, 34, 6, outline='z')
    for x in (11, 36):
        rect(img, x, 89, 3, 19, '3')
        box(img, x - 1, 88, 5, 21, outline='z')
    clay_filter(img, 12, 53)
    bag = medbag()
    img.paste(bag, (13, 96), bag)
    pennant(img, 8, 14)
    pennant(img, 28, 14, field=TRIM[0], band=SHIRT[1])
    return img


# ---------------------------------------------------------------- coach's office
def trophy(img, x, y, big=False):
    rows = ['.zzzzzzzzz.', 'zzcffccccz7', 'z.zfccccz.z', 'zzzfccc7zzz', '...zcc7z...', '....zcz....',
            '....zcz....', '...zcccz...', '..z33333z..', '..zzzzzzz..']
    rows = [r.replace('7', 'z') for r in rows]
    stamp(img, rows, x, y)
    if not big:
        return
    stamp(img, ['..zzz..', '..zfz..'], x + 2, y - 2)


def office():
    img = canvas(480, 120)
    rect(img, 0, 0, 480, 96, 'm')
    dither_rect(img, 0, 0, 480, 10, 'n', 0.5)
    hline(img, 0, 0, 480, 'o')
    speckle(img, 0, 8, 480, 66, ['n'], 500, seed=12)
    rect(img, 0, 70, 480, 26, SHIRT[1])
    rect(img, 0, 66, 480, 3, TRIM[0])
    hline(img, 0, 69, 480, TRIM[2])
    hline(img, 0, 65, 480, 'z')
    for x in range(0, 480, 16):
        vline(img, x, 70, 26, SHIRT[2])
    rect(img, 0, 93, 480, 3, '4')
    hline(img, 0, 92, 480, 'z')
    # wooden floor
    for i, y in enumerate(range(96, 120, 6)):
        rect(img, 0, y, 480, 6, '2' if i % 2 else '3')
        hline(img, 0, y, 480, '4')
        for x in range((i * 37) % 64, 480, 64):
            vline(img, x, y, 6, '4')
    speckle(img, 0, 97, 480, 23, ['4', '1'], 300, seed=6)
    hline(img, 0, 96, 480, 'z')

    # door with a blank plate
    rect(img, 10, 18, 42, 78, '3')
    box(img, 10, 18, 42, 79, outline='z')
    box(img, 14, 22, 34, 74, fill='2', outline='4')
    for y in (28, 66):
        box(img, 20, y, 22, 22, fill='3', outline='4')
    rect(img, 21, 55, 20, 7, 'f')
    box(img, 21, 55, 20, 7, outline='z')
    rect(img, 41, 62, 4, 3, 'c')

    # window with the ground outside: hills, floodlight
    window(img, 66, 18, 90, 44)
    vline(img, 128, 30, 28, 'v')
    box(img, 122, 23, 13, 9, fill='x', outline='z')
    for i in range(4):
        for j in range(2):
            put(img, 124 + i * 3, 25 + j * 3, 'f')
    for x in (62, 152):                         # curtains in the club colour
        for i in range(8):
            rect(img, x + i, 16, 1, 40 + (i % 3), SHIRT[0] if i % 3 == 1 else SHIRT[2] if i % 3 == 0 else SHIRT[1])
        hline(img, x, 44, 8, TRIM[0])
    rect(img, 60, 14, 102, 3, '4')
    box(img, 60, 13, 102, 5, outline='z')

    # cork calendar with no words
    box(img, 172, 20, 34, 30, fill='f', outline='z')
    rect(img, 173, 21, 32, 6, SHIRT[1])
    for i in range(6):
        for j in range(4):
            rect(img, 176 + i * 5, 30 + j * 5, 3, 3, 's')
    rect(img, 186, 35, 3, 3, 'd')
    rect(img, 196, 45, 3, 3, SHIRT[1])

    # framed team photo
    box(img, 214, 18, 46, 30, fill='4', outline='z')
    rect(img, 217, 21, 40, 24, 'C')
    rect(img, 217, 36, 40, 9, 'g')
    for row, y in enumerate((27, 33)):
        for x in range(219 + row * 3, 253, 6):
            rect(img, x, y + 2, 4, 5, SHIRT[1])
            rect(img, x + 1, y, 2, 2, '2' if (x + row) % 4 else '4')
    pennant(img, 266, 18)

    # tactics board
    box(img, 292, 14, 84, 48, fill='3', outline='z')
    rect(img, 295, 17, 78, 42, 'J')
    box(img, 297, 19, 74, 38, outline='F')
    vline(img, 334, 19, 38, 'F')
    for a in range(0, 360, 6):
        put(img, int(334 + 9 * math.cos(math.radians(a))), int(38 + 9 * math.sin(math.radians(a))), 'F')
    for x, y in ((304, 24), (304, 46), (316, 35), (352, 27), (354, 44)):
        stamp(img, ['.ff.', 'f..f', 'f..f', '.ff.'], x, y)
    for x, y in ((324, 24), (344, 50), (362, 36)):
        stamp(img, ['c..c', '.cc.', '.cc.', 'c..c'], x, y)
    line(img, (309, 27), (322, 33), 'f')
    line(img, (322, 33), (344, 28), 'f')
    line(img, (344, 28), (340, 26), 'f')
    line(img, (344, 28), (341, 32), 'f')
    rect(img, 300, 62, 68, 3, '2')
    rect(img, 306, 61, 5, 2, 'f')
    rect(img, 316, 61, 5, 2, 'c')

    # trophy shelf
    for y in (36, 62):
        rect(img, 388, y, 58, 4, '2')
        hline(img, 388, y, 58, '1')
        box(img, 388, y - 1, 58, 6, outline='z')
    trophy(img, 393, 26)
    trophy(img, 412, 26, big=True)
    ball_prop(img, 432, 28)
    trophy(img, 400, 52)
    box(img, 422, 49, 18, 12, fill='f', outline='z')
    blob(img, 431, 55, 3, 3, SHIRT[1])

    # clay filter on its table
    rect(img, 448, 72, 28, 4, '1')
    box(img, 448, 71, 28, 6, outline='z')
    for x in (451, 470):
        rect(img, x, 77, 3, 30, '3')
        box(img, x - 1, 76, 5, 32, outline='z')
    clay_filter(img, 452, 40)

    # filing cabinet with a fan
    box(img, 62, 68, 30, 38, fill='a', outline='z')
    for y in (71, 83, 94):
        box(img, 65, y, 24, 9, fill='0', outline='b')
        rect(img, 73, y + 3, 8, 2, 'b')
    blob(img, 77, 54, 11, 11, 'z')
    blob(img, 77, 54, 10, 10, 'a')
    blob(img, 77, 54, 8, 8, 'w')
    for a in (0, 120, 240):
        blob(img, 77 + 4 * math.cos(math.radians(a)), 54 + 4 * math.sin(math.radians(a)), 3.4, 3.4, '0')
    blob(img, 77, 54, 2, 2, '9')
    rect(img, 75, 65, 4, 2, 'z')
    rect(img, 70, 66, 14, 2, 'z')

    # chair behind the desk, then the desk
    box(img, 208, 54, 30, 30, fill='x', outline='z', notch=True)
    box(img, 212, 58, 22, 20, fill='w', outline='z', notch=True)
    rect(img, 168, 74, 116, 6, '1')
    hline(img, 168, 74, 116, 'n')
    box(img, 167, 73, 118, 8, outline='z')
    rect(img, 172, 81, 108, 28, '2')
    box(img, 171, 80, 110, 30, outline='z')
    for x in (176, 240):
        box(img, x, 85, 36, 20, fill='3', outline='4')
        rect(img, x + 14, 88, 8, 2, 'c')
    pennant(img, 219, 83)
    radio(img, 176, 56)
    # papers, mug of coffee, phone, desk lamp
    for x, y in ((212, 69), (215, 68)):
        box(img, x, y, 16, 5, fill='f', outline='z')
    hline(img, 218, 70, 9, 'v')
    stamp(img, ['.s.s....', '..s.....', 'zzzzzz..', 'z4444z..', 'zrrrrzzz', 'zrrrrz.z', 'zrrrrzzz', '.zzzz...'],
          234, 66, colors={'r': SHIRT[1]})
    stamp(img, ['..zzzzzzzzz..', '.zxxxxxxxxxz.', 'zxxzzzzzzzxxz', '.zz.zwwwz.zz.', '...zwsxswz...',
                '..zwwxsxwwz..', '..zzzzzzzzz..'], 247, 67)
    stamp(img, ['...zzzzz....', '..zrrrrrz...', '.zrrrrrrrz..', '.zffffffqz..', '..zzzzzzz...', '.....zz.....',
                '......z.....', '.....zz.....', '....zz......', '...zzzzzz...', '..zaaaaaaz..'],
          262, 63, colors={'r': SHIRT[1], 'q': SHIRT[2]})
    # floor: ball sack and a loose ball
    ball_bag(img, 352, 84)
    ball_prop(img, 390, 106)
    boot_pair(img, 296, 101)
    return img


# ---------------------------------------------------------------- small pieces
def sign():
    """Wooden board on two posts, blank: the words come from the UI."""
    img = canvas(48, 32)
    for x in (9, 36):
        rect(img, x, 19, 3, 12, '3')
        box(img, x - 1, 18, 5, 14, outline='z')
    rect(img, 2, 2, 44, 19, '2')
    hline(img, 3, 3, 42, '1')
    hline(img, 3, 11, 42, '3')
    hline(img, 3, 19, 42, '4')
    speckle(img, 3, 4, 42, 15, ['3', '1'], 40, seed=2)
    box(img, 1, 1, 46, 21, outline='z', notch=True)
    for x, y in ((4, 4), (43, 4), (4, 18), (43, 18)):
        put(img, x, y, 's')
    return img


def medbag():
    """White first aid bag with a green cross (the red cross emblem is protected)."""
    return art([
        '........................',
        '........zzzzzzzz........',
        '.......zssssssssz.......',
        '.......zsz....zsz.......',
        '...zzzzzzzzzzzzzzzzzz...',
        '..zfffffffffffffffffsz..',
        '.zffffffffffffffffffssz.',
        '.zffffffffHHHHfffffffsz.',
        '.zffffffffHHHHfffffffsz.',
        '.zffffffHHHHHHHHfffffsz.',
        '.zffffffHHHHHHHHfffffsz.',
        '.zffffffffHHHHfffffffsz.',
        '.zffffffffHHHHfffffffsz.',
        '.zffffffffffffffffffssz.',
        '.zsffffffffffffffffsssz.',
        '.zssssssssssssssssssstz.',
        '.zttttttttttttttttttttz.',
        '..zzzzzzzzzzzzzzzzzzzz..',
        '........................',
        '........................',
    ])


def logo():
    return lettering.render()
