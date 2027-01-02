"""The sacking: the president's office late in the afternoon, the walk out of the gate and the letter."""
import math
import random

from draw import SHIRT, TRIM, dither
import outdoors
from season.scenes import president_room, president_sprite

from .actors import tortoise_walk, walker
from .common import OUTLINE, canvas, col, edge, ellipse_set, line_set, paint, rect_set
from .fig import capsule, polygon


def rect(img, x, y, w, h, c):
    paint(img, rect_set(x, y, w, h), c)


def dots(img, mask, c, level):
    paint(img, {(x, y) for x, y in mask if dither(x, y, level) and 0 <= x < img.width and 0 <= y < img.height}, c)


def outlined(img, mask, colour):
    paint(img, edge(mask), OUTLINE)
    paint(img, mask, colour)


# ---------------------------------------------------------------- the office
def office():
    """The season's office at dusk, drawn tall: ceiling, old team photographs, the long late light."""
    img = canvas(480, 270, '#e2cd9c')
    for x in range(6, 480, 14):
        rect(img, x, 0, 3, 100, '#c4a874')
    # ceiling moulding
    rect(img, 0, 0, 480, 10, '#6f4024')
    rect(img, 0, 10, 480, 3, '#a9683a')
    rect(img, 0, 13, 480, 1, OUTLINE)
    dots(img, rect_set(0, 14, 480, 12), '#9c805a', 0.4)
    # photographs of squads gone by: rows of little heads over shirts
    rng = random.Random(12)
    for x, w in ((136, 58), (206, 68), (286, 58)):
        outlined(img, rect_set(x, 36, w, 42), '#6f4024')
        rect(img, x + 3, 39, w - 6, 36, '#f3e6c4')
        rect(img, x + 5, 41, w - 10, 32, '#c4a874')
        rect(img, x + 5, 62, w - 10, 11, '#9c805a')
        for row, (y, n) in enumerate(((50, (w - 14) // 8), (60, (w - 14) // 8))):
            for i in range(n):
                px = x + 8 + i * 8
                rect(img, px, y - 5 + row, 4, 4, rng.choice(['#6f5842', '#4a3a34']))
                rect(img, px - 1, y - 1 + row, 6, 7, rng.choice(['#f4f1dc', '#6f5842', '#e2cd9c']))
        rect(img, x + w // 2 - 8, 80, 16, 4, '#d57f24')
    # pennants on a cord
    for i, x in enumerate(range(356, 470, 22)):
        paint(img, line_set((x, 40), (x + 22, 40)), '#4f2c1e')
        tri = polygon([(x + 3, 41), (x + 19, 41), (x + 11, 62)])
        outlined(img, tri, SHIRT[1] if i % 2 else TRIM[1])
        paint(img, tri & rect_set(x, 47, 22, 3), TRIM[0] if i % 2 else SHIRT[1])
    # a wall clock: a quarter to six
    face = ellipse_set(70, 52, 17, 17)
    outlined(img, face, '#8a5030')
    paint(img, ellipse_set(70, 52, 13, 13), '#f4f1dc')
    for a in range(0, 360, 30):
        paint(img, {(int(70 + 11 * math.cos(math.radians(a))), int(52 + 11 * math.sin(math.radians(a))))}, '#6f5842')
    paint(img, line_set((70, 52), (70, 61)) | line_set((70, 52), (61, 52)), OUTLINE)
    # the room as the season art has it, sunset in the window and blinds half down
    room = president_room('dusk')
    img.paste(room.crop((0, 0, 480, 120)), (0, 100))
    # repaint the wall above the panelling so the two halves join without a seam
    upper = img.load()
    join = col('#e2cd9c')
    for y in range(100, 108):
        for x in range(0, 480):
            if upper[x, y] == col('#c4a874') and dither(x, y, 0.5):
                upper[x, y] = col('#c4a874') if 6 <= x and (x - 6) % 14 < 3 else join
    rect(img, 0, 98, 480, 6, '#a9683a')                     # a picture rail hides the seam
    rect(img, 0, 98, 480, 1, '#c9854c')
    paint(img, rect_set(0, 97, 480, 1) | rect_set(0, 104, 480, 1), OUTLINE)
    img.alpha_composite(president_sprite()[0], (220, 130))
    # more floor, the rug running to the front
    rect(img, 0, 220, 480, 50, '#6f4024')
    for i, y in enumerate(range(225, 270, 9)):
        rect(img, 0, y, 480, 1, '#4f2c1e')
        for x in range((i * 37) % 80, 480, 80):
            rect(img, x, y - 8, 1, 8, '#4f2c1e')
    for pts, c in ((([(140, 220), (342, 220), (390, 270), (92, 270)]), SHIRT[2]),
                   (([(150, 220), (332, 220), (374, 270), (108, 270)]), TRIM[1]),
                   (([(157, 220), (325, 220), (362, 270), (120, 270)]), SHIRT[1])):
        paint(img, polygon(pts), c)
    # the long shaft of late sun
    shaft = polygon([(22, 115), (116, 115), (300, 270), (130, 270)])
    warm = {col('#6f4024'): col('#a9683a'), col('#4f2c1e'): col('#8a5030'), col('#8a5030'): col('#a9683a'),
            col('#a9683a'): col('#c9854c'), col('#e2cd9c'): col('#f3e6c4'), col('#c4a874'): col('#e2cd9c')}
    px = img.load()
    for x, y in shaft:
        if y > 168 and 0 <= x < 480 and y < 270 and px[x, y] in warm and dither(x, y, 0.55):
            px[x, y] = warm[px[x, y]]
    for i in range(70):
        x, y = rng.randrange(60, 230), rng.randrange(150, 250)
        if (x, y) in shaft:
            paint(img, {(x, y)}, '#fbf4d8')
    return img


# ---------------------------------------------------------------- the gate
def gate(day=False):
    """The club's gate at nightfall (day: for the market), one lamp, the pavement the coach walks along."""
    img = canvas(480, 270)
    bands = ((0, '#1b3644'), (34, '#324b59'), (58, '#556b80'), (80, '#8c3f2c'), (98, '#b85a36'), (114, '#d8794a'),
             (130, '#f7c62f'))
    if day:
        bands = ((0, '#5fb0e4'), (40, '#7cc6ea'), (80, '#9ad3ee'), (114, '#b9e3f3'), (130, '#dcf1f4'))
    for i, (y, c) in enumerate(bands):
        rect(img, 0, y, 480, 150 - y, c)
        if i:
            dots(img, rect_set(0, y - 5, 480, 5), c, 0.45)
    rng = random.Random(21)
    for _ in range(45):
        star = {(rng.randrange(480), rng.randrange(46))}, rng.choice(['#fbf4d8', '#b9e3f3'])
        if not day:
            paint(img, *star)
    for x in range(480):                                     # two ridges of hills and roofs
        far = int(112 + 10 * math.sin(x / 47) + 6 * math.sin(x / 19))
        near = int(134 + 7 * math.sin(x / 31 + 2) + 4 * math.sin(x / 13))
        rect(img, x, far, 1, 160 - far, '#6a9f7e' if day else '#4a4855')
        rect(img, x, near, 1, 160 - near, '#53a446' if day else '#262134')
    for x, y in ((304, 128), (330, 134), (414, 126), (447, 136), (268, 138)):
        rect(img, x, y, 12, 10, '#34313f')
        paint(img, polygon([(x - 2, y), (x + 6, y - 7), (x + 14, y)]), '#34313f')
        rect(img, x + 4, y + 3, 3, 3, '#f7c62f')
    # the club wall, left and far right
    for x0, w in ((0, 60), (244, 236)):
        rect(img, x0, 146, w, 66, '#c4a874')
        rect(img, x0, 146, w, 6, '#9c805a')
        rect(img, x0, 145, w, 1, OUTLINE)
        rect(img, x0, 182, w, 12, SHIRT[2])
        rect(img, x0, 184, w, 3, TRIM[1])
        for x in range(x0 + 6, x0 + w, 28):
            rect(img, x, 152, 1, 30, '#9c805a')
        rect(img, x0, 208, w, 4, '#6f5842')
    # the stadium lights beyond the gate, and the dim ground inside
    for x in (92, 190):
        rect(img, x + 9, 86, 3, 60, '#34313f')
        outlined(img, rect_set(x, 76, 22, 10), '#34313f')
        for i in range(3):
            rect(img, x + 2 + i * 7, 79, 4, 4, '#f4f1dc')
    rect(img, 76, 146, 152, 66, '#34313f')
    rect(img, 76, 170, 152, 42, '#2f5d35')
    dots(img, rect_set(76, 170, 152, 8), '#34313f', 0.5)
    rect(img, 120, 152, 64, 2, '#eef4f6')                    # a goal far inside
    rect(img, 120, 152, 2, 22, '#eef4f6')
    rect(img, 182, 152, 2, 22, '#eef4f6')
    for x in range(124, 182, 6):
        paint(img, line_set((x, 154), (x, 172)), '#7f9aac')
    # pillars and the two leaves of the gate, swung open
    for x in (58, 226):
        pillar = rect_set(x, 114, 20, 98)
        outlined(img, pillar, '#9c805a')
        rect(img, x + 2, 116, 5, 96, '#c4a874')
        outlined(img, rect_set(x - 3, 108, 26, 8), '#c4a874')
        outlined(img, ellipse_set(x + 10, 103, 6, 6), '#d57f24')
        shield = polygon([(x + 3, 128), (x + 17, 128), (x + 17, 140), (x + 10, 148), (x + 3, 140)])
        outlined(img, shield, SHIRT[1])
        paint(img, shield & rect_set(x, 133, 20, 4), TRIM[0])
    arch = {(x, y) for x, y in ellipse_set(152, 122, 76, 34) - ellipse_set(152, 124, 72, 29) if y < 112}
    outlined(img, arch, '#34313f')
    for x in range(86, 226, 14):
        top = int(122 - 30 * math.sqrt(max(0, 1 - ((x - 152) / 72) ** 2)))
        paint(img, line_set((x, top), (x, 112)), '#34313f')
    for s, x0 in ((1, 78), (-1, 225)):                       # open leaves seen at an angle
        for i in range(6):
            x = x0 + s * i * 5
            top, bottom = 122 + i * 3, 212 + i * 4
            outlined(img, rect_set(x - (1 if s < 0 else 0), top, 2, bottom - top), '#4a4855')
            paint(img, {(x, top - 2), (x + (1 if s > 0 else -1), top - 2), (x, top - 3)}, '#85828e')
        for a, b in (((x0, 132), (x0 + s * 26, 147)), ((x0, 200), (x0 + s * 26, 222))):
            outlined(img, capsule(a, b, 1.4), '#4a4855')
    # pavement, kerb and street
    rect(img, 0, 212, 480, 40, '#85828e')
    rect(img, 0, 212, 480, 2, '#a6a3a8')
    for x in range(0, 480, 30):
        paint(img, line_set((x + 12, 214), (x, 251)), '#65626f')
    rect(img, 0, 232, 480, 1, '#65626f')
    rect(img, 0, 252, 480, 4, '#c9c5bd')
    rect(img, 0, 256, 480, 14, '#34313f')
    rect(img, 0, 256, 480, 2, OUTLINE)
    for x in range(20, 480, 56):
        rect(img, x, 264, 24, 2, '#d57f24')
    for _ in range(260):
        paint(img, {(rng.randrange(480), rng.randrange(215, 250))}, rng.choice(['#a6a3a8', '#65626f']))
    if day:
        post_and_head(img, '#c9c5bd')
        return img
    # the dusk settles on everything but the lamp's pool
    dots(img, rect_set(0, 214, 480, 40) - ellipse_set(356, 238, 92, 24), '#4a4855', 0.35)
    # the light cone and the pool
    cone = polygon([(346, 66), (366, 66), (446, 232), (266, 232)])
    px = img.load()
    warm = {col('#c4a874'): col('#e2cd9c'), col('#9c805a'): col('#c4a874'), col('#262134'): col('#4a3a34'),
            col('#4a4855'): col('#6f5842'), col('#34313f'): col('#4a3a34'), col('#6f5842'): col('#9c805a')}
    for x, y in cone:
        if 0 <= x < 480 and 0 <= y < 212 and dither(x, y, 0.35):
            px[x, y] = warm.get(px[x, y], col('#d57f24') if dither(x // 2, y // 2, 0.2) else px[x, y])
    pool = ellipse_set(356, 238, 84, 19)
    for x, y in pool:
        if 0 <= x < 480 and 214 <= y < 252:
            inner = ((x - 356) / 84) ** 2 + ((y - 238) / 19) ** 2
            if dither(x, y, 0.85 - inner * 0.55):
                paint(img, {(x, y)}, '#c4a874' if inner > 0.35 else '#e2cd9c')
    post_and_head(img, '#fbf4d8')
    return img


def post_and_head(img, bulb):
    # the lamp post
    post = rect_set(390, 52, 4, 172) | rect_set(352, 52, 40, 4)
    outlined(img, post, '#34313f')
    rect(img, 390, 54, 1, 168, '#65626f')
    outlined(img, rect_set(386, 220, 12, 6), '#34313f')
    head = polygon([(345, 56), (367, 56), (372, 66), (340, 66)])
    outlined(img, head, '#34313f')
    rect(img, 346, 66, 20, 3, bulb)


def lamp_glow():
    """The lamp flickers and two moths go round it. Pivot at the bulb."""
    frames = []
    for k in range(4):
        img = canvas(64, 48)
        halo = ellipse_set(32, 10, 20 + (k % 2) * 3, 9 + (k % 2)) - rect_set(0, 0, 64, 8)
        dots(img, halo - ellipse_set(32, 10, 10, 4), '#f7c62f', 0.18 if k % 2 else 0.25)
        dots(img, ellipse_set(32, 10, 10, 4) - rect_set(0, 0, 64, 8), '#fbf4d8', 0.6)
        for i, (r, speed) in enumerate(((14, 1), (9, -1))):
            a = speed * k * math.tau / 4 + i * 2.4
            x, y = int(32 + r * math.cos(a)), int(20 + r * 0.6 * math.sin(a))
            wing = 2 if (k + i) % 2 else 1
            paint(img, {(x, y)}, '#4a3a34')
            paint(img, {(x - 1, y - wing + 1), (x + 1, y - wing + 1), (x - 2, y - wing), (x + 2, y - wing)},
                  '#f3e6c4')
        frames.append(img)
    return frames


# ---------------------------------------------------------------- the letter
def crayon(img, points, colour, seed):
    rng = random.Random(seed)
    m = set()
    for a, b in zip(points, points[1:]):
        m |= capsule(a, b, 1.3)
    paint(img, {(x, y) for x, y in m if 0 <= x < img.width and 0 <= y < img.height and rng.random() < 0.9}, colour)


def letter():
    """A page torn from a school notebook, ruled, with Bia's drawings round the text."""
    img = canvas(240, 216)
    page = polygon([(4, 6), (236, 3), (237, 211), (5, 213)])
    paint(img, polygon([(8, 10), (239, 8), (239, 215), (9, 215)]), '#9c805a')
    outlined(img, page, '#ffffff')
    for y in range(38, 204, 14):
        rect(img, 8, y, 226, 1, '#b9e3f3')
    rect(img, 18, 6, 1, 205, '#ff7a66')
    for y in range(14, 208, 16):                             # the torn edge of the spiral
        paint(img, ellipse_set(5.5, y, 3, 2.5), '#9c805a')
        paint(img, rect_set(4, y + 5, 2, 3), '#ffffff')
    # the folds it was in
    for y in (73, 143):
        rect(img, 6, y, 229, 1, '#c9c5bd')
        dots(img, rect_set(6, y + 1, 229, 3), '#eef4f6', 0.6)
    # drawings: sun, tortoise, ball, heart, two little figures holding hands
    for a in range(0, 360, 45):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        crayon(img, [(214 + 10 * c, 18 + 10 * s), (214 + 15 * c, 18 + 15 * s)], '#d57f24', a)
    for rr, colour in ((7, '#f7c62f'), (4, '#ffd21f')):
        paint(img, ellipse_set(214, 18, rr, rr), colour)
    crayon(img, [(30, 196), (34, 188), (44, 184), (54, 188), (58, 196), (30, 196)], '#8a5030', 1)
    crayon(img, [(38, 187), (40, 195)], '#a9683a', 2)
    crayon(img, [(48, 186), (47, 195)], '#a9683a', 3)
    crayon(img, [(58, 193), (66, 188), (69, 192), (64, 196), (58, 196)], '#58771e', 4)
    for x in (34, 52):
        crayon(img, [(x, 198), (x, 202)], '#58771e', x)
    paint(img, rect_set(65, 190, 2, 2), OUTLINE)
    crayon(img, [(44, 181), (38, 176), (38, 180), (44, 181), (50, 176), (50, 180), (44, 181)], SHIRT[1], 5)
    heart = [(92, 203), (84, 195), (84, 190), (88, 188), (92, 192), (96, 188), (100, 190), (100, 195), (92, 203)]
    crayon(img, heart, '#dd3333', 6)
    crayon(img, [(88, 193), (96, 193)], '#dd3333', 7)
    crayon(img, [(90, 197), (94, 197)], '#dd3333', 8)
    for x, tall, colour in ((200, 1.0, SHIRT[1]), (220, 0.72, '#dd3333')):
        head_y = 196 - 26 * tall
        ring = ellipse_set(x, head_y, 5 * tall + 1, 5 * tall + 1) - ellipse_set(x, head_y, 5 * tall - 1, 5 * tall - 1)
        paint(img, ring, '#4a3a34')
        crayon(img, [(x, head_y + 7), (x, 196 - 9 * tall)], colour, x)
        crayon(img, [(x - 5, 200), (x, 196 - 9 * tall), (x + 5, 200)], '#1a5189', x + 1)
    crayon(img, [(192, 183), (200, 180), (210, 187), (220, 187), (227, 190)], '#4a3a34', 9)
    ball = ellipse_set(180, 198, 6, 6)
    outlined(img, ball, '#eef4f6')
    paint(img, ellipse_set(180, 198, 2, 2), OUTLINE)
    return img


def letter_folded():
    img = canvas(64, 48)
    paint(img, rect_set(5, 12, 58, 34) - rect_set(5, 12, 2, 2), '#6f5842')
    page = rect_set(2, 8, 58, 36)
    outlined(img, page, '#ffffff')
    flap = polygon([(2, 8), (60, 8), (31, 28)])
    outlined(img, flap & page, '#eef4f6')
    for y in (34, 39):
        rect(img, 8, y, 20, 1, '#b9e3f3')
    heart = polygon([(31, 33), (24, 26), (24, 22), (27, 20), (31, 23), (35, 20), (38, 22), (38, 26)])
    outlined(img, heart, '#dd3333')
    paint(img, rect_set(26, 22, 2, 2), '#ff7a66')
    return img


PAINT = {'farewell/office': office, 'farewell/gate': gate, 'farewell/letter': letter,
         'farewell/letter-folded': letter_folded, 'farewell/lamp-glow': lamp_glow,
         'farewell/coach-walk': lambda: [walker(i / 8) for i in range(8)], 'farewell/tortoise-walk': tortoise_walk}
for _n in range(1, 9):
    PAINT[f'farewell/coach-walk-coach-{_n}'] = lambda n=_n: [walker(i / 8, coach=n) for i in range(8)]
