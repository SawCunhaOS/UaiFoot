"""The week going by over the town: "week" has one frame per day (Monday to match Sunday), "day-pass"
is one night between two days. 160x56, no words: the date is written by the interface."""
import math

from .common import canvas, col
from pix import box, hline, line, poly, put, rect, stamp, vline
from draw import blob, dither

W, H = 160, 56
SKIES = {          # top, bottom
    'dawn': ('#7cc6ea', '#f7c62f'), 'morning': ('#7cc6ea', '#dcf1f4'), 'noon': ('#5fb0e4', '#b9e3f3'),
    'afternoon': ('#86b7a2', '#fbf4d8'), 'dusk': ('#d8794a', '#f7c62f'), 'evening': ('#1a5189', '#d8794a'),
    'night': ('#0c1f29', '#1b3644'),
}


def sky(img, name):
    top, low = SKIES[name]
    for y in range(H):
        for x in range(W):
            c = low if y > 34 or (y > 18 and dither(x, y, (y - 18) / 17)) else top
            put(img, x, y, c)


def sun(img, x, y):
    blob(img, x, y, 7, 7, '#f7c62f')
    blob(img, x, y, 5.5, 5.5, '#ffd21f')
    blob(img, x - 1.5, y - 1.5, 2.5, 2.5, '#fbf4d8')


def moon(img, x, y):
    blob(img, x, y, 6, 6, '#eef4f6')
    for dx, dy in ((-2, -1), (1, 2), (2, -2)):
        put(img, int(x) + dx, int(y) + dy, '#b8ccd6')
    blob(img, x + 3, y - 2, 4.5, 4.5, '#1b3644')


def town(img, dark, lit):
    far, near, wall, roof = (('#324b59', '#1b3644', '#324b59', '#0c1f29') if dark else
                             ('#6a9f7e', '#4f8a55', '#f3e6c4', '#b85a36'))
    for x in range(W):
        top = 34 + int(5 * math.sin(x / 19.0) + 2 * math.sin(x / 7.0))
        vline(img, x, top, H - top, far)
        top = 43 + int(3 * math.sin(x / 13.0 + 2))
        vline(img, x, top, H - top, near)
    for i, (x, w, h) in enumerate(((10, 14, 9), (27, 12, 7), (42, 16, 11), (92, 13, 8), (108, 17, 10),
                                    (129, 12, 7), (143, 13, 9))):
        y = 50 - h
        rect(img, x, y, w, h, wall)
        poly(img, [(x - 2, y), (x + w // 2, y - 6), (x + w + 2, y)], roof)
        for wx in range(x + 2, x + w - 2, 5):
            rect(img, wx, y + 2, 2, 3, '#f7c62f' if lit and (wx + i) % 3 else '#556b80')
    # church
    rect(img, 64, 34, 18, 16, wall)
    poly(img, [(63, 34), (73, 25), (83, 34)], wall)
    line(img, (63, 34), (73, 25), roof)
    line(img, (73, 25), (83, 34), roof)
    vline(img, 73, 19, 6, roof if not dark else '#556b80')
    hline(img, 71, 21, 5, roof if not dark else '#556b80')
    rect(img, 70, 42, 6, 8, '#f7c62f' if lit else '#6f4024')
    rect(img, 0, 50, W, 6, '#08222f')


def pips(img, day):
    """Seven squares under the town: done, today (gold), to come; the last one is the match."""
    for i in range(7):
        x = 43 + i * 11
        c = '#ebd999' if i < day else '#ffd21f' if i == day else '#324b59'
        if i == 6:
            blob(img, x + 2.5, 52.5, 3.4, 3.4, c)
            put(img, x + 2, 52, '#08222f')
        else:
            rect(img, x, 51, 5, 4, c)


def frame_edge(img):
    box(img, 0, 0, W, H, outline='#17121f', notch=True)


def week():
    frames = []
    names = ('dawn', 'morning', 'morning', 'noon', 'afternoon', 'dusk', 'noon')
    for day, name in enumerate(names):
        img = canvas(W, H)
        sky(img, name)
        t = (day + 0.5) / 7
        sun(img, 14 + t * 132, 30 - 22 * math.sin(math.pi * t))
        for x, y in ((30 - day * 3, 9), (112 - day * 4, 14)):
            stamp(img, ['...ffff.....', '..ffffff.ff.', '.ffffffffff.', 'ffffffffffff', '.99999999999'],
                  x % 140 + 4, y)
        town(img, False, False)
        if day == 6:            # match day: flags on the roofs
            for x in (16, 49, 116, 149):
                vline(img, x, 30, 9, '#17121f')
                poly(img, [(x + 1, 30), (x + 9, 32), (x + 1, 35)], '#ff0000')
        pips(img, day)
        frame_edge(img)
        frames.append(img)
    return frames


def day_pass():
    """Sun down, stars and moon, sun up again: 10 frames, plays once."""
    steps = (('afternoon', 'sun', 112, 18), ('dusk', 'sun', 132, 30), ('evening', 'sun', 142, 44),
             ('night', 'moon', 24, 30), ('night', 'moon', 56, 13), ('night', 'moon', 96, 12),
             ('night', 'moon', 132, 26), ('evening', 'sun', 16, 44), ('dawn', 'sun', 26, 30),
             ('morning', 'sun', 46, 18))
    frames = []
    for k, (name, body, x, y) in enumerate(steps):
        img = canvas(W, H)
        sky(img, name)
        if name == 'night':
            for i in range(28):
                sx, sy = (i * 47 + 13) % 154 + 3, (i * 29 + 5) % 30 + 3
                if (i + k) % 5:
                    put(img, sx, sy, '#ffffff' if i % 4 == 0 else '#b8ccd6')
            moon(img, x, y)
        else:
            sun(img, x, y)
        town(img, name in ('night', 'evening'), name in ('night', 'evening'))
        frame_edge(img)
        frames.append(img)
    return frames


def build(out):
    out.strip('days/week', week(), 4, False)
    out.strip('days/day-pass', day_pass(), 10, False)
