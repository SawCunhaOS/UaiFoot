"""The twenty medals of docs/design/newspaper.md, Galeria > Medalhas: a ribbon, a metal disc, an enamel face
and a sign in colour. The 48 px version is the same sign smoothed to double size, shaded, on a richer disc."""
import math

from season import trophies as season

from .common import OUTLINE, canvas, col, edge, ellipse_set, paint, poly_set

IDS = ('first-win derby big-win comeback late-winner clean-sheets five-wins hat-trick survivor crowd settled '
       'parking goal-met fair-play top-scorer coach-of-year promoted champion comeback-coach top-champion').split()

INK = {'o': OUTLINE, 'W': '#ffffff', 'w': '#f4f1dc', 'g': '#b4b2c2', 'G': '#55505f', 'y': '#ffd21f', 'Y': '#d57f24',
       'n': '#7f4100', 'b': '#a9683a', 'B': '#6f4024', 'c': '#c9854c', 'r': '#dd3333', 'R': '#9c1f2c',
       'l': '#5fb0e4', 'L': '#1a5189', 'e': '#77993a', 'E': '#2d6a38', 's': '#f6c9a0', 'S': '#dfa272',
       't': '#ebd999', 'T': '#c4a874'}
# the two tones the 48 px version models each ink with
LIGHT = {'w': '#ffffff', 'g': '#eef4f6', 'G': '#6d6a7e', 'y': '#fbf4d8', 'Y': '#f7c62f', 'b': '#c9854c',
         'c': '#dfa272', 'r': '#ff7a66', 'l': '#9ad3ee', 'L': '#37576a', 'e': '#86b7a2', 'E': '#4f8a55',
         's': '#ffdcbc', 't': '#f7eec8', 'T': '#e2cd9c', 'B': '#8a5030'}
DARK = {'W': '#c9c6d2', 'w': '#c9c6d2', 'g': '#85828e', 'y': '#d57f24', 'Y': '#7f4100', 'b': '#6f4024',
        'c': '#a9683a', 'r': '#9c1f2c', 'l': '#1a5189', 'e': '#3a5011', 'E': '#283a0b', 's': '#dfa272',
        't': '#c4a874', 'T': '#9c805a', 'B': '#4f2c1e'}

ICONS = {
    'first-win': """
....g...g....
...g...g.....
....g...g....
.............
.WWWWWWWW....
.WBBBBBBWWW..
.WwwwwwwW..W.
.WwwwwwwW..W.
.WwwwwwwWWW..
..wwwwwww....
...wwwww.....
gggggggggggg.
.gggggggggg..""",
    'derby': """
.............
.....cccc....
...ccccccccc.
..ccyccccyccc
.ccytcccytccc
.cytcccytcccc
cytcccytccccc
cccccytcccycc
ccccytcccytcc
bccccccccccc.
bbcccccccccb.
.bbbcccccbb..
...bbbbbb....""",
    'big-win': """
..bB.....bB..
..bB.....bB..
..bcccccccB..
..bB.....bB..
..bB.....bB..
..bcccccccB..
..bB.....bB..
..bB.....bB..
..bcccccccB..
..bB.....bB..
..bB.....bB..
..bcccccccB..
..bB.....bB..""",
    'comeback': """
....yyyyy....
..yyyyyyyyy..
.yyyy...yyyy.
.yyy.....yyy.
.yyy.....yyy.
.yyy.....yyy.
.yyy.....yyy.
.yyy...yyyyyyy
.yyy....yyyyy.
.yyy.....yyy..
.yyy......y...
.yyy..........
.yyy..........""",
    'late-winner': """
.....yyy.....
......y......
....wwwww..y.
..wwrrwwwwy..
..wrrrwwwww..
.wrrrrowwwww.
.wrrrrowwwww.
.wwwwwowwwww.
.wwwwwoooooo.
.wwwwwwwwwww.
..wwwwwwwww..
..gwwwwwwwg..
....ggggg....""",
    'clean-sheets': """
bb.........bb
bbcccccccccbb
bbBBBBBBBccbb
bb......cc.bb
bbcccccccccbb
bbBBBBccBBBbb
bb...cc....bb
bbcccccccccbb
bbBccBBBBBBbb
bbcc.......bb
bbcccccccccbb
bbBBBBBBBBBbb
bb.........bb""",
    'five-wins': """
.....ss......
..ss.ss.ss...
..ss.ss.ss...
..ss.ss.ss.ss
..ssSssSssSss
ss.ssssssssss
sss.sssssssss
.sssssssssss.
..ssssssssss.
...ssssssss..
....SSSSSS...
....llllll...
....LLLLLL...""",
    'hat-trick': None,
    'survivor': """
.bb..........
.bcbbbbbb....
.bb.....b....
.bcbbbbbb....
.bb..........
.bbbbbbbbbb..
.bccccccccccb
.bB......bB..
.bB......bB..
.bB......bB..
.bB......bB..
.bB....wwwww.
.bB..wwwggggg""",
    'crowd': """
.........y...
.........yy..
.......r.y.y.
.....rrr.....
...rrrrr..yy.
wwrrrrrr.....
wwrrwrrr.....
wwrrrrrr..yy.
..GrrrrR.....
..GG.rrr.y...
..GG...R..y..
..GG..........
..GG..........""",
    'settled': """
......gg.....
.....g..g....
........g....
......gg.....
......g......
....llgll....
..lllLgLlll..
.llllLLLllll.
ll.llLlLll.ll
ll.lllLlll.ll
ll.lllLlll.ll
...lllLlll...
...lllLlll...""",
    'parking': """
....EEEE......
..EEeyyeEE....
.EeyyEEyyeE...
.EeEEeeEEeE...
EeeyyeeyyeeEee
EeeeeeeeeeEeoe
EEEEEEEEEEEeee
.TTTTTTTTTTee.
.ee.....ee....
.eee....eee...""",
    'goal-met': None,
    'fair-play': """
..........WW.
.......WWWWW.
.....WWWgWWW.
....WWWgWWWW.
...WWWgWWWW..
...WWgWWWWW..
..WWgWWWWW...
..WgWWWWW....
..gWWWWW.....
..gWWW.......
.bg..........
.b...........
b............""",
    'top-scorer': """
.yyy.....WWW.
.ywy....WWoWW
.yyy....WoooW
.yyyy....WWW.
.yywyw.......
.yyyywyw.....
.yyyyyyyyy...
.yyyyyyyyyyy.
.YYYYYYYYYYYY
.nnnnnnnnnnnn
..n..n...n..n""",
    'coach-of-year': """
......y......
....yyyyy....
.....y.y.....
.............
....ttttt....
...tttTttt...
...ttttttt...
...rrrrrrr...
t..RRRRRRR..t
ttttttttttttt
.TTTTTTTTTTT.""",
    'promoted': """
......yyyyyy.
........yyyy.
.......yyyyy.
......yyy..y.
.....yyy.....
......y......
.........wwww
.........gggg
.....wwwwgggg
.....ggggGGGG
.wwwwggggGGGG
.ggggGGGGGGGG""",
    'champion': """
..yyyyyyyyy..
yy.ywyyyyy.yy
y..ywyyyyy..y
yy.ywyyyyy.yy
.yyywyyyyyyy.
....yyyyy....
.....yYy.....
......Y......
.....yyy.....
....YYYYY....
ccccccccccccc
BbBBBBBbBBBBB
BbBBBBBbBBBBB""",
    'comeback-coach': """
.....yyyy....
...y.ywyy.y..
...yyywyyyy..
.....yyyy....
......yy.....
cc....yy...cc
.cc..YYYY.cc.
bbbbbbbbbbbbb
bccccccccccBb
bcccttttcccBb
bcccttttcccBb
bccccccccccBb
bbbbbbbbbbbbb""",
    'top-champion': """
......y......
.....yyy.....
...yyyyyyy...
....yyyyy....
....yy.yy....
......r......
....rrRrr....
..rrRrrrRrr..
rrRrrrRrrrRrr
RRRRRRRRRRRRR
..wwwwwwwww..
..wBBwwwlLw..
..wBBwwwLLw..""",
}


def target():
    """Rings round a bull's eye with a dart in it."""
    rows = []
    for y in range(13):
        row = ''
        for x in range(13):
            d = math.hypot(x - 5.7, y - 7.3)
            row += '.' if d > 5.9 else 'r' if d > 4.3 else 'w' if d > 2.9 else 'r' if d > 1.5 else 'y'
        rows.append(list(row))
    for i in range(1, 6):                                            # shaft and flights, up to the right
        rows[7 - i][6 + i] = 'b'
    for x, y in ((10, 1), (11, 1), (11, 3), (12, 2), (10, 0), (12, 3)):
        rows[y][x] = 'l'
    return '\n'.join(''.join(r) for r in rows)


# medal id -> (metal, enamel, ribbon)
LOOK = {
    'first-win': ('b', 'red', 'w'), 'derby': ('s', 'wine', 'red'), 'big-win': ('s', 'sky', 'blue'),
    'comeback': ('s', 'blue', 'gold'), 'late-winner': ('s', 'night', 'red'), 'clean-sheets': ('s', 'green', 'w'),
    'five-wins': ('s', 'blue', 'red'), 'hat-trick': ('g', 'green', 'blue'), 'survivor': ('b', 'cream', 'blue'),
    'crowd': ('s', 'night', 'gold'), 'settled': ('b', 'cream', 'green'), 'parking': ('b', 'sky', 'green'),
    'goal-met': ('g', 'night', 'green'), 'fair-play': ('s', 'green', 'blue'), 'top-scorer': ('g', 'blue', 'red'),
    'coach-of-year': ('g', 'wine', 'gold'), 'promoted': ('g', 'blue', 'green'), 'champion': ('g', 'red', 'gold'),
    'comeback-coach': ('g', 'night', 'wine'), 'top-champion': ('g', 'sky', 'gold'),
}
METAL = {'g': season.GOLD, 's': season.SILVER, 'b': season.BRONZE}
ENAMEL = {'red': ('#dd3333', '#9c1f2c'), 'wine': ('#8e0f24', '#4a3a34'), 'sky': ('#b9e3f3', '#7cc6ea'),
          'blue': ('#1a5189', '#1b3644'), 'night': ('#37576a', '#1b3644'), 'green': ('#3e8a3c', '#2d6a38'),
          'cream': ('#f7eec8', '#e2cd9c')}
RIBBON = {'w': ('#ffffff', '#f4f1dc', '#b4b2c2'), 'red': ('#ff7a66', '#dd3333', '#9c1f2c'),
          'blue': ('#b9e3f3', '#5fb0e4', '#1a5189'), 'gold': ('#fbf4d8', '#ffd21f', '#d57f24'),
          'green': ('#86b7a2', '#4f8a55', '#2d6a38'), 'wine': ('#dd3333', '#9c1f2c', '#8e0f24')}


def balls():
    """Three footballs, each with its black patch and seams, one on two."""
    g = [['.'] * 13 for _ in range(13)]
    for cx, cy in ((6, 3), (3, 9), (9, 9)):
        for y in range(13):
            for x in range(13):
                d = math.hypot(x - cx, y - cy)
                if d <= 3.9 and g[y][x] != '.':
                    g[y][x] = 'o'                                     # the line between two balls
                if d <= 3.2:
                    dx, dy = x - cx, y - cy
                    patch = abs(dx) + abs(dy) <= 1
                    g[y][x] = 'o' if patch else 'g' if dx + dy > 2 else 'w'
    return '\n'.join(''.join(r) for r in g)


def grid(name):
    made = {'goal-met': target, 'hat-trick': balls}
    text = made[name]() if name in made else ICONS[name]
    rows = text.strip('\n').split('\n')
    w = max(len(r) for r in rows)
    return [list(r.ljust(w, '.')) for r in rows]


def double(g):
    """EPX: twice the size with the diagonals smoothed."""
    h, w = len(g), len(g[0])

    def at(x, y):
        return g[y][x] if 0 <= x < w and 0 <= y < h else '.'
    out = [['.'] * (w * 2) for _ in range(h * 2)]
    for y in range(h):
        for x in range(w):
            p, a, b, c, d = at(x, y), at(x, y - 1), at(x + 1, y), at(x - 1, y), at(x, y + 1)
            quad = [p, p, p, p]
            if c == a and c != d and a != b:
                quad[0] = a
            if a == b and a != c and b != d:
                quad[1] = b
            if d == c and d != b and c != a:
                quad[2] = c
            if b == d and b != a and d != c:
                quad[3] = d
            out[y * 2][x * 2], out[y * 2][x * 2 + 1] = quad[0], quad[1]
            out[y * 2 + 1][x * 2], out[y * 2 + 1][x * 2 + 1] = quad[2], quad[3]
    return out


def sign(img, g, cx, cy, model=False):
    """Pastes the sign centred on (cx, cy) with an outline; model adds a lit and a shaded edge."""
    h, w = len(g), len(g[0])
    used = [x for x in range(w) if any(g[y][x] != '.' for y in range(h))]
    tall = [y for y in range(h) if any(ch != '.' for ch in g[y])]
    x0 = cx - (used[0] + used[-1] + 1) // 2
    y0 = cy - (tall[0] + tall[-1] + 1) // 2
    cells = {(x, y): g[y][x] for y in range(h) for x in range(w) if g[y][x] != '.'}
    mask = {(x0 + x, y0 + y) for x, y in cells}
    paint(img, edge(mask) & {(i, j) for i in range(img.width) for j in range(img.height)}, OUTLINE)
    for (x, y), ch in cells.items():
        colour = INK[ch]
        if model:
            lit = cells.get((x - 1, y)) != ch or cells.get((x, y - 1)) != ch
            shaded = cells.get((x + 1, y)) != ch or cells.get((x, y + 1)) != ch
            if shaded and ch in DARK:
                colour = DARK[ch]
            elif lit and ch in LIGHT:
                colour = LIGHT[ch]
        img.putpixel((x0 + x, y0 + y), col(colour))


def disc(img, cx, cy, r, metal, enamel, ring):
    hl, light, mid, shade, deep = METAL[metal]
    outer = ellipse_set(cx, cy, r, r)
    paint(img, edge(outer), OUTLINE)
    paint(img, outer, mid)
    paint(img, outer - ellipse_set(cx - 1, cy - 1, r, r), shade)
    paint(img, outer - ellipse_set(cx + 1, cy + 1, r, r), light)
    face = ellipse_set(cx, cy, r - ring, r - ring)
    paint(img, edge(face) & outer, deep)
    top, low = ENAMEL[enamel]
    paint(img, face, low)
    paint(img, face & ellipse_set(cx - 1.5, cy - 2, r - ring - 0.5, r - ring - 0.5), top)
    paint(img, ellipse_set(cx - r * 0.62, cy - r * 0.62, r * 0.09 + 0.3, r * 0.09 + 0.3) & outer, hl)


def ribbon(img, cx, k, colour):
    """Two tails crossing behind the disc. k: 1 for the 24 px medal, 2 for the 48 px one."""
    light, mid, dark = RIBBON[colour]
    for s, c in ((-1, mid), (1, dark)):
        band = poly_set([(cx + s * 9 * k, 0), (cx + s * 2.4 * k, 0), (cx - s * 1 * k, 8 * k),
                         (cx + s * 5 * k, 9 * k)])
        paint(img, edge(band) & {(i, j) for i in range(img.width) for j in range(img.height)}, OUTLINE)
        paint(img, band, c)
        stripe = poly_set([(cx + s * 6.4 * k, 0), (cx + s * 4.6 * k, 0), (cx + s * 1.4 * k, 8 * k),
                           (cx + s * 3.2 * k, 8 * k)])
        paint(img, stripe & band, light)


def medal(name):
    metal, enamel, tie = LOOK[name]
    img = canvas(24, 24)
    ribbon(img, 12, 1, tie)
    disc(img, 12, 14, 9.6, metal, enamel, 1.6)
    sign(img, grid(name), 12, 14)
    return img


def medal_big(name):
    metal, enamel, tie = LOOK[name]
    img = canvas(48, 48)
    ribbon(img, 24, 2, tie)
    disc(img, 24, 28, 19.0, metal, enamel, 3.2)
    hl, light, mid, shade, deep = METAL[metal]
    for i in range(28):                                              # beads round the rim
        a = i / 28 * math.tau
        x, y = int(24 + 17.4 * math.cos(a)), int(28 + 17.4 * math.sin(a))
        img.putpixel((x, y), col(hl if i in range(15, 20) else light if math.sin(a) < 0.3 else deep))
    sign(img, double(grid(name)), 24, 28, model=True)
    return img


LOCK = ['.###.', '#...#', '...#.', '..#..', '.....', '..#..']


def locked(size):
    """Not won yet: a plain slate disc with a question mark."""
    k = size // 24
    img = canvas(size, size)
    for s in (-1, 1):
        band = poly_set([(12 * k + s * 9 * k, 0), (12 * k + s * 2.4 * k, 0), (12 * k - s * k, 8 * k),
                         (12 * k + s * 5 * k, 9 * k)])
        paint(img, edge(band) & {(i, j) for i in range(size) for j in range(size)}, OUTLINE)
        paint(img, band, '#324b59')
    r = 9.6 if k == 1 else 19.0
    face = ellipse_set(12 * k, 14 * k, r, r)
    paint(img, edge(face), OUTLINE)
    paint(img, face, '#37576a')
    paint(img, ellipse_set(12 * k, 14 * k, r - 2 * k, r - 2 * k), '#1b3644')
    g = [list(row.replace('#', 'q')) for row in LOCK]
    if k == 2:
        g = double(g)
    for y, row in enumerate(g):
        for x, ch in enumerate(row):
            if ch == 'q':
                img.putpixel((12 * k - len(g[0]) // 2 + x, 14 * k - len(g) // 2 + y), col('#7f9aac'))
    return img
