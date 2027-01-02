"""The 48x48 bust painter: head shapes, faces, hair, clothes and accessories, all placed by hand.

A person is a dict of choices (see people48.py). Rows and columns are art pixels; the middle of the
picture is between columns 23 and 24, so a mirrored pixel is 47 - x. Light comes from the upper left."""
from .common import (HAIRS, OUTLINE, SKINS, canvas, col, edge, ellipse_set, line_set, paint, poly_set,
                     rect_set, shade, stamp_map)
from draw import SHIRT, TRIM

W = H = 48


def mx(points):
    return {(47 - x, y) for x, y in points}


def both(points):
    return set(points) | mx(points)


# ---------------------------------------------------------------- heads
# half width of each row, from the top of the skull down to the chin
HEADS = {
    'oval':   [5, 7, 9, 10, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 10, 10, 10, 9, 8, 7, 6,
               4],
    'round':  [5, 8, 9, 10, 11, 11, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 11, 11, 11, 10, 9, 8, 6,
               4],
    'square': [6, 8, 10, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 10, 10, 9, 8, 7,
               5],
    'heart':  [5, 8, 9, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 10, 10, 10, 10, 9, 9, 8, 7, 6, 5, 4, 3],
    'long':   [5, 7, 8, 9, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 9, 9, 8, 7, 6, 5,
               3],
    'child':  [5, 8, 9, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 10, 10, 9, 8, 6, 4],
}

# highlight on forehead and cheek, and the blush, per skin ramp
SKIN_EXTRA = [('#ffdcbc', '#d8794a'), ('#f0bb95', '#b85a36'), ('#c98a55', '#8c3f2c'), ('#8c5938', '#8c3f2c'),
              ('#f7eec8', '#e0a57d'), ('#dfa272', '#b85a36')]


def head_mask(shape, top):
    out = set()
    for j, half in enumerate(HEADS[shape]):
        out |= rect_set(24 - half, top + j, half * 2, 1)
    return out


# ---------------------------------------------------------------- eyes, brows, noses, mouths
# left eye, 6 wide, placed at column 15 (the right one is its mirror at column 27)
# o lash line, w white, i iris, k pupil, g glint, s eyelid shadow
EYES = {
    'neutral': ['......', '.oooo.', '.wgiw.', '.wikw.', '.wiiw.', '..ss..'],
    'happy':   ['......', '......', '..oo..', '.oooo.', 'o....o', '......'],
    'angry':   ['......', 'oo....', '.oooo.', '.wgiow', '.wikw.', '..ss..'],
    'worried': ['..oooo', '.owwwo', 'owgiww', '.wikw.', '.wiiw.', '..ss..'],
    'shut':    ['......', '......', '......', 'o....o', '.oooo.', '......'],
}
# left brow, 7 wide, at column 14
BROWS = {
    'neutral': ['.......', '.bbbbb.', '.......', '.......'],
    'happy':   ['..bbb..', '.b...b.', '.......', '.......'],
    'angry':   ['bb.....', '.bbbb..', '....bbb', '.......'],
    'worried': ['....bbb', '..bbb..', 'bbb....', '.......'],
}
# 12 wide at column 18, first row 29
# o line, w teeth, r mouth inside, t tongue, l lip or line, s soft shadow
MOUTHS = {
    'neutral': ['............', '............', '....llll....', '............', '.....ss.....', '............'],
    'happy':   ['............', '..oooooooo..', '..owwwwwwo..', '...orrrro...', '....ottoo...', '.....oo.....'],
    'smile':   ['............', '..l......l..', '...ll..ll...', '.....ll.....', '............', '............'],
    'grin':    ['............', '..oooooooo..', '..owwwwwwo..', '...owwwwo...', '....oooo....', '............'],
    'angry':   ['............', '....oooo....', '...owwwwo...', '..orrrrrro..', '..oo....oo..', '............'],
    'worried': ['............', '............', '....lll..l..', '..ll...ll...', '............', '............'],
    'open':    ['............', '....oooo....', '...owwwwo...', '...orrrro...', '...orttro...', '....oooo....'],
    'frown':   ['............', '............', '....llll....', '...l....l...', '..l......l..', '............'],
    'wow':     ['............', '.....oo.....', '....orro....', '....orro....', '....otto....', '.....oo.....'],
}
# 8 wide at column 20, first row 23: h highlight, s shadow, l line
NOSES = {
    'small':  ['........', '........', '........', '.....s..', '....ss..', '........'],
    'button': ['........', '........', '...hh...', '...hhs..', '..sssss.', '...l.l..'],
    'wide':   ['........', '....s...', '...hhs..', '..shhss.', '..lsssl.', '...l.l..'],
    'long':   ['....s...', '....s...', '...hs...', '...hss..', '..lssl..', '........'],
    'hook':   ['....s...', '....hs..', '...hhss.', '....hss.', '...llss.', '.....l..'],
}


def face(img, p, expr, top, skin):
    light, mid, deep = SKINS[skin]
    hi, blush = SKIN_EXTRA[skin]
    mask = head_mask(p['head'], top)
    # ears first, so the head overlaps their inner half
    ey = top + 14 if p['head'] != 'child' else top + 11
    half = HEADS[p['head']][14 if p['head'] != 'child' else 11]
    ear = rect_set(24 - half - 3, ey, 4, 5) - {(24 - half - 3, ey), (24 - half - 3, ey + 4)}
    for side in (ear, mx(ear)):
        paint(img, edge(side) - mask, OUTLINE)
        paint(img, side, light if side is ear else mid)
    paint(img, both({(24 - half - 1, ey + 1), (24 - half - 2, ey + 2), (24 - half - 1, ey + 3)}), deep)
    # head
    paint(img, mask, light)
    below = top + len(HEADS[p['head']]) - 1
    shadow = {(x, y) for x, y in mask if (x + 3, y) not in mask or (x + 1, y + 2) not in mask and x > 20}
    paint(img, shadow, mid)
    rim = {q for q in edge(mask) if q[1] > top + 6}
    paint(img, {q for q in rim if q[1] <= top + 18}, OUTLINE)
    paint(img, {q for q in rim if q[1] > top + 18}, deep if skin != 3 else OUTLINE)
    paint(img, {q for q in edge(mask) if q[1] <= top + 6}, OUTLINE)
    # highlight on the lit side
    paint(img, {(16, top + 8), (17, top + 7), (18, top + 7), (19, top + 7)} & mask, hi)
    paint(img, {(22, below - 1), (23, below - 1), (24, below - 1)} & mask, mid)
    return mask, below


# bigger eyes for children, same keys
CHILD_EYES = {
    'neutral': ['.oooo.', 'owgiw.', '.wikw.', '.wikw.', '.wiiw.', '..ss..'],
    'happy':   ['......', '......', '..oo..', '.oooo.', 'oo..oo', 'o....o'],
    'angry':   ['oo....', '.oooo.', '.wgiow', '.wikw.', '.wiiw.', '..ss..'],
    'worried': ['..oooo', '.owwwo', 'owgiww', 'owikww', '.wiiw.', '..ss..'],
    'shut':    ['......', '......', '......', 'o....o', '.oooo.', '......'],
}


def features(img, p, expr, top, skin, blink=False):
    light, mid, deep = SKINS[skin]
    hi, blush = SKIN_EXTRA[skin]
    child = p['head'] == 'child'
    ey = top + (10 if child else 12)          # eye stamp row
    mouth_y = top + (16 if child else 22)
    if p.get('moustache'):
        mouth_y += 1
    nose_y = top + (11 if child else 16)
    # blush, freckles, age
    if expr == 'happy' or p.get('blush'):
        paint(img, both({(14, ey + 7), (16, ey + 7), (15, ey + 8), (17, ey + 8)}), blush)
    if p.get('freckles'):
        paint(img, both({(16, ey + 7), (18, ey + 8), (14, ey + 8)}), mid)
    age = p.get('age', 0)
    if age >= 1:    # laugh lines
        paint(img, both({(18, ey + 9), (17, ey + 10), (16, ey + 11)}), mid)
    if age >= 2:    # forehead and under the eyes
        paint(img, both({(17, ey + 6), (18, ey + 7), (19, ey + 7), (14, ey + 3), (14, ey + 5)}), mid)
        paint(img, line_set((19, top + 6), (22, top + 5), (27, top + 5), (28, top + 6)), mid)
    stamp_map(img, NOSES[p.get('nose', 'small')], 20, nose_y, {'h': hi, 's': mid, 'l': deep})

    lip = p.get('lip')
    mouth = p.get('mouth', {}).get(expr, {'neutral': 'neutral', 'happy': 'happy', 'angry': 'angry',
                                          'worried': 'worried', 'talk': 'open'}[expr])
    colours = {'o': OUTLINE, 'w': '#fbf4d8', 'r': '#8e0f24', 't': '#ff7a66', 'l': lip or (deep if skin != 3
               else OUTLINE), 's': mid}
    stamp_map(img, MOUTHS[mouth], 18, mouth_y, colours)
    if p.get('beard') and mouth in ('neutral', 'worried', 'frown', 'smile'):
        paint(img, rect_set(21, mouth_y + 1, 6, 3), mid)
        colours['l'] = lip or '#8c3f2c' if skin != 3 else OUTLINE
    if lip and mouth == 'neutral':
        paint(img, {(22, mouth_y + 3), (23, mouth_y + 3), (24, mouth_y + 3), (25, mouth_y + 3)}, blush)

    look = 'neutral' if expr == 'talk' else expr
    look = p.get('eyes', {}).get(look, look)
    if blink:
        look = 'shut'
    iris = p.get('iris', '#4f2c1e')
    eye = {'o': OUTLINE, 'w': '#fbf4d8', 'i': iris, 'k': OUTLINE, 'g': '#ffffff', 's': mid}
    rows = (CHILD_EYES if child else EYES)[look]
    stamp_map(img, rows, 15, ey, eye)
    # the right eye mirrors the lids but keeps the glint on the upper left of the iris
    right = [r[::-1].replace('ig', 'gi') for r in rows]
    stamp_map(img, right, 27, ey, eye)
    if p.get('lashes') and look not in ('happy', 'shut'):
        paint(img, both({(15, ey + 1), (15, ey)}) if look != 'angry' else both({(14, ey + 1)}), OUTLINE)

    brow = p.get('brow') or HAIRS[p['hair']][2]
    by = ey - 3
    rows = BROWS[look if look in BROWS else 'neutral']
    lift = 2 if p.get('raised') and look in ('neutral', 'happy') else 0     # one eyebrow up
    right_rows = BROWS['happy'] if lift else rows
    stamp_map(img, rows, 14, by, {'b': brow})
    stamp_map(img, right_rows, 27, by - lift, {'b': brow}, flip=True)
    if p.get('thick'):
        step = 1 if look != 'happy' else -1
        stamp_map(img, rows, 14, by + step, {'b': brow})
        stamp_map(img, right_rows, 27, by - lift + step, {'b': brow}, flip=True)
    return ey, mouth_y


# ---------------------------------------------------------------- clothes
def shoulders(img, width=0):
    """Mask of the bust: width 0 normal, negative narrower, positive broader."""
    w = width
    return poly_set([(6 - w, 48), (6.5 - w, 44), (9 - w, 41), (14 - w, 38.5), (19, 37), (29, 37), (34 + w, 38.5),
                     (39 + w, 41), (41.5 + w, 44), (42 + w, 48)]) & rect_set(0, 0, 48, 48)


def cloth(img, mask, ramp):
    light, mid, deep = ramp
    paint(img, mask, mid)
    paint(img, {(x, y) for x, y in mask if x < 22 and ((x - 2, y - 2) not in mask)}, light)
    paint(img, {(x, y) for x, y in mask if x > 30 and ((x + 4, y - 1) not in mask)}, deep)
    paint(img, edge(mask) & rect_set(0, 0, 48, 48), OUTLINE)
    # arm seams
    paint(img, both(line_set((13, 42), (12, 45), (12, 47))) & mask, deep)


SLATE_CLOTH = ('#37576a', '#1b3644', '#0c1f29')
WHITE_CLOTH = ('#ffffff', '#eef4f6', '#b8ccd6')


def outfit(img, kind, p, skin):
    """Returns nothing: paints shoulders, neck and collar."""
    light, mid, deep = SKINS[skin]
    neck = p.get('neck', 5)
    mask = shoulders(img, p.get('broad', 0))
    neck_set = rect_set(24 - neck, 30, neck * 2, 9)
    ramps = {'jacket': (SHIRT[0], SHIRT[1], SHIRT[2]), 'jersey': (SHIRT[0], SHIRT[1], SHIRT[2]),
             'suit': SLATE_CLOTH, 'coat': WHITE_CLOTH, 'apron': ('#dd3333', '#9c1f2c', '#8e0f24'),
             'olive': ('#77993a', '#58771e', '#3a5011'), 'ivory': ('#fbf4d8', '#ebd999', '#c3aa55'),
             'wine': ('#dd3333', '#9c1f2c', '#5c2f00'), 'teal': ('#86b7a2', '#075a49', '#0c1f29'),
             'blue': ('#5fb0e4', '#1a5189', '#1b3644'), 'brown': ('#c9854c', '#8a5030', '#4f2c1e'),
             'grey': ('#c9c5bd', '#85828e', '#4a4855'), 'orange': ('#d57f24', '#b85e00', '#7a3e00')}
    base = kind.split(':')
    style, ramp_name = base[0], base[1] if len(base) > 1 else base[0]
    ramp = p.get('cloth') or ramps.get(ramp_name, ramps['grey'])
    cloth(img, mask, ramp)
    paint(img, edge(neck_set) & rect_set(0, 30, 48, 8), OUTLINE)
    paint(img, neck_set, mid)
    paint(img, {(x, y) for x, y in neck_set if x < 24 - neck + 2 and y > 34}, light)
    paint(img, {(x, y) for x, y in neck_set if y <= p.get('chin', 34) + 2}, deep if skin != 3 else '#472a22')

    if style == 'jacket':          # club track jacket: standing collar in the trim, zipper
        collar = poly_set([(17, 37), (20, 36), (23, 41), (21, 43)])
        for c in (collar, mx(collar)):
            paint(img, edge(c), OUTLINE)
        shade(img, collar, TRIM, dark=(1, 2))
        shade(img, mx(collar), (TRIM[1], TRIM[1], TRIM[2]))
        paint(img, poly_set([(22, 39), (26, 39), (24, 42)]), mid)
        paint(img, line_set((23, 42), (23, 47)), SHIRT[2])
        paint(img, line_set((24, 42), (24, 47)), SHIRT[0])
        paint(img, {(23, 43), (24, 43), (23, 44)}, '#b8ccd6')
        paint(img, both(line_set((8, 44), (14, 40))) & mask, TRIM[0])
    elif style == 'jersey':        # v neck shirt
        v = poly_set([(19, 37), (29, 37), (24, 43)])
        paint(img, v, TRIM[0])
        paint(img, poly_set([(20.5, 37), (27.5, 37), (24, 40.5)]), mid)
        paint(img, edge(v) - neck_set, OUTLINE)
        paint(img, both(line_set((9, 45), (16, 39))) & mask, TRIM[0])
        paint(img, both(line_set((9, 46), (17, 39))) & mask, TRIM[2])
    elif style == 'polo':
        v = poly_set([(20, 37), (28, 37), (24, 42)])
        paint(img, v, mid)
        flap = poly_set([(17, 36), (21, 37), (24, 42), (19, 43), (16, 39)])
        for f in (flap, mx(flap)):
            paint(img, edge(f), OUTLINE)
            shade(img, f, ramp, dark=(1, 1))
        paint(img, {(23, 44), (23, 46)}, '#fbf4d8')
    elif style == 'suit':
        shirt = poly_set([(18, 37), (30, 37), (24, 48)])
        paint(img, shirt, '#fbf4d8')
        paint(img, {q for q in shirt if q[0] > 26}, '#ebd999')
        tie = p.get('tie', ('#dd3333', '#9c1f2c'))
        knot = poly_set([(22, 38), (26, 38), (25, 41), (23, 41)])
        blade = poly_set([(23, 41), (25, 41), (26.5, 48), (21.5, 48)])
        paint(img, edge(knot | blade), OUTLINE)
        paint(img, knot | blade, tie[0])
        paint(img, {q for q in (knot | blade) if q[0] >= 24}, tie[1])
        lapel = poly_set([(17, 37), (19.5, 37), (23, 48), (18, 48), (19, 43), (15, 42)])
        for f in (lapel, mx(lapel)):
            paint(img, edge(f), OUTLINE)
            paint(img, f, ramp[0] if f is lapel else ramp[1])
        collar = poly_set([(19, 36), (22, 36), (23, 39), (20, 40)])
        for f in (collar, mx(collar)):
            paint(img, edge(f) - neck_set, OUTLINE)
            paint(img, f, '#ffffff')
        if p.get('pin'):
            paint(img, {(34, 43), (33, 44), (34, 44), (35, 44), (34, 45)}, '#ffd21f')
    elif style == 'coat':          # white coat over a coloured shirt
        inner = poly_set([(19, 37), (29, 37), (26, 48), (22, 48)])
        paint(img, inner, '#075a49')
        paint(img, {q for q in inner if q[0] < 23}, '#86b7a2')
        lapel = poly_set([(17, 37), (19, 37), (22, 48), (17, 48), (18, 43), (14, 42)])
        for f in (lapel, mx(lapel)):
            paint(img, edge(f), '#7f9aac')
            paint(img, f, '#ffffff' if f is lapel else '#eef4f6')
        paint(img, rect_set(32, 44, 5, 1), '#556b80')
        paint(img, line_set((33, 41), (33, 43)), '#1a5189')
        paint(img, line_set((35, 42), (35, 43)), '#dd3333')
    elif style == 'apron':         # blouse with a red apron and its straps
        cloth(img, mask, ramps[p.get('under', 'ivory')])
        paint(img, edge(neck_set) & rect_set(0, 30, 48, 8), OUTLINE)
        paint(img, neck_set, mid)
        paint(img, {(x, y) for x, y in neck_set if y <= p.get('chin', 34) + 2}, deep if skin != 3 else '#472a22')
        scoop = ellipse_set(24, 37, 6, 3.4) & rect_set(0, 37, 48, 6)
        paint(img, edge(scoop) - neck_set, OUTLINE)
        paint(img, scoop, mid)
        bib = poly_set([(17, 43), (31, 43), (33, 48), (15, 48)])
        strap = line_set((15, 38), (18, 43)) | line_set((16, 38), (19, 43))
        paint(img, edge(bib), OUTLINE)
        paint(img, bib, ramp[1])
        paint(img, {q for q in bib if q[0] < 20}, ramp[0])
        paint(img, both(strap), ramp[1])
        paint(img, line_set((17, 44), (30, 44)), '#fbf4d8')
    elif style == 'tee':           # round neck
        ring = ellipse_set(24, 37, 7, 4) & rect_set(0, 37, 48, 8)
        paint(img, ring, ramp[2])
        paint(img, ellipse_set(24, 37, 5.5, 2.6) & rect_set(0, 37, 48, 8), mid)
    return mask


# ---------------------------------------------------------------- putting a person together
def bust(p, expr='neutral', blink=False, bob=0):
    """expr: neutral, happy, angry, worried or talk (mouth open)."""
    img = canvas(W, H)
    skin = p['skin']
    top = p.get('top', 8)
    ramp = HAIRS[p['hair']]
    hair = p.get('style')
    if hair and hair.back:
        hair.back(img, ramp, top)
    outfit(img, p['body'], p, skin)
    if p.get('under_head'):
        p['under_head'](img, ramp, top)
    mask, chin = face(img, p, expr, top, skin)
    if p.get('stubble'):
        st = {q for q in mask if q[1] >= top + 20 and (q[0] + q[1]) % 2 == 0 and not (19 <= q[0] <= 28 and
              q[1] <= top + 25)}
        paint(img, st, p['stubble'])
    if p.get('beard'):
        p['beard'](img, ramp, top, mask)
    ey, mouth_y = features(img, p, expr, top, skin, blink)
    if p.get('moustache'):
        p['moustache'](img, ramp, mouth_y - 2)
    if hair and hair.front:
        hair.front(img, ramp, top, mask)
    for extra in p.get('extras', ()):
        extra(img, p, expr, top)
    if expr == 'worried':          # a drop of sweat on the temple, read at a glance
        drop = {(35, top + 8), (35, top + 9), (34, top + 10), (35, top + 10), (36, top + 10), (34, top + 11),
                (35, top + 11), (36, top + 11), (35, top + 12)}
        paint(img, edge(drop), OUTLINE)
        paint(img, drop, '#7cc6ea')
        paint(img, {(34, top + 11), (35, top + 9)}, '#ffffff')
    # outline of everything against the background
    alpha = img.getchannel('A').load()
    for y in range(H):
        for x in range(W):
            if not alpha[x, y] and any(0 <= a < W and 0 <= b < H and img.getpixel((a, b))[3] == 255 and
                                       img.getpixel((a, b)) != col(OUTLINE)
                                       for a, b in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1))):
                img.putpixel((x, y), col(OUTLINE))
    return img
