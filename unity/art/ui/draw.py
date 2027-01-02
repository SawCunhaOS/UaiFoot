"""Shared painters of the scenery: dithering and the props that show up in more than one room."""
import math
import random

from pal import KEYS
from pix import art, box, canvas, hline, line, poly, put, rect, stamp, vline

SHIRT = KEYS['shirt']     # light, mid, dark: recoloured at run time
TRIM = KEYS['trim']
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


def dither(x, y, level):
    """True for about level (0..1) of the pixels, on the 4x4 Bayer grid."""
    return level * 16 > BAYER[y % 4][x % 4]


def dither_rect(img, x, y, w, h, c, level):
    for j in range(max(0, y), min(img.height, y + h)):
        for i in range(max(0, x), min(img.width, x + w)):
            if dither(i, j, level):
                put(img, i, j, c)


def gradient(img, x, y, w, h, stops, soft=6):
    """Vertical bands. stops: [(first row, colour)], dithered over `soft` rows before each change."""
    for j in range(y, y + h):
        k = max(i for i, (row, _) in enumerate(stops) if row <= j - y)
        for i in range(x, x + w):
            c = stops[k][1]
            if k + 1 < len(stops):
                near = stops[k + 1][0] - (j - y)
                if near <= soft and dither(i, j, (soft - near + 1) / (soft + 2)):
                    c = stops[k + 1][1]
            put(img, i, j, c)


def speckle(img, x, y, w, h, colors, count, seed=1, only=None):
    rng = random.Random(seed)
    for _ in range(count):
        px, py = x + rng.randrange(w), y + rng.randrange(h)
        if only is None or (0 <= px < img.width and 0 <= py < img.height and img.getpixel((px, py)) in only):
            put(img, px, py, rng.choice(colors))


def blob(img, cx, cy, rx, ry, c):
    for j in range(int(cy - ry) - 1, int(cy + ry) + 2):
        for i in range(int(cx - rx) - 1, int(cx + rx) + 2):
            if ((i + 0.5 - cx) / rx) ** 2 + ((j + 0.5 - cy) / ry) ** 2 <= 1:
                put(img, i, j, c)


# ---------------------------------------------------------------- props
def ball_prop(img, x, y):
    stamp(img, [
        '..zzz..',
        '.zffxz.',
        'zfxfffz',
        'zfxxfsz',
        'zffffxz',
        '.zxssz.',
        '..zzz..',
    ], x, y)


def bottle(img, x, y, water=True):
    """A squeeze bottle, 6x13, standing on row y+12."""
    stamp(img, [
        '..zz..',
        '..ddz.',
        '.zzzz.',
        'z90aaz',
        'z90aaz',
        'zrrrqz',
        'zyyyvz',
        'zrrrqz',
        'z90aaz',
        'z90aaz',
        'z00abz',
        'z0aabz',
        '.zzzz.',
    ], x, y, colors={'r': SHIRT[0], 'q': SHIRT[2], 'y': TRIM[0], 'v': TRIM[2]})


def pennant(img, x, y, field=None, band=None, flip=False):
    """Triangular club pennant hanging from a little rod, 14x20, no lettering."""
    stamp(img, [
        'z444444444444z',
        '.zrrrrrrrrqqz.',
        '.zrrrrrrrrqqz.',
        '.zyyyyyyyyvvz.',
        '.zrrrffrrrqqz.',
        '.zrrfzzfrrqqz.',
        '.zrrrffrrrqqz.',
        '..zrrrrrrqqz..',
        '..zyyyyyyvvz..',
        '...zrrrrqqz...',
        '...zrrrrqqz...',
        '....zrrqqz....',
        '....zyyvvz....',
        '.....zrqz.....',
        '......zz......',
        '......yy......',
        '......vv......',
    ], x, y, colors={'r': field or SHIRT[1], 'q': SHIRT[2], 'y': band or TRIM[0], 'v': TRIM[2]}, flip=flip)


def radio(img, x, y):
    """Old portable radio, 24x18 with the antenna."""
    stamp(img, [
        '...................z....',
        '..................zz....',
        '.................z9.....',
        '................z9......',
        '...zzzzzzzzzzzzz9zzz....',
        '...z.............z......',
        '.zzzzzzzzzzzzzzzzzzzzz..',
        '.z333333333333333333332z',
        '.z2wwwwwwwwwz9999999992z',
        '.z2wsxsxsxsxz9dffffff92z',
        '.z2wxsxsxsxsz9dffffff92z',
        '.z2wsxsxsxsxz9999999992z',
        '.z2wxsxsxsxsz22222222222',
        '.z2wsxsxsxsxz2cz22szz22z',
        '.z2wwwwwwwwwz2zz22zzz22z',
        '.z333333333333333333333z',
        '..zzzzzzzzzzzzzzzzzzzzz.',
        '...zz..............zz...',
    ], x, y)


def ball_bag(img, x, y):
    """Net sack full of balls, 34x26."""
    for bx, by in ((5, 16), (12, 17), (19, 16), (9, 10), (16, 10), (23, 13), (13, 4), (2, 18), (25, 18)):
        ball_prop(img, x + bx, y + by)
    # mesh over the balls
    pts = [(x + 14, y + 1), (x + 8, y + 7), (x + 1, y + 20), (x + 3, y + 25), (x + 31, y + 25),
           (x + 33, y + 20), (x + 24, y + 8), (x + 18, y + 1)]
    for a, b in zip(pts, pts[1:] + pts[:1]):
        line(img, a, b, '4')
    for d in (6, 13, 20, 27):
        line(img, (x + 16, y + 2), (x + d, y + 25), '4')
    rect(img, x + 13, y, 7, 3, '3')
    hline(img, x + 13, y, 7, '2')


def boot_pair(img, x, y):
    stamp(img, [
        '.zz....zz...',
        'zKwz..zKwz..',
        'zwwzz.zwwzz.',
        'zwfwwzzwfwwz',
        'zxxxxzzxxxxz',
        '.z.z.z.z.z..',
    ], x, y, colors={'K': 'u'})


def clay_filter(img, x, y):
    """The clay water filter every mineiro kitchen has, with its tap and a glass, 24x32."""
    stamp(img, [
        '........zzzz............',
        '.......z1661z...........',
        '........zzzz............',
        '....zzzzzzzzzzzz........',
        '...z661111667788z.......',
        '...zzzzzzzzzzzzzz.......',
        '....z6166667778z........',
        '....z6166667778z........',
        '....z6166667778z........',
        '....z6166667778z........',
        '....z6166667778z........',
        '....z6166667778z........',
        '..zzzzzzzzzzzzzzzz......',
        '..z88666666777888z......',
        '..zzzzzzzzzzzzzzzz......',
        '..z6116666666778888z....',
        '.z61666666666777788z....',
        '.z61666ffff66777788z....',
        '.z6166ffffff6777788z....',
        '.z61666ffff66777788z....',
        '.z61666666666777788z....',
        '.z61666666666777788zzz..',
        '.z66666666666777788z9az.',
        '.z66666666667777888zzaz.',
        '..z777777777778888z.zz..',
        '..zzzzzzzzzzzzzzzzz.....',
        '...z888z.....z888z......',
        '...zzzzz.....zzzzz..zzzz',
        '....................z90z',
        '....................z9az',
        '....................zaaz',
        '....................zzzz',
    ], x, y)


def cloth(img, x, y):
    """A towel thrown over something, 10x22, with club stripes near the fringe."""
    stamp(img, [
        '..zzzzzz..',
        '.zffffffz.',
        'zffffffssz',
        'zssssssssz',
        'zffsffffsz',
        'zffsffffsz',
        'zffsffffsz',
        'zffsfffssz',
        'zffsfffsz.',
        'zffsfffsz.',
        'zfsffffsz.',
        'zfsffffsz.',
        'zrrrrrrqz.',
        'zfsffffsz.',
        'zrrrrrrqz.',
        'zfsfffssz.',
        'zfsfffsssz',
        'zzzzzzzzzz',
        'zf.zf.zf.z',
        'z..z..z..z',
    ], x, y, colors={'r': SHIRT[0], 'q': SHIRT[2]})


def hanging_shirt(img, x, y):
    """Club shirt on a hanger seen from the back, 22x26."""
    stamp(img, [
        '..........aa..........',
        '.........a..a.........',
        '............a.........',
        '...........a..........',
        '......zzzzaazzzz......',
        '....zzrryyyyyyRqzz....',
        '..zzrrrrrrrrrrRRqqzz..',
        '.zrrrrrrrrrrrrRRRqqqz.',
        'zrrrrrrrrrrrrrRRRRqqqz',
        'zrrrrzrrrrrrrrRRzRqqqz',
        'zyyyzzrrrrrrrrRRzzvvvz',
        '.zzz.zyyyyyyyyyvz.zzz.',
        '.....zyyyyyyyyyvz.....',
        '.....zrrrrrrrrRRz.....',
        '.....zrrrrrrrrRRz.....',
        '.....zyyyyyyyyyvz.....',
        '.....zrrrrrrrrRRz.....',
        '.....zrrrrrrrrRRz.....',
        '.....zrrrrrrrrRRz.....',
        '.....zrrrrrrrRRqz.....',
        '.....zzzzzzzzzzzz.....',
    ], x, y, colors={'r': SHIRT[1], 'R': SHIRT[1], 'q': SHIRT[2], 'y': TRIM[0], 'v': TRIM[2]})


def wall_clock(img, cx, cy, r=9):
    blob(img, cx, cy, r + 1, r + 1, 'z')
    blob(img, cx, cy, r, r, '3')
    blob(img, cx, cy, r - 2, r - 2, 'f')
    for a in range(0, 360, 90):
        put(img, int(cx + (r - 3) * math.cos(math.radians(a))), int(cy + (r - 3) * math.sin(math.radians(a))), 'v')
    line(img, (cx, cy), (cx, cy - r + 4), 'z')
    line(img, (cx, cy), (cx + r - 5, cy), 'z')
    put(img, cx, cy, 'd')
