"""The trophy room: background, frames and plates, twelve trophies (won and not yet), twenty medals."""
import math
import random

from draw import SHIRT, TRIM, dither
from season import trophies as season

from .common import OUTLINE, canvas, col, edge, ellipse_set, line_set, paint, rect_set, stamp_map
from .fig import capsule, polygon
from . import manifest

GOLD, SILVER, BRONZE, WOOD = season.GOLD, season.SILVER, season.BRONZE, season.WOOD
IRON = ('#eef4f6', '#c9c5bd', '#a6a3a8', '#85828e', '#4a4855')


def rect(img, x, y, w, h, c):
    paint(img, rect_set(x, y, w, h), c)


def dots(img, mask, c, level):
    paint(img, {(x, y) for x, y in mask if dither(x, y, level) and 0 <= x < img.width and 0 <= y < img.height}, c)


def outlined(img, mask, colour):
    paint(img, edge(mask), OUTLINE)
    paint(img, mask, colour)


def polished(img, mask, metal):
    """A flat metal shape: lit rim top left, shade bottom right."""
    hl, light, mid, shade_, deep = metal
    outlined(img, mask, mid)
    paint(img, {(x, y) for x, y in mask if (x - 2, y - 1) not in mask}, light)
    paint(img, {(x, y) for x, y in mask if (x - 1, y - 1) not in mask}, hl)
    paint(img, {(x, y) for x, y in mask if (x + 2, y + 2) not in mask}, shade_)
    paint(img, {(x, y) for x, y in mask if (x + 1, y + 1) not in mask}, deep)


# ---------------------------------------------------------------- trophies
def turned(img, rows, metal, cx=24):
    mask = set()
    for y, h in rows:
        mask |= rect_set(cx - h, y, h * 2, 1)
    paint(img, edge(mask) & rect_set(0, 0, 48, 64), OUTLINE)
    hl, light, mid, shade_, deep = metal
    for y, h in rows:
        for x in range(cx - h, cx + h):
            t = (x - (cx - h) + 0.5) / (2 * h)
            c = (mid if t < .12 else light if t < .24 else hl if t < .32 else light if t < .42 else
                 mid if t < .64 else shade_ if t < .76 else deep if t < .88 else shade_)
            img.putpixel((x, y), col(c))
    return mask


def plinth(img, metal, top=55, half=14):
    """The wooden block with its brass plate that every trophy stands on; its foot is row 63."""
    turned(img, [(y, half - 2) for y in range(top, top + 3)], WOOD)
    turned(img, [(y, half) for y in range(top + 3, 63)], WOOD)
    turned(img, [(63, half + 1)], WOOD)
    m = rect_set(18, top + 4, 12, 3)
    paint(img, edge(m), OUTLINE)
    paint(img, m, metal[1])
    paint(img, rect_set(20, top + 5, 8, 1), metal[4])


def on_plinth(cup, metal):
    """A season cup (48x48, approved) lifted onto a block."""
    img = canvas(48, 64)
    img.alpha_composite(cup.crop((0, 0, 48, 47)), (0, 9))
    plinth(img, metal)
    return img


def serie_d():
    img = canvas(48, 64)
    season_handles = (((10, 33), (7, 34), (7, 37), (11, 40)),)
    for pts in season_handles:
        for s in (pts, tuple((47 - x, y) for x, y in pts)):
            m = set()
            for a, b in zip(s, s[1:]):
                m |= capsule((a[0] + .5, a[1] + .5), (b[0] + .5, b[1] + .5), 1.3)
            polished(img, m, IRON)
    turned(img, [(31, 14), (32, 14)], IRON)
    turned(img, [(y, h) for y, h in zip(range(33, 44), (13, 13, 13, 12, 12, 11, 10, 9, 7, 5, 3))], IRON)
    turned(img, [(44, 2), (45, 2), (46, 2), (47, 2), (48, 3), (49, 3), (50, 4), (51, 6), (52, 8), (53, 8),
                 (54, 9)], IRON)
    for x in (16, 23, 30):
        paint(img, {(x, 35), (x + 1, 36), (x - 1, 36), (x, 37)}, IRON[4])
    plinth(img, IRON)
    return img


def copa():
    """National cup: a tall amphora with a lid and long handles."""
    img = canvas(48, 64)
    for s in (1, -1):
        pts = [(24 + s * 6, 17), (24 + s * 13, 14), (24 + s * 16, 21), (24 + s * 13, 30), (24 + s * 8, 35)]
        m = set()
        for a, b in zip(pts, pts[1:]):
            m |= capsule(a, b, 1.6)
        polished(img, m, GOLD)
    turned(img, [(13, 8), (14, 8), (15, 6), (16, 5), (17, 5), (18, 6), (19, 7), (20, 8), (21, 9), (22, 10), (23, 10),
                 (24, 11), (25, 11), (26, 11), (27, 11), (28, 10), (29, 10), (30, 9), (31, 9), (32, 8), (33, 7),
                 (34, 6), (35, 5), (36, 4), (37, 3), (38, 3), (39, 3), (40, 4), (41, 3), (42, 3), (43, 3), (44, 3),
                 (45, 3), (46, 4), (47, 4), (48, 5), (49, 6), (50, 8), (51, 9), (52, 10), (53, 10), (54, 11)], GOLD)
    turned(img, [(9, 3), (10, 5), (11, 6), (12, 9)], GOLD)
    turned(img, [(5, 2), (6, 3), (7, 2), (8, 1)], GOLD)
    for y in (22, 30):
        paint(img, rect_set(14, y, 20, 1) & {(x, j) for x, j in rect_set(0, y, 48, 1) if img.getpixel((x, j))[3]},
              GOLD[4])
    for x in (17, 21, 25, 29):
        paint(img, {(x, 26), (x + 1, 25), (x + 2, 26), (x + 1, 27)}, GOLD[4])
    plinth(img, GOLD)
    return img


def estadual():
    """State championship: a gold shield with a ball, crowned by a star."""
    img = canvas(48, 64)
    turned(img, [(44, 3), (45, 3), (46, 3), (47, 3), (48, 4), (49, 4), (50, 6), (51, 8), (52, 10), (53, 10),
                 (54, 11)], GOLD)
    shield = polygon([(8, 14), (16, 11), (24, 14), (32, 11), (40, 14), (39, 30), (33, 39), (24, 45), (15, 39),
                      (9, 30)])
    polished(img, shield, GOLD)
    inner = polygon([(13, 18), (24, 20), (35, 18), (34, 29), (30, 35), (24, 39), (18, 35), (14, 29)])
    outlined(img, inner, SHIRT[1] if False else '#1a5189')
    paint(img, {(x, y) for x, y in inner if (x - 2, y - 2) not in inner}, '#5fb0e4')
    ball = ellipse_set(24, 27.5, 7, 7)
    outlined(img, ball, '#f4f1dc')
    for q in ((24, 27), (19, 24), (29, 24), (20, 32), (28, 32)):
        paint(img, ellipse_set(q[0], q[1] + .5, 2.2, 2.2) & ball, '#34313f')
    season.star(img, 24, 7, GOLD)
    plinth(img, GOLD)
    return img


def supercopa():
    """Super cup: a silver salver standing on two little feet, gold rosette in the middle."""
    img = canvas(48, 64)
    turned(img, [(50, 7), (51, 8), (52, 9), (53, 11), (54, 12)], SILVER)
    disc = ellipse_set(24, 30, 21, 21)
    polished(img, disc, SILVER)
    ring = ellipse_set(24, 30, 16, 16)
    paint(img, edge(ring) & disc, SILVER[4])
    paint(img, ellipse_set(24, 30, 15, 15) - ellipse_set(24, 30, 13.5, 13.5), SILVER[0])
    for a in range(0, 360, 30):
        x, y = 24 + 18.5 * math.cos(math.radians(a)), 30 + 18.5 * math.sin(math.radians(a))
        paint(img, ellipse_set(x, y, 1.2, 1.2), SILVER[4])
    rose = ellipse_set(24, 30, 9, 9)
    polished(img, rose, GOLD)
    season.star(img, 24, 30, GOLD)
    plinth(img, GOLD)
    return img


def continental():
    """A footballer in gold about to strike, on a silver column."""
    img = canvas(48, 64)
    turned(img, [(33, 9), (34, 9)], SILVER)
    turned(img, [(y, 5) for y in range(35, 49)], SILVER)
    turned(img, [(49, 7), (50, 7), (51, 9), (52, 10), (53, 10), (54, 11)], SILVER)
    for x in (21, 24, 27):
        paint(img, rect_set(x, 36, 1, 12), SILVER[4])
    limbs = (((24, 22), (20, 27)), ((20, 27), (20, 32)),      # standing leg
             ((25, 22), (31, 25)), ((31, 25), (35, 22)),      # kicking leg
             ((23, 14), (24, 22)),                             # trunk
             ((23, 15), (16, 18)), ((16, 18), (13, 14)),       # arms
             ((23, 15), (30, 16)), ((30, 16), (33, 11)))
    m = set()
    for i, (a, b) in enumerate(limbs):
        m |= capsule(a, b, 2.9 if i == 4 else 1.8)
    m |= capsule((19, 32.5), (23, 32.5), 1.4) | capsule((35, 22), (37, 20), 1.6)
    m |= ellipse_set(23.5, 8.5, 4, 4)
    polished(img, m, GOLD)
    ball = ellipse_set(40, 27, 4, 4)
    polished(img, ball, GOLD)
    plinth(img, SILVER)
    return img


def mundial():
    """World cup of clubs: a blue and gold globe inside a tilted ring, a star above."""
    img = canvas(48, 64)
    turned(img, [(36, 5), (37, 4), (38, 3), (39, 3), (40, 3), (41, 3), (42, 3), (43, 3), (44, 4), (45, 3), (46, 3),
                 (47, 4), (48, 5), (49, 6), (50, 7), (51, 9), (52, 10), (53, 11), (54, 12)], GOLD)
    globe = ellipse_set(24, 23, 13, 13)
    outlined(img, globe, '#1a5189')
    paint(img, ellipse_set(20, 19, 8, 8) & globe, '#5fb0e4')
    for land in (polygon([(16, 14), (23, 12), (25, 17), (21, 20), (23, 24), (19, 29), (17, 23), (13, 20)]),
                 polygon([(28, 16), (34, 18), (36, 24), (32, 24), (33, 30), (28, 29), (27, 23), (29, 21)])):
        paint(img, land & globe, '#ffd21f')
        paint(img, {(x, y) for x, y in land & globe if (x + 1, y + 1) not in land}, '#d57f24')
    paint(img, ellipse_set(19, 17, 2, 2), '#ffffff')
    ring = ellipse_set(24, 24, 20, 8) - ellipse_set(24, 23, 17, 5.5)
    ring = {q for q in ring if q[1] >= 23 or q not in globe}
    polished(img, ring, GOLD)
    season.star(img, 24, 6, GOLD)
    plinth(img, GOLD)
    return img


def coach_month():
    """A silver whistle on a small stand."""
    img = canvas(48, 64)
    turned(img, [(45, 2), (46, 2), (47, 2), (48, 2), (49, 3), (50, 3), (51, 5), (52, 7), (53, 8), (54, 9)], SILVER)
    m = ellipse_set(20, 36, 10, 10) | polygon([(20, 26), (40, 26), (40, 35), (27, 35)])
    polished(img, m, SILVER)
    paint(img, ellipse_set(20, 36, 4.5, 4.5), SILVER[4])
    paint(img, ellipse_set(21, 37, 3, 3), '#34313f')
    paint(img, rect_set(31, 26, 1, 9), SILVER[4])
    loop = ellipse_set(13, 23, 5, 5) - ellipse_set(13, 23, 2.6, 2.6)
    polished(img, loop, SILVER)
    plinth(img, SILVER, 55, 11)
    return img


def laurel(img, cx, cy, r, metal):
    for side in (1, -1):
        for i in range(7):
            a = math.radians(100 + i * 21)
            x, y = cx + side * r * math.cos(a), cy + r * math.sin(a)
            tip = (x + side * 3.5 * math.cos(a + 1.1), y + 3.5 * math.sin(a + 1.1))
            polished(img, capsule((x, y), tip, 2.1, 0.8), metal)


def coach_year():
    """A golden clipboard with a move drawn on it, between laurels."""
    img = canvas(48, 64)
    turned(img, [(45, 3), (46, 3), (47, 3), (48, 3), (49, 4), (50, 5), (51, 7), (52, 9), (53, 10), (54, 11)], GOLD)
    laurel(img, 24, 27, 19, GOLD)
    board = rect_set(12, 9, 24, 37) - {(12, 9), (35, 9), (12, 45), (35, 45)}
    polished(img, board, GOLD)
    sheet = rect_set(15, 15, 18, 27)
    outlined(img, sheet, '#f4f1dc')
    clip = rect_set(19, 6, 10, 6)
    polished(img, clip, SILVER)
    paint(img, line_set((17, 38), (20, 34), (26, 31), (28, 24), (28, 20)), '#dd3333')
    paint(img, line_set((26, 22), (28, 19), (30, 22)), '#dd3333')
    for x, y in ((19, 20), (22, 28)):
        paint(img, line_set((x - 2, y - 2), (x + 2, y + 2)) | line_set((x - 2, y + 2), (x + 2, y - 2)), '#1a5189')
    paint(img, ellipse_set(29, 37, 2.6, 2.6) - ellipse_set(29, 37, 1.2, 1.2), '#075a49')
    plinth(img, GOLD)
    return img


def unbeaten():
    """The unbroken ring: a ball inside a full laurel, on a gold stem."""
    img = canvas(48, 64)
    turned(img, [(44, 2), (45, 2), (46, 2), (47, 2), (48, 2), (49, 3), (50, 4), (51, 6), (52, 8), (53, 9),
                 (54, 10)], GOLD)
    ring = ellipse_set(24, 25, 20, 20) - ellipse_set(24, 25, 16, 16)
    polished(img, ring, GOLD)
    laurel(img, 24, 25, 18, GOLD)
    ball = ellipse_set(24, 25, 11.5, 11.5)
    polished(img, ball, SILVER)
    for x, y, r in ((24, 25, 3.6), (16, 20, 2.4), (32, 20, 2.4), (19, 33, 2.4), (29, 33, 2.4)):
        paint(img, ellipse_set(x, y, r, r) & ball, '#34313f')
    for a, b in (((24, 21), (24, 15)), ((21, 24), (17, 21)), ((27, 24), (31, 21)), ((22, 28), (20, 32)),
                 ((26, 28), (28, 32))):
        paint(img, line_set(a, b) & ball, SILVER[4])
    season.star(img, 24, 47, GOLD)
    plinth(img, GOLD)
    return img


MAKERS = {'serie-a': lambda: on_plinth(season.serie_a(), GOLD), 'serie-b': lambda: on_plinth(season.serie_b(), SILVER),
          'serie-c': lambda: on_plinth(season.serie_c(), BRONZE), 'serie-d': serie_d, 'copa-nacional': copa,
          'estadual': estadual, 'supercopa': supercopa, 'continental': continental, 'mundial': mundial,
          'coach-month': coach_month, 'coach-year': coach_year, 'unbeaten': unbeaten}


def locked(img):
    """Not yet: the same outline as a dark shape with a faint light on its edge."""
    mask = {(x, y) for y in range(img.height) for x in range(img.width) if img.getpixel((x, y))[3]}
    out = canvas(*img.size)
    paint(out, mask, '#324b59')
    dots(out, {(x, y) for x, y in mask if y > 44}, '#1b3644', 0.5)
    paint(out, {(x, y) for x, y in mask if (x - 1, y) not in mask or (x, y - 1) not in mask}, '#556b80')
    paint(out, {(x, y) for x, y in mask if (x + 1, y) not in mask or (x, y + 1) not in mask}, '#0c1f29')
    return out


def shine():
    """Draw over any trophy: a slanted glint passes, then two sparkles."""
    frames = []
    for k in range(8):
        img = canvas(48, 64)
        if k < 5:
            start = 10 + k * 12
            for y in range(8, 52):
                x = start + (52 - y) // 2 - 10
                for d in range(3):
                    if 12 <= x + d < 36 and dither(x + d, y, 0.5 if d != 1 else 0.9):
                        paint(img, {(x + d, y)}, '#ffffff')
        for frame, cx, cy, size in ((3, 38, 12, 1), (4, 38, 12, 4), (5, 38, 12, 2), (6, 38, 12, 1),
                                    (5, 9, 36, 1), (6, 9, 36, 3), (7, 9, 36, 2), (0, 30, 6, 2), (1, 30, 6, 1)):
            if k == frame:
                arms = {(cx + s * i, cy) for i in range(size + 1) for s in (-1, 1)}
                arms |= {(cx, cy + s * i) for i in range(size + 1) for s in (-1, 1)}
                paint(img, edge(arms), '#f7c62f')
                paint(img, arms, '#ffffff')
        frames.append(img)
    return frames


# ---------------------------------------------------------------- medals
ICONS = {
    'first-win': ['...##....', '..###....', '.####....', '...##....', '...##....', '...##....', '...##....',
                  '.######..', '.........'],
    'five-wins': ['.######..', '.##......', '.##......', '.#####...', '.....##..', '......##.', '.##...##.',
                  '..#####..', '.........'],
    'derby-win': ['##.....##', '####.####', '######.##', '##.#.#.##', '...###...', '...###...', '..##.##..',
                  '.##...##.', '##.....##'],
    'comeback': ['..####...', '.##..##..', '##....##.', '##....##.', '##..######', '##...####.', '.##...##..',
                 '..####....', '..........'],
    'clean-sheets': ['..#.#.#..', '..#.#.#..', '..#.#.#.#', '..#.#.#.#', '#.#######', '########.', '.######..',
                     '..#####..', '..#####..'],
    'promotion': ['....#....', '...###...', '..#####..', '.#######.', '#########', '...###...', '...###...',
                  '...###...', '...###...'],
    'champion': ['.........', '#...#...#', '##..#..##', '###.#.###', '#########', '#########', '.........',
                 '#########', '.........'],
    'survived-ultimatum': ['#########', '.#.....#.', '.#.###.#.', '..#.#.#..', '...###...', '..#.#.#..',
                           '.#..#..#.', '.#.###.#.', '#########'],
    'hundred-matches': ['...........', '.#..###.###', '##..#.#.#.#', '.#..#.#.#.#', '.#..#.#.#.#',
                        '.#..#.#.#.#', '###.###.###', '...........', '...........'],
    'fed-ventania': ['......###', '...######', '..###.###', '.###.####', '.##.#####', '.#.######', '.#.#####.',
                     '#.#####..', '#........'],
    'own-half-goal': ['..####...', '.#....#..', '#......#.', '#......#.', '#.....###', '#....#####', '.....#####',
                      '......###.', '..........'],
    'thrashing': ['#...#...#', '.#..#..#.', '..#.#.#..', '...###...', '#########', '...###...', '..#.#.#..',
                  '.#..#..#.', '#...#...#'],
    'hat-trick': ['...###...', '..#####..', '..##.##..', '...###...', '.........', '.##...##.', '####.####',
                  '##.#.##.#', '.##...##.'],
    'shootout-win': ['..#####..', '.#.....#.', '#..###..#', '#.#...#.#', '#.#.#.#.#', '#.#...#.#', '#..###..#',
                     '.#.....#.', '..#####..'],
    'youth-debut': ['##.......', '####.....', '.####..##', '..####.###', '....#####.', '....##....', '....##....',
                    '..######..', '..........'],
    'giant-killer': ['##.....##', '##.....##', '.##...##.', '..#####..', '...###...', '...###...', '...###...',
                     '...###...', '...###...'],
    'great-escape': ['..####...', '.##..##..', '.##..##..', '.....##..', '#########', '####.####', '###...###',
                     '####.####', '#########'],
    'full-house': ['...###...', '...###...', '##..#..##', '##.###.##', '...###...', '###.#.###', '###...###',
                   '.#.....#.', '.........'],
    'unbeaten-run': ['#########', '#########', '#######.#', '######..#', '#.###..##', '#..#..###', '.#...###.',
                     '..#.###..', '...###...'],
    'top-scorer': ['.###.....', '.###.....', '.###.....', '.####....', '.######..', '#########', '#########',
                   '#.#.#.#.#', '.........'],
}
DISCS = {'g': GOLD, 's': SILVER, 'b': BRONZE,
         'blue': ('#b9e3f3', '#5fb0e4', '#1a5189', '#1b3644', '#0c1f29'),
         'green': ('#86e3bd', '#53a446', '#075a49', '#2f5d35', '#0c1f29'),
         'red': ('#ff7a66', '#dd3333', '#9c1f2c', '#8e0f24', '#4a3a34')}
LOOK = {'first-win': ('b', 'red'), 'five-wins': ('s', 'red'), 'derby-win': ('red', 'g'), 'comeback': ('blue', 'g'),
        'clean-sheets': ('green', 's'), 'promotion': ('g', 'green'), 'champion': ('g', 'blue'),
        'survived-ultimatum': ('s', 'b'), 'hundred-matches': ('g', 'red'), 'fed-ventania': ('green', 'g'),
        'own-half-goal': ('blue', 's'), 'thrashing': ('red', 'blue'), 'hat-trick': ('s', 'blue'),
        'shootout-win': ('b', 'blue'), 'youth-debut': ('green', 'b'), 'giant-killer': ('b', 'green'),
        'great-escape': ('blue', 'red'), 'full-house': ('red', 's'), 'unbeaten-run': ('s', 'green'),
        'top-scorer': ('g', 'b')}


def medal(name):
    """A ribbon above a round medal with its sign embossed."""
    disc_metal, ribbon = LOOK[name]
    img = canvas(24, 24)
    r = DISCS[ribbon]
    for s, colour in ((-1, r[1]), (1, r[2])):
        band = polygon([(12 + s * 8, 0), (12 + s * 2, 0), (12 + s * 0, 7), (12 + s * 5, 8)])
        outlined(img, band, colour)
        paint(img, polygon([(12 + s * 5.5, 0), (12 + s * 4, 0), (12 + s * 2, 7), (12 + s * 3.5, 7)]) & band, r[0])
    metal = DISCS[disc_metal]
    disc = ellipse_set(12, 14, 9.6, 9.6)
    polished(img, disc, metal)
    icon = ICONS[name]
    w = max(len(row) for row in icon)
    x0, y0 = 12 - (w + 1) // 2, 10
    ink = metal[4] if disc_metal in ('g', 's', 'b') else '#ffffff'
    mark = {(x0 + i, y0 + j) for j, row in enumerate(icon) for i, ch in enumerate(row) if ch == '#'} & disc
    if disc_metal in ('g', 's', 'b'):
        paint(img, {(x + 1, y + 1) for x, y in mark} & disc, metal[0])
    else:
        paint(img, {(x + 1, y + 1) for x, y in mark} & disc, metal[4])
    paint(img, mark, ink)
    return img


def medal_locked():
    img = locked(medal('first-win'))
    paint(img, ellipse_set(12, 14, 6.5, 6.5), '#1b3644')
    stamp_map(img, ['.###.', '#...#', '...#.', '..#..', '.....', '..#..'], 10, 11, {'#': '#7f9aac'})
    return img


# ---------------------------------------------------------------- frames, plates, pedestal
def frame():
    img = canvas(24, 24)
    outlined(img, rect_set(1, 1, 22, 22), '#d57f24')
    rect(img, 2, 2, 20, 1, '#ffd21f')
    rect(img, 2, 2, 1, 20, '#ffd21f')
    rect(img, 2, 21, 20, 1, '#7f4100')
    rect(img, 21, 2, 1, 20, '#7f4100')
    outlined(img, rect_set(4, 4, 16, 16), '#8a5030')
    rect(img, 6, 6, 12, 12, '#17121f')
    for y in range(7, 17):
        for x in range(7, 17):
            img.putpixel((x, y), (0, 0, 0, 0))
    for x, y in ((3, 3), (20, 3), (3, 20), (20, 20)):
        img.putpixel((x, y), col('#fbf4d8'))
    return img


def plate():
    img = canvas(20, 14)
    body = rect_set(1, 1, 18, 12) - {(1, 1), (18, 1), (1, 12), (18, 12)}
    outlined(img, body, '#f7c62f')
    rect(img, 2, 1, 16, 1, '#fbf4d8')
    rect(img, 2, 12, 16, 1, '#7f4100')
    rect(img, 2, 11, 16, 1, '#d57f24')
    for x in (3, 16):                          # two screws, inside the corners of the slice
        img.putpixel((x, 4), col('#7f4100'))
        img.putpixel((x, 3), col('#fbf4d8'))
    return img


def ribbon():
    """A banner with forked ends; only its middle stretches sideways."""
    img = canvas(40, 18)
    for s, x in ((1, 0), (-1, 39)):
        tail = polygon([(x + s * 1, 5), (x + s * 14, 5), (x + s * 14, 17), (x + s * 1, 17), (x + s * 7, 11)])
        outlined(img, tail, '#7a3e00')
    fold_l = polygon([(8, 14), (14, 14), (14, 17)])
    fold_r = polygon([(32, 14), (26, 14), (26, 17)])
    outlined(img, fold_l, '#4a3a34')
    outlined(img, fold_r, '#4a3a34')
    band = rect_set(8, 1, 24, 13)
    outlined(img, band, '#b85e00')
    rect(img, 8, 2, 24, 1, '#d57f24')
    rect(img, 8, 12, 24, 1, '#7a3e00')
    return img


def pedestal():
    img = canvas(64, 32)
    top = rect_set(6, 4, 52, 6)
    outlined(img, top, '#c9c5bd')
    rect(img, 6, 4, 52, 2, '#eef4f6')
    body = rect_set(12, 11, 40, 16)
    outlined(img, body, '#a6a3a8')
    rect(img, 13, 11, 6, 16, '#c9c5bd')
    rect(img, 42, 11, 10, 16, '#85828e')
    for x in (22, 30, 38):
        rect(img, x, 13, 2, 12, '#85828e')
    foot = rect_set(4, 27, 56, 4)
    outlined(img, foot, '#85828e')
    rect(img, 4, 27, 56, 1, '#c9c5bd')
    return img


# ---------------------------------------------------------------- the room
def room():
    layout = next(e for n, _, _, e in manifest.PIECES if n == 'gallery/room')['layout']
    img = canvas(480, 270, '#1b3644')
    for x in range(10, 480, 24):                              # panelled wall
        rect(img, x, 0, 2, 196, '#324b59')
    rect(img, 0, 0, 480, 10, '#0c1f29')
    dots(img, rect_set(0, 10, 480, 10), '#0c1f29', 0.5)
    rect(img, 0, 10, 480, 1, '#c3aa55')
    # the two open bookcases on the left
    case = rect_set(16, 24, 174, 176)
    outlined(img, case, '#6f4024')
    rect(img, 22, 30, 162, 164, '#4f2c1e')
    for y in (36, 114):
        dots(img, rect_set(22, y - 6, 162, 12), '#17121f', 0.5)
    for y in (106, 184):                                      # shelf boards: trophies stand on them
        rect(img, 18, y, 170, 7, '#a9683a')
        rect(img, 18, y, 170, 2, '#c9854c')
        paint(img, edge(rect_set(18, y, 170, 7)), OUTLINE)
        dots(img, rect_set(22, y + 7, 162, 7), '#17121f', 0.5)
    rect(img, 16, 24, 174, 3, '#c9854c')
    rect(img, 20, 196, 8, 8, '#4f2c1e')
    rect(img, 178, 196, 8, 8, '#4f2c1e')
    # glass cabinet
    cab = rect_set(204, 22, 120, 178)
    outlined(img, cab, '#8a5030')
    rect(img, 204, 22, 120, 4, '#c9854c')
    inner = rect_set(210, 32, 108, 160)
    outlined(img, inner, '#556b80')
    dots(img, inner, '#324b59', 0.5)
    for y in (106, 184):
        rect(img, 210, y, 108, 4, '#b8ccd6')
        rect(img, 210, y, 108, 1, '#eef4f6')
        rect(img, 210, y + 4, 108, 1, '#324b59')
    for x0 in (214, 292):                                     # reflections on the glass
        paint(img, line_set((x0, 66), (x0 + 16, 36)) | line_set((x0 + 5, 68), (x0 + 19, 42)), '#b8ccd6')
    rect(img, 210, 32, 108, 2, '#fbf4d8')                     # the cabinet light
    dots(img, rect_set(212, 34, 104, 12), '#dcf1f4', 0.18)
    rect(img, 320, 104, 2, 16, '#c3aa55')
    # picture wall: hooks and shadows where the front pages hang
    for x, y, w, h in layout['frames']:
        dots(img, rect_set(x + 3, y + 3, w, h), '#0c1f29', 0.6)
        paint(img, rect_set(x, y, w, h), '#324b59')
        paint(img, edge(rect_set(x + 2, y + 2, w - 4, h - 4)) , '#1b3644')
        paint(img, ellipse_set(x + w / 2, y - 2, 1.5, 1.5), '#c3aa55')
    # the spotlight from the ceiling over the pedestal
    px_, py_ = layout['pedestal']
    rect(img, px_ - 2, 10, 4, 6, '#65626f')
    lamp = polygon([(px_ - 10, 22), (px_ - 5, 14), (px_ + 5, 14), (px_ + 10, 22)])
    outlined(img, lamp, '#4a4855')
    rect(img, px_ - 8, 22, 16, 2, '#fbf4d8')
    # floor: dark boards, a red runner
    rect(img, 0, 200, 480, 70, '#4f2c1e')
    rect(img, 0, 200, 480, 2, OUTLINE)
    for i, y in enumerate(range(212, 270, 12)):
        rect(img, 0, y, 480, 1, '#4a3a34')
        for x in range((i * 53) % 90, 480, 90):
            rect(img, x, y - 11, 1, 11, '#4a3a34')
    carpet = polygon([(350, 216), (450, 216), (480, 270), (320, 270)])
    outlined(img, carpet, '#8e0f24')
    paint(img, polygon([(358, 220), (442, 220), (464, 270), (336, 270)]), '#9c1f2c')
    # cone and pool of light
    cone = polygon([(px_ - 8, 24), (px_ + 8, 24), (px_ + 46, 224), (px_ - 46, 224)])
    warm = {col('#1b3644'): col('#556b80'), col('#324b59'): col('#556b80'), col('#4f2c1e'): col('#8a5030'),
            col('#9c1f2c'): col('#dd3333'), col('#8e0f24'): col('#9c1f2c')}
    data = img.load()
    for x, y in cone:
        if 0 <= x < 480 and 22 < y < 270 and data[x, y] in warm and dither(x, y, 0.4):
            if not any(fx <= x < fx + fw and fy <= y < fy + fh for fx, fy, fw, fh in layout['frames']):
                data[x, y] = warm[data[x, y]]
    for x, y in ellipse_set(px_, 226, 54, 12):
        if 0 <= x < 480 and y < 270 and dither(x, y, 0.5):
            img.putpixel((x, y), col('#d57f24'))
    # the medal board
    first, last = layout['medals'][0], layout['medals'][-1]
    board = rect_set(first[0] - 8, first[1] - 6, last[0] - first[0] + 24 + 16, last[1] - first[1] + 24 + 12)
    board &= rect_set(0, 0, 480, 268)
    outlined(img, board, '#6f4024')
    felt = rect_set(first[0] - 4, first[1] - 3, last[0] - first[0] + 32, last[1] - first[1] + 30)
    felt &= rect_set(0, 0, 480, 265)
    paint(img, felt, '#283a0b')
    dots(img, felt, '#3a5011', 0.4)
    for x, y in layout['medals']:
        dots(img, ellipse_set(x + 12, y + 14, 8, 8), '#17121f', 0.35)
    # a pennant pair in the club colours and a ball on the floor
    for x in (342, 440):
        tri = polygon([(x, 142), (x + 22, 142), (x + 11, 172)])
        outlined(img, tri, SHIRT[1])
        paint(img, tri & rect_set(x, 148, 22, 4), TRIM[0])
        rect(img, x - 2, 139, 26, 3, '#a9683a')
    return img


PAINT = {'gallery/room': room, 'gallery/frame': frame, 'gallery/plate': plate, 'gallery/ribbon': ribbon,
         'gallery/pedestal': pedestal, 'gallery/medal-locked': medal_locked, 'gallery/shine': shine}
for _t, _make in MAKERS.items():
    PAINT[f'gallery/trophy-{_t}'] = _make
    PAINT[f'gallery/trophy-{_t}-locked'] = lambda m=_make: locked(m())
for _m in manifest.MEDALS:
    PAINT[f'gallery/medal-{_m}'] = lambda n=_m: medal(n)
