"""Hand drawn heads. Skin s S z and hair h H j are key colours, so the game recolours them."""
from season.people48 import COACHES

from .common import HAIRS, OUTLINE, SKINS, canvas, col, edge, ellipse_set, line_set, paint, poly_set, rect_set, stamp_map
from .fig import HAIR, SKIN, TRIM

COLOURS = {'o': OUTLINE, 's': SKIN[0], 'S': SKIN[1], 'z': SKIN[2], 'h': HAIR[0], 'H': HAIR[1], 'j': HAIR[2],
           'w': '#ffffff', 'g': '#ffffff', 'e': '#241a2c', 'f': '#f4f1dc', 'm': '#4f2c1e', 'd': '#dd3333',
           'b': '#9ad3ee'}


def picture(rows):
    img = canvas(len(rows[0]), len(rows))
    for r in rows:
        assert len(r) == len(rows[0]), r
    stamp_map(img, rows, 0, 0, COLOURS)
    return img


FRONT = [
    ".......ooooooo.......",
    ".....oohhhhhhhoo.....",
    "....ohhhhhhhhhHHo....",
    "...ohhhhhhhhHHHHHo...",
    "..ohhhhhhHHHHHHHHHo..",
    "..ohhHHHHHHHHHHHHHo..",
    "..oHHHHsHHHHssHHHHo..",
    "..oHHssssssssssSHHo..",
    "..oHsssssssssssSSHo..",
    "..oHssssssssssssSHo..",
    ".ossssssssssssssSSSo.",
    "oszssssssssssssssSzSo",
    "oszssssssssssssssSzSo",
    ".osssssssssssssssSSo.",
    "..osssssssssssssSSo..",
    "..ossssssssssssSSSo..",
    "...ossssssssssSSSo...",
    "....ossssssssSSSo....",
    ".....oosssssSSoo.....",
    ".......ooooooo.......",
]

# features: (rows, x, y)
BROWS = {
    'focus': [(["jj...", "..jjj"], 4, 8), (["...jj", "jjj.."], 12, 8)],
    'calm': [(["jjjj"], 5, 8), (["jjjj"], 12, 8)],
    'up': [(["..jj", "jj.."], 5, 8), (["jj..", "..jj"], 12, 8)],       # worried
    'high': [(["jjjj"], 5, 7), (["jjjj"], 12, 7)],
}
EYES = {
    'open': [(["wge", "wee", "wee"], 5, 10), (["gew", "eew", "eew"], 13, 10)],
    'wide': [(["www", "wge", "wee", "www"], 5, 10), (["www", "gew", "eew", "www"], 13, 10)],
    'shut': [(["e..e", ".ee."], 5, 11), (["e..e", ".ee."], 12, 11)],
    'happy': [([".ee.", "e..e"], 5, 11), ([".ee.", "e..e"], 12, 11)],
}
NOSE = [(["S..", "SzS"], 10, 13)]
MOUTHS = {
    'line': [(["zzzzz"], 8, 16)],
    'grit': [(["ooooooo", "offfffo", "ooooooo"], 7, 15)],
    'shout': [(["ooooooo", "offfffo", "ommmmmo", ".odddo.", "..ooo.."], 7, 15)],
    'smile': [(["o.....o", ".ooooo."], 7, 15)],
    'grin': [(["ooooooo", "offfffo", ".offfo.", "..ooo.."], 7, 15)],
    'sad': [(["..ooo..", ".o...o."], 7, 16)],
    'o': [([".oo.", "ommo", "ommo", ".oo."], 9, 15)],
}
FACES = {  # brows, eyes, mouth
    'focus': ('focus', 'open', 'line'), 'calm': ('calm', 'open', 'line'), 'grit': ('focus', 'open', 'grit'),
    'shout': ('focus', 'wide', 'shout'), 'yell': ('high', 'shut', 'shout'), 'joy': ('high', 'happy', 'grin'),
    'smile': ('calm', 'happy', 'smile'), 'sad': ('up', 'shut', 'sad'), 'shock': ('high', 'wide', 'o'),
    'glum': ('up', 'open', 'sad'),
}


def front(face='focus', shape=1, coach=None, pencil=False):
    """pencil: Astolfo's thin moustache, in the hair's dark key; the mouth drops a row to make room."""
    if coach:
        return _coach_front(coach, face)
    img = _front_hair(shape) if shape != 1 else picture(FRONT)
    off = (PAD_X, PAD_Y) if shape != 1 else (0, 0)
    brows, eyes, mouth = FACES[face]
    for rows, x, y in BROWS[brows] + EYES[eyes] + NOSE:
        stamp_map(img, rows, x + off[0], y + off[1], COLOURS)
    for rows, x, y in MOUTHS[mouth]:
        if pencil and mouth == 'smile':        # a soft lip, so that the moustache is the one dark line
            rows = [".z...z.", "..zzz.."]
        stamp_map(img, rows, x + off[0], y + off[1] + (1 if pencil else 0), COLOURS)
    if pencil:
        stamp_map(img, ["jj.jj"], 8 + off[0], 15 + off[1], COLOURS)
    return img


BACK = [
    ".........oooooooooo.........",
    "......ooohhhhhhhhhhooo......",
    ".....ohhhhhhhhhhhhhhHHo.....",
    "....ohhhhhhhhhhhhhhHHHHo....",
    "...ohhhhhhhhhhhhhhHHHHHHo...",
    "..ohhhhhhhhhhhhhHHHHHHHHHo..",
    "..ohhhhhhhhhhhHHHHHHHHHHHo..",
    ".ohhhhhhhhhHHHHHHHHHHHHHHjo.",
    ".ohhhhhhHHHHHHHHHHHHHHHHjjo.",
    ".ohhhhHHHHHHHHHHHHHHHHHjjjo.",
    ".ohHHHHHHHHHHHHHHHHHHHjjjjo.",
    "ooHHHHHHHHHHHHHHHHHHHjjjjjoo",
    "osoHHHHHHHHHHHHHHHHHjjjjjozo",
    "osSoHHHHHHHHHHHHHHHjjjjjoSzo",
    "osSzoHHHHHHHHHHHHHjjjjjozSzo",
    "osSzoHHHHHHHHHHHHjjjjjjozSzo",
    ".oSSoHHHHHHHHHHHjjjjjjjozzo.",
    "..ooooHHHHHHHHHjjjjjjjoooo..",
    "......oHHHHHHHjjjjjjjo......",
    ".......oSHHjjjjjjjjSzo......",
    "........osSSjjjjSSzzo.......",
    "........ossssSSSSSzzo.......",
    "........osssSSSSSSzzo.......",
    "........ossssSSSSzzzo.......",
]

SIDE = [  # facing right
    "......oooooo.......",
    "....oohhhhhhoo.....",
    "...ohhhhhhhhhHo....",
    "..ohhhhhhhHHHHHo...",
    ".ohhhhhHHHHHHHHHo..",
    ".ohHHHHHHHHHHHHHo..",
    "ohHHHHHHHHsssssSo..",
    "ohHHHHHHssssjjjso..",
    "oHHHHHHsssssssssso.",
    "oHHHHoszsssssegsso.",
    "oHHHoszSosssseeso..",
    ".oHHoszSosssssssso.",
    ".ojjjosossssssssSso",
    "..ojjjoSsssssssSoo.",
    "...ooosssssssssso..",
    "....oSsssssssoooo..",
    "....oSSsssssssso...",
    ".....oSSsssssso....",
    "......ooSSSSoo.....",
    "........oooo.......",
]


# ---------------------------------------------------------------- hair shapes and coaches
# Every head is the base skull with a hairdo on a wider canvas: the padding is the same on opposite
# sides, so the centre (what Pen.stamp places) never moves.
PAD_X, PAD_Y = 7, 9
SHAPES = 4          # 1 short, 2 curly, 3 shaved, 4 tied back
FACE_FRONT = [(3, 11), (4, 8), (8, 6), (13, 6), (17, 8), (18, 11), (18, 20), (3, 20)]
RAMP = (HAIR[0], HAIR[1], HAIR[2])


def _bald(rows):
    return [r.translate(str.maketrans('hHj', 'sSz')) for r in rows]


def _canvas(rows):
    img = canvas(len(rows[0]) + 2 * PAD_X, len(rows) + 2 * PAD_Y)
    stamp_map(img, rows, PAD_X, PAD_Y, COLOURS)
    return img


def _at(mask):
    return {(x + PAD_X, y + PAD_Y) for x, y in mask}


def _put(img, mask, colour):
    paint(img, {(x, y) for x, y in _at(mask) if 0 <= x < img.width and 0 <= y < img.height}, colour)


def _mass(img, mask, ramp=RAMP, strands=True):
    """A body of hair: lit on the upper left, dark on the lower right, outlined against the air."""
    mask = {(x, y) for x, y in mask if -PAD_X < x + 1 and x < img.width - PAD_X - 1
            and -PAD_Y < y + 1 and y < img.height - PAD_Y - 1}
    if not mask:
        return
    xs, ys = [x for x, _ in mask], [y for _, y in mask]
    cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
    rx, ry = max(1, (max(xs) - min(xs)) / 2), max(1, (max(ys) - min(ys)) / 2)
    empty = {q for q in _at(mask) if img.getpixel(q)[3] == 0}
    for x, y in mask:
        v = (x - cx) / rx * 0.8 + (y - cy) / ry
        c = ramp[0] if v < -0.55 else ramp[2] if v > 0.5 else ramp[1]
        if strands and (x * 3 + y) % 11 == 0:
            c = ramp[2] if c == ramp[1] else ramp[1]
        img.putpixel((x + PAD_X, y + PAD_Y), col(c))
    for x, y in empty:
        if any(img.getpixel((x + i, y + j))[3] == 0 for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1))):
            img.putpixel((x, y), col(OUTLINE))


def _bumps(points, r):
    out = set()
    for x, y in points:
        out |= ellipse_set(x, y, r, r)
    return out


def _line(img, points, colour):
    for a, b in zip(points, points[1:]):
        _put(img, line_set(a, b), colour)


def _front_hair(shape):
    """The keeper from the front in one of the four hair shapes."""
    face = poly_set(FACE_FRONT)
    if shape == 1:
        return _canvas(FRONT)
    if shape == 2:
        img = _canvas(FRONT)
        mass = ellipse_set(10.5, 4, 11.5, 7) | _bumps([(1, 5), (3, 1), (7, -1), (11, -2), (15, -1), (19, 2), (21, 6),
                                                       (20, 10), (1, 10)], 3)
        _mass(img, mass - face)
        return img
    if shape == 3:
        img = _canvas(_bald(FRONT))
        crown = {(x, y) for x, y in ellipse_set(10.5, 7, 9, 6.5) if y <= 5}
        _put(img, crown, RAMP[1])
        _put(img, {(x, y) for x, y in crown if y == 5 or x < 4 or x > 16} & {(x, y) for x, y in crown
                                                                             if (x + y) % 2}, SKIN[2])
        return img
    img = _canvas(FRONT)
    _mass(img, poly_set([(17, 3), (22, 5), (24, 10), (23.5, 17), (21, 22), (19.5, 18), (20.5, 12), (18, 8)]))
    _put(img, line_set((18, 4), (20, 7)) | line_set((19, 4), (21, 7)), '#ffd21f')
    _mass(img, poly_set([(2, 6), (8, 3), (17, 4), (19, 9), (15, 7), (9, 6), (3, 9)]))
    return img


def _back_hair(shape):
    if shape == 1:
        return _canvas(BACK)
    if shape == 2:
        img = _canvas(BACK)
        mass = ellipse_set(13.5, 8.5, 15, 10) | _bumps([(1, 9), (2, 3), (7, -1), (13, -2), (19, -1), (25, 3), (27, 9),
                                                        (25, 14), (2, 14)], 3.6)
        _mass(img, {(x, y) for x, y in mass if y <= 19})
        return img
    if shape == 3:
        img = _canvas(_bald(BACK))
        scalp = {(x, y) for x, y in ellipse_set(13.5, 10, 11.5, 9.5) if y <= 17}
        for x, y in scalp:
            fade = y > 12 or (x < 5 or x > 22) and y > 8
            if not fade or (x + y) % 2 == 0:
                _put(img, {(x, y)}, RAMP[1] if x + y < 30 else RAMP[2])
        _put(img, line_set((7, 5), (11, 3)), RAMP[0])
        _put(img, line_set((9, 19), (18, 19)), SKIN[2])          # the fold of the neck
        return img
    img = _canvas(BACK)
    tail = poly_set([(10.5, 11), (17, 11), (19.5, 17), (18.5, 25), (15, 31), (12, 27), (9, 19)])
    _put(img, {q for q in _bumps(list(tail), 1.2) if q[1] > 12}, OUTLINE)
    _mass(img, tail)
    _put(img, {(x, y) for x, y in tail if 11 <= y <= 13}, TRIM[0])
    _put(img, line_set((11, 13), (16, 13)), TRIM[2])
    return img


# skin and hair ramps as in the portraits (season/people48.py), by coach id
def coach_look(n):
    who = COACHES[n - 1]
    return SKINS[who['skin']], HAIRS[who['hair']]


WOMEN = (1, 3, 5, 7)


def _coach_front(n, face):
    window = poly_set(FACE_FRONT)
    bald = n in (4, 6)
    img = _canvas(_bald(FRONT) if bald else FRONT)
    # the hairdo
    if n == 1:
        _mass(img, poly_set([(17, 3), (23, 6), (25, 13), (23, 20), (20, 23), (20.5, 17), (21, 11), (18, 8)]))
        _mass(img, poly_set([(2, 7), (8, 3), (17, 4), (19, 9), (15, 7), (10, 6.5), (3, 10)]))
        _put(img, line_set((18, 4), (20, 7)) | line_set((19, 4), (21, 7)), TRIM[0])
    elif n == 2:
        _line(img, [(7, 2), (8, 6)], RAMP[2])
        _line(img, [(9, 3), (13, 2), (17, 5)], RAMP[0])
    elif n == 3:
        mass = ellipse_set(10.5, 4, 11, 6) | _bumps([(1, 8), (3, 3), (7, 0), (11, -1), (15, 0), (19, 3), (20, 8),
                                                    (0, 12), (21, 12)], 2.8)
        _mass(img, mass - window)
    elif n == 4:
        top = {(x, y) for x, y in ellipse_set(10.5, 6, 8.5, 5.8) if y <= 4}
        _mass(img, top, strands=False)
        beard = poly_set([(2, 12), (4, 12), (5, 15), (8, 16), (13, 16), (16, 15), (17, 12), (19, 12), (18, 16),
                          (15, 19), (12, 20), (9, 20), (6, 19), (3, 16)])
        _put(img, beard, RAMP[1])
        _put(img, {(x, y) for x, y in beard if (x + y) % 3 == 0}, RAMP[2])
    elif n == 5:
        left = poly_set([(-1, 7), (1, 2), (4, 3), (4, 16), (5, 19), (1, 20), (-1, 17)])
        right = {(20 - x, y) for x, y in left}
        cap = ellipse_set(10.5, 5, 11.5, 6.5) - window
        fringe = poly_set([(2, 4), (18, 4), (18.5, 9), (15, 7.5), (12, 8.5), (8, 7.5), (5, 8.5), (2, 10)])
        _mass(img, cap | left | right | fringe)
        _put(img, {(16, 5), (17, 5), (16, 6), (17, 6)}, '#ffd21f')          # the hair clip
    elif n == 6:
        tuft = poly_set([(0, 8), (2, 6), (3.5, 8), (3, 13), (1.5, 15), (0, 12)])
        _mass(img, tuft | {(20 - x, y) for x, y in tuft}, strands=False)
        _put(img, {(6, 3), (7, 2), (8, 2), (7, 3)}, '#ffdcbc')               # shine on the scalp
    elif n == 7:
        _mass(img, ellipse_set(10.5, -1.5, 6, 3.8))
        _put(img, line_set((6, 1), (15, 1)), '#ffd21f')
        for x0 in (-2, 20):
            braid = {(x, y) for y in range(7, 27) for x in range(x0 + (y // 2) % 2, x0 + 3 + (y // 2) % 2)}
            _mass(img, braid, strands=False)
            _put(img, {(x, y) for x, y in braid if y % 4 == 0}, RAMP[2])
            _put(img, {(x0 + 1, 27), (x0 + 2, 27)}, '#ffd21f')
    else:
        twists = [(2, 6), (4, 3), (7, 1), (11, 0), (15, 1), (17, 3), (19, 6), (6, 4), (10, 3), (14, 4)]
        _mass(img, _bumps(twists, 2.3) - window, strands=False)
        for x, y in twists:
            _put(img, {(x - 1, y - 1), (x, y - 1)}, RAMP[0])
            _put(img, {(x + 1, y + 1)}, RAMP[2])
    # the face
    brows, eyes, mouth = FACES[face]
    for rows, x, y in BROWS[brows] + EYES[eyes] + NOSE + MOUTHS[mouth]:
        stamp_map(img, rows, x + PAD_X, y + PAD_Y, COLOURS)
    who = COACHES[n - 1]
    if n in WOMEN:
        if eyes in ('open', 'wide'):
            _put(img, {(4, 10), (16, 10), (4, 9), (16, 9)}, '#241a2c')
        _put(img, {(9, 17), (10, 17), (11, 17)} if mouth in ('smile', 'line') else set(), who.get('lip', '#b85a36'))
    # glasses, earrings, whiskers
    if n == 3:
        for cx in (6, 14):
            _put(img, ellipse_set(cx + 0.5, 11.5, 3.6, 3.4) - ellipse_set(cx + 0.5, 11.5, 2.4, 2.2), '#4f2c1e')
        _put(img, line_set((10, 11), (11, 11)), '#4f2c1e')
        _put(img, {(-1, 14), (-1, 15), (21, 14), (21, 15)}, '#ffd21f')
    if n == 6:
        for x0 in (3, 12):
            box = rect_set(x0, 9, 7, 5)
            _put(img, edge(box), '#1a5189')
        _put(img, line_set((10, 10), (11, 10)), '#1a5189')
    if n in (2, 6):
        tash = line_set((7, 15), (9, 14), (11, 14), (13, 15))
        _put(img, tash | {(8, 15), (9, 15), (11, 15), (12, 15)}, RAMP[1])
        _put(img, {(6, 16), (14, 16), (10, 15)}, RAMP[2])
        if n == 6:
            _put(img, {(5, 15), (15, 15), (7, 14), (13, 14)}, RAMP[1])
    if n == 7:
        for x in (-1, 19):
            _put(img, ellipse_set(x + 1, 16, 2.2, 2.4) - ellipse_set(x + 1, 16, 1.1, 1.3), '#ffd21f')
    if n == 8:
        _put(img, poly_set([(8, 18), (13, 18), (12, 20), (9, 20)]), RAMP[1])
        _put(img, {(10, 19), (11, 19)}, RAMP[2])
    return img


def _coach_side(n, face):
    """Facing the screen's right."""
    bald = n in (4, 6)
    img = _canvas(_bald(SIDE) if bald else SIDE)
    if n == 1:
        _mass(img, poly_set([(2, 5), (-3, 8), (-5, 14), (-4, 21), (-1, 25), (-1, 18), (0, 13), (3, 10)]))
        _put(img, line_set((0, 7), (2, 10)) | line_set((-1, 7), (1, 10)), TRIM[0])
    elif n == 3:
        mass = ellipse_set(7.5, 4.5, 9, 6) | _bumps([(0, 7), (1, 3), (5, 0), (9, -1), (13, 1), (16, 4), (0, 11),
                                                    (1, 14)], 2.8)
        _mass(img, mass - poly_set([(9, 7), (13, 5), (19, 6), (19, 20), (8, 20), (8, 12), (5, 11), (6, 8)]))
    elif n == 4:
        _mass(img, {(x, y) for x, y in ellipse_set(9, 7, 8, 7) if y <= 4}, strands=False)
        beard = poly_set([(7, 12), (9, 13), (11, 15), (16, 15.5), (17, 17), (14, 19.5), (10, 18.5), (7.5, 16)])
        _put(img, beard, RAMP[1])
        _put(img, {(x, y) for x, y in beard if (x + y) % 3 == 0}, RAMP[2])
    elif n == 5:
        face_cut = poly_set([(10, 7), (13, 6), (19, 7), (19, 20), (8, 20), (8, 16)])
        mass = ellipse_set(7.5, 6, 9.5, 7) | poly_set([(-1, 6), (7, 6), (9, 17), (4, 20), (-1, 17)])
        _mass(img, mass - face_cut)
        _mass(img, poly_set([(9, 2), (16, 4), (17.5, 8), (14, 7), (11, 8)]))
        _put(img, {(6, 5), (7, 5), (6, 6), (7, 6)}, '#ffd21f')
    elif n == 6:
        _mass(img, poly_set([(0, 7), (3, 6), (5, 9), (5, 14), (2, 15), (0, 12)]), strands=False)
        _put(img, {(6, 3), (7, 2), (8, 2), (7, 3)}, '#ffdcbc')
    elif n == 7:
        _mass(img, ellipse_set(6, -1, 5, 3.6))
        _put(img, line_set((3, 2), (10, 2)), '#ffd21f')
        braid = {(x, y) for y in range(9, 27) for x in range((y // 2) % 2, 4 + (y // 2) % 2)}
        _mass(img, braid, strands=False)
        _put(img, {(x, y) for x, y in braid if y % 4 == 0}, RAMP[2])
        _put(img, {(1, 27), (2, 27)}, '#ffd21f')
    elif n == 8:
        twists = [(1, 9), (1, 5), (4, 2), (8, 0), (12, 1), (15, 4), (5, 5), (10, 4)]
        _mass(img, _bumps(twists, 2.4), strands=False)
        for x, y in twists:
            _put(img, {(x - 1, y - 1), (x, y - 1)}, RAMP[0])
            _put(img, {(x + 1, y + 1)}, RAMP[2])
    # expression, as on the plain head
    if face == 'sad':
        stamp_map(img, ["sss", "ooo"], 13 + PAD_X, 9 + PAD_Y, {'s': SKIN[0], 'o': OUTLINE})
        stamp_map(img, ["ooo", "o.."], 13 + PAD_X, 15 + PAD_Y, {'o': OUTLINE})
    elif face == 'smile':
        stamp_map(img, ["...o", "ooo."], 12 + PAD_X, 14 + PAD_Y, {'o': OUTLINE})
    if n in WOMEN:
        _put(img, {(16, 9), (16, 10)}, '#241a2c')
        _put(img, {(15, 16), (16, 16)}, COACHES[n - 1].get('lip', '#b85a36'))
    if n == 3:
        _put(img, ellipse_set(15, 11, 3.2, 3) - ellipse_set(15, 11, 2, 1.8), '#4f2c1e')
        _put(img, line_set((7, 10), (12, 10)), '#4f2c1e')
        _put(img, {(7, 14), (7, 15)}, '#ffd21f')
    if n == 6:
        _put(img, edge(rect_set(12, 8, 7, 5)), '#1a5189')
        _put(img, line_set((7, 10), (11, 10)), '#1a5189')
    if n in (2, 6):
        _put(img, line_set((13, 15), (14, 14), (17, 13)) | {(14, 15), (15, 14), (16, 14), (17, 14)}, RAMP[1])
        if n == 6:
            _put(img, {(12, 14), (18, 12), (13, 16)}, RAMP[1])
    if n == 7:
        _put(img, ellipse_set(7, 15, 2.2, 2.4) - ellipse_set(7, 15, 1.1, 1.3), '#ffd21f')
    if n == 8:
        _put(img, poly_set([(13, 17), (16.5, 17), (15, 20), (13, 19)]), RAMP[1])
    return img


def back(shape=1):
    return _back_hair(shape)


def side(face='calm', coach=None):
    if coach:
        return _coach_side(coach, face)
    img = picture(SIDE)
    if face == 'sad':                       # lowered lid and a mouth turned down
        stamp_map(img, ["sss", "ooo"], 13, 9, {'s': SKIN[0], 'o': OUTLINE})
        stamp_map(img, ["ooo", "o.."], 13, 15, {'o': OUTLINE})
    elif face == 'smile':
        stamp_map(img, ["...o", "ooo."], 12, 14, {'o': OUTLINE})
    return img
