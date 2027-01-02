"""The new coach is presented: press room, table, the shirt held up, flashes, photographers, handshake."""
import math
import random

from draw import SHIRT, TRIM, dither

from . import heads
from .actors import DARK_TROUSERS, SUIT, WHITE_SHIRT, front_person, president, recolour
from .body import arm, torso
from .common import HAIRS, OUTLINE, SKINS, canvas, col, edge, ellipse_set, paint, rect_set
from .fig import (HAIR, SHIRT as K_SHIRT, SKIN, TRIM as K_TRIM, Pen, add, band, capsule, fist, glove, polygon,
                  unit)


def rect(img, x, y, w, h, c):
    paint(img, rect_set(x, y, w, h), c)


def dots(img, mask, c, level):
    paint(img, {(x, y) for x, y in mask if dither(x, y, level)}, c)


def outlined(img, mask, colour):
    paint(img, edge(mask), OUTLINE)
    paint(img, mask, colour)


def crest(img, x, y, w, field, band_colour):
    """A small shield, the club crest pattern of the sponsor wall."""
    h = w + 2
    shape = polygon([(x, y), (x + w, y), (x + w, y + h * 0.55), (x + w / 2, y + h), (x, y + h * 0.55)])
    outlined(img, shape, field)
    paint(img, shape & rect_set(x, y + h // 3, w, max(2, h // 6)), band_colour)
    paint(img, shape & rect_set(x + w // 2 - 1, y + 1, 2, h), band_colour)


def press_room():
    img = canvas(480, 270, '#0c1f29')
    rect(img, 0, 0, 480, 230, '#e2cd9c')                     # side walls
    dots(img, rect_set(0, 0, 480, 20), '#c4a874', 0.5)
    rect(img, 0, 150, 480, 80, '#9c805a')
    rect(img, 0, 150, 480, 3, '#c4a874')
    for x in range(8, 480, 22):
        rect(img, x, 153, 2, 77, '#6f5842')
    # the sponsor wall: white with crests and plain shapes, no brands
    rect(img, 56, 12, 368, 190, '#eef4f6')
    dots(img, rect_set(56, 12, 368, 10), '#b8ccd6', 0.5)
    for row, y in enumerate(range(22, 190, 30)):
        for i, x in enumerate(range(66 + (row % 2) * 24, 404, 48)):
            if (i + row) % 2 == 0:
                crest(img, x, y, 12, SHIRT[1], TRIM[0])
            else:
                kind = (i + row) % 6
                c = ('#1a5189', '#075a49', '#b85e00')[kind // 2]
                if kind < 2:
                    ring = ellipse_set(x + 7, y + 7, 7, 7) - ellipse_set(x + 7, y + 7, 3, 3)
                    paint(img, ring, c)
                elif kind < 4:
                    paint(img, polygon([(x, y + 13), (x + 7, y + 1), (x + 14, y + 13)]), c)
                    paint(img, polygon([(x + 4, y + 11), (x + 7, y + 6), (x + 10, y + 11)]), '#eef4f6')
                else:                              # a four petal flower
                    for dx, dy in ((7, 3), (11, 7), (7, 11), (3, 7)):
                        paint(img, ellipse_set(x + dx, y + dy, 3.4, 3.4), c)
                    paint(img, ellipse_set(x + 7, y + 7, 2.2, 2.2), '#f7c62f')
    paint(img, edge(rect_set(56, 12, 368, 190)), OUTLINE)
    rect(img, 56, 8, 368, 4, '#85828e')
    paint(img, edge(rect_set(56, 8, 368, 4)), OUTLINE)
    for x in (70, 406):                                      # the wall's feet
        rect(img, x, 202, 4, 30, '#4a4855')
    # curtains in the club colour
    for x0 in (0, 436):
        for i in range(44):
            c = SHIRT[0] if i % 11 in (2, 3) else SHIRT[2] if i % 11 in (7, 8, 9) else SHIRT[1]
            rect(img, x0 + i, 0, 1, 206 + (3 if i % 11 in (7, 8, 9) else 0), c)
        paint(img, edge(rect_set(x0, -2, 44, 212)), OUTLINE)
        rect(img, x0, 118, 44, 3, TRIM[0])
        rect(img, x0, 121, 44, 2, TRIM[2])
    # wall lamps and floor
    for x in (48, 428):
        rect(img, x, 40, 5, 12, '#d57f24')
        dots(img, ellipse_set(x + 2, 34, 9, 9), '#fbf4d8', 0.4)
    rect(img, 0, 228, 480, 42, '#65626f')
    rect(img, 0, 228, 480, 2, '#34313f')
    rng = random.Random(2)
    for _ in range(420):
        paint(img, {(rng.randrange(480), rng.randrange(232, 270))}, rng.choice(['#85828e', '#4a4855']))
    img.alpha_composite(table(), (40, 132))
    return img


FOAM = (('#dd3333', '#9c1f2c', '#5c2f00'), ('#f7c62f', '#d57f24', '#7f4100'), ('#5fb0e4', '#1a5189', '#1b3644'),
        ('#77993a', '#58771e', '#3a5011'), ('#ffffff', '#eef4f6', '#b8ccd6'), ('#4a4855', '#34313f', '#17121f'))


def table():
    """The table with the microphones: draw it over whoever sits behind it. 400 x 104."""
    img = canvas(400, 104)
    top = polygon([(14, 38), (386, 38), (398, 50), (2, 50)])
    outlined(img, top, '#a9683a')
    paint(img, top & rect_set(0, 38, 400, 3), '#c9854c')
    rect(img, 2, 50, 396, 5, '#8a5030')
    paint(img, edge(rect_set(2, 50, 396, 5)), OUTLINE)
    front = rect_set(10, 56, 380, 47)
    outlined(img, front, SHIRT[1])
    for x in range(22, 390, 24):                             # pleats of the cloth
        rect(img, x, 57, 3, 46, SHIRT[2])
        rect(img, x + 4, 57, 1, 46, SHIRT[0])
    rect(img, 10, 61, 380, 2, TRIM[0])
    rect(img, 10, 63, 380, 1, TRIM[2])
    plate = rect_set(166, 64, 68, 38)
    paint(img, plate, SHIRT[1])
    crest(img, 184, 66, 32, TRIM[0], SHIRT[1])
    # microphones, cables, glass and bottle
    rng = random.Random(6)
    spots = ((100, 13, 0), (130, 20, 2), (156, 10, 1), (184, 22, 5), (222, 16, 3), (250, 11, 4), (276, 21, 0),
             (306, 15, 2))
    for i, (x, y, f) in enumerate(spots):
        lean = (200 - x) // 22
        pole = capsule((x, 44), (x + lean, y + 11), 1.2)
        outlined(img, pole, '#85828e')
        stand = ellipse_set(x, 45, 6, 2.6)
        outlined(img, stand, '#34313f')
        head = capsule((x + lean, y + 9), (x + lean * 1.4, y + 3), 5.4, 6.2)
        light, mid, deep = FOAM[f]
        outlined(img, head, mid)
        paint(img, {q for q in head if (q[0] - 2, q[1] - 2) not in head}, light)
        paint(img, {q for q in head if (q[0] + 2, q[1] + 2) not in head}, deep)
        dots(img, head, deep, 0.15)
        flag = rect_set(x + int(lean * 0.6) - 5, y + 16, 11, 9)
        outlined(img, flag, ('#f4f1dc', '#1a5189', '#f4f1dc', '#8e0f24', '#17121f', '#ffd21f', '#f4f1dc',
                             '#075a49')[i])
        mark = ('#dd3333', '#ffffff', '#075a49', '#ffd21f', '#f4f1dc', '#17121f', '#1a5189', '#ffffff')[i]
        if i % 2:
            paint(img, ellipse_set(x + int(lean * 0.6) + 0.5, y + 20.5, 2.5, 2.5), mark)
        else:
            paint(img, polygon([(x + lean // 2 - 3, y + 23), (x + lean // 2, y + 18), (x + lean // 2 + 4, y + 23)]),
                  mark)
        paint(img, {(x + d, 47 + (d // 5) % 2) for d in range(3, 16)}, OUTLINE)
    glass = rect_set(332, 30, 10, 15)
    outlined(img, glass, '#dcf1f4')
    rect(img, 333, 36, 8, 8, '#9ad3ee')
    rect(img, 334, 31, 1, 12, '#ffffff')
    bottle = polygon([(62, 45), (62, 28), (65, 24), (65, 19), (71, 19), (71, 24), (74, 28), (74, 45)])
    outlined(img, bottle, '#9ad3ee')
    rect(img, 65, 17, 6, 3, '#1a5189')
    rect(img, 62, 31, 12, 7, '#eef4f6')
    rect(img, 64, 27, 2, 18, '#ffffff')
    return img


def shirt_up(coach=None):
    """The new shirt, seen from the back, held by the shoulders: the coach's hand on the left (keyed skin) and
    the president's on the right. Name and number are written by the game."""
    pen = Pen((128, 128), (0, 0))
    body = polygon([(36, 26), (50, 22), (56, 27), (72, 27), (78, 22), (92, 26), (118, 44), (108, 64), (94, 56),
                    (96, 118), (82, 121), (64, 119), (46, 121), (32, 118), (34, 56), (20, 64), (10, 44)])
    pen.part(body, K_SHIRT, lit=(3, 3), dark=(4, 3))
    for s in (-1, 1):                                        # sleeve cuffs and seams
        cuff = polygon([(64 + s * 56, 42), (64 + s * 60, 46), (64 + s * 47, 67), (64 + s * 41, 63)])
        pen.part(cuff & body, K_TRIM, outline=None)
        pen.line((64 + s * 27, 28), (64 + s * 30, 56), K_SHIRT[2], 1.2, clip=body)
        pen.line((64 + s * 30, 58), (64 + s * 30, 117), K_TRIM[1], 2.0, clip=body)
    collar = polygon([(50, 22), (56, 27), (72, 27), (78, 22), (75, 30), (64, 33), (53, 30)])
    pen.part(collar, K_TRIM)
    pen.line((33, 112), (95, 112), K_TRIM[0], 3.0, clip=body)
    pen.line((33, 116), (95, 116), K_SHIRT[2], 1.5, clip=body)
    pen.line((46, 98), (52, 110), K_SHIRT[2], 1.0, clip=body)
    pen.line((84, 96), (78, 110), K_SHIRT[2], 1.0, clip=body)
    # only the hands show, curled over the shoulders from behind: arms that stop in mid air read as cut off
    mine = heads.coach_look(coach)[0] if coach else SKIN
    for s, skin in ((-1, mine), (1, tuple(SKINS[0]))):
        pen.part(capsule((64 + s * 34, 27), (64 + s * 27, 31), 5.4), skin)
        for i in range(4):                                   # four fingers curled down over the cloth
            x = 64 + s * (21 + i * 4.6)
            finger = capsule((x, 30 + i * 0.4), (x - s * 0.5, 39.5 - abs(i - 1.5)), 2.5, 2.1)
            pen.part(finger, skin, lit=(1, 1), dark=(1, 1))
            pen.dot((x - s * 0.5, 39.5 - abs(i - 1.5)), skin[0])
        pen.part(capsule((64 + s * 34, 25), (64 + s * 20, 26), 3.4, 2.6), skin, lit=(1, 1), dark=(1, 1))
    return pen.img


def flash():
    frames = []
    c = 32
    for k, (r, rays, colour) in enumerate(((4, 10, '#ffffff'), (12, 31, '#ffffff'), (9, 28, '#fbf4d8'),
                                           (5, 22, '#fbf4d8'), (2, 14, '#dcf1f4'), (1, 6, '#b9e3f3'))):
        img = canvas(64, 64)
        core = ellipse_set(c, c, r, r)
        paint(img, core, colour)
        if k in (1, 2):
            dots(img, ellipse_set(c, c, r * 1.8, r * 1.8) - core, colour, 0.35 if k == 1 else 0.2)
        for dx, dy, reach in ((1, 0, 1.0), (-1, 0, 1.0), (0, 1, 0.9), (0, -1, 0.9), (0.7, 0.7, 0.55),
                              (-0.7, 0.7, 0.55), (0.7, -0.7, 0.55), (-0.7, -0.7, 0.55)):
            n = rays * reach
            start = r * 0.8 if k < 3 else r + 2 + k
            i = start
            while i < n:
                x, y = int(c + dx * i), int(c + dy * i)
                wide = (0, 1, -1) if i < n * 0.45 and abs(dx * dy) == 0 and k < 4 else (0,)
                for w in wide:
                    paint(img, {(x + (w if dx == 0 else 0), y + (w if dy == 0 else 0))}, colour)
                i += 1
        frames.append(img)
    return frames


def photographers():
    """Six of them from behind, cameras up; a different one fires on each frame."""
    people = ((34, 0, 0, 1, ('#65626f', '#4a4855', '#34313f')), (112, 7, 2, 0, ('#a9683a', '#8a5030', '#6f4024')),
              (188, 2, 1, 5, ('#37576a', '#1b3644', '#0c1f29')), (292, 4, 3, 6, ('#506c1b', '#3a5011', '#283a0b')),
              (368, 0, 2, 4, ('#85828e', '#65626f', '#4a4855')), (446, 6, 0, 2, ('#9c1f2c', '#8e0f24', '#4a3a34')))
    firing = (1, 4, 2, 5)
    frames = []
    for k in range(4):
        img = canvas(480, 88)
        for i, (x, drop, skin, hair, coat) in enumerate(people):
            pen = Pen((480, 88), (x, 0))
            y = drop + (1 if (k + i) % 3 == 0 else 0)
            torso(pen, (0, 50 + y), (0, 92 + y), 1.5, back=True)
            side = -1 if i % 2 else 1
            pen.stamp(heads.back(), (0, 40 + y))
            for s in (-1, 1):
                arm(pen, (s * 19, 58 + y), (s * 30, 52 + y), (s * 18 + side * 10, 32 + y), 1.25)
            cx, cy = side * 11, 24 + y
            cam = polygon([(cx - 14, cy - 8), (cx + 14, cy - 8), (cx + 14, cy + 10), (cx - 14, cy + 10)])
            pen.part(cam, ('#4a4855', '#34313f', '#262134'))
            pen.part(polygon([(cx - 5, cy - 13), (cx + 5, cy - 13), (cx + 6, cy - 8), (cx - 6, cy - 8)]),
                     ('#4a4855', '#34313f', '#262134'))
            screen = polygon([(cx - 10, cy - 4), (cx + 6, cy - 4), (cx + 6, cy + 6), (cx - 10, cy + 6)])
            pen.part(screen, ('#9ad3ee', '#7f9aac', '#556b80'))
            pen.flat({(cx + 9, cy - 3), (cx + 10, cy - 3), (cx + 9, cy + 2), (cx + 10, cy + 2)}, '#c9c5bd')
            for s in (-1, 1):
                fist(pen, (cx + s * 18 - side * 0, cy + 9), (-s, -0.35), s, 1.0, SKIN)
            person = recolour(pen.img, {K_SHIRT: coat, K_TRIM: (coat[0], coat[1], coat[2]), SKIN: SKINS[skin],
                                        HAIR: HAIRS[hair]})
            img.alpha_composite(person)
            if firing[k] == i:
                fx, fy = x + cx, cy - 12
                star = rect_set(fx - 1, fy - 9, 2, 19) | rect_set(fx - 10, fy - 1, 21, 2) | ellipse_set(fx, fy, 5, 5)
                paint(img, star, '#ffffff')
                dots(img, (ellipse_set(fx, fy, 10, 10) - ellipse_set(fx, fy, 5, 5)),
                     '#fbf4d8', 0.4)
        frames.append(img)
    return frames


# l L m: the president's hand, light to dark; r R q: the coach's (keyed skin)
CLASP = (
    ".......ooooo............",
    "......olllllooooo.......",
    "..ooooLLLLLlllllloooo...",
    "ollllLLmmmmLLLLLLorrrrro",
    "oLLLLLoooooooooooRRRRRRo",
    "oLLLLorrorrorrorRRRRRRRo",
    "oLLLLorRorRorRorRRRRRRRo",
    "ommmmoRRoRRoRRoRRRRqqqqo",
    ".ooooorqorqorqooqqqoooo.",
    "......oo.oo.oo..ooo.....",
)


def clasp(img, x, y, coach=None):
    """Two right hands gripping, as seen from in front: his thumb over the top, the coach's fingers
    wrapped down over the back of it. Drawn by hand: capsules read as a stack of bars."""
    left, right = SKINS[0], heads.coach_look(coach)[0] if coach else SKIN
    inks = {'o': OUTLINE, 'l': left[0], 'L': left[1], 'm': left[2], 'r': right[0], 'R': right[1], 'q': right[2]}
    for j, row in enumerate(CLASP):
        for i, c in enumerate(row):
            if c != '.':
                img.putpixel((x - 12 + i, y - 5 + j), col(inks[c]))


def handshake(coach=None):
    frames = []
    k = 1.38
    for shake in (0, -3, -1, 2, 3, 0):
        cell, y = (176, 144), -40 + shake / k
        left = president(cell, (52, 142), k, face='smile', hands=True,
                         arms=(((-18, -38), (-18, -26), (0, 1), 'fist'), ((17, -35), (22, y), (1, 0), None)))
        right = front_person(cell, (124, 142), k, coach=coach, face='joy' if shake else 'smile',
                             arms=(((-17, -35), (-22, y), (-1, 0), None), ((18, -38), (18, -26), (0, 1), 'fist')))
        img = canvas(*cell)
        img.alpha_composite(left)
        img.alpha_composite(right)
        clasp(img, 88, int(round(142 + y * k)) + 1, coach)
        frames.append(img)
    return frames


PAINT = {'presentation/press-room': press_room, 'presentation/table': table, 'presentation/shirt-up': shirt_up,
         'presentation/flash': flash, 'presentation/photographers': photographers,
         'presentation/handshake': handshake}
for _n in range(1, 9):
    PAINT[f'presentation/handshake-coach-{_n}'] = lambda n=_n: handshake(n)
    PAINT[f'presentation/shirt-up-coach-{_n}'] = lambda n=_n: shirt_up(n)
