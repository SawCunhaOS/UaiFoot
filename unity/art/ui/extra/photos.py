"""The newspaper photographs, 120x80: each one is staged with the game's own actors and printed in sepia
with an ordered screen."""
import math
import random

from draw import dither
from season import bust as busts
from season.animals import cow, tortoise
from season.people48 import CAST, COACHES
from season import trophies

from . import keeper
from .actors import front_person, recolour, walker
from .balls import ball_image
from .kit import line, poly
from .common import HAIRS, OUTLINE, SKINS, canvas, col, edge, ellipse_set, paint, rect_set
from .fig import HAIR, SHIRT, SHORTS, SKIN, SOCKS, TRIM, capsule, polygon, scale2x

W, H = 120, 80
# the print's tones, dark to light, with their brightness
INKS = (('#17121f', 18), ('#4a3a34', 62), ('#6f5842', 92), ('#9c805a', 130), ('#c4a874', 170), ('#e2cd9c', 205),
        ('#f3e6c4', 229), ('#f4f1dc', 242))

LIGHT_KIT = {SHIRT: ('#ffffff', '#eef4f6', '#b8ccd6'), TRIM: ('#34313f', '#262134', '#17121f'),
             SHORTS: ('#556b80', '#34313f', '#17121f'), SOCKS: ('#ffffff', '#eef4f6', '#b8ccd6')}
DARK_KIT = {SHIRT: ('#85828e', '#65626f', '#4a4855'), TRIM: ('#ffffff', '#eef4f6', '#b8ccd6'),
            SHORTS: ('#ffffff', '#eef4f6', '#b8ccd6'), SOCKS: ('#65626f', '#4a4855', '#34313f')}


def who(kit=LIGHT_KIT, skin=1, hair=0):
    return dict(kit) | {SKIN: tuple(SKINS[skin]), HAIR: tuple(HAIRS[hair])}


def actor(img, pose, x, y, table):
    """The keeper's body, dressed and placed with its feet (pivot) at x, y."""
    f = recolour(keeper.draw(pose), table)
    sprite(img, f, x - keeper.PIVOT[0], y - keeper.PIVOT[1])


def sprite(img, s, x, y):
    """alpha_composite that allows a picture to hang off any side."""
    left, top = max(0, -x), max(0, -y)
    right, bottom = min(s.width, img.width - x), min(s.height, img.height - y)
    if right > left and bottom > top:
        img.alpha_composite(s.crop((left, top, right, bottom)), (x + left, y + top))


def backdrop(top='#9c805a'):
    return canvas(W, H, top)


def crowd(img, top, bottom, seed, soft=True):
    rng = random.Random(seed)
    rect(img, 0, top, W, bottom - top, '#6f5842')
    for row, y in enumerate(range(top, bottom, 7)):
        for x in range(-(row % 2) * 4, W, 8):
            shirt = rng.choice(['#85828e', '#9c805a', '#c4a874', '#a6a3a8', '#6f5842'])
            paint(img, ellipse_set(x + 4, y + 8, 4.5, 4) & rect_set(0, top, W, bottom - top), shirt)
            paint(img, ellipse_set(x + 4, y + 3, 2.6, 2.8) & rect_set(0, top, W, bottom - top),
                  rng.choice(['#c4a874', '#9c805a', '#e2cd9c']))
            paint(img, rect_set(x + 2, y, 4, 2) & rect_set(0, top, W, bottom - top), '#4a3a34')


def rect(img, x, y, w, h, c):
    paint(img, rect_set(x, y, w, h), c)


def grass(img, top):
    rect(img, 0, top, W, H - top, '#85828e')
    for y in range(top, H, 8):
        rect(img, 0, y, W, 4, '#65626f')


def net(img, top, bottom, x0=0, x1=W):
    paint(img, {(x, y) for x in range(x0, x1) for y in range(top, bottom)
                if (x + y // 7) % 7 == 0 or (y % 7 == 0)}, '#e2cd9c')


def print_(img):
    """Brightness to sepia, with an ordered screen between neighbouring inks."""
    out = canvas(W, H)
    src = img.convert('RGB').load()
    for y in range(H):
        for x in range(W):
            r, g, b = src[x, y]
            lum = 0.3 * r + 0.59 * g + 0.11 * b
            lum = (lum - 128) * 1.08 + 130
            # a soft vignette
            d = ((x - 59.5) / 60) ** 2 + ((y - 39.5) / 40) ** 2
            lum -= max(0.0, d - 0.75) * 55
            i = 0
            while i < len(INKS) - 2 and lum > INKS[i + 1][1]:
                i += 1
            lo, hi = INKS[i][1], INKS[i + 1][1]
            t = max(0.0, min(1.0, (lum - lo) / (hi - lo)))
            t = max(0.0, min(1.0, (t - 0.25) * 2))
            out.putpixel((x, y), col(INKS[i + 1][0] if dither(x, y, t) else INKS[i][0]))
    return out


def high(dy=0):
    return dict(ell=(-23, -53 + dy), elr=(23, -53 + dy), hal=(-25, -67 + dy), har=(25, -67 + dy), dl=(-0.15, -1),
                dr=(0.15, -1))


# ---------------------------------------------------------------- the fourteen
def goal():
    img = backdrop()
    crowd(img, 0, 50, 3)
    net(img, 4, 50, 0, 46)
    grass(img, 56)
    for x, y, skin, hair in ((22, 84, 2, 0), (100, 86, 0, 3)):
        actor(img, keeper.jumping(2, 0, 'shout', high(6), 2) | {'hands': 'bare'}, x, y, who(DARK_KIT, skin, hair))
    actor(img, keeper.jumping(-6, 8, 'joy', high(-2), 4) | {'hands': 'bare'}, 60, 82, who(LIGHT_KIT, 1, 0))
    for x, y in ((10, 8), (44, 5), (88, 12), (108, 30), (30, 24)):       # confetti
        rect(img, x, y, 2, 3, '#ffffff')
        rect(img, x + 6, y + 9, 3, 2, '#17121f')
    return img


def own_goal():
    img = backdrop('#c4a874')
    crowd(img, 0, 36, 9)
    rect(img, 0, 36, W, 24, '#6f5842')
    net(img, 4, 60)
    rect(img, 4, 3, 112, 3, '#ffffff')
    rect(img, 4, 3, 3, 57, '#ffffff')
    rect(img, 113, 3, 3, 57, '#ffffff')
    grass(img, 60)
    sprite(img, ball_image(16, 3), 88, 42)
    for a, b in (((84, 38), (70, 28)), ((86, 46), (72, 40)), ((86, 54), (74, 52))):
        paint(img, capsule(a, b, 0.9), '#ffffff')
    up = dict(ell=(-27, -40), elr=(27, -40), hal=(-17, -53), har=(17, -53), dl=(0.28, -1), dr=(-0.28, -1))
    actor(img, keeper.kneel(7, 'yell', 1, up) | {'hands': 'palms'}, 44, 78, who(LIGHT_KIT, 2, 0))
    return img


def save():
    img = backdrop('#6f5842')
    crowd(img, 0, 52, 5)
    net(img, 6, 60)
    rect(img, 6, 4, 3, 58, '#ffffff')
    rect(img, 6, 4, 114, 3, '#ffffff')
    grass(img, 60)
    p = keeper.flying((0, -30), -60, 'shout')
    actor(img, p, 70, 88, who(DARK_KIT, 1, 1))
    point = keeper.glove_point(p)
    bx, by = point[0] - keeper.PIVOT[0] + 70, point[1] - keeper.PIVOT[1] + 88
    sprite(img, ball_image(15, 1), bx - 13, by - 10)
    return img


def sit(face, arms, lean=0.0):
    p = keeper.pose(dy=7, face=face)
    p.update(knl=(-12, -20), knr=(12, -20), ftl=(-11, -3), ftr=(11, -3), hands='palms')
    p['neck'] = (lean, -45)
    p['head'] = (lean * 1.6, -55)
    p.update(arms)
    return p


def bench():
    img = backdrop('#c4a874')
    rect(img, 0, 0, W, 10, '#4a4855')
    rect(img, 0, 10, W, 3, '#17121f')
    rect(img, 0, 13, W, 40, '#9c805a')
    for x in (2, 40, 78, 116):
        rect(img, x, 13, 3, 60, '#6f5842')
    rect(img, 0, 58, W, 7, '#6f4024')
    rect(img, 0, 65, W, 15, '#85828e')
    chin = dict(ell=(-9, -24), elr=(9, -24), hal=(-6, -41), har=(6, -41), dl=(0.2, -1), dr=(-0.2, -1))
    head_in = dict(ell=(-18, -30), elr=(18, -30), hal=(-10, -46), har=(10, -46), dl=(0.25, -1), dr=(-0.25, -1))
    lap = dict(ell=(-15, -31), elr=(15, -31), hal=(-5, -23), har=(5, -23), dl=(0.8, 0.6), dr=(-0.8, 0.6))
    actor(img, sit('glum', chin), 22, 78, who(LIGHT_KIT, 0, 1))
    actor(img, sit('sad', head_in) | {'head': (0, -52)}, 60, 80, who(LIGHT_KIT, 2, 0))
    actor(img, sit('sad', lap, 2), 99, 78, who(LIGHT_KIT, 1, 3))
    return img


def crowd_photo():
    """The stand itself: two packed rows close to the camera over the small heads behind."""
    img = backdrop()
    crowd(img, 0, 60, 11)
    for x, y, h in ((6, 2, 0), (84, 0, 1)):                  # flags
        rect(img, x, y, 2, 40, '#17121f')
        flag = polygon([(x + 2, y), (x + 32, y + 3), (x + 30, y + 18), (x + 2, y + 15)])
        paint(img, edge(flag), OUTLINE)
        paint(img, flag, '#ffffff')
        paint(img, flag & rect_set(0, y + 6, W, 5), '#4a4855')
    fans = ((16, 98, 0, 1, 'joy', DARK_KIT), (46, 95, 2, 0, 'yell', LIGHT_KIT), (76, 99, 1, 4, 'shout', DARK_KIT),
            (106, 96, 0, 6, 'joy', LIGHT_KIT),
            (0, 120, 1, 2, 'yell', LIGHT_KIT), (31, 123, 0, 3, 'smile', DARK_KIT), (62, 118, 2, 0, 'joy', LIGHT_KIT),
            (92, 122, 1, 1, 'shout', DARK_KIT), (121, 119, 2, 0, 'yell', LIGHT_KIT))
    for i, (x, y, skin, hair, face, kit) in enumerate(fans):
        pose = keeper.jumping(0, 0, face, high(i % 2 * 3)) | {'hands': 'palms' if i % 3 else 'fist'}
        actor(img, pose, x, y, who(kit, skin, hair))
    return img


def red_card():
    img = backdrop('#c4a874')
    crowd(img, 0, 40, 2)
    rect(img, 0, 40, W, 12, '#9c805a')
    grass(img, 52)
    referee_kit = {SHIRT: ('#65626f', '#34313f', '#262134'), TRIM: ('#eef4f6', '#b8ccd6', '#7f9aac'),
                   SHORTS: ('#4a4855', '#34313f', '#17121f'), SOCKS: ('#4a4855', '#34313f', '#17121f')}
    ref = keeper.pose(face='grit', ell=(-18, -36), elr=(21, -50), hal=(-17, -25), har=(20, -63), hands='bare',
                      dl=(0, 1), dr=(0, -1))
    actor(img, ref, 34, 86, who(referee_kit, 1, 6))
    card = polygon([(49, 1), (60, 3), (58, 19), (47, 17)])
    paint(img, edge(card), OUTLINE)
    paint(img, card, '#8e0f24')
    plead = keeper.pose(face='shock', ell=(-19, -36), elr=(19, -36), hal=(-27, -45), har=(27, -45), hands='palms',
                        dl=(-0.8, -0.6), dr=(0.8, -0.6), spread=1.8)
    actor(img, plead, 88, 86, who(LIGHT_KIT, 2, 0))
    return img


def rain():
    img = backdrop('#85828e')
    rect(img, 0, 0, W, 30, '#65626f')
    crowd(img, 18, 44, 14)
    grass(img, 44)
    for x, y, rx in ((24, 72, 18), (92, 66, 22), (64, 77, 14)):
        pool = ellipse_set(x, y, rx, 3.4)
        paint(img, pool, '#c9c5bd')
        paint(img, ellipse_set(x - 3, y - 1, rx * 0.5, 1.2), '#eef4f6')
    run = keeper.pose(sway=2, face='grit', ell=(-17, -40), elr=(22, -42), hal=(-22, -52), har=(27, -30),
                      hands='bare', dl=(0, -1), dr=(0, 1))
    run.update(knl=(-11, -18), ftl=(-13, -3), knr=(16, -24), ftr=(24, -17), toer=(1, 0.3))
    actor(img, run, 50, 78, who(LIGHT_KIT, 1, 0))
    sprite(img, ball_image(14, 5), 80, 58)
    for dx, dy in ((-9, -4), (-6, -9), (8, -7), (11, -2), (2, -11), (-12, 1), (14, 3)):
        rect(img, 85 + dx, 66 + dy, 1, 2, '#ffffff')
    rng = random.Random(3)
    for _ in range(150):
        x, y = rng.randrange(W), rng.randrange(H - 6)
        for i in range(rng.choice((3, 4, 5))):
            if 0 <= x - i // 2 < W:
                img.putpixel((x - i // 2, y + i), col('#eef4f6'))
    return img


def trophy():
    img = backdrop('#6f5842')
    crowd(img, 0, 60, 7)
    for i in range(0, 360, 20):                            # a burst behind the cup
        a = math.radians(i)
        paint(img, capsule((60 + 16 * math.cos(a), 24 + 16 * math.sin(a)),
                           (60 + 44 * math.cos(a), 24 + 44 * math.sin(a)), 0.8, 2.0),
              '#c4a874')
    lift = dict(ell=(-23, -57), elr=(23, -57), hal=(-14, -72), har=(14, -72), dl=(0.3, -1), dr=(-0.3, -1))
    for x, skin, hair in ((20, 3, 0), (101, 0, 3)):
        actor(img, keeper.jumping(0, 0, 'shout', high(8)) | {'hands': 'bare'}, x, 110, who(DARK_KIT, skin, hair))
    actor(img, keeper.jumping(0, 0, 'joy', lift) | {'hands': 'palms', 'behind': True}, 60, 112,
          who(LIGHT_KIT, 1, 0))
    sprite(img, trophies.serie_a(), 36, -3)
    for s in (-1, 1):                                      # the fingers that hold it
        paint(img, edge(capsule((60 + s * 16, 35), (60 + s * 9, 38), 3.2)), OUTLINE)
        paint(img, capsule((60 + s * 16, 35), (60 + s * 9, 38), 3.2), SKINS[1][1])
    return img


def bust_of(person, expr, table):
    return recolour(busts.bust(person, expr), table)


def signing(coach=1):
    img = backdrop('#c4a874')
    for row, y in enumerate(range(4, 60, 14)):
        for x in range(6 + (row % 2) * 10, W, 20):
            shield = polygon([(x, y), (x + 7, y), (x + 7, y + 5), (x + 3.5, y + 9), (x, y + 5)])
            paint(img, shield, '#9c805a')
    presi = next(p for p in CAST if p['id'] == 'presi')
    sprite(img, bust_of(presi, 'happy', LIGHT_KIT), 2, 14)
    chosen = COACHES[coach - 1]
    sprite(img, bust_of(chosen, 'happy',
                        DARK_KIT | {SKIN: tuple(SKINS[chosen['skin']]), HAIR: tuple(HAIRS[chosen['hair']])}), 70, 14)
    rect(img, 0, 62, W, 18, '#6f4024')
    rect(img, 0, 62, W, 2, '#c9854c')
    shirt = polygon([(45, 32), (53, 29), (57, 32), (63, 32), (67, 29), (75, 32), (85, 41), (79, 49), (73, 45),
                     (74, 72), (46, 72), (47, 45), (41, 49), (35, 41)])
    paint(img, edge(shirt), OUTLINE)
    paint(img, shirt, '#ffffff')
    paint(img, shirt & rect_set(0, 52, W, 6), '#4a4855')
    paint(img, shirt & rect_set(0, 60, W, 2), '#4a4855')
    for x, skin in ((38, 0), (82, chosen['skin'])):
        paint(img, edge(ellipse_set(x, 44, 4.5, 4)), OUTLINE)
        paint(img, ellipse_set(x, 44, 4.5, 4), SKINS[skin][0])
    return img


def farewell(coach=1):
    img = backdrop('#65626f')
    rect(img, 0, 0, W, 34, '#4a4855')
    rect(img, 0, 34, W, 30, '#9c805a')
    for x in range(6, 40, 7):                              # the gate
        rect(img, x, 12, 2, 52, '#17121f')
    rect(img, 2, 18, 42, 3, '#17121f')
    rect(img, 0, 64, W, 16, '#85828e')
    rect(img, 101, 4, 3, 66, '#17121f')
    rect(img, 84, 4, 19, 3, '#17121f')
    cone = polygon([(82, 10), (92, 10), (114, 68), (46, 68)])
    paint(img, {(x, y) for x, y in cone if 0 <= x < W and 0 <= y < H and dither(x, y, 0.45)}, '#e2cd9c')
    paint(img, ellipse_set(87, 9, 6, 3), '#f4f1dc')
    paint(img, ellipse_set(76, 72, 34, 5), '#c4a874')
    sprite(img, recolour(walker(0.1, coach=coach), who(LIGHT_KIT, 1, 0)), 40, -9)
    from .actors import tortoise_walk
    sprite(img, recolour(tortoise_walk()[0], {SHIRT: ('#eef4f6', '#b8ccd6', '#7f9aac')}), 4, 40)
    return img


def ventania():
    img = backdrop('#c4a874')
    rect(img, 0, 0, W, 40, '#e2cd9c')
    crowd(img, 10, 34, 20)
    for x in range(4, W, 16):
        rect(img, x, 30, 3, 20, '#6f5842')
    rect(img, 0, 36, W, 3, '#6f5842')
    grass(img, 48)
    paint(img, ellipse_set(58, 72, 38, 5), '#4a4855')
    big = scale2x(scale2x(tortoise(step=1)))
    big = recolour(big, {SHIRT: ('#ffffff', '#eef4f6', '#b8ccd6'), TRIM: ('#65626f', '#4a4855', '#34313f')})
    sprite(img, big, 12, 5)
    for x, y in ((100, 66), (104, 69), (97, 70)):          # its lettuce
        leaf = ellipse_set(x, y, 7, 4)
        paint(img, edge(leaf), OUTLINE)
        paint(img, leaf, '#c9c5bd')
        paint(img, capsule((x - 5, y), (x + 5, y - 1), 0.7), '#65626f')
    return img


def mimosa():
    img = backdrop('#e2cd9c')
    for x in range(W):
        top = int(30 + 8 * math.sin(x / 17 + 1))
        rect(img, x, top, 1, H - top, '#9c805a')
    rect(img, 8, 20, 30, 22, '#6f5842')
    paint(img, polygon([(5, 21), (23, 10), (41, 21)]), '#4a3a34')
    grass(img, 52)
    rect(img, 0, 44, W, 3, '#6f4024')
    for x in range(8, W, 22):
        rect(img, x, 40, 3, 18, '#6f4024')
    paint(img, ellipse_set(60, 71, 40, 5), '#4a4855')
    sprite(img, scale2x(cow('chew', 1)), 16, 14)
    return img


def ribbon():
    img = backdrop('#c4a874')
    rect(img, 0, 0, W, 30, '#e2cd9c')
    for x, w in ((4, 30), (86, 30)):
        rect(img, x, 14, w, 40, '#9c805a')
        paint(img, polygon([(x - 3, 15), (x + w / 2, 3), (x + w + 3, 15)]), '#6f5842')
        rect(img, x + 10, 30, 10, 24, '#4a3a34')
    crowd(img, 44, 66, 25)
    mayor = next(p for p in CAST if p['id'] == 'prefeito')
    big = scale2x(bust_of(mayor, 'happy', {}))
    sprite(img, big, 12, -6)
    band = rect_set(0, 66, 120, 7)
    paint(img, edge(band), OUTLINE)
    paint(img, band, '#ffffff')
    paint(img, rect_set(0, 69, 120, 1), '#a6a3a8')
    bow = capsule((88, 69), (80, 62), 2.5, 5) | capsule((88, 69), (96, 62), 2.5, 5) | ellipse_set(88, 69, 4, 4) \
        | capsule((87, 70), (83, 79), 2) | capsule((89, 70), (93, 79), 2)
    paint(img, edge(bow), OUTLINE)
    paint(img, bow, '#65626f')
    return img


def empty_stadium():
    img = backdrop('#e2cd9c')
    rect(img, 0, 8, W, 5, '#4a4855')
    rect(img, 0, 13, W, 40, '#a6a3a8')
    for row, y in enumerate(range(16, 52, 7)):
        rect(img, 0, y + 4, W, 2, '#65626f')
        for x in range(2, W, 6):
            rect(img, x, y, 4, 4, '#85828e')
    for x in (28, 88):
        rect(img, x, 13, 6, 40, '#c9c5bd')
    for x in (6, 106):
        rect(img, x + 3, 0, 2, 16, '#4a4855')
        rect(img, x - 2, 0, 12, 6, '#34313f')
    rect(img, 0, 53, W, 27, '#85828e')
    for y in range(53, 80, 8):
        rect(img, 0, y, W, 4, '#9c805a')
    rect(img, 0, 57, W, 2, '#f4f1dc')
    for x in (34, 84):
        rect(img, x, 34, 3, 25, '#f4f1dc')
    rect(img, 34, 34, 53, 3, '#f4f1dc')
    for x in range(38, 84, 6):
        rect(img, x, 37, 1, 20, '#c9c5bd')
    paint(img, ellipse_set(78, 72, 15, 3), '#4a3a34')
    sprite(img, ball_image(13, 2), 63, 61)
    return img


def continent():
    """The night of the title: the captain lifts the cup, the condor overhead. The shirt is printed last, in the
    key colours, so that the game paints it with the club's."""
    img = backdrop('#556b80')
    crowd(img, 38, 62, 31)
    grass(img, 62)
    for x, y in ((12, 9), (26, 4), (100, 14), (110, 5), (18, 24), (96, 30)):
        rect(img, x - 1, y, 3, 1, '#f4f1dc')
        rect(img, x, y - 1, 1, 3, '#f4f1dc')
    for d in (-1, 1):                                          # the condor, wings wide
        polygon_ = [(90, 10), (90 + d * 7, 7), (90 + d * 17, 5), (90 + d * 23, 1), (90 + d * 22, 5),
                    (90 + d * 26, 4), (90 + d * 22, 9), (90 + d * 24, 10), (90 + d * 17, 12), (90 + d * 7, 13),
                    (90, 18)]
        poly(img, polygon_, '#17121f')
        rect(img, 90 + d * 8 - 3, 9, 7, 2, '#f4f1dc')
    rect(img, 88, 8, 4, 4, '#f4f1dc')
    rect(img, 89, 6, 3, 3, '#6f5842')
    arms = (((-17, -56), (-9, -72), (1, -1), 'fist'), ((17, -56), (9, -72), (-1, -1), 'fist'))
    man_ = front_person((80, 112), (40, 108), 0.72, coat=None, kit=True, skin=1, hair=0, face='joy', arms=arms)
    recolour(man_, {SHORTS: LIGHT_KIT[SHORTS], SOCKS: LIGHT_KIT[SOCKS]})
    sprite(img, man_, 16, -30)
    gold, shade = '#f7c62f', '#d57f24'
    poly(img, [(45, 2), (67, 2), (65, 13), (59, 18), (53, 18), (47, 13)], gold, outline=OUTLINE)
    for d, x in ((-1, 45), (1, 67)):
        for a, b in (((x, 4), (x + d * 5, 5)), ((x + d * 5, 5), (x + d * 1, 12))):
            line(img, a, b, gold, 2)
    rect(img, 54, 18, 5, 5, shade)
    rect(img, 50, 23, 13, 3, gold)
    rect(img, 49, 2, 3, 10, '#fbf4d8')
    out = print_(img)
    # the shirt: back to the keys wherever the captain's cloth is what shows
    keys = {col(c) for c in SHIRT + TRIM}
    src, dst = img.load(), out.load()
    for y in range(58):                                        # above the waist: the shirt only
        for x in range(W):
            if src[x, y] in keys:
                dst[x, y] = src[x, y]
    return out


SHOTS = {'goal': goal, 'own-goal': own_goal, 'save': save, 'bench': bench, 'crowd': crowd_photo,
         'red-card': red_card, 'rain': rain, 'trophy': trophy, 'signing': signing, 'farewell': farewell,
         'ventania': ventania, 'mimosa': mimosa, 'ribbon': ribbon, 'empty-stadium': empty_stadium}
PAINT = {f'paper/photo-{name}': (lambda f=fn: print_(f())) for name, fn in SHOTS.items()}
PAINT['paper/photo-continent'] = continent
for _n in range(1, 9):
    PAINT[f'paper/photo-farewell-coach-{_n}'] = lambda n=_n: print_(farewell(n))
    PAINT[f'paper/photo-signing-coach-{_n}'] = lambda n=_n: print_(signing(n))


# ---------------------------------------------------------------- the paper boy
def paper_boy():
    """A kid in a cap waves the late edition and shouts. 80x64, feet at the pivot."""
    frames = []
    k = 0.68
    for i, (lift, dy, face) in enumerate(((0, 0, 'shout'), (-3, -2, 'yell'), (-4, -3, 'yell'), (-2, -1, 'shout'),
                                          (1, 0, 'smile'), (2, 1, 'smile'))):
        p = keeper.pose(dy=dy * 1.5, face=face, hands='bare')
        p.update(head=(0, -60 + dy), ell=(-19, -38 + dy), elr=(22, -52 + lift), hal=(-9, -30 + dy),
                 har=(23 + lift, -62 + lift), dl=(0.6, 0.8), dr=(0, -1))

        def small(v):
            return (v[0] * k, v[1] * k)

        q = dict(p)
        for key in ('hip', 'neck', 'shl', 'shr', 'ell', 'elr', 'hal', 'har', 'hpl', 'hpr', 'knl', 'knr', 'ftl',
                    'ftr'):
            q[key] = small(p[key])
        q['head'] = (p['head'][0] * k, p['neck'][1] * k - 8)
        body = recolour(keeper.draw(q, k), {SHIRT: ('#dcf1f4', '#9ad3ee', '#556b80'), SOCKS: ('#ffffff', '#eef4f6', '#b8ccd6'),
                                            TRIM: ('#c9854c', '#8a5030', '#4f2c1e'), SKIN: tuple(SKINS[1]),
                                            SHORTS: ('#c9854c', '#8a5030', '#4f2c1e'), HAIR: tuple(HAIRS[1])})
        img = canvas(80, 64)
        sprite(img, body, 40 - keeper.PIVOT[0], 62 - keeper.PIVOT[1])
        hx, hy = int(40 + q['har'][0]), int(62 + q['har'][1])
        head_x, head_y = int(40 + q['head'][0]), int(62 + q['head'][1])
        # flat cap with its peak, and the satchel of papers on the far hip
        cap = ellipse_set(head_x, head_y - 8.5, 10.5, 4.2) | rect_set(head_x, head_y - 8, 15, 2)
        paint(img, edge(cap), OUTLINE)
        paint(img, cap, '#4f2c1e')
        paint(img, ellipse_set(head_x - 2, head_y - 10, 6, 1.6), '#8a5030')
        paint(img, capsule((34, 62 - 37 * k - 8), (49, 45), 0.9), '#4f2c1e')
        rect(img, 47, 40, 9, 5, '#f4f1dc')
        rect(img, 48, 42, 7, 1, '#4a3a34')
        bag = polygon([(46, 44), (58, 44), (57, 53), (47, 53)])
        paint(img, edge(bag), OUTLINE)
        paint(img, bag, '#a9683a')
        paint(img, bag & rect_set(0, 44, 80, 3), '#c9854c')
        # the paper in the raised hand
        tip = (-2, 0, 2, 1, -1, -2)[i]
        page = polygon([(hx - 9, hy - 11 + tip), (hx + 9, hy - 11 - tip), (hx + 8, hy + 1 - tip),
                        (hx - 8, hy + 1 + tip)])
        page &= rect_set(0, 0, 80, 64)
        paint(img, edge(page), OUTLINE)
        paint(img, page, '#f4f1dc')
        for row in (-8, -6, -3, -1):
            paint(img, rect_set(hx - 6, hy + row, 12, 1 if row > -8 else 2) & page, '#4a3a34')
        paint(img, ellipse_set(hx - 1, hy + 2, 3.2, 2.8), SKINS[1][1])
        paint(img, edge(ellipse_set(hx - 1, hy + 2, 3.2, 2.8)) - page, OUTLINE)
        if i in (1, 2, 3):                                 # the shout
            for a, b in (((head_x - 16, head_y + 3), (head_x - 21, head_y + 2)),
                         ((head_x - 15, head_y - 5), (head_x - 20, head_y - 8))):
                paint(img, capsule(a, b, 0.8), '#ffffff')
        frames.append(img)
    return frames


PAINT['paper/boy'] = paper_boy
