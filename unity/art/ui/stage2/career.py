"""The end of a career, the year's album and the hall of fame."""
import math
import random

from extra.actors import front_person, tortoise_walk
from extra.kit import box, ell, line, outlined, poly, put, rect, speckle

from .ceremony import banner, crowd_wall, litter, pitch
from .club import KEY_SHIRT, KEY_SHIRT2, KEY_TRIM, floodlight
from .common import OUTLINE, canvas, col, ellipse_set, paint, rect_set
from .training import man
from . import manifest


def farewell_field():
    img = canvas(480, 270, '#f0bb95')
    for y, c in ((0, '#37576a'), (28, '#8c3f2c'), (56, '#d57f24'), (80, '#f7c62f')):
        rect(img, 0, y, 480, 120 - y, c)
        if y:
            speckle(img, rect_set(0, y - 5, 480, 5), c, 0.5)
    for x in (26, 454):
        floodlight(img, x, 40, 100, 3)
    crowd_wall(img, 66, 11, 21)
    for x, w in ((20, 80), (380, 80), (150, 50), (282, 50)):
        banner(img, x, 104 if w > 60 else 132, w, 13)
    rect(img, 164, 33, 152, 20, KEY_SHIRT, outline=OUTLINE)          # the banner that takes the coach's name
    rect(img, 166, 35, 148, 16, KEY_TRIM)
    rect(img, 168, 36, 144, 14, '#f7eec8')
    for x in (164, 315):
        rect(img, x, 53, 1, 16, OUTLINE)
    rect(img, 0, 156, 480, 6, '#eef4f6', outline=OUTLINE)
    pitch(img, 162)
    ell(img, 240, 236, 96, 26, '#f4f1dc')
    ell(img, 240, 236, 94, 24, '#46963f')
    rect(img, 0, 235, 480, 1, '#f4f1dc')
    litter(img, 22, 170, 160)
    return img


def old_coach(n):
    """The coach many seasons later: same face, white hair, waving goodbye."""
    frames = []
    for f in range(6):
        x = (20, 24, 27, 24, 20, 17)[f]
        frames.append(front_person((112, 144), (56, 138), 1.25, coat=None, coach=n, grey=True,
                                   face=('smile', 'smile', 'joy', 'joy', 'smile', 'smile')[f],
                                   arms=(((-17, -36), (-6, -41), (1, -0.2), 'fist'),
                                         ((20, -53), (x, -70), ((x - 20) * 0.08, -1), 'open'))))
    return frames


def wave_line():
    """Everybody in one line: the players and, slow at the end of it, Ventania."""
    frames = []
    turtle = tortoise_walk()
    for f in range(4):
        img = canvas(480, 56)
        for i in range(13):
            clip_, way = (('clap', 'down'), ('jump', 'down'), ('clap', 'down'))[i % 3]
            x = 8 + i * 33
            put(img, man(clip_, way, f + i, who=i, flip=i % 2 == 0), x, 22 + (i % 2) * 2)
        put(img, turtle[f], 424, 16)
        frames.append(img)
    return frames


# ---------------------------------------------------------------- the book that closes
PAGE, PAGE_SHADE, LEATHER = '#f7eec8', '#e2cd9c', '#6f4024'


def scribbles(img, x, y, w, rows, seed, step=6):
    rng = random.Random(seed)
    for r in range(rows):
        at = x
        while at < x + w - 6:
            n = rng.randrange(4, 14)
            rect(img, at, y + r * step, min(n, x + w - at), 2, '#9c805a')
            at += n + 3


def little_photo(img, x, y, w, h, seed):
    """A snapshot too small for faces: pitch, sky, a few shirts and a golden cup."""
    rect(img, x - 2, y - 2, w + 4, h + 4, '#ffffff', outline=OUTLINE)
    rect(img, x, y, w, h, '#9ad3ee')
    rect(img, x, y + h // 2, w, h - h // 2, '#53a446')
    rng = random.Random(seed)
    for i in range(max(2, w // 12)):
        px_ = x + 3 + i * 10 + rng.randrange(3)
        if px_ + 5 < x + w:
            rect(img, px_, y + h // 2 - 2, 5, h // 3, KEY_SHIRT)
            ell(img, px_ + 2.5, y + h // 2 - 4, 2, 2, '#dfa272')
    rect(img, x + w // 2 - 1, y + 2, 4, 4, '#ffd21f')


def open_book(img, x, y, w, h, seed, blank_right=False):
    half = w // 2
    rect(img, x - 5, y + 3, w + 10, h + 2, LEATHER, outline=OUTLINE)
    for side in (0, 1):
        px_ = x + side * half
        rect(img, px_, y, half, h, PAGE, outline=OUTLINE)
        rect(img, px_ + (half - 5 if side == 0 else 0), y, 5, h, PAGE_SHADE)
        rect(img, px_ + 2, y + h - 3, half - 4, 1, PAGE_SHADE)
    rect(img, x + half, y - 1, 1, h + 2, OUTLINE)
    little_photo(img, x + 10, y + 10, half - 24, h // 2 - 8, seed)
    scribbles(img, x + 10, y + h // 2 + 12, half - 20, (h // 2 - 18) // 6, seed)
    if not blank_right:
        scribbles(img, x + half + 10, y + 12, half - 20, (h - 22) // 6, seed + 1)


def leaf(img, spine, y, h, reach, lift, back=False):
    """A page in the air: its free edge is `reach` from the spine and `lift` higher."""
    pts = [(spine, y), (spine + reach, y - lift), (spine + reach, y + h - lift), (spine, y + h)]
    poly(img, pts, PAGE_SHADE if back else PAGE, outline=OUTLINE)
    if abs(reach) > 16:
        for r in range(6):
            a = (spine + reach * 0.18, y + 14 + r * 10 - lift * 0.18)
            b = (spine + reach * 0.82, y + 14 + r * 10 - lift * 0.82)
            line(img, a, b, '#9c805a')


def cover(img, x, y, w, h):
    box(img, x, y, w, h, '#8e0f24', hi='#9c1f2c', lo='#4f2c1e')
    rect(img, x + 6, y, 2, h, '#4f2c1e')
    for cx, cy in ((x + 10, y + 3), (x + w - 12, y + 3), (x + 10, y + h - 11), (x + w - 12, y + h - 11)):
        rect(img, cx, cy, 9, 8, '#f7c62f', outline=OUTLINE)
        rect(img, cx + 2, cy + 2, 3, 2, '#fbf4d8')
    rect(img, x + 6, y + h, w - 10, 4, PAGE_SHADE, outline=OUTLINE)


def book():
    frames = []
    W, H = 192, 128
    for f in range(8):
        img = canvas(W, H)
        if f <= 4:
            open_book(img, 10, 22, 172, 100, 3 if f < 2 else 5)
            if f == 1:
                leaf(img, 96, 22, 100, 66, 14)
            elif f == 2:
                leaf(img, 96, 22, 100, 10, 20)
            elif f == 3:
                leaf(img, 96, 22, 100, -62, 14, back=True)
        elif f == 5:                                      # the right half comes over
            open_book(img, 10, 22, 172, 100, 5)
            poly(img, [(96, 20), (150, 4), (150, 106), (96, 124)], '#9c1f2c', outline=OUTLINE)
            poly(img, [(96, 22), (144, 10), (144, 100), (96, 120)], PAGE_SHADE)
        elif f == 6:
            cover(img, 48, 20, 100, 102)
            poly(img, [(48, 20), (28, 6), (28, 108), (48, 122)], '#9c1f2c', outline=OUTLINE)
        else:
            cover(img, 46, 22, 100, 102)
            rect(img, 58, 34, 76, 28, '#f7c62f', outline=OUTLINE)
            rect(img, 60, 36, 72, 24, PAGE)                 # blank: the game writes the coach's name
            ell(img, 96, 90, 13, 13, '#f4f1dc', outline=OUTLINE)
            poly(img, [(96, 83), (102, 88), (100, 95), (92, 95), (90, 88)], '#34313f')
        frames.append(img)
    return frames


def book_spread():
    img = canvas(384, 216)
    rect(img, 4, 10, 376, 204, LEATHER, outline=OUTLINE)
    for side in (0, 1):
        x = 10 + side * 182
        rect(img, x, 4, 182, 202, PAGE, outline=OUTLINE)
        rect(img, x + (174 if side == 0 else 0), 4, 8, 202, PAGE_SHADE)
        rect(img, x + 3, 203, 176, 1, PAGE_SHADE)
    rect(img, 192, 3, 1, 204, OUTLINE)
    rect(img, 22, 26, 152, 112, '#ffffff', outline=OUTLINE)            # where the photo goes
    rect(img, 26, 30, 144, 104, '#c4a874')
    for x, y, dx, dy in ((20, 24, 1, 1), (176, 24, -1, 1), (20, 140, 1, -1), (176, 140, -1, -1)):
        poly(img, [(x, y), (x + dx * 14, y), (x, y + dy * 14)], '#8a5030', outline=OUTLINE)
    poly(img, [(344, 4), (356, 4), (356, 40), (350, 34), (344, 40)], KEY_SHIRT, outline=OUTLINE)   # bookmark
    return img


# ---------------------------------------------------------------- the year's album
def wood_table(img):
    rect(img, 0, 0, 480, 270, '#8a5030')
    for y in range(0, 270, 30):
        rect(img, 0, y, 480, 1, '#4f2c1e')
        rect(img, 0, y + 1, 480, 1, '#a9683a')
    rng = random.Random(2)
    for _ in range(220):
        rect(img, rng.randrange(470), rng.randrange(268), rng.randrange(3, 9), 1, '#6f4024')


def tape(img, x, y):
    rect(img, x, y, 22, 7, '#ebd999')
    speckle(img, rect_set(x, y, 22, 7), '#fbf4d8', 0.35)
    for i in range(0, 7, 2):
        img.putpixel((x, y + i), col('#c3aa55'))
        img.putpixel((x + 21, y + i), col('#c3aa55'))


def album_pages(img):
    rect(img, 34, 22, 412, 232, '#37576a', outline=OUTLINE)            # the album's cloth cover
    for side in (0, 1):
        x = 40 + side * 200
        rect(img, x, 24, 200, 224, '#e2cd9c', outline=OUTLINE)
        speckle(img, rect_set(x + 2, 26, 196, 220), '#ebd999', 0.12)
        rect(img, x + (192 if side == 0 else 0), 24, 8, 224, '#c4a874')
    rect(img, 240, 23, 1, 226, OUTLINE)
    for y in range(40, 240, 40):                                        # binding rings
        box(img, 233, y, 15, 7, '#b8ccd6', hi='#eef4f6', lo='#85828e')


def album_page():
    img = canvas(480, 270)
    wood_table(img)
    album_pages(img)
    rect(img, 58, 28, 164, 18, PAGE, outline=OUTLINE)                  # the year goes here
    for x, y in ((64, 60), (264, 44)):
        rect(img, x - 4, y - 4, 160, 104, '#ffffff', outline=OUTLINE)
        rect(img, x, y, 152, 96, '#c4a874')
        tape(img, x - 12, y - 7)
        tape(img, x + 142, y - 7)
    for x, y, w, h in ((64, 170, 152, 40), (264, 154, 152, 56)):       # ruled labels for the captions
        rect(img, x, y, w, h, PAGE, outline=OUTLINE)
        for ly in range(y + 11, y + h - 2, 11):
            rect(img, x + 4, ly, w - 8, 1, PAGE_SHADE)
    for cx, cy, c in ((90, 226, '#ffd21f'), (418, 232, '#dd3333')):    # stickers
        ell(img, cx, cy, 11, 11, c, outline=OUTLINE)
        ell(img, cx, cy, 5, 5, '#f4f1dc', outline=OUTLINE)
        rect(img, cx - 1, cy - 1, 3, 3, '#34313f')
    rect(img, 300, 224, 60, 10, KEY_SHIRT, outline=OUTLINE)            # a scarf stripe glued in
    rect(img, 300, 228, 60, 2, KEY_TRIM)
    return img


def album_turn():
    """Half size: show at 2x at 'at' (art pixels). The leaf lifts from the right page and lands on the left."""
    frames = []
    spine, y, h = 100, 0, 112
    steps = ((98, 2), (82, 9), (52, 12), (10, 10), (-40, 12), (-74, 10), (-92, 5), (-99, 1))
    for reach, lift in steps:
        img = canvas(200, 112)
        pts = [(spine, y + 12), (spine + reach, y + 12 - lift), (spine + reach, y + h - 2 - lift),
               (spine, y + h - 2)]
        poly(img, pts, '#c4a874' if reach < 0 else '#e2cd9c', outline=OUTLINE)
        for r in range(5):
            if abs(reach) > 20:
                line(img, (spine + reach * 0.18, 36 + r * 13 - lift * 0.18),
                     (spine + reach * 0.84, 36 + r * 13 - lift * 0.84), '#9c805a')
        frames.append(img)
    return frames


def photo_frame():
    img = canvas(24, 24)
    rect(img, 1, 1, 22, 22, '#ffffff', outline=OUTLINE)
    for x in range(8, 16):
        for y in range(8, 16):
            img.putpixel((x, y), (0, 0, 0, 0))
    for x in range(7, 17):
        for y in (7, 16):
            img.putpixel((x, y), col('#c4a874'))
            img.putpixel((y, x), col('#c4a874'))
    return img


# ---------------------------------------------------------------- hall of fame
def hall():
    img = canvas(480, 270, '#4f2c1e')
    rect(img, 0, 0, 480, 236, '#8e0f24')
    for x in range(0, 480, 24):
        rect(img, x, 0, 12, 236, '#9c1f2c')
    rect(img, 0, 0, 480, 20, '#4f2c1e')
    rect(img, 0, 20, 480, 3, '#f7c62f', outline=OUTLINE)
    rect(img, 0, 30, 480, 2, '#d57f24')
    rect(img, 0, 236, 480, 34, '#6f4024')
    for x in range(0, 480, 40):
        rect(img, x, 236, 1, 34, '#4f2c1e')
        rect(img, x + 20, 252, 1, 18, '#4f2c1e')
    rect(img, 0, 236, 480, 3, '#4f2c1e', outline=OUTLINE)
    layout = next(e for n, _, _, e in manifest.PIECES if n == 'career/hall')['layout']
    for i, ((x, y, w, h), (px_, py_, pw, ph)) in enumerate(zip(layout['frames'], layout['plaques'])):
        box(img, x - 4, y - 4, w + 8, h + 8, '#f7c62f', hi='#fbf4d8', lo='#d57f24')
        rect(img, x, y, w, h, '#1b3644', outline=OUTLINE)
        speckle(img, ellipse_set(x + w / 2, y + h * 0.4, w * 0.42, h * 0.42), '#37576a', 0.5)
        box(img, px_ - 1, py_ - 1, pw + 2, ph + 2, '#c4a874', hi='#ebd999', lo='#9c805a')
        box(img, x + w // 2 - 7, y - 14, 14, 5, '#d57f24', hi='#ffd21f')      # picture lamp
        speckle(img, {(a, b) for b in range(y - 9, y - 4) for a in range(x + w // 2 - 8 - (b - y + 9),
                                                                     x + w // 2 + 8 + (b - y + 9))},
                '#f6d878', 0.4)
    for x in (24, 160, 320, 456):                                           # velvet rope
        rect(img, x - 2, 236, 5, 26, '#f7c62f', outline=OUTLINE)
        ell(img, x + 0.5, 234, 4, 4, '#ffd21f', outline=OUTLINE)
        rect(img, x - 6, 262, 13, 4, '#d57f24', outline=OUTLINE)
    for a, b in ((27, 157), (163, 317), (323, 453)):
        for x in range(a, b):
            t = (x - a) / (b - a)
            y = int(240 + 12 * math.sin(t * math.pi))
            rect(img, x, y, 1, 4, '#dd3333')
            img.putpixel((x, y - 1), col(OUTLINE))
            img.putpixel((x, y + 4), col(OUTLINE))
    return img


PAINT = {'career/farewell-field': farewell_field, 'career/wave-line': wave_line, 'career/book': book,
         'career/book-spread': book_spread, 'career/album-page': album_page, 'career/album-turn': album_turn,
         'career/photo-frame': photo_frame, 'career/hall': hall}
for _n in range(1, 9):
    PAINT[f'career/old-coach-{_n}'] = lambda n=_n: old_coach(n)
