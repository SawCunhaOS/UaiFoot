"""Ventania, the tortoise mascot (ribbon in the club colour), and Mimosa, the serious spotted cow: small
side view sprites that face right (mirror them to walk left)."""
from .common import OUTLINE, canvas, col
from draw import SHIRT


def part(img, rows, x, y, colours):
    """Stamps a piece with its own one pixel outline, over whatever is already there."""
    cells = {(x + i, y + j): ch for j, row in enumerate(rows) for i, ch in enumerate(row) if ch != '.'}
    for px, py in cells:
        for n in ((px - 1, py), (px + 1, py), (px, py - 1), (px, py + 1)):
            if n not in cells and 0 <= n[0] < img.width and 0 <= n[1] < img.height:
                img.putpixel(n, col(OUTLINE))
    for (px, py), ch in cells.items():
        img.putpixel((px, py), col(colours[ch]))


# ---------------------------------------------------------------- Ventania, 24x18
T = {'o': OUTLINE, 'l': '#c9854c', 'm': '#a9683a', 'd': '#6f4024', 'p': '#4f2c1e', 'b': '#ebd999',
     'B': '#c3aa55', 'g': '#77993a', 'G': '#58771e', 'D': '#3a5011', 'w': '#ffffff', 'r': SHIRT[0],
     'R': SHIRT[1], 'q': SHIRT[2]}
SHELL = [
    '....lllll....',
    '..llmpllmpl..',
    '.lmmmpmmmpmm.',
    'lmmpmmmmpmmmd',
    'mppmmppppmmpd',
    'mmmpmmmmmpmmd',
    'ddddddddddddd',
    'bbbbbbbbbbbbB',
    '.BBBBBBBBBBB.',
]
BOW = ['rr...rr', 'rRr.rRr', 'rRRqRRr', '.rrqrr.', '.r...r.']
HEAD = ['..gggg.', '.ggggwg', 'gggggog', 'GggggGG', '.DGGDD.']
HEAD_SHUT = ['..gggg.', '.gggggg', 'ggggooG', 'GggggGG', '.DGGDD.']
NECK = ['..ggg', '.gggG', 'gggGD', 'gGDD.']
LEG = ['gGD', 'gGD', 'GDD']


def tortoise(step=0, out=1.0, shut=False, drop=0, peek=False):
    """step 0..3 walks; out is how far head and legs are (1 out, 0 inside); drop lowers the shell."""
    img = canvas(24, 18)
    lift = ((0, 1), (0, 0), (1, 0), (0, 0))[step]
    slide = ((1, -1), (0, 0), (-1, 1), (0, 0))[step]
    sy = 5 + drop + (1 if step in (1, 3) else 0)
    legs = round(3 * out)
    if legs:                                       # far legs first, a tone darker
        for x, k in ((6, 1), (12, 0)):
            part(img, LEG[:legs], x + slide[k], 17 - legs - lift[k], dict(T, g='#58771e', G='#3a5011'))
    if out > 0:
        reach = round((1 - out) * 8)
        part(img, NECK, 13 - reach, sy + 3, T)
        part(img, HEAD_SHUT if shut else HEAD, 16 - reach, sy + (0 if out > 0.7 else 2), T)
    if legs:
        for x, k in ((3, 0), (10, 1)):
            part(img, LEG[:legs], x + slide[k], 17 - legs - lift[k], T)
    part(img, SHELL, 2, sy, T)
    part(img, BOW, 5, sy - 2, T)
    if out == 0:                                   # the dark mouth of the shell, sometimes with eyes
        for q in ((13, sy + 4), (14, sy + 4), (12, sy + 5), (13, sy + 5), (14, sy + 5), (13, sy + 6),
                  (14, sy + 6)):
            img.putpixel(q, col(OUTLINE))
        if peek:
            img.putpixel((12, sy + 5), col('#ffffff'))
            img.putpixel((14, sy + 5), col('#ffffff'))
    return img


def tortoise_clips():
    return {
        'walk': ([tortoise(s) for s in range(4)], 4, True),
        'blink': ([tortoise(1), tortoise(1, shut=True), tortoise(1), tortoise(0)], 3, True),
        'hide': ([tortoise(1), tortoise(1, out=0.75, shut=True), tortoise(1, out=0.4, shut=True),
                  tortoise(1, out=0, drop=2), tortoise(1, out=0, drop=2, peek=True),
                  tortoise(1, out=0, drop=2)], 5, False),
    }


# ---------------------------------------------------------------- Mimosa, 44x32
C = {'o': OUTLINE, 'w': '#ffffff', 'W': '#eef4f6', 'g': '#b8ccd6', 'k': '#34313f', 'K': '#4a4855',
     'z': '#17121f', 'p': '#f0bb95', 'P': '#e0a57d', 'n': '#633b2c', 'y': '#ebd999', 'Y': '#c3aa55',
     'm': '#53a446', 'c': '#ffd21f', 'C': '#d57f24'}
BODY = [
    '....wwwwwwwwwwwwwwww....',
    '..wwwwwKKkkwwwwwwwwwww..',
    '.wwwwwKkkkkkwwwwwwKKkww.',
    'wwwwwwkkkkkkwwwwwKkkkkww',
    'wKKwwwkkkkkwwwwwwkkkkkww',
    'kkkkwwwkkkwwwwwwwwkkkwww',
    'kkkkwwwwwwwwKKwwwwwwwwwW',
    'kkkwwwwwwwwKkkkwwwwwwwWW',
    'WkwwwwwwwwwkkkkwwwwwwWWg',
    'WWWwwwwwwwwwkkwwwwwWWWg.',
    '.gWWWWWWWWWWWWWWWWWWgg..',
    '...gggggggggggggggg.....',
]
FACE = [
    '..y.........y..',
    '..yy.......yy..',
    '...yKkkwwwwY...',
    'kk.kkkkwwwww.kk',
    'kPPkkkkwwwwwPPk',
    '.kkkkkwwwwwwkk.',
    '...kgggwwgggw..',
    '...kwzkwwwzww..',
    '...kwwwwwwwww..',
    '..ppppppppppp..',
    '.ppppppppppppp.',
    '.ppnnpppppnnpp.',
    '.ppppppppppppP.',
    '..PPnnnnnnnPP..',
    '...PPPPPPPPP...',
]
NAPE = ['....www', '..wwwww', 'wwwwwww', 'wwwwwww']
LEGS = ['wwg', 'wwg', 'wwg', 'wwg', 'Wwg', 'zzz']
FAR = ['ggk', 'ggk', 'ggk', 'gkk', 'gkk', 'zzz']
UDDER = ['pppp', '.PPP', '.P.P']
TAIL = (['.w', '.w', 'w.', 'w.', 'w.', 'w.', 'kk', 'kk', '.k'],
        ['.w', 'w.', 'w.', 'w.', 'kk', 'kk', 'k.', '..', '..'])


def nape(img, x, y):
    """The neck joins body and head: outlined along its top edge only, so it melts into the back."""
    cells = {(x + i, y + j) for j, row in enumerate(NAPE) for i, ch in enumerate(row) if ch == 'w'}
    for q in cells:
        img.putpixel(q, col(C['w']))
    for px, py in cells:
        if (px, py - 1) not in cells and img.getpixel((px, py - 1))[3] == 0:
            img.putpixel((px, py - 1), col(OUTLINE))


def cow(clip='stand', k=0):
    img = canvas(44, 32)
    low = 6 if clip == 'lie' else 0
    breath = 1 if (clip == 'lie' and k in (1, 2)) else 0
    face = [list(r) for r in FACE]
    jaw = 0
    if clip == 'chew':
        jaw = (-1, 0, 1, 0)[k]
        for j in range(9, 15):
            face[j] = list(('.' + ''.join(face[j]) + '.')[1 - jaw:16 - jaw])
    if k == 2 and clip != 'chew':                  # a slow blink
        face[7] = list('...kwggwwwggw..')
    face = [''.join(r) for r in face]
    part(img, TAIL[1 if (clip == 'stand' and k in (1, 3)) or (clip == 'lie' and k == 3) else 0], 2, 9 + low, C)
    if clip != 'lie':
        for x in (8, 22):
            part(img, FAR, x, 20, C)
        part(img, UDDER, 14, 21, C)
        part(img, BODY, 4, 9, C)
        for x in (5, 25):
            part(img, LEGS, x, 20, C)
    else:
        part(img, BODY, 4, 15 + breath, C)
        part(img, ['wwwwwg', 'zzgggg'], 24, 27, C)          # folded front legs
        part(img, ['.wwwwwww', 'zwwggggg'], 5, 26, C)
    nape(img, 23, (9 if not low else 15) + breath)
    nod = 1 if (clip == 'chew' and k in (1, 3)) else 0
    part(img, face, 27, (3 if not low else 9) + nod + breath, C)
    if clip == 'chew':                              # the grass in her mouth
        for q, c in (((38 + jaw, 17 + nod), 'm'), ((39 + jaw, 17 + nod), 'm'), ((40 + jaw, 16 + nod), 'm'),
                     ((41 + jaw, 16 + nod), 'm'), ((41 + jaw, 15 + nod), 'm'), ((40 + jaw, 18 + nod), 'm')):
            img.putpixel(q, col(C[c]))
    if not low:                                     # bell under the chin
        part(img, ['.cc.', 'cccC', 'cCCC'], 32, 19 + nod, C)
    return img


def cow_clips():
    return {
        'stand': ([cow('stand', k) for k in range(4)], 3, True),
        'chew': ([cow('chew', k) for k in range(4)], 5, True),
        'lie': ([cow('lie', k) for k in range(4)], 2, True),
    }


def build(out):
    for name, (frames, fps, loop) in tortoise_clips().items():
        out.strip(f'mascot/ventania-{name}', frames, fps, loop, pivot=[12, 17])
    for name, (frames, fps, loop) in cow_clips().items():
        out.strip(f'mascot/mimosa-{name}', frames, fps, loop, pivot=[22, 27])
