"""Small signs in ASCII: promotion and relegation, confidence faces and player status. Every state has a
shape of its own besides the colour."""
from .common import canvas, col
from draw import SHIRT, TRIM
from pix import art

# o outline, w white, f field, W warn, y tan, d danger, r red, g green, G dark green, b blue, l light blue,
# s silver, k dark grey, n brown, N siena, 1..3 club shirt light/mid/dark
C = {'o': '#17121f', 'w': '#ffffff', 'f': '#fbf4d8', 'W': '#ffd21f', 'y': '#c3aa55', 'Y': '#d57f24',
     'd': '#8e0f24', 'r': '#dd3333', 'R': '#ff7a66', 'g': '#53a446', 'G': '#075a49', 'm': '#86e3bd', 'b': '#1a5189',
     'l': '#7cc6ea', 's': '#b8ccd6', 'S': '#7f9aac', 'k': '#34313f', 'K': '#6d6a7e', 'n': '#8a5030',
     'N': '#b85e00', '1': SHIRT[0], '2': SHIRT[1], '3': SHIRT[2], 't': TRIM[0]}


def a(rows):
    return art(rows, C)


STATUS = {
    'injured': [            # the medical bag of the home screen
        '............',
        '....oooo....',
        '...o....o...',
        '.oooooooooo.',
        'owwwwggwwwwo',
        'owwwwggwwwso',
        'owwggggggwso',
        'owwggggggwso',
        'owwwwggwwwso',
        'owwwwggwwsso',
        'osssssssssso',
        '.oooooooooo.',
    ],
    'suspended': [          # a red card struck through
        '..ooooooo...',
        '.orRrrrrro..',
        '.oRrrrrrdo..',
        '.orrrrrrdo..',
        '.orwwrwwdo..',
        '.orrwwwrdo..',
        '.orrrwrrdo..',
        '.orrwwwrdo..',
        '.orwwrwwdo..',
        '.orrrrrrdo..',
        '.oddddddoo..',
        '..ooooooo...',
    ],
    'yellow-1': [
        '............',
        '...ooooo....',
        '..offWWWo...',
        '..ofWWWYo...',
        '..oWWWWYo...',
        '..oWWWWYo...',
        '..oWWWWYo...',
        '..oWWWWYo...',
        '..oWWWWYo...',
        '..oYYYYYo...',
        '...ooooo....',
        '............',
    ],
    'yellow-2': [
        '............',
        '.....ooooo..',
        '....offWWWo.',
        '.ooooofWWYo.',
        'offWWWoWWYo.',
        'ofWWWYoWWYo.',
        'oWWWWYoWWYo.',
        'oWWWWYoWWYo.',
        'oWWWWYoYYYo.',
        'oWWWWYoooo..',
        'oYYYYYo.....',
        '.ooooo......',
    ],
    'yellow-3': [
        '......ooooo.',
        '.....offWWWo',
        '...ooooofWYo',
        '..offWWWoWYo',
        'oooooofWoWYo',
        'offWWWoWoWYo',
        'ofWWWYoWoWYo',
        'oWWWWYoWoYYo',
        'oWWWWYoYooo.',
        'oWWWWYooo...',
        'oYYYYYo.....',
        '.ooooo......',
    ],
    'tired': [              # a battery lying down, one red bar left
        '............',
        '............',
        'oooooooooo..',
        'owwwwwwwwo..',
        'orrwwwwwwooo',
        'orrwwwwwwoko',
        'orrwwwwwwoko',
        'orrwwwwwwooo',
        'osssssssso..',
        'oooooooooo..',
        '............',
        '............',
    ],
    'morale-low': [
        '...oooooo...',
        '..orrrrrro..',
        '.orRRrrrrro.',
        'orrrrrrrrrro',
        'orroorroorro',
        'orroorroorro',
        'orrrrrrrrrro',
        'orrroooorrro',
        'orrorrrrorro',
        '.orrrrrrrro.',
        '..orrrrrro..',
        '...oooooo...',
    ],
    'morale-mid': [
        '...oooooo...',
        '..oWWWWWWo..',
        '.oWffWWWWWo.',
        'oWWWWWWWWWWo',
        'oWWooWWooWWo',
        'oWWooWWooWWo',
        'oWWWWWWWWWWo',
        'oWWWWWWWWWWo',
        'oWWooooooWWo',
        '.oWWWWWWWWo.',
        '..oWWWWWWo..',
        '...oooooo...',
    ],
    'morale-high': [
        '...oooooo...',
        '..oggggggo..',
        '.ogmmgggggo.',
        'oggggggggggo',
        'oggooggooggo',
        'ogoggooggogo',
        'oggggggggggo',
        'ogoooooooogo',
        'oggowwwwoggo',
        '.oggooooggo.',
        '..oggggggo..',
        '...oooooo...',
    ],
    'captain': [
        '............',
        '.oooooooooo.',
        'oWWWooooWWWo',
        'oWWooWWWoWWo',
        'oWWooWWWWWWo',
        'oWWooWWWWWWo',
        'oWWooWWWWWWo',
        'oWWooWWWoWWo',
        'oWWWooooWWYo',
        'oYYYYYYYYYYo',
        '.oooooooooo.',
        '............',
    ],
    'home': [
        '.....oo.....',
        '....orro....',
        '...orrrro.o.',
        '..orRrrrrodo',
        '.orRrrrrrrdo',
        'orRrrrrrrrro',
        'oooooooooooo',
        '.offfffffyo.',
        '.oflloonnyo.',
        '.oflloonnyo.',
        '.offfoonnyo.',
        '.oooooooooo.',
    ],
    'away': [               # the club bus
        '............',
        '.oooooooooo.',
        'o1111111111o',
        'ollollolloso',
        'ollollolloso',
        'o2222222222o',
        'otttttttttto',
        'o2222222222W',
        'o3333333333o',
        '.ookooooOko.',
        '..okk..okko.',
        '...oo...oo..',
    ],
    'form-win': [
        '..oooo..',
        '.oggggo.',
        'oggggwgo',
        'ogggwggo',
        'ogwwgggo',
        'oggwgggo',
        '.oggggo.',
        '..oooo..',
    ],
    'form-draw': [
        'oooooooo',
        'oyyyyyyo',
        'oyyyyyyo',
        'oywwwwyo',
        'oywwwwyo',
        'oyyyyyyo',
        'oyyyyyyo',
        'oooooooo',
    ],
    'form-loss': [
        '...oo...',
        '..orro..',
        '.owrrwo.',
        'orrwwrro',
        'orrwwrro',
        '.owrrwo.',
        '..orro..',
        '...oo...',
    ],
    'form-none': [
        '..oooo..',
        '.o....o.',
        'o......o',
        'o......o',
        'o......o',
        'o......o',
        '.o....o.',
        '..oooo..',
    ],
}
STATUS['away'] = [r.replace('O', 'o') for r in STATUS['away']]

BIG = {
    'calendar': [
        '................',
        '...oo......oo...',
        '.ooSsooooooSsoo.',
        'orrSsrrrrrrSsrro',
        'orrrrrrrrrrrrrro',
        'oddddddddddddddo',
        'ooooooooooooooo.',
        'offfffffffffffo.',
        'ofsofsofsofsoso.',
        'offfffffffffffo.',
        'ofsofsofrrfsoso.',
        'offffffforrfffo.',
        'ofsofsofsofsoso.',
        'offfffffffffyyo.',
        '.oooooooooooooo.',
        '................',
    ],
    'whistle': [
        '................',
        '..WWW...........',
        '.W...W..........',
        '.W...ooooooooo..',
        '..W.owwsssssssoo',
        '...oswssssssssSo',
        '..osssoooSSSSSSo',
        '.oswsoKKkoSooooo',
        '.osssoKkkoSo....',
        '.osssoKkkoSo....',
        '.osSsoooooSo....',
        '..oSSSSSSSo.....',
        '...oSSSSSo......',
        '....ooooo.......',
        '................',
        '................',
    ],
}

SIGNS = {
    'arrow-up': [
        '.....oo.....',
        '....ommo....',
        '...omggGo...',
        '..omggggGo..',
        '.omggggggGo.',
        'ooooggggoooo',
        '...oggggGo..',
        '...oggggGo..',
        '...oggggGo..',
        '...oGGGGGo..',
        '...ooooooo..',
        '............',
    ],
    'arrow-down': [
        '............',
        '...ooooooo..',
        '...oRrrrdo..',
        '...oRrrrdo..',
        '...oRrrrdo..',
        'ooooRrrroooo',
        '.oRrrrrrrdo.',
        '..oRrrrrdo..',
        '...oRrrdo...',
        '....oddo....',
        '.....oo.....',
        '............',
    ],
    'arrow-same': [
        '............',
        '............',
        '............',
        '.oooooooooo.',
        'offsssssssSo',
        'ossssssssSSo',
        'oSSSSSSSSSSo',
        '.oooooooooo.',
        '............',
        '............',
        '............',
        '............',
    ],
}


def banner(up):
    """32x32 pennant for the end of the season: green going up, red going down."""
    from .common import edge, paint, poly_set, rect_set
    img = canvas(32, 32)
    light, mid, deep = (('#53a446', '#075a49', '#0c1f29') if up else ('#dd3333', '#9c1f2c', '#5c2f00'))
    shield = poly_set([(3, 3), (29, 3), (29, 18), (24, 25), (16, 30), (8, 25), (3, 18)])
    paint(img, edge(shield), '#17121f')
    paint(img, shield, mid)
    paint(img, {q for q in shield if q[0] < 16 and q[1] < 16}, light)
    paint(img, {q for q in shield if (q[0] + 2, q[1] + 2) not in shield}, deep)
    arrow = poly_set([(16, 6), (25, 15), (20, 15), (20, 23), (12, 23), (12, 15), (7, 15)])
    if not up:
        arrow = {(x, 30 - y) for x, y in arrow}
    paint(img, edge(arrow), '#17121f')
    paint(img, arrow, '#fbf4d8')
    paint(img, {q for q in arrow if (q[0] + 1, q[1] + 1) not in arrow}, '#c3aa55')
    for x, y in ((6, 5), (7, 5), (8, 5), (6, 6), (6, 7)):
        img.putpixel((x, y), col('#ffffff'))
    return img


# ---------------------------------------------------------------- confidence faces
BOARD = [
    '................',
    '.....oooooo.....',
    '...ooHHHHHHoo...',
    '..oHhhhHHHHHHo..',
    '..oHhssssssHHo..',
    '.osHsssssssssso.',
    '.osssssssssssSo.',
    '.osssssssssssSo.',
    '.osssssssssssSo.',
    '..osssssssssSo..',
    '..osssssssssSo..',
    '...osssssssSo...',
    '....ooSSSSoo....',
    '...owwottowwo...',
    '..okwwwttwwwko..',
    '..okkkwttwkkko..',
]
CROWD = [
    '................',
    '.....oooooo.....',
    '...oo111222oo...',
    '..o1112tt2223o..',
    '..o2222222233o..',
    '.oooooooooooooo.',
    '.osssssssssssSo.',
    '.osssssssssssSo.',
    '.osssssssssssSo.',
    '..osssssssssSo..',
    '..osssssssssSo..',
    '...osssssssSo...',
    '....ooSSSSoo....',
    '...o11ssss23o...',
    '..o1112tt2223o..',
    '..o1122222233o..',
]
# rows 6 to 11 laid over the face, from furious to delighted
MOODS = {
    1: ['....oo....oo....',
        '......o..o......',
        '.....oo..oo.....',
        '.....oooooo.....',
        '.....owwwwo.....',
        '.....oooooo.....'],
    2: ['......o..o......',
        '....oo....oo....',
        '.....o....o.....',
        '......oooo......',
        '.....o....o.....',
        '................'],
    3: ['................',
        '.....o....o.....',
        '.....o....o.....',
        '................',
        '......oooo......',
        '................'],
    4: ['................',
        '.....o....o.....',
        '.....o....o.....',
        '....o......o....',
        '.....oooooo.....',
        '................'],
    5: ['.....o....o.....',
        '....o.o..o.o....',
        '................',
        '....oooooooo....',
        '....owwwwwwo....',
        '.....orrrro.....'],
}
# skin, shade, per mood: flushed when furious
TONE = {1: ('R', 'r'), 2: ('p', 'q'), 3: ('p', 'q'), 4: ('p', 'q'), 5: ('p', 'q')}


def face(base, mood):
    skin, shade = TONE[mood]
    colours = dict(C, s='#ff7a66' if skin == 'R' else '#f0bb95', S='#dd3333' if skin == 'R' else '#c2826c',
                   H='#653b22' if base is CROWD else '#9d99aa',
                   h='#8a5632' if base is CROWD else '#c9c6d2', w='#ffffff', k='#1b3644', t=C['t'] if base is CROWD else '#dd3333')
    img = art(base, colours)
    over = art(MOODS[mood], dict(C, o='#17121f'))
    img.paste(over, (0, 6), over)
    if mood == 1:       # steam
        for q in ((13, 1), (14, 0), (14, 2), (15, 1), (2, 1), (1, 0), (1, 2), (0, 1)):
            img.putpixel(q, col('#dd3333'))
    if mood in (4, 5):  # cheeks
        for q in ((3, 9), (12, 9)):
            img.putpixel(q, col('#ff7a66'))
    if mood == 2:       # a drop of sweat
        for q, c in (((13, 4), '#17121f'), ((12, 5), '#7cc6ea'), ((13, 5), '#7cc6ea'), ((13, 6), '#7cc6ea'),
                     ((12, 6), '#ffffff')):
            img.putpixel(q, col(c))
    if mood == 5:       # sparkle
        for q in ((14, 1), (13, 2), (14, 2), (15, 2), (14, 3)):
            img.putpixel(q, col('#ffd21f'))
    return img


def build(out):
    for name, rows in STATUS.items():
        out.piece(f'status/{name}', a(rows))
    for name, rows in BIG.items():
        out.piece(f'status/{name}', a(rows))
    for name, rows in SIGNS.items():
        out.piece(f'sign/{name}', a(rows))
    out.piece('sign/promotion', banner(True))
    out.piece('sign/relegation', banner(False))
    for who, base in (('board', BOARD), ('crowd', CROWD)):
        for mood in MOODS:
            out.piece(f'face/{who}-{mood}', face(base, mood))
