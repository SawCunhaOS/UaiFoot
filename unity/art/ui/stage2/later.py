"""What E06 to E08 still asked for after the first pass: stalled works, plaques, the sponsors on cloth and on
boards, the trial's other two moves, the recap photos, legends, foreign crests and the small E08 windows."""
import math
import random

from extra.actors import front_person, recolour
from extra.fig import SHIRT, SHORTS, SKIN, SOCKS, TRIM, HAIR
from extra.kit import box, ell, line, outlined, poly, put, rect, speckle, sprite, text
from season import hair as H
from season.bust import bust
from season.people48 import CAST

from . import manifest
from .ceremony import crowd_wall, pitch, trophy
from .club import KEY_SHIRT, KEY_SHIRT2, KEY_TRIM, citizen, sponsor
from .common import HAIRS, OUTLINE, SKINS, canvas, col, edge, ellipse_set, paint, rect_set
from .system import big_tortoise, shadow, shirt_at
from .training import BUILD, _cache, man

KID_LOOKS = ((0, 4), (1, 1), (2, 0), (3, 0))       # the same four children as the run and kick strips
JEANS = ('#37576a', '#1a5189', '#1b3644')


def frames_of(clip, way):
    if (clip, way) not in _cache:
        _cache[(clip, way)] = [f.image() for f in BUILD[(clip, way)]()]
    return _cache[(clip, way)]


def ball(img, x, y):
    """A 5 px round ball: an ellipse this small comes out square."""
    put(img, sprite('.ooo.\nofwfo\nofkfo\nofffo\n.ooo.', {'o': OUTLINE, 'f': '#f4f1dc', 'w': '#ffffff',
                                                          'k': '#34313f'}), int(x) - 2, int(y) - 2)


# ---------------------------------------------------------------- works stopped for lack of money
def tarp(w, h):
    img = canvas(w, h)
    x0, x1, top, base = 2, w - 3, max(3, h // 3), h - 3
    sag = [(x0, base)]
    n = max(3, w // 24)
    for i in range(n + 1):
        x = x0 + (x1 - x0) * i / n
        sag.append((x, top + (0 if i in (0, n) else (i % 2) * 5 - 1)))
    sag.append((x1, base))
    poly(img, sag, '#1a5189', outline=OUTLINE)
    for i in range(1, n):
        x = int(x0 + (x1 - x0) * i / n)
        line(img, (x, top + (i % 2) * 5), (x - 3, base - 1), '#1b3644', 2)
        line(img, (x + 2, top + (i % 2) * 5 + 1), (x - 1, base - 1), '#5fb0e4')
    rect(img, x0, base - 3, x1 - x0, 1, '#1b3644')
    rng = random.Random(w * h)
    for x in range(x0 + 6, x1 - 8, 14):                    # creases
        y = rng.randrange(top + 6, max(top + 7, base - 7))
        line(img, (x, y), (x + rng.randrange(4, 9), y + rng.randrange(-2, 3)), '#1b3644')
    for x in range(x0 + 4, x1 - 8, max(18, w // 5)):       # bricks holding it down
        rect(img, x, base - 2, 6, 4, '#b85a36', outline=OUTLINE)
    if w >= 64:
        sw = 34
        x, y = (w - sw) // 2, (top + base) // 2 - 6
        box(img, x, y, sw, 12, '#ffd21f', hi='#fbf4d8', lo='#d57f24')
        text(img, x + (sw - 4 * 5) // 2 + 1, y + 3, 'OBRA', OUTLINE)
    for x in (x0, x1 - 2):                                 # the ropes' pegs
        rect(img, x, base - 2, 3, 4, '#8a5030', outline=OUTLINE)
    return img


# ---------------------------------------------------------------- plaques
def plaque():
    img = canvas(24, 16)
    for x in (4, 18):
        rect(img, x, 9, 2, 6, '#6f4024', outline=OUTLINE)
    box(img, 1, 1, 22, 10, '#d57f24', hi='#ffd21f', lo='#7f4100')
    for y in (4, 7):
        rect(img, 5, y, 14, 1, '#4f2c1e')
    return img


def plaque_window():
    img = canvas(32, 32)
    box(img, 1, 1, 30, 30, '#d57f24', hi='#ffd21f', lo='#7f4100')
    rect(img, 5, 5, 22, 22, '#7f4100')
    rect(img, 6, 6, 20, 20, '#c4a874')
    for x in (2, 27):
        for y in (2, 27):
            rect(img, x, y, 3, 3, '#fbf4d8')
    return img


# ---------------------------------------------------------------- the sponsors on cloth and boards
def mark_of(brand):
    return sponsor(brand)                                   # the 32x16 board of the brand


def two_colours(brand):
    """The board's own colour and the colour of its drawing."""
    board = mark_of(brand)
    counts = sorted(((n, c) for n, c in board.getcolors(512) if c[3] and c != col(OUTLINE)), reverse=True)
    return counts[0][1], counts[1][1]


def tag(brand):
    """Six by four: what fits on a match shirt; only the brand's two colours."""
    back, ink = two_colours(brand)
    img = canvas(6, 4)
    for y in range(4):
        for x in range(6):
            img.putpixel((x, y), back)
    seed = manifest.SPONSORS.index(brand)
    pattern = (('.xxxx.', 'x....x'), ('xx....', '..xxxx'), ('x.xx.x', '.x..x.'), ('xxxxx.', 'x.x.x.'),
               ('.x..x.', 'x.xx.x'), ('xx.xx.', 'xx.xx.'), ('..xx..', 'x.xx.x'), ('.x.x.x', 'x.x.x.'))[seed]
    for y, row in enumerate(pattern):
        for x, c in enumerate(row):
            if c == 'x':
                img.putpixel((x, y + 1), ink)
    return img


def chest(brand):
    """The mark for the big shirt of the offer card, 28x14."""
    img = canvas(28, 14)
    img.alpha_composite(mark_of(brand).crop((2, 1, 30, 15)))
    rect(img, 0, 0, 28, 1, OUTLINE)
    rect(img, 0, 13, 28, 1, OUTLINE)
    rect(img, 0, 0, 1, 14, OUTLINE)
    rect(img, 27, 0, 1, 14, OUTLINE)
    return img


def big_shirt():
    img = canvas(64, 64)
    poly(img, [(18, 4), (25, 4), (29, 9), (35, 9), (39, 4), (46, 4), (62, 18), (54, 29), (48, 24), (48, 60),
               (16, 60), (16, 24), (10, 29), (2, 18)], KEY_SHIRT, outline=OUTLINE)
    line(img, (25, 5), (31, 12), KEY_TRIM, 2)
    line(img, (38, 5), (32, 12), KEY_TRIM, 2)
    for a, b in (((4, 18), (11, 27)), ((59, 18), (52, 27))):
        line(img, a, b, KEY_TRIM, 2)
    rect(img, 44, 25, 2, 34, KEY_SHIRT2)
    rect(img, 16, 55, 33, 2, KEY_TRIM)
    return img


def pitch_board(brand):
    img = canvas(56, 14)
    back, _ = two_colours(brand)
    rect(img, 0, 0, 56, 12, OUTLINE)
    for x in range(1, 55):
        for y in range(1, 11):
            img.putpixel((x, y), back)
    img.alpha_composite(mark_of(brand).crop((4, 3, 28, 13)), (16, 1))
    for x in (6, 48):
        rect(img, x, 12, 2, 2, '#65626f')
    return img


DEMANDS = ('none', 'position', 'wins', 'goals', 'attack', 'homegrown', 'nored', 'cup')


def demand(kind):
    img = canvas(16, 16)
    if kind == 'none':
        line(img, (3, 9), (6, 12), '#53a446', 2)
        line(img, (6, 12), (12, 4), '#53a446', 2)
    elif kind == 'position':
        for x, h, c in ((2, 5, '#b8ccd6'), (6, 9, '#ffd21f'), (10, 3, '#b85a36')):
            rect(img, x, 14 - h, 4, h, c)
    elif kind == 'wins':                                     # the number itself, on the winning green
        ell(img, 8, 8, 6.6, 6.6, '#3d7440')
        for y, row in enumerate(('xxxx.', '...xx', '...xx', '.xxx.', '...xx', '...xx', 'xxxx.')):
            for x, c in enumerate(row):
                if c == 'x':
                    img.putpixel((6 + x, 5 + y), col('#ffffff'))
    elif kind == 'goals':                                    # the ball in the net
        for x in range(3, 13, 3):
            rect(img, x, 3, 1, 10, '#7f9aac')
        for y in (6, 9):
            rect(img, 2, y, 12, 1, '#7f9aac')
        for x in (1, 13):
            rect(img, x, 2, 2, 12, '#f4f1dc')
        rect(img, 1, 2, 14, 2, '#f4f1dc')
        ball(img, 8, 9)
    elif kind == 'attack':
        poly(img, [(8, 1), (14, 8), (10, 8), (10, 14), (6, 14), (6, 8), (2, 8)], '#dd3333')
    elif kind == 'homegrown':
        poly(img, [(8, 1), (15, 8), (1, 8)], '#dd3333')
        rect(img, 3, 8, 10, 6, '#f7eec8')
        rect(img, 7, 10, 3, 4, '#8a5030')
    elif kind == 'nored':
        rect(img, 5, 2, 7, 11, '#dd3333')
        line(img, (2, 13), (13, 2), '#f4f1dc', 2)
    else:
        poly(img, [(3, 2), (13, 2), (12, 7), (9, 9), (9, 12), (12, 14), (4, 14), (7, 12), (7, 9), (4, 7)], '#f7c62f')
    return outlined(img)


# ---------------------------------------------------------------- the trial: dribble and save
def kid_dribble(tone):
    skin, hair = KID_LOOKS[tone]
    out = []
    for f in range(6):
        body = man('run', 'side', f, skin=skin, hair=hair)
        bb = body.getbbox()
        part = body.crop(bb)
        part = part.resize((round(part.width * 0.84), round(part.height * 0.84)), 0)
        img = canvas(24, 24)
        put(img, part, (1, 3, 5, 5, 3, 1)[f], 23 - part.height - (0, 1, 0, 0, 1, 0)[f])
        ball(img, (13, 16, 20, 19, 16, 13)[f], 21 - (0, 1, 2, 0, 1, 0)[f])
        out.append(img)
    return out


def kid_save(tone):
    skin, hair = KID_LOOKS[tone]
    dive = frames_of('gk_dive', 'side')
    out = []
    for f in range(6):
        src = dive[min(len(dive) - 1, (0, 0, 1, 2, 3, 3)[f])] if f else frames_of('gk_idle', 'side')[0]
        body = recolour(src.copy(), {SKIN: tuple(SKINS[skin]), HAIR: tuple(HAIRS[hair]), SHORTS: JEANS,
                                     SOCKS: ('#ffffff', '#eef4f6', '#b8ccd6')})
        bb = body.getbbox()
        part = body.crop(bb)
        part = part.resize((max(1, round(part.width * 0.84)), max(1, round(part.height * 0.84))), 0)
        img = canvas(32, 24)
        x, y = (2, 2, 5, 8, 9, 9)[f], 23 - part.height - (0, 0, 3, 5, 2, 0)[f]
        put(img, part, x, max(0, y))
        ball(img, (29, 26, 23, 20, 21, 21)[f], (6, 7, 8, 9, 13, 17)[f])
        out.append(img)
    return out


def mother(tone):
    """The mother with the sign, in her child's skin."""
    skin, hair = ((0, 4), (1, 1), (2, 0), (3, 0))[tone]
    p = citizen(head='heart', skin=skin, hair=hair, style=(H.BUN, H.BOB, H.LONG, H.SHORT_CURLS)[tone],
                body=('tee:teal', 'tee:wine', 'polo:olive', 'tee:wine')[tone], moustache=None, lashes=True,
                lip='#8c3f2c', neck=4, age=1, iris='#3f2218')
    out = []
    for f in range(4):
        img = canvas(48, 48)
        img.alpha_composite(bust(p, 'talk' if f % 2 else 'happy', bob=0), (0, -5 + (f % 2)))
        y = 30 - (0, 2, 3, 1)[f]
        box(img, 7, y, 34, 16, '#f7eec8', hi='#ffffff', lo='#c4a874')
        for cx in (18, 30):                                  # two hearts, the child's and hers
            ell(img, cx - 2, y + 6, 3, 3, '#dd3333')
            ell(img, cx + 2, y + 6, 3, 3, '#dd3333')
            poly(img, [(cx - 5, y + 7), (cx + 5, y + 7), (cx, y + 13)], '#dd3333')
        for x in (3, 39):
            box(img, x, y + 5, 7, 8, SKINS[skin][1], hi=SKINS[skin][0], lo=SKINS[skin][2])
        out.append(img)
    return out


def snack():
    """The consolation: Dona Cida's bread roll and a glass of juice on a napkin."""
    img = canvas(32, 32)
    poly(img, [(2, 22), (28, 20), (30, 28), (4, 30)], '#f4f1dc', outline=OUTLINE)
    ell(img, 11, 20, 9, 7, '#c9854c', outline=OUTLINE)
    ell(img, 9, 18, 5, 3, '#e2cd9c')
    rect(img, 22, 10, 7, 15, '#b9e3f3', outline=OUTLINE)
    rect(img, 23, 15, 5, 9, '#d57f24')
    line(img, (27, 5), (25, 14), '#dd3333')
    return img


def handshake_icon():
    img = canvas(32, 32)
    poly(img, [(1, 10), (9, 9), (9, 23), (1, 23)], KEY_SHIRT, outline=OUTLINE)
    poly(img, [(31, 10), (23, 9), (23, 23), (31, 23)], '#1a5189', outline=OUTLINE)
    poly(img, [(9, 12), (16, 10), (23, 13), (23, 20), (18, 24), (12, 22), (9, 19)], SKINS[1][1], outline=OUTLINE)
    poly(img, [(9, 12), (15, 11), (20, 17), (17, 19), (13, 16), (9, 18)], SKINS[3][1], outline=OUTLINE)
    for x in (13, 16, 19):
        line(img, (x, 20), (x + 1, 23), OUTLINE)
    return img


# ---------------------------------------------------------------- E04 and E01 left overs
def piggy():
    """The squeeze on the cash: the piggy bank shaking, one coin left."""
    out = []
    for f in range(6):
        img = canvas(48, 48)
        dx = (0, -2, 2, -1, 1, 0)[f]
        shadow(img, 24, 43, 17)
        for x in (13, 29):
            rect(img, x + dx, 35, 5, 7, '#dd3333', outline=OUTLINE)
        ell(img, 23 + dx, 28, 16, 12, '#ff7a66', outline=OUTLINE)
        ell(img, 19 + dx, 23, 6, 3, '#f0bb95')
        ell(img, 39 + dx, 28, 5, 6, '#dd3333', outline=OUTLINE)
        for x in (38, 41):
            rect(img, x + dx, 27, 1, 3, OUTLINE)
        poly(img, [(29 + dx, 19), (35 + dx, 11), (37 + dx, 21)], '#dd3333', outline=OUTLINE)
        rect(img, 31 + dx, 24, 2, 3, OUTLINE)
        rect(img, 16 + dx, 17, 10, 2, OUTLINE)
        line(img, (7 + dx, 24), (3 + dx, 20 + f % 2), '#dd3333')
        y = (2, 4, 7, 10, 13, 2)[f]
        ell(img, 21, y + 2, 4, 4 if f % 2 == 0 else 2, '#ffd21f', outline=OUTLINE)
        out.append(img)
    return out


def stretcher():
    """Two helpers in wine jackets carry the stretcher off; the hurt player's shirt keeps the club keys."""
    out = []
    for f in range(4):
        img = canvas(96, 48)
        shadow(img, 48, 43, 42)
        bob = f % 2
        y = 30 + bob
        for x, who, step in ((0, 3, 0), (66, 1, 3)):
            body = man('run', 'side', f + step, skin=who, hair=1, shirt=('#9c1f2c', '#8e0f24', '#4f2c1e'))
            put(img, body, x, 43 - body.getbbox()[3] - bob)
        rect(img, 20, y + 3, 56, 3, '#c9854c', outline=OUTLINE)           # the poles and the canvas
        rect(img, 28, y, 40, 4, '#c4a874', outline=OUTLINE)
        ell(img, 33, y - 4, 5, 5, SKINS[2][1], outline=OUTLINE)            # lying on the back, face up
        rect(img, 28, y - 7, 5, 6, HAIRS[1][1])
        rect(img, 34, y - 6, 2, 1, OUTLINE)
        rect(img, 38, y - 6, 14, 7, KEY_SHIRT, outline=OUTLINE)
        rect(img, 51, y - 5, 7, 6, '#eef4f6', outline=OUTLINE)
        rect(img, 57, y - 4, 7, 4, SKINS[2][1], outline=OUTLINE)
        rect(img, 63, y - 7, 4, 7, '#34313f', outline=OUTLINE)
        line(img, (43, y - 5), (46, y - 11 - f // 2), SKINS[2][1], 2)      # one hand up: "ai, ai"
        out.append(img)
    return out


# ---------------------------------------------------------------- the year's six photos (152 x 96)
ARMS_UP = (((-18, -54), (-22, -70), (0, -1), 'fist'), ((18, -54), (22, -70), (0, -1), 'fist'))


def player(skin, hair, arms):
    img = front_person((80, 112), (40, 108), 1.0, coat=None, kit=True, skin=skin, hair=hair, face='joy', arms=arms)
    return recolour(img, {SHORTS: ('#ffffff', '#eef4f6', '#b8ccd6'), SOCKS: SHIRT})


def stage_photo(sky='#9ad3ee', night=False):
    img = canvas(152, 96, '#17121f' if night else sky)
    wall = canvas(480, 120, '#262134')
    crowd_wall(wall, 0, 7, 5)
    img.alpha_composite(wall.crop((60, 0, 212, 40)), (0, 18))
    rect(img, 0, 58, 152, 38, '#2d6a38' if night else '#3e8a3c')
    for x in range(0, 152, 32):
        rect(img, x, 58, 16, 38, '#3e8a3c' if night else '#46963f')
    rect(img, 0, 58, 152, 1, '#f4f1dc')
    return img


def goal_frame(img, x, y, w, h):
    for k in range(x + 4, x + w, 7):
        rect(img, k, y, 1, h, '#b8ccd6')
    for k in range(y + 5, y + h, 7):
        rect(img, x, k, w, 1, '#b8ccd6')
    rect(img, x, y, w, 3, '#f4f1dc', outline=OUTLINE)
    for k in (x, x + w - 3):
        rect(img, k, y, 3, h, '#f4f1dc', outline=OUTLINE)


def photo(kind):
    if kind == 'win':                                        # the biggest win: everybody in the air
        img = stage_photo()
        for i, x in enumerate((6, 34, 62, 90, 118)):
            put(img, man('jump', 'down', 2 + i, who=i), x, 52 + (i % 2) * 5)
        for i in range(60):
            rng = random.Random(i)
            rect(img, rng.randrange(150), rng.randrange(60), 2, 1, (KEY_SHIRT, '#ffd21f', '#f4f1dc')[i % 3])
    elif kind == 'worst':                                    # the worst day: rain and a sat down team
        img = stage_photo('#556b80')
        goal_frame(img, 84, 34, 60, 40)
        ball(img, 128, 68)
        for i, x in enumerate((14, 46, 104)):
            put(img, man('sit', 'down', 0, who=i), x, 56 + (i % 2) * 8)
        for i in range(90):
            rng = random.Random(100 + i)
            x, y = rng.randrange(150), rng.randrange(90)
            line(img, (x, y), (x - 2, y + 5), '#b9e3f3')
    elif kind == 'scorer':                                   # the top scorer and his golden boot
        img = stage_photo(night=True)
        put(img, player(2, 1, ARMS_UP), 4, -14)
        poly(img, [(96, 40), (112, 40), (114, 58), (136, 62), (136, 72), (96, 72)], '#ffd21f', outline=OUTLINE)
        line(img, (99, 44), (99, 68), '#fbf4d8', 2)
        for x in (102, 112, 122, 130):
            rect(img, x, 72, 4, 4, '#d57f24', outline=OUTLINE)
        for x, y in ((14, 14), (134, 20), (88, 10)):
            line(img, (x - 4, y), (x + 4, y), '#fbf4d8')
            line(img, (x, y - 4), (x, y + 4), '#fbf4d8')
    elif kind == 'deal':                                     # the dearest call: paper, pen and money
        img = canvas(152, 96, '#8a5030')
        for y in range(0, 96, 16):
            rect(img, 0, y, 152, 1, '#4f2c1e')
        rect(img, 18, 10, 66, 76, '#f4f1dc', outline=OUTLINE)
        for y in range(20, 66, 7):
            rect(img, 26, y, 50 - (y % 3) * 6, 2, '#9d99aa')
        line(img, (28, 76), (46, 72), '#1a5189')
        line(img, (46, 72), (60, 78), '#1a5189')
        line(img, (54, 70), (74, 50), '#34313f', 4)
        for k in range(4):
            y = 70 - k * 8
            rect(img, 98, y, 40, 10, '#53a446', outline=OUTLINE)
            ell(img, 118, y + 5, 5, 3, '#dfead2')
        for x, y in ((100, 24), (124, 34), (134, 16)):
            ell(img, x, y, 7, 7, '#ffd21f', outline=OUTLINE)
            rect(img, x - 1, y - 3, 2, 7, '#d57f24')
    elif kind == 'newcomer':                                 # who showed up: a kid holds the shirt
        img = stage_photo()
        put(img, player(1, 3, (((-17, -40), (-19, -26), (0, 1), 'fist'), ((19, -44), (30, -50), (1, -1), 'fist'))),
            14, -14)
        shirt_at(img, 74, 12)                                # the shirt held out, waiting for a name
        for x, y in ((92, 30), (126, 36), (120, 20)):
            line(img, (x - 3, y), (x + 3, y), '#ffd21f')
            line(img, (x, y - 3), (x, y + 3), '#ffd21f')
    else:                                                    # Bia's sentence: her drawing of the club
        img = canvas(152, 96, '#ffffff')
        for y in range(10, 96, 8):
            rect(img, 0, y, 152, 1, '#b9e3f3')
        rect(img, 16, 0, 1, 96, '#ff7a66')
        ell(img, 128, 18, 10, 10, '#ffd21f', outline='#d57f24')
        for a in range(0, 360, 45):
            t = math.radians(a)
            line(img, (128 + 13 * math.cos(t), 18 + 13 * math.sin(t)),
                 (128 + 18 * math.cos(t), 18 + 18 * math.sin(t)), '#d57f24')
        line(img, (18, 78), (150, 76), '#53a446', 3)
        for x, c in ((34, KEY_SHIRT), (62, KEY_SHIRT), (90, '#1a5189')):      # crayon people
            ell(img, x, 44, 8, 8, '#f0bb95', outline=OUTLINE)
            rect(img, x - 3, 42, 2, 2, OUTLINE)
            rect(img, x + 2, 42, 2, 2, OUTLINE)
            line(img, (x - 3, 46), (x - 1, 48), OUTLINE)
            line(img, (x - 1, 48), (x + 1, 48), OUTLINE)
            line(img, (x + 1, 48), (x + 3, 46), OUTLINE)
            line(img, (x, 52), (x, 66), c, 3)
            line(img, (x - 9, 55), (x + 9, 58), c, 2)
            line(img, (x, 66), (x - 6, 76), OUTLINE)
            line(img, (x, 66), (x + 6, 76), OUTLINE)
        ball(img, 112, 72)
        poly(img, [(128, 52), (140, 40), (148, 52)], '#dd3333')
    return img


def record_badge():
    out = []
    for f in range(6):
        img = canvas(24, 24)
        for x in (7, 14):
            poly(img, [(x, 14), (x + 4, 14), (x + 5, 23), (x + 2, 20), (x - 1, 23)], '#dd3333', outline=OUTLINE)
        r = (9, 10, 10.5, 10, 9, 8.5)[f]
        pts = []
        for i in range(16):
            a = i / 16 * math.tau + f / 6 * math.tau / 8
            k = r if i % 2 == 0 else r * 0.72
            pts.append((12 + k * math.cos(a), 11 + k * math.sin(a)))
        poly(img, pts, '#ffd21f', outline=OUTLINE)
        ell(img, 12, 11, 4.5, 4.5, '#fbf4d8' if f in (2, 3) else '#f7c62f', outline='#d57f24')
        out.append(img)
    return out


# ---------------------------------------------------------------- legends and the ones who became coaches
LEGENDS = ((0, 1), (2, 1), (4, 3), (5, 0))


def legend(n):
    """The old shirt goes over the head and down: stripes of the club's colours, baked face."""
    skin, hair = LEGENDS[n]
    out = []
    for f in range(6):
        arms = ((((-18, -62), (-8, -74), (1, -1), 'fist'), ((18, -62), (8, -74), (-1, -1), 'fist')) if f < 3 else
                None)
        img = front_person((80, 112), (40, 108), 1.0, coat=None, kit=True, skin=skin, hair=hair,
                           face='smile' if f < 4 else 'joy', arms=arms)
        recolour(img, {SHORTS: ('#ffffff', '#eef4f6', '#b8ccd6'), SOCKS: SHIRT})
        px = img.load()                                      # the vintage stripes
        cloth = {col(c) for c in SHIRT}
        for y in range(img.height):
            for x in range(img.width):
                if px[x, y] in cloth and y < 82 and (x // 4) % 2:
                    px[x, y] = col(('#f4f1dc', '#e2cd9c', '#c4a874')[[col(c) for c in SHIRT].index(px[x, y])])
        if f < 3:                                            # the shirt on its way down
            y = (6, 14, 30)[f]
            h = (24, 24, 14)[f]
            cloth_ = canvas(80, 112)
            poly(cloth_, [(31, y), (49, y), (57, y + 8), (52, y + 13), (49, y + 10), (49, y + h), (31, y + h),
                          (31, y + 10), (28, y + 13), (23, y + 8)], '#f4f1dc')
            px = cloth_.load()
            for yy in range(112):
                for xx in range(80):
                    if px[xx, yy][3] and (xx // 4) % 2 == 0:
                        px[xx, yy] = col(KEY_SHIRT)
            paint(cloth_, edge({(xx, yy) for yy in range(112) for xx in range(80) if px[xx, yy][3]}), OUTLINE)
            img.alpha_composite(cloth_)
        if f == 5:
            for x, y in ((14, 30), (66, 40), (62, 16)):
                line(img, (x - 3, y), (x + 3, y), '#ffd21f')
                line(img, (x, y - 3), (x, y + 3), '#ffd21f')
        out.append(img)
    return out


def ex_coach(n):
    """A player of yours, now on the other bench: tracksuit in the new club's keys, arms crossed."""
    skin, hair = LEGENDS[n]
    hidden = (((-15, -44), (-14, -40), (1, 0), 'fist'), ((15, -44), (14, -40), (-1, 0), 'fist'))
    img = front_person((112, 144), (56, 138), 1.25, coat=None, skin=skin, hair=hair, face='calm', arms=hidden,
                       hands=False)
    light, mid, dark = SHIRT
    tones = SKINS[skin]
    for d in (-1, 1):                                        # upper arms down to the elbows
        poly(img, [(56 + d * 12, 71), (56 + d * 20, 73), (56 + d * 26, 93), (56 + d * 22, 99), (56 + d * 16, 96)],
             mid, outline=OUTLINE)
    # under forearm: from the left elbow up to the other biceps
    poly(img, [(32, 90), (36, 97), (76, 86), (76, 78), (68, 78)], dark, outline=OUTLINE)
    box(img, 72, 76, 9, 9, tones[1], hi=tones[0], lo=tones[2])          # its fingers, over the sleeve
    for y in (79, 82):
        rect(img, 74, y, 6, 1, tones[2])
    rect(img, 70, 79, 3, 7, TRIM[1], outline=OUTLINE)                   # cuff
    # top forearm: from the right elbow across to the left, hand tucked under that arm
    poly(img, [(81, 90), (77, 98), (38, 89), (36, 81), (43, 79)], mid, outline=OUTLINE)
    line(img, (43, 82), (77, 91), light, 2)
    rect(img, 38, 81, 3, 8, TRIM[1], outline=OUTLINE)
    box(img, 33, 82, 6, 6, tones[1], hi=tones[0], lo=tones[2])
    return img


def photo_excoach():
    img = stage_photo()
    body = recolour(ex_coach(1), {SHIRT: ('#556b80', '#37576a', '#1b3644'), TRIM: ('#eef4f6', '#b8ccd6', '#7f9aac')})
    put(img, body.crop((16, 36, 96, 116)), 36, 8)
    return img.crop((16, 8, 136, 88))


def wave_cast():
    """The ten who write to you, side by side, waving goodbye."""
    people = [p for p in CAST if p['id'] in ('tiao', 'cida', 'pacheco', 'presi', 'ze', 'juca', 'katia', 'lourdes',
                                             'bia', 'prefeito')]
    out = []
    for f in range(4):
        img = canvas(480, 56)
        for i, p in enumerate(people):
            x = i * 48
            lift = (0, 1, 0, 1)[(f + i) % 4]
            img.alpha_composite(bust(p, 'happy', bob=lift).crop((0, 0, 48, 48)), (x, 8))
            hx = x + (36, 38, 40, 38)[(f + i) % 4]
            skin = SKINS[p['skin']]
            rect(img, hx + 2, 38, 4, 12, skin[1], outline=OUTLINE)
            box(img, hx, 30, 8, 9, skin[1], hi=skin[0], lo=skin[2])
            for k in (2, 4, 6):
                rect(img, hx + k - 1, 30, 1, 4, skin[2])
        out.append(img)
    return out


# ---------------------------------------------------------------- the five foreign countries
def foreign(kind, w=48, h=56):
    img = canvas(48, 56)
    shield = [(5, 4), (43, 4), (43, 32), (34, 46), (24, 53), (14, 46), (5, 32)]
    base, second = {'argental': ('#5fb0e4', '#ffffff'), 'paraqui': ('#3d7440', '#ffd21f'),
                    'uruvia': ('#262134', '#ffffff'), 'mexara': ('#1a5189', '#53a446'),
                    'estadana': ('#ffffff', '#dd3333')}[kind]
    poly(img, shield, base, outline=OUTLINE)
    inner = {p for p in ellipse_set(24, 26, 30, 34) if img.getpixel((min(47, max(0, p[0])),
                                                                     min(55, max(0, p[1])))) == col(base)}
    if kind == 'argental':                                   # a sun over three stripes
        paint(img, {p for p in inner if (p[0] // 8) % 2}, second)
        for a in range(0, 360, 30):
            t = math.radians(a)
            line(img, (24, 24), (24 + 11 * math.cos(t), 24 + 11 * math.sin(t)), '#d57f24')
        ell(img, 24, 24, 6, 6, '#ffd21f', outline=OUTLINE)
    elif kind == 'paraqui':                                  # a palm on a diagonal band
        paint(img, {p for p in inner if 44 < p[0] + p[1] < 60}, second)
        line(img, (24, 42), (25, 22), '#6f4024', 3)
        for dx, dy in ((-11, 3), (-8, -6), (0, -10), (9, -6), (12, 3)):
            line(img, (25, 21), (25 + dx, 21 + dy), '#53a446', 3)
    elif kind == 'uruvia':                                   # four stripes and a big star
        paint(img, {p for p in inner if p[1] > 28 and (p[1] // 5) % 2 == 0}, second)
        poly(img, [(24, 8), (28, 17), (37, 18), (30, 24), (32, 33), (24, 28), (16, 33), (18, 24), (11, 18), (20, 17)],
             '#ffd21f', outline=OUTLINE)
    elif kind == 'mexara':                                   # a mountain and a jaguar head
        paint(img, {p for p in inner if p[1] > 34}, second)
        poly(img, [(15, 16), (19, 22), (29, 22), (33, 16), (34, 30), (28, 37), (20, 37), (14, 30)], '#f7c62f',
             outline=OUTLINE)
        for x, y in ((19, 27), (28, 27)):
            rect(img, x, y, 2, 2, OUTLINE)
        rect(img, 22, 31, 4, 3, OUTLINE)
        for x, y in ((17, 23), (24, 24), (31, 31), (17, 32)):
            rect(img, x, y, 2, 2, '#6f4024')
    else:                                                    # a cross and an anchor
        paint(img, {p for p in inner if 20 <= p[0] < 28 or 18 <= p[1] < 26}, second)
        line(img, (24, 22), (24, 42), '#1b3644', 2)
        line(img, (19, 27), (30, 27), '#1b3644', 2)
        line(img, (17, 36), (24, 43), '#1b3644', 2)
        line(img, (32, 36), (25, 43), '#1b3644', 2)
        ell(img, 25, 19, 3, 3, '#1b3644')
    return img if w == 48 else img.resize((w, h), 0)


FOREIGN = ('argental', 'paraqui', 'uruvia', 'mexara', 'estadana')


# ---------------------------------------------------------------- the small E08 windows (96 x 72)
def window_frame(img, x, y, w, h, bar='#37576a'):
    rect(img, x, y, w, h, '#f4f1dc', outline=OUTLINE)
    rect(img, x, y, w, 9, bar)
    for k, c in enumerate(('#dd3333', '#ffd21f', '#53a446')):
        rect(img, x + 3 + k * 5, y + 3, 3, 3, c)


def disk(img, x, y):
    box(img, x, y, 32, 32, '#1a5189', hi='#5fb0e4', lo='#1b3644')
    rect(img, x + 6, y + 2, 18, 10, '#b8ccd6', outline=OUTLINE)
    rect(img, x + 18, y + 4, 4, 6, '#37576a')
    rect(img, x + 4, y + 17, 24, 13, '#f7eec8', outline=OUTLINE)
    for k in (20, 24):
        rect(img, x + 7, y + k, 18, 1, '#9c805a')


def arrow(img, x, y, up):
    pts = [(x + 7, y), (x + 15, y + 9), (x + 10, y + 9), (x + 10, y + 20), (x + 4, y + 20), (x + 4, y + 9), (x - 1, y + 9)]
    if not up:
        pts = [(px_, 2 * y + 20 - py_) for px_, py_ in pts]
    poly(img, pts, '#53a446', outline=OUTLINE)


def window(name):
    img = canvas(96, 72)
    shadow(img, 48, 66, 36)
    if name == 'report':                                     # a letter and a loupe over a bug
        rect(img, 10, 18, 54, 40, '#f7eec8', outline=OUTLINE)
        line(img, (10, 18), (37, 40), '#9c805a')
        line(img, (64, 18), (37, 40), '#9c805a')
        ell(img, 68, 38, 18, 18, '#d57f24', outline=OUTLINE)
        ell(img, 68, 38, 14, 14, '#b9e3f3', outline=OUTLINE)
        ell(img, 68, 39, 5, 7, '#9c1f2c', outline=OUTLINE)
        for d in (-1, 1):
            for k in (34, 39, 44):
                line(img, (68 + d * 5, k), (68 + d * 9, k - 2), OUTLINE)
        line(img, (80, 51), (92, 64), OUTLINE, 5)
        line(img, (81, 52), (91, 63), '#a9683a', 3)
    elif name in ('save-export', 'save-import'):
        disk(img, 16, 30)
        arrow(img, 62, 22 if name == 'save-export' else 24, name == 'save-export')
        rect(img, 56, 52, 28, 12, '#a9683a', outline=OUTLINE)
        rect(img, 59, 52, 22, 4, '#4f2c1e')
    elif name == 'private-tab':                              # a window wearing a mask
        window_frame(img, 12, 10, 72, 54, '#262134')
        rect(img, 13, 20, 71, 44, '#37576a')
        poly(img, [(24, 34), (40, 30), (48, 35), (56, 30), (72, 34), (68, 48), (56, 50), (48, 43), (40, 50),
                   (28, 48)], '#17121f', outline='#9d99aa')
        for x in (34, 62):
            ell(img, x, 39, 6, 4, '#f4f1dc')
            rect(img, x - 1, 38, 3, 3, OUTLINE)
    elif name == 'small-screen':                             # Ventania does not fit
        rect(img, 30, 24, 40, 32, '#34313f', outline=OUTLINE)
        rect(img, 33, 27, 34, 26, '#9ad3ee')
        rect(img, 45, 56, 10, 6, '#55505f', outline=OUTLINE)
        rect(img, 38, 62, 24, 4, '#55505f', outline=OUTLINE)
        put(img, big_tortoise(step=1).crop((0, 8, 96, 64)).resize((72, 42), 0), 12, 18)
        for x, d in ((6, 1), (90, -1)):
            poly(img, [(x, 14), (x + d * 8, 20), (x, 26)], '#dd3333', outline=OUTLINE)
    elif name == 'slot-full':                                # the box that takes no more
        for k, (x, y) in enumerate(((20, 10), (42, 4), (52, 18))):
            put(img, (lambda: (lambda c: (disk(c, 0, 0), c)[1])(canvas(32, 32)))().resize((22, 22), 0), x, y)
        poly(img, [(16, 34), (80, 34), (74, 66), (22, 66)], '#c9854c', outline=OUTLINE)
        rect(img, 16, 30, 64, 6, '#a9683a', outline=OUTLINE)
        rect(img, 42, 44, 12, 12, '#ffd21f', outline=OUTLINE)
        rect(img, 47, 46, 2, 6, OUTLINE)
        rect(img, 47, 53, 2, 2, OUTLINE)
    else:                                                    # update: a parcel that just arrived
        box(img, 22, 30, 52, 36, '#c9854c', hi='#e2cd9c', lo='#8a5030')
        rect(img, 44, 30, 8, 36, '#dd3333')
        rect(img, 22, 30, 52, 6, '#a9683a', outline=OUTLINE)
        for x in (38, 56):
            ell(img, x + 1, 26, 8, 5, '#dd3333', outline=OUTLINE)
        ell(img, 48, 28, 4, 4, '#9c1f2c', outline=OUTLINE)
        for x, y in ((12, 22), (82, 20), (74, 6), (20, 6)):
            line(img, (x - 4, y), (x + 4, y), '#ffd21f', 1)
            line(img, (x, y - 4), (x, y + 4), '#ffd21f', 1)
    return img


def locker_retired():
    """The save of a finished career: closed door, the gold star and the closed book on it."""
    from .system import door, frame_of, tags, vents
    img = canvas(112, 176)
    frame_of(img, ('#f7c62f', '#7f4100'))
    door(img, 10, 102)
    vents(img)
    tags(img)
    poly(img, [(56, 74), (60, 84), (71, 85), (63, 92), (65, 103), (56, 97), (47, 103), (49, 92), (41, 85), (52, 84)],
         '#ffd21f', outline=OUTLINE)
    box(img, 42, 152, 28, 12, '#8e0f24', hi='#9c1f2c', lo='#4f2c1e')
    rect(img, 49, 155, 14, 4, '#f7c62f')
    return img


# ---------------------------------------------------------------- T031
def bia_notebook():
    img = canvas(16, 16)
    rect(img, 3, 1, 11, 14, '#dd3333', outline=OUTLINE)
    rect(img, 12, 2, 1, 12, '#f4f1dc')                        # the edge of the pages
    rect(img, 5, 4, 6, 5, '#fbf4d8', outline=OUTLINE)         # the label, with a scribble
    rect(img, 6, 6, 4, 1, '#1a5189')
    for y in (2, 5, 8, 11, 13):                               # the spiral
        rect(img, 1, y, 4, 1, '#eef4f6')
        img.putpixel((1, y), col(OUTLINE))
    return img


def records_book():
    img = canvas(96, 72)
    shadow(img, 48, 64, 40)
    poly(img, [(6, 22), (46, 18), (48, 22), (50, 18), (90, 22), (90, 62), (50, 58), (48, 62), (46, 58), (6, 62)],
         '#8e0f24', outline=OUTLINE)
    for d in (-1, 1):                                        # the two blank pages
        poly(img, [(48, 20), (48 + d * 12, 14), (48 + d * 38, 18), (48 + d * 38, 56), (48 + d * 12, 53), (48, 58)],
             '#fbf4d8', outline=OUTLINE)
        for y in (26, 33, 40, 47):
            line(img, (48 + d * 7, y), (48 + d * 33, y + 1), '#c9c5bd')
    line(img, (48, 20), (48, 57), '#c4a874', 2)
    poly(img, [(58, 54), (82, 30), (88, 36), (64, 60)], '#ffd21f', outline=OUTLINE)      # the pencil
    line(img, (63, 55), (83, 35), '#d57f24', 2)
    poly(img, [(58, 54), (64, 60), (54, 64)], '#e2cd9c', outline=OUTLINE)
    rect(img, 54, 62, 3, 2, OUTLINE)
    poly(img, [(82, 30), (85, 27), (91, 33), (88, 36)], '#ff7a66', outline=OUTLINE)
    return img


def legend_nails():
    """Eleven nails and the paler squares that wait for the photographs."""
    img = canvas(96, 72)
    box(img, 2, 2, 92, 68, '#9c805a', hi='#c4a874', lo='#6f5842')
    for row, xs in enumerate(((12, 32, 52, 72), (22, 42, 62), (12, 32, 52, 72))):
        for x in xs:
            y = 10 + row * 20
            rect(img, x, y + 3, 12, 13, '#c4a874')
            line(img, (x + 6, y + 1), (x + 8, y + 5), '#4a3a34')          # the nail's shadow
            rect(img, x + 5, y, 3, 3, '#b8ccd6', outline=OUTLINE)
    return img


PAINT = {'club/plaque': plaque, 'club/plaque-window': plaque_window, 'club/shirt': big_shirt, 'club/snack': snack,
         'club/handshake': handshake_icon, 'props/piggy': piggy, 'props/stretcher': stretcher,
         'career/record-badge': record_badge, 'career/wave-cast': wave_cast, 'career/photo-excoach': photo_excoach,
         'slots/locker-retired': locker_retired, 'career/bia-notebook': bia_notebook,
         'empty/records': records_book, 'empty/legends': legend_nails}
for _n, (_w, _h) in manifest.TARPS.items():
    PAINT[f'club/tarp-{_n}'] = lambda w=_w, h=_h: tarp(w, h)
for _b in manifest.SPONSORS:
    PAINT[f'club/tag-{_b}'] = lambda b=_b: tag(b)
    PAINT[f'club/chest-{_b}'] = lambda b=_b: chest(b)
    PAINT[f'club/board-{_b}'] = lambda b=_b: pitch_board(b)
for _d in DEMANDS:
    PAINT[f'club/demand-{_d}'] = lambda d=_d: demand(d)
for _t in range(4):
    PAINT[f'club/kid-{_t + 1}-dribble'] = lambda t=_t: kid_dribble(t)
    PAINT[f'club/kid-{_t + 1}-save'] = lambda t=_t: kid_save(t)
    PAINT[f'club/mother-{_t + 1}'] = lambda t=_t: mother(t)
    PAINT[f'career/legend-{_t + 1}'] = lambda t=_t: legend(t)
    PAINT[f'career/ex-coach-{_t + 1}'] = lambda t=_t: ex_coach(t)
for _k in manifest.RECAP:
    PAINT[f'career/photo-{_k}'] = lambda k=_k: photo(k)
for _f in FOREIGN:
    PAINT[f'continent/crest-{_f}'] = lambda f=_f: foreign(f)
    PAINT[f'continent/mini-{_f}'] = lambda f=_f: foreign(f, 24, 28)
for _n in manifest.WINDOWS:
    PAINT[f'empty/{_n}'] = lambda n=_n: window(n)
