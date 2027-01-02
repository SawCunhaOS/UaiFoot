"""The newspaper: the sheet, its nine-slice and frames, the coffee stain, the spin-in and the paper boy.
Text is drawn by the game; these leave room for it."""
import math
import random

from draw import dither

from .common import OUTLINE, canvas, col, edge, ellipse_set, paint, rect_set
from . import manifest

PAPER, SHADE, AGED, DARK = '#f4f1dc', '#e2cd9c', '#f3e6c4', '#c4a874'
INK, SOFT, GREY = '#17121f', '#4a3a34', '#9c805a'


def rect(img, x, y, w, h, c):
    paint(img, rect_set(x, y, w, h), c)


def dots(img, mask, c, level):
    paint(img, {(x, y) for x, y in mask if dither(x, y, level)}, c)


def sheet():
    w, h = 300, 225
    layout = next(e for n, _, _, e in manifest.PIECES if n == 'paper/sheet')['layout']
    img = canvas(w, h)
    body = rect_set(1, 1, w - 4, h - 4)
    paint(img, rect_set(4, 4, w - 4, h - 4), GREY)              # the pages under this one
    paint(img, edge(rect_set(4, 4, w - 4, h - 4)) & rect_set(0, 0, w, h), INK)
    paint(img, body, PAPER)
    paint(img, edge(body), INK)
    rng = random.Random(8)
    for _ in range(420):                                        # paper grain
        paint(img, {(rng.randrange(3, w - 6), rng.randrange(3, h - 6))}, AGED)
    for d, level in ((1, 0.6), (4, 0.25)):                      # yellowed edges
        ring = rect_set(d, d, w - 4 - 2 * d + 2, h - 4 - 2 * d + 2)
        dots(img, ring - rect_set(d + 3, d + 3, w - 8 - 2 * d, h - 8 - 2 * d), SHADE, level)
    mx, my, mw, mh = layout['masthead']
    rect(img, mx, my - 3, mw, 2, INK)
    rect(img, mx, my + mh + 1, mw, 1, INK)
    for x in (mx, mx + mw - 12):                                # little balls flanking the title
        ball = ellipse_set(x + 6, my + mh / 2, 5, 5)
        paint(img, edge(ball), INK)
        paint(img, ellipse_set(x + 6, my + mh / 2, 2, 2), INK)
        paint(img, {(x + 2, my + mh // 2 - 3), (x + 9, my + mh // 2 - 3), (x + 2, my + mh // 2 + 3),
                    (x + 9, my + mh // 2 + 3)}, INK)
    dx, dy, dw, dh = layout['dateline']
    rect(img, dx, dy + dh + 1, dw, 2, INK)
    rect(img, dx, dy + dh + 4, dw, 1, SOFT)
    hx, hy, hw, hh = layout['headline']
    rect(img, hx, hy + hh + 2, hw, 1, SOFT)
    px, py, pw, ph = layout['photo']
    paint(img, edge(rect_set(px - 2, py - 2, pw + 4, ph + 4)), INK)
    for x in (144, 217):                                        # column rules
        rect(img, x, 92, 1, 122, SOFT)
    bx, by, bw, bh = layout['below']
    rect(img, bx, by - 3, bw, 1, SOFT)
    # the fold across the middle: a lit ridge over a shadow
    fold = 112
    for x in range(1, w - 3):
        here = img.getpixel((x, fold))
        if here != col(INK) and here != col(SOFT):
            img.putpixel((x, fold), col(AGED))
    dots(img, rect_set(1, fold + 1, w - 4, 3), SHADE, 0.2)
    # a dog ear
    corner = {(x, y) for x, y in rect_set(w - 21, h - 21, 18, 18) if (x - (w - 21)) + (y - (h - 21)) >= 17}
    paint(img, corner, GREY)
    flap = {(x, y) for x, y in rect_set(w - 21, h - 21, 18, 18) if (x - (w - 21)) + (y - (h - 21)) < 17}
    paint(img, flap & rect_set(w - 19, h - 19, 18, 18), SHADE)
    paint(img, {(x, h - 4 - (x - (w - 21))) for x in range(w - 21, w - 3)}, INK)
    return img


def slice_piece():
    img = canvas(32, 32)
    body = rect_set(1, 1, 28, 28)
    paint(img, rect_set(3, 3, 29, 29), GREY)
    paint(img, body, PAPER)
    paint(img, edge(body), INK)
    ring = rect_set(1, 1, 28, 28) - rect_set(3, 3, 24, 24)
    paint(img, ring, SHADE)
    paint(img, rect_set(5, 5, 20, 1), INK)
    paint(img, rect_set(5, 24, 20, 1), INK)
    return img


def photo_frame():
    img = canvas(16, 16)
    outer = rect_set(1, 1, 14, 14)
    paint(img, edge(outer), INK)
    paint(img, outer, PAPER)
    paint(img, rect_set(3, 3, 10, 10), SOFT)
    for y in range(4, 12):
        for x in range(4, 12):
            img.putpixel((x, y), (0, 0, 0, 0))
    return img


def column_rule():
    img = canvas(3, 16)
    rect(img, 1, 0, 1, 16, SOFT)
    return img


def headline_rule():
    img = canvas(16, 5)
    rect(img, 0, 0, 16, 2, INK)
    rect(img, 0, 4, 16, 1, SOFT)
    return img


def coffee_stain():
    """The ring a cup left, with a second, fainter one and a few drops. Draw it over the sheet."""
    img = canvas(56, 52)
    outer = ellipse_set(25, 25, 22, 21)
    inner = ellipse_set(26, 25.5, 18.5, 17.5)
    ring = outer - inner
    dots(img, ring, '#9c805a', 0.5)
    paint(img, {(x, y) for x, y in edge(ring) if x + y > 40 or x < 12}, '#9c805a')    # the dried rim
    dots(img, {(x, y) for x, y in ring if x + y > 58}, '#6f5842', 0.5)
    dots(img, inner - ellipse_set(25, 24, 15, 14), '#c4a874', 0.25)
    for x, y, r in ((50, 12, 2.8), (47, 45, 2.4), (6, 45, 2.0)):
        paint(img, ellipse_set(x, y, r, r), '#9c805a')
    return img


# ---------------------------------------------------------------- the spin
def design(u, v):
    """The front page seen small: u, v from 0 to 1. Big blocks, so that it survives the turning."""
    if not (0 <= u < 1 and 0 <= v < 1):
        return None
    x, y = u * 100, v * 75
    if x < 1.6 or x > 98.4 or y < 1.6 or y > 73.4:
        return INK
    if 5 <= x < 95 and 5 <= y < 13:
        return INK if int((x - 5) / 7.5) % 1 == 0 and int(x * 0.62) % 5 else PAPER
    if 5 <= x < 95 and (15 <= y < 16.4 or 26.5 <= y < 27.6):
        return SOFT
    if 8 <= x < 92 and 19 <= y < 24:
        return INK if int(x / 6) % 4 != 3 else PAPER
    if 5 <= x < 46 and 30 <= y < 58:
        if (x - 22) ** 2 + (y - 40) ** 2 < 30 or (y > 45 and abs(x - 22) < 12 - (y - 45) * 0.2):
            return SOFT
        return GREY if y < 50 else DARK
    if (49 <= x < 71 or 73 <= x < 95) and 30 <= y < 70 or 5 <= x < 46 and 61 <= y < 70:
        return GREY if int(y / 2.4) % 2 else PAPER
    return PAPER


def spin():
    """The page flies in turning and lands as paper/sheet itself, pixel for pixel, so nothing jumps."""
    page = sheet()
    pw, ph = page.size
    seen = page.load()
    mx, my = pw // 2, ph // 2
    frames = []
    for scale, angle in ((0.08, 20), (0.17, 140), (0.3, 250), (0.5, 20), (0.78, 352)):       # 6 x 300 fits 2048
        img = canvas(pw, ph)
        w, h = pw * scale, ph * scale
        a = math.radians(angle)
        ca, sa = math.cos(a), math.sin(a)
        reach = int(math.hypot(w, h) / 2) + 6
        for y in range(max(0, my - reach), min(ph, my + reach)):
            for x in range(max(0, mx - reach), min(pw, mx + reach)):
                dx, dy = x + 0.5 - mx, y + 0.5 - my
                u, v = (dx * ca + dy * sa) / w + 0.5, (-dx * sa + dy * ca) / h + 0.5
                if scale < 0.5:                     # small: big blocks read better than a shrunk page
                    c = design(u, v)
                    if c:
                        img.putpixel((x, y), col(c))
                elif 0 <= u < 1 and 0 <= v < 1:
                    p = seen[int(u * pw), int(v * ph)]
                    if p[3]:
                        img.putpixel((x, y), p)
        r = math.hypot(w, h) / 2 + 5                # arcs of speed around the turning page
        for start in (angle + 30, angle + 210):
            for i in range(0, 50, 2):
                t = math.radians(start - i)
                x, y = int(mx + r * math.cos(t)), int(my + r * math.sin(t))
                if 0 <= x < pw and 0 <= y < ph:
                    img.putpixel((x, y), col('#fbf4d8' if i < 24 else '#c3aa55'))
        frames.append(img)
    return frames + [page]


PAINT = {'paper/sheet': sheet, 'paper/slice': slice_piece, 'paper/photo-frame': photo_frame,
         'paper/column-rule': column_rule, 'paper/headline-rule': headline_rule,
         'paper/coffee-stain': coffee_stain, 'paper/spin': spin}
