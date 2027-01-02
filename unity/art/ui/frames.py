"""Nine-slice frames, buttons and the other small interface pieces. One art pixel each line:
ink outline with stepped corners, two tone bevel."""
from pal import *  # noqa: F401,F403
from pix import art, box, canvas, hline, put, rect, vline


def frame(w=12, h=12, fill=IVORY, light=FIELD, shade=TAN, edge=INK, drop=1, notch=1):
    """drop: rows of shade at the bottom."""
    img = canvas(w, h)
    rect(img, 0, 0, w, h, fill)
    if light:
        hline(img, 1, 1, w - 2, light)
        vline(img, 1, 1, h - 2, light)
    if shade:
        vline(img, w - 2, 1, h - 2, shade)
        rect(img, 1, h - 1 - drop, w - 2, drop, shade)
    box(img, 0, 0, w, h, outline=edge)
    corners = [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)]
    if notch:
        for p in corners:
            img.putpixel(p, CLEAR)
    if notch == 2:
        for x, y in corners:
            dx, dy = (1 if x == 0 else -1), (1 if y == 0 else -1)
            img.putpixel((x + dx, y), CLEAR)
            img.putpixel((x, y + dy), CLEAR)
            put(img, x + dx, y + dy, edge)
    return img


def ring(img, inset, c):
    box(img, inset, inset, img.width - 2 * inset, img.height - 2 * inset, outline=c)


def focus_ring():
    img = canvas(12, 12)
    ring(img, 0, INK)
    ring(img, 1, IVORY)
    ring(img, 2, INK)
    for p in ((0, 0), (11, 0), (0, 11), (11, 11)):
        img.putpixel(p, CLEAR)
    return img


# name: (fill, light, shade, drop)
BUTTONS = {
    'btn-primary': {
        '': (SIENNA, SIENNA_LIGHT, SIENNA_SHADE, 2),
        '-hover': (SIENNA_HOVER, SIENNA_HOVER_LIGHT, SIENNA_SHADE, 2),
        '-pressed': (PRESSED, PRESSED_SHADE, SIENNA_LIGHT, 1),
        '-disabled': (DIMMED, DIMMED, TAN, 1),
    },
    'btn-secondary': {
        '': (OLIVE_2, OLIVE, OLIVE_SHADE, 2),
        '-hover': (OLIVE_BAND, OLIVE_LIGHT, OLIVE_SHADE, 2),
        '-pressed': (OLIVE_SHADE, DEEP, OLIVE, 1),
        '-disabled': (DIMMED, DIMMED, TAN, 1),
    },
    'btn-light': {
        '': (ZEBRA, FIELD, TAN, 2),
        '-hover': (FIELD, WHITE, SIENNA_LIGHT, 2),
        '-pressed': (IVORY, TAN, FIELD, 1),
        '-disabled': (DIMMED, DIMMED, TAN, 1),
    },
    'btn-dark': {
        '': (SLATE, SLATE_LIGHT, DEEP, 2),
        '-hover': (SUPPORT, '#7f9aac', DEEP, 2),
        '-pressed': (DEEP, INK, SLATE_LIGHT, 1),
        '-disabled': (SUPPORT, SUPPORT, SLATE, 1),
    },
}


def check_box(on):
    img = frame(10, 10, SIENNA if on else FIELD, SIENNA_LIGHT if on else TAN,
                SIENNA_SHADE if on else FIELD)
    if on:
        tick = art(['.....w', '....ww', 'w..ww.', 'wwww..', '.ww...'], {'w': WHITE})
        img.paste(tick, (2, 2), tick)
    return img


def arrow_down():
    return art(['........', '........', 'wwwwwwww', '.wwwwww.', '..wwww..', '...ww...', '........', '........'],
               {'w': WHITE})


def scroll_track():
    return frame(6, 8, DEEP, INK, SLATE)


def scroll_thumb():
    return frame(6, 8, IVORY, FIELD, TAN)


def bubble():
    return frame(12, 12, ZEBRA, FIELD, TAN, notch=2)


def bubble_tail():
    # the two top rows cover the bubble's shade and outline, so the balloon stays one shape
    return art([
        'fffffff',
        'offfffo',
        '.offto.',
        '..ofo..',
        '...o...',
    ], {'f': ZEBRA, 't': TAN, 'o': INK})


def cell(fill, light, edge=INK):
    img = canvas(6, 6)
    rect(img, 0, 0, 6, 6, fill)
    hline(img, 1, 1, 4, light)
    box(img, 0, 0, 6, 6, outline=edge)
    return img


def crest():
    """24x28 shield in three white layers to tint: field, border (with ink edge) and shine."""
    # half widths per row, mirrored: a flat top and a pointed bottom
    spans = [(1, 23)] * 2 + [(0, 24)] * 15 + [(1, 23)] * 2 + [(2, 22)] * 1 + [(3, 21)] * 1 + [(4, 20)] * 2 \
        + [(6, 18)] * 1 + [(7, 17)] * 1 + [(9, 15)] * 1 + [(11, 13)] * 1
    inside = {(x, y) for y, (a, b) in enumerate(spans) for x in range(a, b)}

    def erode(s):
        return {(x, y) for x, y in s
                if all(n in s for n in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)))}

    i1 = erode(inside)          # inside the ink edge
    i2 = erode(erode(i1))       # inside the two pixel rim
    field, border, shine = canvas(24, 28), canvas(24, 28), canvas(24, 28)
    for x, y in i2:
        put(field, x, y, GREY_1 if x >= 12 else WHITE)
    for x, y in inside - i2:
        put(border, x, y, INK if (x, y) not in i1 else (GREY_1 if x >= 12 or y >= 18 else WHITE))
    for x, y in i2:      # a short diagonal glint in the top left corner
        if x + y in (9, 10) and 3 <= x <= 6:
            put(shine, x, y, WHITE)
    return field, border, shine


def score_tile():
    return frame(20, 24, ZEBRA, FIELD, TAN, drop=2)


def all_pieces():
    """name -> (image, slice [left, top, right, bottom])"""
    out = {}

    def add(name, img, s=(4, 4, 4, 4)):
        out[name] = (img, list(s))

    add('panel', frame())
    add('panel-title', frame(fill=SLATE, light=SLATE_LIGHT, shade=DEEP))
    add('panel-dark', frame(fill=DEEP, light=INK, shade=SLATE))
    add('panel-club', frame(fill=WHITE, light=WHITE, shade=GREY_1, drop=2))
    add('plate', frame(fill=ZEBRA, light=FIELD, shade=TAN))
    add('field', frame(fill=FIELD, light=TAN, shade=FIELD))
    f = frame(fill=FIELD, light=None, shade=None)
    ring(f, 1, SIENNA)
    add('field-focus', f)
    r = frame(fill=ZEBRA, light=FIELD, shade=TAN, edge=SIENNA)
    add('row-selected', r)
    add('badge', frame(8, 8, WARN, FIELD, TAN), (3, 3, 3, 3))
    t = frame(fill=DEEP, light=None, shade=None)
    ring(t, 1, IVORY)
    add('tooltip', t)
    add('bubble', bubble())
    add('bubble-tail', bubble_tail(), (0, 0, 0, 0))
    for name, states in BUTTONS.items():
        for suffix, (fill, light, shade, drop) in states.items():
            add(name + suffix, frame(fill=fill, light=light, shade=shade, drop=drop))
    add('focus-ring', focus_ring())
    add('tab-on', frame(fill=SLATE, light=SLATE_LIGHT, shade=SIENNA, drop=2))
    add('tab-off', frame(fill=ZEBRA, light=FIELD, shade=TAN, drop=2))
    add('check-on', check_box(True), (0, 0, 0, 0))
    add('check-off', check_box(False), (0, 0, 0, 0))
    add('arrow-down', arrow_down(), (0, 0, 0, 0))
    add('scroll-track', scroll_track(), (2, 2, 2, 2))
    add('scroll-thumb', scroll_thumb(), (2, 2, 2, 2))
    add('cell-on', cell(IVORY, FIELD), (2, 2, 2, 2))
    add('cell-off', cell(SUPPORT, SLATE), (2, 2, 2, 2))
    add('cell-good', cell(MINT, FIELD), (2, 2, 2, 2))
    add('cell-warn', cell(WARN, FIELD), (2, 2, 2, 2))
    add('score-tile', score_tile())
    field, border, shine = crest()
    add('crest-field', field, (0, 0, 0, 0))
    add('crest-border', border, (0, 0, 0, 0))
    add('crest-shine', shine, (0, 0, 0, 0))
    return out
