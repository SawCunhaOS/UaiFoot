"""Places of the season, 480x120 like the changing room. Shirt and trim key colours mark the club.
Static backgrounds; what moves is a separate looped strip placed by the "on" field of season16.json."""
import math
import random

from .common import SKINS, HAIRS, canvas, col, edge, ellipse_set, line_set, paint, poly_set, rect_set, stamp_map
from draw import (SHIRT, TRIM, ball_bag, ball_prop, blob, boot_pair, bottle, clay_filter, cloth, dither,
                  dither_rect, hanging_shirt, pennant, radio, speckle, wall_clock)
from pix import art, box as pix_box, hline, line, poly, put, rect, stamp, vline
import outdoors
import rooms


def box(img, x, y, w, h, fill=None, outline='z', notch=False):
    """pix.box for a scene: a notched corner shows what is behind it instead of a hole in the picture."""
    corners = [p for p in ((x, y), (x + w - 1, y), (x, y + h - 1), (x + w - 1, y + h - 1))
               if 0 <= p[0] < img.width and 0 <= p[1] < img.height]
    behind = [img.getpixel(p) for p in corners] if notch else []
    pix_box(img, x, y, w, h, fill=fill, outline=outline)
    for p, c in zip(corners, behind):
        img.putpixel(p, c)


def dith(img, x, y, w, h, c, level):
    dither_rect(img, x, y, w, h, c, level)


# ---------------------------------------------------------------- the president's office
def sky_view(img, x, y, w, h, mood):
    """What the window shows: the town by day, at sunset or under rain."""
    if mood == 'day':
        view = outdoors.sky().crop((60, 120 - h, 60 + w, 120))
        img.paste(view, (x, y))
        return
    bands = (['1', '6', '6', 'c'] if mood == 'dusk' else ['b', 'a', '0', '0'])
    for j in range(h):
        k = min(3, j * 4 // h)
        for i in range(w):
            c = bands[k]
            if k < 3 and j * 4 % h > h * 0.7 and dither(i, j, 0.5):
                c = bands[k + 1]
            put(img, x + i, y + j, c)
    if mood == 'dusk':
        blob(img, x + w * 0.7, y + h - 14, 7, 7, 'f')
        far, near, roof = '8', '5', 'z'
    else:
        far, near, roof = 'b', 'w', 'x'
    for i in range(w):
        top = y + h - 14 + int(3 * math.sin(i / 11.0))
        vline(img, x + i, top, y + h - top, far)
        top = y + h - 8 + int(2 * math.sin(i / 7.0 + 2))
        vline(img, x + i, top, y + h - top, near)
    for hx in range(x + 6, x + w - 12, 19):
        rect(img, hx, y + h - 9, 8, 6, roof)
        poly(img, [(hx - 1, y + h - 9), (hx + 4, y + h - 14), (hx + 9, y + h - 9)], roof)
        put(img, hx + 3, y + h - 6, 'c')


def president_room(mood):
    """mood: day (congratulation), dusk (ultimatum), rain (sacking)."""
    img = canvas(480, 120)
    wall, stripe, shade_ = {'day': ('m', 'n', 'o'), 'dusk': ('n', 'o', 'p'), 'rain': ('o', 'p', 'q')}[mood]
    rect(img, 0, 0, 480, 96, wall)
    for x in range(6, 480, 14):                       # striped wallpaper
        rect(img, x, 0, 3, 60, stripe)
    dith(img, 0, 0, 480, 8, shade_, 0.5)
    # wood panelling
    rect(img, 0, 60, 480, 36, '3')
    hline(img, 0, 59, 480, 'z')
    rect(img, 0, 60, 480, 3, '2')
    hline(img, 0, 60, 480, '1')
    for x in range(8, 480, 40):
        box(img, x, 67, 30, 22, outline='4')
        hline(img, x + 1, 68, 28, '2')
    rect(img, 0, 93, 480, 3, '4')
    # floor and rug in the club colour
    rect(img, 0, 96, 480, 24, '4')
    hline(img, 0, 96, 480, 'z')
    for i, y in enumerate(range(97, 120, 6)):
        hline(img, 0, y, 480, '5')
        for x in range((i * 29) % 56, 480, 56):
            vline(img, x, y, 6, '5')
    poly(img, [(160, 101), (322, 101), (342, 120), (140, 120)], SHIRT[2])
    poly(img, [(166, 104), (316, 104), (332, 120), (150, 120)], TRIM[1])
    poly(img, [(170, 106), (312, 106), (325, 120), (157, 120)], SHIRT[1])

    # window
    rect(img, 16, 10, 104, 62, '4')
    box(img, 16, 10, 104, 62, outline='z')
    sky_view(img, 21, 15, 94, 52, mood)
    box(img, 20, 14, 96, 54, outline='z')
    vline(img, 68, 15, 52, '3')
    vline(img, 69, 15, 52, '5')
    hline(img, 21, 40, 94, '3')
    rect(img, 13, 72, 110, 4, '2')
    box(img, 13, 72, 110, 5, outline='z')
    for x in (10, 112):                               # heavy curtains
        for i in range(12):
            c = SHIRT[0] if i % 4 == 1 else SHIRT[2] if i % 4 == 3 else SHIRT[1]
            vline(img, x + i, 7, 74 + (i % 3), c)
        hline(img, x, 50, 12, TRIM[0])
        hline(img, x, 51, 12, TRIM[2])
    rect(img, 6, 4, 124, 4, '4')
    box(img, 6, 3, 124, 6, outline='z')
    if mood == 'dusk':                                # blinds half down
        for y in range(15, 34, 3):
            hline(img, 21, y, 94, 'n')
            hline(img, 21, y + 1, 94, 'o')

    # framed photograph of the president's own car in its space
    box(img, 140, 16, 52, 36, fill='c', outline='z')
    box(img, 143, 19, 46, 30, fill='C', outline='z')
    rect(img, 144, 37, 44, 11, 'u')
    for x in (150, 182):
        vline(img, x, 38, 10, 'c')
    stamp(img, [
        '.......zzzzzzzzz........',
        '......zb00zb000bz.......',
        '.....zb000zb0000bz......',
        '..zzzzzzzzzzzzzzzzzzz...',
        '.zdddddddddzdddddddddz..',
        'zcddddddddddddddddddddz.',
        'zeeeeeeeeeeeeeeeeeeeeez.',
        '.zzzzzeeeeeeeeeeezzzzz..',
        '...zz9z.........zz9z....',
        '....zz...........zz.....',
    ], 154, 30)
    # a certificate and a club crest
    box(img, 200, 22, 28, 22, fill='f', outline='z')
    box(img, 202, 24, 24, 18, outline='c')
    for y in (28, 31, 34):
        hline(img, 206, y, 16, 'v')
    blob(img, 220, 38, 3, 3, 'd')

    # wall calendar: three days ringed when there is an ultimatum
    box(img, 300, 14, 40, 38, fill='f', outline='z')
    rect(img, 301, 15, 38, 7, SHIRT[1])
    for i in range(6):
        for j in range(5):
            rect(img, 304 + i * 6, 25 + j * 5, 3, 3, 's')
    if mood == 'dusk':
        for cx in (311, 323, 335):
            box(img, cx - 2, 38, 7, 7, outline='d', notch=True)
            rect(img, cx, 40, 3, 3, 'd')
    elif mood == 'rain':
        line(img, (304, 25), (336, 47), 'd')
        line(img, (336, 25), (304, 47), 'd')
    # glass cabinet of trophies
    rect(img, 352, 14, 70, 78, '4')
    box(img, 352, 14, 70, 79, outline='z')
    rect(img, 356, 18, 62, 50, 'b')
    dith(img, 356, 18, 62, 50, 'w', 0.5)
    for y in (34, 50, 66):
        rect(img, 356, y, 62, 3, '0')
        hline(img, 356, y + 3, 62, 'z')
    if mood != 'rain':
        for x, y in ((360, 24), (378, 24), (398, 24), (368, 40), (392, 40), (360, 56), (404, 56)):
            rooms.trophy(img, x, y, big=(x % 4 == 2))
        ball_prop(img, 380, 58)
    else:                                             # emptied out, only dust rings
        for x, y in ((362, 33), (382, 33), (372, 49), (398, 49)):
            hline(img, x, y, 8, 's')
        rooms.trophy(img, 404, 56)
    for i in range(12):
        put(img, 362 + i, 40 - i, '9')
        put(img, 365 + i, 40 - i, '9')
    vline(img, 387, 18, 50, '3')
    box(img, 355, 17, 64, 52, outline='z')
    for x in (358, 390):
        box(img, x, 72, 28, 16, fill='3', outline='5')
        rect(img, x + 10, 78, 8, 2, 'c')
    # the safe in the corner
    box(img, 438, 66, 34, 34, fill='v', outline='z')
    box(img, 441, 69, 28, 28, fill='u', outline='w')
    blob(img, 455, 83, 6, 6, 'z')
    blob(img, 455, 83, 5, 5, '0')
    line(img, (455, 83), (458, 80), 'z')
    rect(img, 446, 80, 3, 7, 's')
    if mood == 'rain':
        # coat stand stripped, a single scarf
        pass
    vline(img, 454, 20, 44, '4')                       # coat stand
    vline(img, 455, 20, 44, '3')
    for dx, dy in ((-7, 4), (7, 4), (-5, 12), (6, 12)):
        line(img, (454, 20 + dy - 4), (454 + dx, 20 + dy), '3')
    if mood != 'rain':                                    # a blazer and a hat
        coat = poly_set([(449, 27), (460, 27), (466, 32), (469, 50), (465, 51), (463, 38), (464, 58), (445, 58),
                         (446, 38), (444, 51), (440, 50), (443, 32)])
        paint(img, edge(coat), 'z')
        paint(img, coat, 'b')
        paint(img, {q for q in coat if q[0] < 449}, 'a')
        paint(img, poly_set([(450, 27), (459, 27), (454.5, 38)]), 'f')
        line(img, (454, 38), (454, 57), 'x')
        for y in (43, 49):
            put(img, 456, y, 'c')
        stamp(img, ['..zzzzzz..', '..zffffz..', '..zddddz..', 'zzzffffzzz', '.zzzzzzzz.'], 450, 15)
    # the president's tall leather chair, then the desk
    chair = ellipse_set(240, 44, 30, 17) | rect_set(210, 44, 60, 40)
    paint(img, edge(chair), 'z')
    paint(img, chair, 'x')
    paint(img, ellipse_set(240, 47, 24, 14) | rect_set(216, 47, 48, 35), 'y')
    for x in (225, 240, 255):
        for y in (42, 54, 66):
            put(img, x, y, 'w')
            put(img, x - 1, y - 1, 'v')
    for x in (204, 264):                                  # arm rests
        box(img, x, 62, 13, 8, fill='w', outline='z', notch=True)
        hline(img, x + 2, 63, 9, 'v')
    rect(img, 164, 74, 152, 6, '1')
    hline(img, 164, 74, 152, 'n')
    box(img, 163, 73, 154, 8, outline='z')
    rect(img, 170, 81, 140, 30, '3')
    box(img, 169, 80, 142, 32, outline='z')
    box(img, 176, 85, 34, 22, fill='2', outline='5')
    box(img, 270, 85, 34, 22, fill='2', outline='5')
    for x in (189, 283):
        rect(img, x, 89, 8, 2, 'c')
    box(img, 218, 86, 44, 18, fill='4', outline='5')
    pennant(img, 233, 84)
    # things on the desk: phone and coffee always, the rest says what kind of day it is
    stamp(img, ['zzzzzz..', 'z4444z..', 'zfffzzz.', 'zfffz.z.', 'zfffzzz.', '.zzzz...'], 262, 68)
    stamp(img, ['..zzzzzzzzz..', '.zdddddddddz.', 'zddzzzzzzzddz', '.zz.zdddz.zz.', '...zdfefdz...',
                '..zddefeddz..', '..zzzzzzzzz..'], 288, 67)
    if mood == 'day':
        rooms.trophy(img, 180, 64, big=True)
        for x in (196, 202):                              # guarana bottles and cups
            stamp(img, ['.zz.', '.zz.', 'z77z', 'zjjz', 'z99z', 'zjjz', 'zjhz', 'zjhz', 'zhhz', 'zzzz'], x, 64)
        for x in (270, 278):
            stamp(img, ['zzzzz', 'z999z', 'z766z', '.z66z', '.zzz.'], x, 69)
        rng = random.Random(3)
        for _ in range(140):
            x, y = rng.randrange(130, 350), rng.randrange(97, 119)
            put(img, x, y, rng.choice([SHIRT[0], TRIM[0], 'c', 'f', 'R']))
        # bunting
        for x in range(134, 352, 14):
            sag = int(5 * math.sin(math.pi * (x - 134) / 218))
            line(img, (x, 6 + sag), (x + 14, 6 + sag), 'q')
            poly(img, [(x + 2, 7 + sag), (x + 12, 7 + sag), (x + 7, 15 + sag)],
                 SHIRT[1] if (x // 14) % 2 else TRIM[0])
    elif mood == 'dusk':
        stamp(img, ['...zzz...', '..zfffz..', '.zfzzzfz.', '.zzzzzzz.'], 180, 68)     # desk bell
        for x in (196, 199):
            box(img, x, 70, 22, 4, fill='f', outline='z')
        hline(img, 200, 71, 12, 'd')
    else:
        # the cardboard box with your things, and the letter with a red stamp
        poly(img, [(176, 56), (210, 56), (208, 74), (178, 74)], '1')
        box(img, 176, 55, 35, 4, fill='2', outline='z')
        line(img, (176, 58), (178, 73), 'z')
        line(img, (210, 58), (208, 73), 'z')
        hline(img, 178, 73, 31, 'z')
        rect(img, 190, 63, 8, 8, '2')
        pennant(img, 178, 37)
        bottle(img, 196, 44)
        stamp(img, ['..zzzzz..', '.zfffffz.', 'zfzfffzfz', '.zfffffz.', '..zzzzz..'], 200, 50)
        poly(img, [(264, 70), (284, 68), (286, 74), (266, 74)], 'f')
        line(img, (264, 70), (284, 68), 'z')
        blob(img, 279, 71, 2.5, 2, 'd')
        for x, y in ((140, 106), (352, 112), (120, 114)):     # crumpled paper
            stamp(img, ['.zzz..', 'zfsfz.', 'zsffsz', '.zzzz.'], x, y)
    return img


def president_sprite():
    """Astolfo behind the desk, 32x40: waiting, talking, talking with a finger up, counting coins."""
    head = [
        '......zzzzzzzzzz......',
        '....zzyyyyvvyyyyzz....',
        '...zyvvyyyyyyyyyyyz...',
        '...zyyzzzzzzzzyyyyz...',
        '..zyzssssssssssszyyz..',
        '..zyzssssssssssssyyz..',
        '..zyzsyyysssyyyssyyz..',
        '.zszsssssssssssssszsz.',
        '.zsssszfzssszfzsssssz.',
        '..zsssszssssszssssSz..',
        '...zssssssSSssssssz...',
        '...zsssyyyyyyyysssz...',
        '...zssssssssssssssz...',
        '....zsssssssssssSz....',
        '.....zzsssssssSzz.....',
        '.......zzzzzzzz.......',
    ]
    frames = []
    for frame in range(4):
        img = canvas(40, 48)
        bob = 1 if frame == 2 else 0
        # jacket
        body = poly_set([(2, 48), (3, 30), (8, 23), (15, 20), (25, 20), (32, 23), (37, 30), (38, 48)])
        paint(img, edge(body) & rect_set(0, 0, 40, 48), 'z')
        paint(img, body, '#1a5189')
        paint(img, {(x, y) for x, y in body if x < 11}, '#5fb0e4')
        paint(img, {(x, y) for x, y in body if x > 30}, '#1b3644')
        shirt = poly_set([(15, 20), (25, 20), (20, 35)])
        paint(img, shirt, '#fbf4d8')
        tie = poly_set([(18.5, 21), (21.5, 21), (22, 32), (20, 35), (18, 32)])
        paint(img, edge(tie), 'z')
        paint(img, tie, '#ffd21f')
        for pts in ([(12, 22), (17, 36)], [(28, 22), (23, 36)]):
            paint(img, line_set(*pts), 'z')
        rect(img, 27, 30, 5, 2, 'f')
        colours = {'s': '#f6c9a0', 'S': '#e0a57d', 'y': '#2c2635', 'v': '#4d4658', 'z': '#17121f', 'f': '#17121f'}
        face = [list(r) for r in head]
        if frame in (1, 2):
            face[12][9:13] = list('zzzz')
            face[13][10:12] = list('dd')
        colours['d'] = '#8e0f24'
        stamp(img, art([''.join(r) for r in face], colours), 9, 3 + bob)
        # forearms on the desk and hands
        arm_ramp = '#1a5189'
        if frame in (0, 1):
            poly(img, [(4, 36), (17, 39), (17, 45), (4, 45)], arm_ramp)
            poly(img, [(36, 36), (23, 39), (23, 45), (36, 45)], arm_ramp)
            line(img, (4, 36), (17, 39), 'z')
            line(img, (36, 36), (23, 39), 'z')
            stamp(img, ['.zzzzzzz.', 'zssSzsssz', 'zsSzsSzSz', 'zssSzsssz', '.zzzzzzz.'], 16, 39,
                  colors={'s': '#f6c9a0', 'S': '#e0a57d'})
        elif frame == 2:              # one finger up
            poly(img, [(36, 36), (23, 39), (23, 45), (36, 45)], arm_ramp)
            line(img, (36, 36), (23, 39), 'z')
            poly(img, [(4, 34), (9, 25), (14, 27), (10, 43), (4, 43)], arm_ramp)
            line(img, (4, 34), (9, 25), 'z')
            line(img, (14, 27), (10, 43), 'z')
            stamp(img, ['..zz...', '.zssz..', '.zssz..', '.zsszz.', 'zssssSz', 'zsSsSsz', 'zssssSz', '.zzzzz.'],
                  7, 17, colors={'s': '#f6c9a0', 'S': '#e0a57d'})
            stamp(img, ['.zzzzz.', 'zsssssz', 'zsSsSSz', '.zzzzz.'], 22, 40,
                  colors={'s': '#f6c9a0', 'S': '#e0a57d'})
        else:                         # counting coins
            poly(img, [(4, 36), (16, 38), (16, 45), (4, 45)], arm_ramp)
            poly(img, [(36, 36), (24, 38), (24, 45), (36, 45)], arm_ramp)
            line(img, (4, 36), (16, 38), 'z')
            line(img, (36, 36), (24, 38), 'z')
            for x, n in ((14, 3), (20, 2)):
                for k in range(n):
                    stamp(img, ['.zzzz.', 'zccccz', '.zzzz.'], x, 42 - k * 2)
            stamp(img, ['.zzzz.', 'zssssz', 'zsSsSz', '.zzzz.'], 11, 38, colors={'s': '#f6c9a0', 'S': '#e0a57d'})
            stamp(img, ['.zzzz.', 'zssssz', 'zSsSsz', '.zzzz.'], 24, 37, colors={'s': '#f6c9a0', 'S': '#e0a57d'})
        frames.append(img)
    return frames


# ---------------------------------------------------------------- press room
def microphone(img, x, y, cube, foam):
    """A table microphone: foam head, colour cube, stem and foot. 9 wide."""
    vline(img, x + 4, y + 11, 8, 'x')
    hline(img, x + 1, y + 19, 7, 'z')
    hline(img, x + 2, y + 18, 5, 'x')
    blob(img, x + 4.5, y + 3, 4, 4, 'z')
    blob(img, x + 4.5, y + 3, 3, 3, foam)
    put(img, x + 3, y + 1, 'f')
    box(img, x + 1, y + 7, 7, 6, fill=cube, outline='z')
    rect(img, x + 3, y + 9, 3, 2, 'f')


def press_room():
    img = canvas(480, 120)
    rect(img, 0, 0, 480, 96, 'w')
    # sponsor backdrop: invented shapes in a grid, no lettering
    rect(img, 70, 0, 340, 88, '9')
    box(img, 69, -1, 342, 90, outline='z')
    shapes = [
        (['..dddd..', '.dffffd.', 'dffddffd', 'dffddffd', '.dffffd.', '..dddd..'], {}),
        (['...rr...', '..rrrr..', '.rrffrr.', 'rrrrrrrr', '........', 'rrrrrrrr'], {'r': SHIRT[1]}),
        (['JJJJJJJ.', 'JffffJJ.', '.JffJJ..', '..JJJ...', '...J....', '........'], {}),
        (['b..b..b.', '.b.b.b..', '..bbb...', 'bbbcbbb.', '..bbb...', '.b.b.b..'], {}),
    ]
    for row in range(5):
        for column in range(14):
            shape, colours = shapes[(column + row) % 4]
            x = 78 + column * 24 + (row % 2) * 8
            if x < 400:
                stamp(img, shape, x, 7 + row * 16, colors=colours or None)
    # side walls: door and window, a clock, pennants
    for x0 in (0, 410):
        rect(img, x0, 0, 70, 96, 'n')
        dith(img, x0, 0, 70, 10, 'o', 0.5)
        rect(img, x0, 66, 70, 30, SHIRT[1])
        rect(img, x0, 62, 70, 4, TRIM[0])
    rect(img, 12, 20, 40, 76, '3')
    box(img, 12, 20, 40, 77, outline='z')
    box(img, 16, 24, 32, 72, fill='2', outline='4')
    box(img, 22, 32, 20, 24, fill='C', outline='z')
    rect(img, 43, 64, 3, 4, 'c')
    wall_clock(img, 438, 24, 10)
    pennant(img, 456, 12)
    pennant(img, 418, 40, field=TRIM[0], band=SHIRT[1])
    # ledge, floor
    rect(img, 0, 96, 480, 24, 'v')
    hline(img, 0, 96, 480, 'z')
    speckle(img, 0, 98, 480, 22, ['u', 'w'], 700, seed=5)
    # the long table with its cloth
    rect(img, 120, 66, 240, 7, '1')
    hline(img, 120, 66, 240, 'n')
    box(img, 119, 65, 242, 9, outline='z')
    rect(img, 124, 74, 232, 34, SHIRT[2])
    for x in range(124, 356, 16):
        rect(img, x + 3, 74, 7, 34, SHIRT[1])
        vline(img, x + 4, 74, 34, SHIRT[0])
    box(img, 123, 73, 234, 36, outline='z')
    rect(img, 124, 76, 232, 3, TRIM[0])
    crest = poly_set([(229, 82), (251, 82), (251, 95), (240, 104), (229, 95)])
    paint(img, edge(crest), 'z')
    paint(img, crest, TRIM[0])
    paint(img, poly_set([(232, 85), (248, 85), (248, 94), (240, 100), (232, 94)]), SHIRT[1])
    ball_prop(img, 237, 88)
    for x, cube, foam in ((178, 'd', 'x'), (196, 'c', 'd'), (210, 'b', 'x'), (262, 'J', 'x'), (276, 'd', 'c'),
                          (294, 'f', 'b')):
        microphone(img, x, 46, cube, foam)
    for x in (148, 326):                                    # water bottles and glasses
        bottle(img, x, 53)
        stamp(img, ['zzzzz', 'z999z', 'z900z', 'z000z', '.zzz.'], x + 8, 61)
    radio(img, 134, 49)
    # TV camera on a tripod
    for a, b in (((76, 66), (64, 112)), ((76, 66), (90, 112)), ((76, 66), (76, 106))):
        line(img, a, b, 'z')
        line(img, (a[0] + 1, a[1]), (b[0] + 1, b[1]), 'x')
    box(img, 62, 48, 30, 18, fill='x', outline='z', notch=True)
    box(img, 90, 52, 10, 10, fill='w', outline='z')
    blob(img, 97, 57, 3, 3, 'b')
    put(img, 96, 55, '9')
    box(img, 66, 43, 14, 6, fill='w', outline='z')
    rect(img, 66, 52, 12, 5, 'b')
    hline(img, 67, 53, 6, '0')
    # the journalists' heads and cameras in front
    rng = random.Random(8)
    for n, x in enumerate((24, 112, 166, 304, 372, 430)):
        hair = ['y', 'x', '5', 'x', '4', 'w'][n]
        top = 94 + (n * 5) % 7
        shoulders = ['b', '8', 'J', 'w', '4', 'b'][n]
        blob(img, x + 10, top + 27, 20, 14, 'z')
        blob(img, x + 10, top + 28, 19, 13, shoulders)
        blob(img, x + 10, top + 7, 9, 10, 'z')
        blob(img, x + 10, top + 7, 8, 9, hair)
        blob(img, x + 7, top + 3, 3, 2, 'v')
        put(img, x + 1, top + 9, '3')
        put(img, x + 19, top + 9, '3')
        if n in (1, 3, 5):
            box(img, x + 18, top - 4, 16, 11, fill='x', outline='z')
            blob(img, x + 26, top + 2, 3, 3, 'b')
            put(img, x + 25, top, '9')
            box(img, x + 20, top - 7, 6, 4, fill='s', outline='z')
    return img


# ---------------------------------------------------------------- champions' party
def night(img, h):
    for y in range(h):
        for x in range(480):
            c = '#0c1f29' if y < h * 0.4 else '#1b3644' if y < h * 0.75 else '#324b59'
            if abs(y - h * 0.4) < 5 and dither(x, y, 0.5):
                c = '#1b3644'
            if abs(y - h * 0.75) < 5 and dither(x, y, 0.5):
                c = '#324b59'
            put(img, x, y, c)


def champions():
    img = canvas(480, 120)
    night(img, 60)
    rng = random.Random(4)
    for _ in range(60):
        put(img, rng.randrange(480), rng.randrange(26), rng.choice(['f', 's', 'a']))
    for x in (22, 428):
        mast = outdoors.lights()
        img.paste(mast.crop((0, 0, 32, 70)), (x, 0), mast.crop((0, 0, 32, 70)))
    # the stands, full, jumping in the club colour
    rect(img, 0, 40, 480, 44, 'x')
    for row, y in enumerate(range(40, 80, 6)):
        hline(img, 0, y + 5, 480, 'y')
        for x in range((row % 2) * 3, 480, 6):
            up = rng.random() < 0.4
            shirt = rng.choice([SHIRT[0], SHIRT[1], SHIRT[1], SHIRT[2], TRIM[0], 'f'])
            skin = rng.choice(['1', '2', '3', '4'])
            yy = y - (1 if up else 0)
            rect(img, x, yy + 2, 4, 3, shirt)
            rect(img, x + 1, yy, 2, 2, skin)
            if up:
                put(img, x - 1, yy, skin)
                put(img, x + 4, yy, skin)
    for x in (92, 388):                                   # stairways cut the stands
        rect(img, x, 40, 9, 44, 'w')
        for y in range(42, 84, 4):
            hline(img, x, y, 9, 'u')
    for x, w in ((30, 40), (412, 46)):                    # supporters' banners, no words
        rect(img, x, 62, w, 9, SHIRT[1])
        hline(img, x, 64, w, TRIM[0])
        hline(img, x, 68, w, TRIM[0])
        box(img, x - 1, 61, w + 2, 11, outline='z')
    # pitch
    rect(img, 0, 84, 480, 36, 'g')
    for x in range(0, 480, 48):
        rect(img, x, 84, 24, 36, 'h')
    hline(img, 0, 84, 480, 'z')
    hline(img, 0, 85, 480, 's')
    speckle(img, 0, 86, 480, 34, ['i', 'j'], 400, seed=2)
    # the arch of the stage with a banner (crest, no lettering)
    for x in (130, 344):
        rect(img, x, 14, 7, 76, 'u')
        box(img, x - 1, 13, 9, 78, outline='z')
        for y in range(16, 88, 7):
            line(img, (x, y), (x + 6, y + 6), 'w')
    rect(img, 130, 8, 221, 8, 'u')
    box(img, 129, 7, 223, 10, outline='z')
    for x in range(132, 346, 8):
        line(img, (x, 9), (x + 7, 14), 'w')
    rect(img, 150, 16, 181, 24, SHIRT[1])
    box(img, 149, 15, 183, 26, outline='z')
    hline(img, 150, 18, 181, TRIM[0])
    hline(img, 150, 37, 181, TRIM[0])
    for x in (160, 290):
        for k, dx in enumerate((0, 12, 24)):
            star = ['...c...', '..ccc..', 'ccccccc', '.ccccc.', '.cc.cc.', 'c.....c']
            cells = {(x + dx + i, 24 + j) for j, row in enumerate(star) for i, ch in enumerate(row) if ch == 'c'}
            paint(img, edge(cells), 'z')            # so the stars still show on a gold kit
            stamp(img, star, x + dx, 24)
    crest = poly_set([(229, 17), (252, 17), (252, 31), (240.5, 39), (229, 31)])
    paint(img, edge(crest), 'z')
    paint(img, crest, TRIM[0])
    paint(img, poly_set([(232, 20), (249, 20), (249, 30), (240.5, 35), (232, 30)]), SHIRT[2])
    ball_prop(img, 237, 22)
    for x in (140, 176, 206, 268, 298, 334):             # spot lamps
        box(img, x, 3, 8, 6, fill='x', outline='z')
        rect(img, x + 2, 8, 4, 2, 'c')
    # the stage
    rect(img, 118, 88, 244, 5, 's')
    box(img, 117, 87, 246, 7, outline='z')
    rect(img, 122, 94, 236, 20, SHIRT[2])
    for x in range(122, 358, 24):
        rect(img, x, 94, 12, 20, SHIRT[1])
    rect(img, 122, 98, 236, 3, TRIM[0])
    box(img, 121, 93, 238, 22, outline='z')
    for k in range(3):                                    # steps
        y = 100 + k * 6
        rect(img, 362 + k * 10, y, 11, 120 - y, 't')
        hline(img, 362 + k * 10, y, 11, '9')
        box(img, 361 + k * 10, y - 1, 13, 122 - y, outline='z')
    for x in (100, 372):                                  # flag poles (the cloth is the flag strip)
        vline(img, x, 44, 60, 'z')
        vline(img, x + 1, 44, 60, 's')
        blob(img, x + 1, 43, 2, 2, 'c')
    # smoke machines and confetti already on the grass
    for x in (70, 396):
        box(img, x, 104, 20, 12, fill='x', outline='z')
        rect(img, x + 3, 107, 14, 2, 'v')
    for _ in range(360):
        x, y = rng.randrange(480), rng.randrange(86, 120)
        put(img, x, y, rng.choice([SHIRT[0], SHIRT[1], TRIM[0], 'c', 'f', 'R']))
    return img


# ---------------------------------------------------------------- training ground
def training():
    img = canvas(480, 120)
    sky = outdoors.sky()
    img.paste(sky.crop((0, 44, 480, 120)), (0, 0))
    for name, x in ((outdoors.cloud_1(), 120), (outdoors.cloud_2(), 300)):
        img.paste(name, (x, 4), name)
    # Seu Nono's pasture behind the fence
    rect(img, 0, 66, 480, 10, 'j')
    speckle(img, 0, 66, 480, 10, ['g', 'H'], 260, seed=7)
    stamp(img, [                                          # Mimosa grazing far away
        '...........zz.....',
        '..zzzzzzzzzffz....',
        '.zfffxxfffffxfz...',
        '.zfxxxxffxxfffzz..',
        'z.zffxffxxxxzRRz..',
        'z.zffffffffzzzz...',
        '..zfzzzzzzfz......',
        '..z.z....z.z......',
    ], 408, 61)
    # pitch
    rect(img, 0, 76, 480, 44, 'g')
    y, h, s = 76, 5, 0
    while y < 120:
        rect(img, 0, y, 480, h, 'gh'[s])
        y, h, s = y + h, h + 2, 1 - s
    speckle(img, 0, 78, 480, 42, ['i', 'j'], 500, seed=13)
    # wooden fence
    for x in range(0, 480, 16):
        rect(img, x + 6, 64, 3, 15, '3')
        vline(img, x + 6, 64, 15, '2')
        put(img, x + 7, 63, '2')
    for y in (67, 73):
        hline(img, 0, y, 480, '2')
        hline(img, 0, y + 1, 480, '4')
    # tool shed with a tin roof
    rect(img, 12, 44, 74, 48, 'm')
    box(img, 12, 44, 74, 49, outline='z')
    poly(img, [(6, 46), (16, 32), (82, 32), (92, 46)], 'a')
    for x in range(16, 86, 6):
        line(img, (x, 33), (x - 4, 45), 'b')
    line(img, (6, 46), (16, 32), 'z')
    line(img, (82, 32), (92, 46), 'z')
    hline(img, 16, 32, 67, 'z')
    hline(img, 6, 46, 87, 'z')
    rect(img, 20, 56, 22, 36, '3')
    box(img, 20, 56, 22, 37, outline='z')
    vline(img, 31, 57, 35, '4')
    rect(img, 52, 56, 24, 18, 'b')
    box(img, 52, 56, 24, 18, outline='z')
    ball_prop(img, 54, 66)
    ball_prop(img, 62, 66)
    rect(img, 12, 80, 74, 5, SHIRT[1])
    ball_bag(img, 88, 74)
    # goal with its net
    x0, x1, y0, y1 = 190, 292, 48, 88
    for x in range(x0 + 4, x1 - 2, 6):
        line(img, (x, y0 + 3), (x, y1 - 7), 't')
    for y in range(y0 + 6, y1 - 6, 6):
        line(img, (x0 + 3, y), (x1 - 3, y), 't')
    for a, b in (((x0, y0), (x1, y0)), ((x0, y0), (x0, y1)), ((x1, y0), (x1, y1))):
        line(img, a, b, 'f')
        line(img, (a[0] + 1, a[1] + 1), (b[0] + 1, b[1] + 1), 's')
    box(img, x0 - 1, y0 - 1, x1 - x0 + 4, y1 - y0 + 4, outline=None) if False else None
    hline(img, x0 - 1, y0 - 1, x1 - x0 + 3, 'z')
    vline(img, x0 - 1, y0 - 1, y1 - y0 + 2, 'z')
    vline(img, x1 + 2, y0 - 1, y1 - y0 + 3, 'z')
    # training wall of dummies in bibs
    for x in (326, 340, 354):
        blob(img, x + 5, 66, 4, 4, 'z')
        blob(img, x + 5, 66, 3, 3, 'c')
        box(img, x, 70, 11, 20, fill=SHIRT[1], outline='z', notch=True)
        rect(img, x + 1, 75, 9, 2, TRIM[0])
        vline(img, x + 3, 90, 7, 'z')
        vline(img, x + 7, 90, 7, 'z')
    # cones, ladder, loose balls, cooler
    for x, y in ((120, 100), (138, 106), (156, 100), (174, 106), (192, 100)):
        stamp(img, ['...z...', '..z6z..', '..z6z..', '.zfffz.', '.z666z.', 'z66667z', 'zzzzzzz'], x, y)
    for x in range(232, 320, 12):
        vline(img, x, 102, 12, 'c')
    hline(img, 232, 102, 85, 'c')
    hline(img, 232, 113, 85, 'c')
    for x, y in ((110, 110), (214, 92), (306, 96), (396, 108), (412, 100)):
        ball_prop(img, x, y)
    box(img, 434, 86, 24, 22, fill='f', outline='z', notch=True)
    rect(img, 435, 88, 22, 5, SHIRT[1])
    rect(img, 438, 82, 16, 5, '0')
    box(img, 437, 81, 18, 6, outline='z')
    box(img, 444, 104, 5, 5, fill='b', outline='z')
    for x in (460, 466):
        bottle(img, x, 96)
    vline(img, 112, 30, 50, 'z')                          # flag pole
    vline(img, 113, 30, 50, 's')
    blob(img, 113, 29, 2, 2, 'c')
    # the sprinkler head
    stamp(img, ['..zz..', '.z99z.', 'zaaaaz', 'zzzzzz'], 397, 88)
    return img


# ---------------------------------------------------------------- a small town, the week
def town_house(img, x, w, top, wall, trim, door):
    rect(img, x, top + 8, w, 92 - top - 8, wall)
    box(img, x, top + 8, w, 92 - top - 7, outline='z')
    # clay tiles
    rect(img, x - 3, top, w + 6, 8, '7')
    for tx in range(x - 3, x + w + 3, 4):
        vline(img, tx, top + 1, 7, '8')
        put(img, tx + 1, top + 1, '6')
        put(img, tx + 2, top + 7, '8')
    box(img, x - 3, top, w + 6, 9, outline='z')
    hline(img, x + 1, top + 9, w - 2, 'z')
    n = max(1, (w - 16) // 20)
    for i in range(n):
        wx = x + 20 + i * 20
        if wx + 12 > x + w - 3:
            break
        rect(img, wx, top + 18, 12, 16, trim)
        box(img, wx, top + 18, 12, 16, outline='z')
        box(img, wx + 2, top + 20, 8, 12, fill='b', outline=trim)
        vline(img, wx + 6, top + 20, 12, trim)
        hline(img, wx + 2, top + 26, 8, trim)
        hline(img, wx - 1, top + 34, 14, 'f')
        put(img, wx + 3, top + 22, '9')
    rect(img, x + 5, 68, 12, 24, door)
    box(img, x + 5, 68, 12, 24, outline='z')
    vline(img, x + 11, 70, 21, 'z')
    put(img, x + 9, 81, 'c')
    hline(img, x + 4, 66, 14, trim)
    rect(img, x, 88, w, 4, trim)


def bus(img, x, y):
    """The club bus, 92x44, side view, painted in the club colours."""
    body = poly_set([(x + 4, y), (x + 84, y), (x + 90, y + 8), (x + 92, y + 22), (x + 92, y + 36),
                     (x, y + 36), (x, y + 6)])
    paint(img, edge(body), 'z')
    paint(img, body, SHIRT[1])
    paint(img, {(i, j) for i, j in body if j < y + 4}, SHIRT[0])
    paint(img, {(i, j) for i, j in body if j > y + 30}, SHIRT[2])
    rect(img, x, y + 23, 93, 4, TRIM[0])
    hline(img, x, y + 27, 93, TRIM[2])
    for i in range(5):
        wx = x + 5 + i * 14
        box(img, wx, y + 7, 12, 13, fill='b', outline='z', notch=True)
        line(img, (wx + 2, y + 15), (wx + 6, y + 9), '0')
    poly(img, [(x + 76, y + 7), (x + 86, y + 7), (x + 90, y + 20), (x + 76, y + 20)], '0')
    line(img, (x + 79, y + 17), (x + 84, y + 10), '9')
    box(img, x + 76, y + 7, 12, 25, outline='z')
    # players looking out of the windows
    for i, skin in ((0, '1'), (1, '4'), (3, '2')):
        wx = x + 7 + i * 14
        blob(img, wx + 4, y + 16, 3, 3, skin)
        hline(img, wx + 2, y + 13, 5, 'y')
        put(img, wx + 3, y + 16, 'z')
        put(img, wx + 5, y + 16, 'z')
    rect(img, x + 89, y + 27, 3, 4, 'c')
    rect(img, x, y + 27, 2, 4, 'd')
    for wx in (x + 18, x + 70):
        blob(img, wx, y + 36, 9, 9, 'z')
        blob(img, wx, y + 36, 7, 7, 'x')
        blob(img, wx, y + 36, 3, 3, 's')
        put(img, wx - 1, y + 35, '9')


def town():
    img = canvas(480, 120)
    sky = outdoors.sky()
    img.paste(sky.crop((0, 34, 480, 120)), (0, 0))
    rect(img, 0, 86, 480, 6, 'I')
    for c, x, y in ((outdoors.cloud_1(), 40, 4), (outdoors.cloud_2(), 250, 8), (outdoors.cloud_1(), 390, 2)):
        img.paste(c, (x, y), c)
    # houses of a Minas town
    town_house(img, 6, 58, 34, 'f', 'b', 'J')
    town_house(img, 66, 44, 42, 'c', '8', 'b')
    town_house(img, 112, 62, 28, '0', 'f', 'e')
    # the bakery: awning and a counter window
    town_house(img, 178, 60, 40, 'm', '4', '3')
    for i in range(10):
        poly(img, [(198 + i * 4, 64), (202 + i * 4, 64), (202 + i * 4, 72), (198 + i * 4, 72)],
             'd' if i % 2 else 'f')
    hline(img, 198, 63, 40, 'z')
    box(img, 200, 73, 36, 15, fill='5', outline='z')
    for bx in (203, 213, 224):
        stamp(img, ['.zzzzzz.', 'z1111zz.', 'z212122z', '.zzzzzz.'], bx, 82)
    # church on the corner
    rect(img, 246, 30, 40, 62, 'f')
    box(img, 246, 30, 40, 63, outline='z')
    poly(img, [(246, 30), (266, 12), (286, 30)], 'f')
    line(img, (246, 30), (266, 12), 'z')
    line(img, (266, 12), (286, 30), 'z')
    line(img, (249, 31), (266, 16), 'b')
    line(img, (266, 16), (283, 31), 'b')
    vline(img, 266, 3, 9, 'z')
    hline(img, 263, 6, 7, 'z')
    blob(img, 266, 30, 5, 5, 'b')
    blob(img, 266, 30, 3, 3, 'c')
    poly(img, [(258, 92), (258, 70), (262, 64), (270, 64), (274, 70), (274, 92)], 'b')
    vline(img, 266, 66, 26, 'z')
    rect(img, 246, 88, 40, 4, 'b')
    town_house(img, 290, 54, 38, 'R', 'f', '4')
    town_house(img, 346, 46, 46, 'm', 'J', 'b')
    town_house(img, 396, 60, 34, '9', 'd', 'e')
    town_house(img, 458, 30, 44, 'c', 'b', '4')
    for cx, cy in ((91, 37), (417, 28)):                  # the chimneys that smoke
        rect(img, cx, cy, 9, 44 - cy if cx < 200 else 36 - cy, '7')
        box(img, cx, cy, 9, (44 - cy if cx < 200 else 36 - cy) + 1, outline='z')
        rect(img, cx - 1, cy - 1, 11, 3, '8')
        box(img, cx - 1, cy - 2, 11, 4, outline='z')
    # sidewalk and stone street
    rect(img, 0, 92, 480, 6, 's')
    hline(img, 0, 92, 480, 'z')
    hline(img, 0, 97, 480, 'u')
    for x in range(0, 480, 12):
        vline(img, x, 93, 4, 't')
    rect(img, 0, 98, 480, 22, 'u')
    for row, y in enumerate(range(99, 120, 5)):
        for x in range((row % 2) * 4, 480, 9):
            hline(img, x + 1, y, 6, 't')
            hline(img, x + 1, y + 3, 6, 'v')
            put(img, x, y + 1, 'v')
            put(img, x + 7, y + 1, 'v')
    # ipe tree, lamp post with wires, bar chairs
    rect(img, 172, 60, 4, 34, '4')
    box(img, 171, 59, 6, 36, outline='z')
    for cx, cy, r in ((163, 52, 9), (176, 44, 11), (188, 55, 8), (172, 59, 8)):
        blob(img, cx, cy, r + 1, r + 1, 'z')
    for cx, cy, r in ((163, 52, 9), (176, 44, 11), (188, 55, 8), (172, 59, 8)):
        blob(img, cx, cy, r, r, 'c')
    speckle(img, 160, 40, 30, 24, ['f', '1'], 90, seed=3, only={col('c')})
    rect(img, 338, 20, 3, 76, 'w')
    box(img, 337, 19, 5, 78, outline='z')
    stamp(img, ['.zzzzz.', 'zcccccz', '.zfffz.'], 340, 20)
    for sag_from, sag_to in (((0, 14), (338, 22)), ((342, 22), (480, 12))):
        pts = []
        for k in range(13):
            t = k / 12
            pts.append((int(sag_from[0] + (sag_to[0] - sag_from[0]) * t),
                        int(sag_from[1] + (sag_to[1] - sag_from[1]) * t + 6 * math.sin(math.pi * t))))
        for a, b in zip(pts, pts[1:]):
            line(img, a, b, 'y')
    for x in (300, 326):                                  # the bar's table and chairs
        stamp(img, ['zzzzzzzz', 'zfffffsz', 'zzzzzzzz', 'z.z..z.z', 'z.z..z.z'], x + 2, 101)
        stamp(img, ['zz......', 'zdz.....', 'zdz.....', 'zdzzzzz.', 'zdddddz.', 'zzzzzzz.', 'z.....z.',
                    'z.....z.'], x - 8, 99)
    bus(img, 364, 66)
    # the street dog, a caramelo, dozing on the pavement with its head on its paws
    stamp_map(img, [
        '...........zzz....',
        '..........zaaaz...',
        '.....zzzzzbbaaaz..',
        '...zzaaaaabbazzaz.',
        '..zaaaaaaaabaaawzz',
        '.zaaaaabaaaaawwwzz',
        'zazaaaabaaaaazzzz.',
        'zbzbbbbbawwzawwz..',
        '.zzzzzzzzzzzzzzz..',
    ], 76, 90, {'z': '#17121f', 'a': '#d57f24', 'b': '#b85e00', 'w': '#fbf4d8'})
    return img


# ---------------------------------------------------------------- the empty changing room
def empty_room():
    img = canvas(480, 120)
    rooms.tiles(img, 0, 0, 480, 104, 'o', 'p')
    rect(img, 0, 0, 480, 7, SHIRT[2])
    rect(img, 0, 7, 480, 3, TRIM[2])
    hline(img, 0, 10, 480, 'q')
    rooms.tiles(img, 0, 78, 480, 26, 'p', 'q')
    rect(img, 0, 104, 480, 16, 'v')
    hline(img, 0, 104, 480, 'x')
    for x in range(-8, 496, 24):
        line(img, (x + 8, 105), (x + 4, 112), 'w')
        line(img, (x + 4, 112), (x - 2, 119), 'w')
    speckle(img, 0, 106, 480, 14, ['u', 'w'], 380, seed=3)
    # empty lockers, doors gone, nothing but the last shirt
    for n, x in enumerate((60, 108, 156, 204, 252)):
        rect(img, x, 14, 46, 90, '4')
        box(img, x, 14, 46, 90, outline='z')
        rect(img, x + 3, 17, 40, 70, '5')
        vline(img, x + 1, 15, 88, '3')
        rect(img, x + 3, 31, 40, 3, '3')
        hline(img, x + 3, 34, 40, 'z')
        hline(img, x + 5, 39, 36, 'a')
        box(img, x + 14, 22, 18, 8, fill='s', outline='z')
        if n == 2:
            hanging_shirt(img, x + 12, 39)
            hline(img, x + 17, 25, 12, 'v')
        else:                                             # a bare hanger
            stamp(img, ['....aa....', '...a..a...', '......a...', '....aa....', '.aaa..aaa.', 'aaaaaaaaaa'],
                  x + 18, 39)
    rect(img, 56, 87, 246, 4, '2')
    rect(img, 56, 91, 246, 3, '4')
    box(img, 56, 86, 246, 9, outline='z')
    for x in range(62, 300, 48):
        rect(img, x, 95, 4, 14, '5')
        box(img, x - 1, 94, 6, 16, outline='z')
    # the box with the coach's things on the bench
    poly(img, [(208, 70), (246, 70), (244, 87), (210, 87)], '2')
    box(img, 207, 67, 41, 5, fill='1', outline='z')
    line(img, (208, 71), (210, 86), 'z')
    line(img, (246, 71), (244, 86), 'z')
    rect(img, 222, 76, 12, 7, '3')
    pennant(img, 210, 49)
    bottle(img, 234, 55)
    radio(img, 214, 51) if False else None
    rect(img, 222, 66, 10, 2, 'y')
    boot_pair(img, 122, 103)
    # tap and sink on the right wall, bucket under it
    box(img, 340, 20, 58, 34, fill='a', outline='z')
    rect(img, 343, 23, 52, 28, 'b')
    for i in range(14):
        put(img, 348 + i, 42 - i, '0')
    line(img, (356, 24), (364, 38), 'x')
    line(img, (364, 38), (362, 48), 'x')
    line(img, (364, 38), (376, 44), 'x')
    rect(img, 336, 66, 66, 8, 'f')
    box(img, 335, 65, 68, 10, outline='z', notch=True)
    rect(img, 342, 75, 54, 5, 's')
    box(img, 341, 74, 56, 7, outline='z')
    rect(img, 367, 58, 4, 8, '0')
    rect(img, 367, 57, 10, 3, '0')
    box(img, 366, 56, 12, 5, outline='z')
    vline(img, 369, 81, 22, 'a')
    stamp(img, ['.zzzzzzzzzzzz.', 'z000000000000z', '.zaaaaaaaaaaz.', '.zaaaaaaaaaaz.', '..zaaaaaaaaz..',
                '..zbbbbbbbbz..', '...zzzzzzzz...'], 367, 101)
    # shower at the far right
    rect(img, 424, 12, 56, 92, '0')
    rooms.tiles(img, 424, 12, 56, 92, '0', 'a', 8)
    vline(img, 423, 10, 94, 'z')
    vline(img, 422, 10, 94, '9')
    rect(img, 450, 24, 18, 3, 'a')
    rect(img, 466, 24, 3, 40, 'a')
    box(img, 444, 26, 12, 5, fill='s', outline='z')
    blob(img, 467, 66, 3, 3, 'z')
    blob(img, 467, 66, 2, 2, 's')
    rect(img, 430, 110, 42, 5, 'b')
    for x in range(433, 470, 5):
        vline(img, x, 111, 3, 'z')
    # the dead clock and a lamp on its wire
    wall_clock(img, 24, 30, 10)
    vline(img, 318, 0, 22, 'z')
    stamp(img, ['...zzzz...', '..zwwwwz..', '.zwwwwwwz.', 'zzzzzzzzzz'], 313, 20)
    # pale light under the lamp, dim elsewhere
    return img


# ---------------------------------------------------------------- build
SCENES = (('president-congrats', lambda: president_room('day')),
          ('president-ultimatum', lambda: president_room('dusk')),
          ('president-sacking', lambda: president_room('rain')),
          ('press-room', press_room), ('champions', champions), ('training', training), ('town', town),
          ('dressing-room-empty', empty_room))
