"""The penalty scene: the goal at night and by day, the net that gives, the ball's companions, the
referee and the marks of the shootout board."""
import math
import random

from draw import SHIRT, TRIM, dither
import outdoors

from .balls import ball_image
from .body import arm, leg, shorts, torso
from .common import HAIRS, OUTLINE, SKINS, canvas, col, edge, ellipse_set, paint, rect_set
from .fig import (HAIR, SHIRT as K_SHIRT, SHORTS as K_SHORTS, SKIN as K_SKIN, SOCKS as K_SOCKS, TRIM as K_TRIM,
                  Pen, add, capsule, fist, polygon, unit)
from . import heads, manifest
from palette import rgb

W, H = 480, 270
NX, NY = manifest.NET_AT
NW, NH = manifest.NET_CELL


def rect(img, x, y, w, h, c):
    paint(img, rect_set(max(0, x), max(0, y), min(w, img.width - x), min(h, img.height - y)), c)


def hline(img, x, y, w, c):
    rect(img, x, y, w, 1, c)


def dots(img, x, y, w, h, c, level):
    paint(img, {(i, j) for i, j in rect_set(x, y, w, h) if dither(i, j, level)}, c)


# ---------------------------------------------------------------- what is behind the net
def crowd(img, night, top, bottom, seed=7):
    """Rows of supporters, home colours in the majority; they grow a little towards the pitch."""
    rng = random.Random(seed)
    rect(img, 0, top, W, bottom - top, 'x' if night else 'v')
    y = top + 2
    row = 0
    while y < bottom - 4:
        step = 8 + (y - top) // 40
        hline(img, 0, y + step, W, 'y' if night else 'w')
        x = -(row % 2) * 4
        while x < W:
            up = rng.random() < 0.18
            shirt = rng.choice([SHIRT[1], SHIRT[1], SHIRT[2], SHIRT[2], SHIRT[0] if not night else SHIRT[2],
                                TRIM[1], 'w', 'v'])
            skin = rng.choice(SKINS[:4] + SKINS[4:])
            hair = rng.choice(HAIRS[:6])
            tone = skin[2] if night and rng.random() < 0.6 else skin[1]
            yy = y - (2 if up else 0)
            # shoulders, head, hair
            paint(img, rect_set(x + 1, yy + 5, 6, step - 4) | rect_set(x, yy + 6, 8, step - 6), shirt)
            paint(img, rect_set(x + 2, yy + 1, 4, 4), tone)
            paint(img, rect_set(x + 2, yy, 4, 2) | {(x + 2, yy + 2)}, hair[1])
            if up:
                paint(img, {(x, yy + 3), (x, yy + 4), (x + 7, yy + 3), (x + 7, yy + 4)}, tone)
                paint(img, {(x, yy + 5), (x + 7, yy + 5)}, shirt)
            x += 9
        y += step
        row += 1
    # the stands step back into the shade, so the keeper stands out
    dots(img, 0, top, W, bottom - top, 'y' if night else 'w', 0.38)
    for x in (58, 238, 418):                      # stairways cut the stands
        rect(img, x, top, 8, bottom - top, 'y' if night else 'v')
        for j in range(top + 3, bottom, 5):
            hline(img, x, j, 8, 'w' if night else 't')
    if night:
        rng = random.Random(seed + 1)
        for _ in range(26):                       # phone lights and flashes
            x, j = rng.randrange(W), rng.randrange(top, bottom - 4)
            paint(img, {(x, j)}, '#ffffff')
            if rng.random() < 0.3:
                paint(img, {(x - 1, j), (x + 1, j), (x, j - 1), (x, j + 1)}, '#dcf1f4')


def banner(img, x, y, w, style):
    """A supporters' flag hung on the rail: stripes or a diamond, never words."""
    rect(img, x, y, w, 12, SHIRT[1])
    if style == 0:
        hline(img, x, y + 3, w, TRIM[0])
        hline(img, x, y + 4, w, TRIM[0])
        hline(img, x, y + 8, w, TRIM[1])
    else:
        for i in range(8, w - 6, 16):
            paint(img, polygon([(x + i, y + 6), (x + i + 5, y + 1), (x + i + 10, y + 6), (x + i + 5, y + 11)]),
                  TRIM[0])
    paint(img, edge(rect_set(x, y, w, 12)), OUTLINE)
    hline(img, x + 1, y + 10, w - 2, SHIRT[2])


def boards(img, night):
    """Advertising boards with shapes only, no brands."""
    y, h = 136, 18
    colours = ['#1a5189', '#b85e00', '#075a49', '#8e0f24', '#37576a', '#58771e']
    for i, x in enumerate(range(0, W, 60)):
        c = colours[i % len(colours)]
        rect(img, x, y, 60, h, c)
        light = '#ebd999'
        kind = i % 4
        if kind == 0:
            for k in range(4):
                paint(img, polygon([(x + 10 + k * 11, y + 14), (x + 15 + k * 11, y + 4), (x + 20 + k * 11, y + 14)]),
                      light)
        elif kind == 1:
            for k in range(3):
                paint(img, ellipse_set(x + 16 + k * 14, y + 9, 5, 5), light)
                paint(img, ellipse_set(x + 16 + k * 14, y + 9, 2, 2), c)
        elif kind == 2:
            for k in range(5):
                paint(img, polygon([(x + 6 + k * 11, y + 15), (x + 12 + k * 11, y + 3), (x + 17 + k * 11, y + 3),
                                    (x + 11 + k * 11, y + 15)]), light)
        else:
            rect(img, x + 8, y + 5, 44, 3, light)
            rect(img, x + 8, y + 10, 30, 3, light)
        paint(img, rect_set(x, y, 1, h), OUTLINE)
    hline(img, 0, y - 1, W, 'z')
    hline(img, 0, y + h, W, 'z')
    hline(img, 0, y + h - 1, W, 'y')
    if night:
        dots(img, 0, y, W, 4, 'y', 0.35)


def pitch(img, night):
    rect(img, 0, 155, W, H - 155, 'g')
    y, k, step = 155, 0, 5
    while y < H:
        rect(img, 0, y, W, step, 'h' if k % 2 else 'g')
        y += step
        step += 4 if step < 30 else 0
        k += 1
    rng = random.Random(3)
    for _ in range(1500):                          # blades, longer near the camera
        x, y = rng.randrange(W), rng.randrange(157, H - 2)
        c = rng.choice(['i', 'j', 'j', 'i', 'k'])
        paint(img, {(x, y)} | ({(x, y + 1)} if y > 200 else set()), c)
    # goal line, goal area, spot
    rect(img, 0, 163, W, 2, 'l')
    for x0, x1 in ((48, 14), (432, 466)):
        paint(img, capsule((x0, 165), (x1, 199), 1.2), 'l')
    rect(img, 13, 198, 454, 3, 'l')
    paint(img, ellipse_set(240, 231, 9, 3.4), 'k')
    paint(img, ellipse_set(240, 230, 8, 3), '#f4f1dc')
    paint(img, ellipse_set(240, 230.5, 5, 1.6), '#dfead2')
    # shadow of the goal and dark corners
    dots(img, 88, 165, 308, 5, 'k', 0.5)
    for j in range(170, H):
        reach = int(70 * ((j - 170) / 100.0) ** 1.2) + (26 if night else 0)
        for i in list(range(0, reach)) + list(range(W - reach, W)):
            d = min(i, W - 1 - i)
            if dither(i, j, max(0.0, 0.75 * (1 - d / max(1, reach)))):
                paint(img, {(i, j)}, 'k')


def sky(img, night):
    if night:
        for y, c in ((0, '#0c1f29'), (14, '#08222f'), (26, '#1b3644')):
            rect(img, 0, y, W, 16, c)
        dots(img, 0, 11, W, 3, '#08222f', 0.5)
        dots(img, 0, 23, W, 3, '#1b3644', 0.5)
        rng = random.Random(11)
        for _ in range(70):
            paint(img, {(rng.randrange(W), rng.randrange(28))}, rng.choice(['f', 'a', 's']))
    else:
        view = outdoors.sky().crop((0, 60, W, 100))
        img.paste(view, (0, 0))
    # the roof of the far stand
    rect(img, 0, 32, W, 8, 'w' if night else 'u')
    hline(img, 0, 32, W, 'z')
    hline(img, 0, 33, W, 'u' if night else 's')
    hline(img, 0, 39, W, 'z')
    for x in range(10, W, 36):
        rect(img, x, 40, 3, 6, 'z')


def floodlights(img, night):
    for x in (14, 414):
        rect(img, x + 24, 18, 4, 16, 'w')
        rect(img, x, 2, 52, 18, 'x')
        paint(img, edge(rect_set(x, 2, 52, 18)), OUTLINE)
        for i in range(6):
            for j in range(2):
                lx, ly = x + 3 + i * 8, 5 + j * 7
                rect(img, lx, ly, 6, 5, '#fbf4d8' if night else '#b8ccd6')
                if night:
                    hline(img, lx + 1, ly + 1, 4, '#ffffff')
        if night:                                   # a thin glow around the lamps
            cx, cy = x + 26, 11
            halo = {(i, j) for i, j in rect_set(x - 24, 0, 100, 34) - rect_set(x - 1, 1, 54, 20)
                    if 0 <= i < W and dither(i, j, 0.5 * max(0.0, 1.35 - math.hypot((i - cx) / 34, (j - cy) / 13)))}
            paint(img, halo, '#556b80')


def backdrop(night):
    img = canvas(W, H, '#08222f')
    sky(img, night)
    floodlights(img, night)
    crowd(img, night, 40, 136)
    for x, w, style in ((14, 40, 0), (116, 66, 1), (300, 66, 0), (430, 40, 1)):
        banner(img, x, 122, w, style)
    boards(img, night)
    pitch(img, night)
    return img


# ---------------------------------------------------------------- the goal itself
FRONT = (88, 60, 392, 164)                      # posts' centre lines and crossbar
BACK = (104, 76, 376, 152)                      # the frame behind, seen smaller


def mesh_lines():
    """Every thread of the net as a polyline of points one pixel apart."""
    fx0, fy0, fx1, fy1 = FRONT
    bx0, by0, bx1, by1 = BACK
    lines = []

    def seg(a, b):
        n = max(1, int(max(abs(b[0] - a[0]), abs(b[1] - a[1]))))
        lines.append([(a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n) for i in range(n + 1)])

    for i in range(0, 35):                                   # back sheet, vertical and horizontal
        x = bx0 + (bx1 - bx0) * i / 34
        seg((x, by0), (x, by1))
    for j in range(0, 10):
        y = by0 + (by1 - by0) * j / 9
        seg((bx0, y), (bx1, y))
    for i in range(0, 35, 2):                                # the roof
        seg((fx0 + (fx1 - fx0) * i / 34, fy0), (bx0 + (bx1 - bx0) * i / 34, by0))
    seg(((fx0 + bx0) / 2, (fy0 + by0) / 2), ((fx1 + bx1) / 2, (fy0 + by0) / 2))
    for side_f, side_b in ((fx0, bx0), (fx1, bx1)):          # the two sides
        for j in range(0, 10):
            seg((side_f, fy0 + (fy1 - fy0) * j / 9), (side_b, by0 + (by1 - by0) * j / 9))
        mid = (side_f + side_b) / 2
        seg((mid, (fy0 + by0) / 2), (mid, (fy1 + by1) / 2))
    return lines


IMPACT = {'left': (136, 118), 'centre': (240, 108), 'right': (344, 118)}
# where the ball of the high and low targets lands (manifest.PENALTY_LAYOUT['targets'])
for _side, _x in (('left', 122), ('centre', 240), ('right', 358)):
    IMPACT[f'{_side}-high'], IMPACT[f'{_side}-low'] = (_x, 88), (_x, 144)
PUSH = (1.0, 0.72, -0.28, 0.3, -0.12, 0.0)


def give(p, at, amount):
    """Where a point of the net goes when the ball drags a pocket around `at`."""
    dx, dy = p[0] - at[0], p[1] - at[1]
    fall = math.exp(-(dx * dx + dy * dy) / (2 * 30.0 ** 2))
    k = 0.46 * amount * fall
    return p[0] - dx * k, p[1] - dy * k + 5.0 * amount * fall


def net(img, night, at=None, amount=0.0):
    thread = '#a6a3a8' if night else '#c9c5bd'
    m = set()
    for line in mesh_lines():
        for p in line:
            if at is not None:
                p = give(p, at, amount)
            m.add((int(math.floor(p[0])), int(math.floor(p[1]))))
    if at is not None and amount > 0.05:              # the pocket casts a shade behind itself
        hollow = ellipse_set(at[0], at[1] + 4, 20 * amount, 16 * amount)
        paint(img, {(x, y) for x, y in hollow if dither(x, y, 0.4)}, 'y' if night else 'w')
    paint(img, m, thread)
    if at is not None and amount > 0.3:
        paint(img, {(x, y) for x, y in m if math.hypot(x - at[0], y - at[1] - 4) < 20 * amount}, '#ffffff')
    # back bars
    bx0, by0, bx1, by1 = BACK
    for a, b in (((bx0, by1), (bx1, by1)), ((FRONT[0], FRONT[3]), (bx0, by1)), ((FRONT[2], FRONT[3]), (bx1, by1))):
        paint(img, capsule(a, b, 1.1), 'u')


def frame_posts(img):
    fx0, fy0, fx1, fy1 = FRONT
    posts = (rect_set(fx0 - 3, fy0 - 3, 6, fy1 - fy0 + 4) | rect_set(fx1 - 3, fy0 - 3, 6, fy1 - fy0 + 4)
             | rect_set(fx0 - 3, fy0 - 3, fx1 - fx0 + 6, 6))
    paint(img, edge(posts), OUTLINE)
    paint(img, posts, '#eef4f6')
    paint(img, {(x, y) for x, y in posts if (x + 2, y) not in posts or (x, y + 2) not in posts}, '#b8ccd6')
    paint(img, {(x, y) for x, y in posts if (x - 1, y) not in posts or (x, y - 1) not in posts}, '#ffffff')
    for x in (fx0 - 5, fx1 - 5):
        paint(img, ellipse_set(x + 5, fy1 + 1, 6, 2), 'k')
        rect(img, x + 2, fy1 - 3, 6, 4, '#c9c5bd')


_backdrops = {}


def scene(night, side=None, amount=0.0):
    if night not in _backdrops:
        _backdrops[night] = backdrop(night)
    img = _backdrops[night].copy()
    net(img, night, IMPACT[side] if side else None, amount)
    frame_posts(img)
    return img


def shake(side, night):
    return [scene(night, side, a).crop((NX, NY, NX + NW, NY + NH)) for a in PUSH]


# ---------------------------------------------------------------- small things
def ball_strip(size):
    return [ball_image(size, i) for i in range(8)]


def ball_shadow():
    img = canvas(18, 6)
    m = ellipse_set(9, 3, 9, 3)
    paint(img, {(x, y) for x, y in m if dither(x, y, 0.6) or abs(x - 8.5) < 5 and abs(y - 2.5) < 1.5}, '#2d6a38')
    return img


def dust():
    """Grass and chalk kicked up at the strike or at a landing; ground at the pivot."""
    rng = random.Random(5)
    bits = [(rng.uniform(-1, 1), rng.uniform(0.3, 1)) for _ in range(12)]
    frames = []
    for k in range(6):
        img = canvas(40, 20)
        t = (k + 1) / 6
        for dx, size, c in ((-9, 4.5, '#e2cd9c'), (8, 4.0, '#e2cd9c'), (0, 5.0, '#f3e6c4')):
            r = size * (0.5 + t) * (1.15 - t * 0.75)
            cx = 20 + dx * (0.4 + t)
            m = ellipse_set(cx, 18 - r * 0.6 - t * 2, r, r * 0.7)
            paint(img, {(x, y) for x, y in m if t < 0.5 or dither(x, y, 1.5 - t * 1.4)}, c)
        for vx, vy in bits:
            x = int(20 + vx * 19 * t)
            y = int(17 - vy * 16 * math.sin(min(1.0, t * 1.1) * math.pi * 0.8))
            if 0 <= x < 39 and 0 <= y < 19:
                paint(img, {(x, y), (x + 1, y)}, '#53a446' if vy > 0.6 else '#2d6a38')
        frames.append(img)
    return frames


REF = {K_SHIRT: ('#ffd21f', '#f7c62f', '#d57f24'), K_TRIM: ('#37576a', '#1b3644', '#0c1f29'),
       K_SHORTS: ('#4a4855', '#34313f', '#17121f'), K_SOCKS: ('#4a4855', '#34313f', '#17121f'),
       K_SKIN: tuple(SKINS[2]), HAIR: tuple(HAIRS[6])}


def recolour(img, table):
    mapping = {rgb(k): rgb(v) for key, ramp in table.items() for k, v in zip(key, ramp)}
    px = img.load()
    for y in range(img.height):
        for x in range(img.width):
            if px[x, y] in mapping:
                px[x, y] = mapping[px[x, y]]
    return img


def referee():
    """Lifts the whistle, blows and points to the spot (to the screen's left)."""
    K = 1.1

    def draw(mouth_hand, point, face, sound):
        pen = Pen((80, 96), (46, 95))
        hip, neck, head = (4, -34), (4, -61), (4, -72)
        for s, toe in ((-1, (-0.35, 1)), (1, (0.35, 1))):
            leg(pen, (4 + s * 6, -34), (4 + s * 8, -19), (4 + s * 9, -5), 1.05, toe)
        shorts(pen, neck, hip, [((-2, -34), (-4, -19)), ((10, -34), (12, -19))], 1.05)
        torso(pen, neck, hip, K)
        pen.part(capsule(neck, head, 4.4), K_SKIN)
        pen.stamp(heads.front(face), head)
        # the arm on the screen's right brings the whistle up
        elbow, hand = mouth_hand
        arm(pen, (16, -57), elbow, hand, 1.0, sleeve='short')
        fist(pen, hand, unit((head[0] - hand[0], head[1] - hand[1])), -1, 0.9, K_SKIN)
        if hand[1] < -58:
            whistle = capsule((head[0] + 2, head[1] + 7.5), (head[0] + 5, head[1] + 8), 1.7)
            pen.part(whistle, ('#eef4f6', '#b8ccd6', '#7f9aac'), lit=(1, 1), dark=(1, 1))
        elbow, hand, way = point
        arm(pen, (-8, -57), elbow, hand, 1.0, sleeve='short')
        fist(pen, hand, way, 1, 0.9, K_SKIN)
        if way[0] < -0.5:                                   # the finger that points
            d = unit(way)
            pen.part(capsule((hand[0] + d[0] * 6, hand[1] + d[1] * 6), (hand[0] + d[0] * 12, hand[1] + d[1] * 12),
                             1.6), K_SKIN, lit=(1, 1), dark=(1, 1))
        if sound:
            for a, b in (((13, -76), (16 + sound, -79)), ((14, -70), (18 + sound, -70)), ((13, -64), (16 + sound, -61))):
                pen.line(a, b, '#ffffff', 1.2)
        return recolour(pen.img, REF)

    down = ((-14, -44), (-14, -30), (0, 1))
    rest = ((21, -44), (20, -31))
    return [
        draw(rest, down, 'calm', 0),
        draw(((24, -48), (15, -56)), down, 'calm', 0),
        draw(((24, -54), (14, -62)), down, 'grit', 0),
        draw(((24, -54), (14, -62)), ((-16, -50), (-20, -46), (-1, 0.35)), 'grit', 1),
        draw(((24, -54), (14, -62)), ((-19, -56), (-23, -57), (-1, 0.05)), 'grit', 3),
        draw(((24, -54), (14, -62)), ((-19, -56), (-23, -57), (-1, 0.05)), 'grit', 5),
    ]


# ---------------------------------------------------------------- the shootout board
def mark(kind):
    img = canvas(16, 16)
    disc = ellipse_set(8, 8, 7, 7)
    paint(img, edge(disc), OUTLINE)
    if kind == 'pending':
        paint(img, disc, '#324b59')
        hole = ellipse_set(8, 8, 4.6, 4.6)
        paint(img, edge(hole), '#c3aa55')
        paint(img, hole, '#0c1f29')
        return img
    paint(img, disc, '#075a49' if kind == 'scored' else '#8e0f24')
    paint(img, {(x, y) for x, y in disc if (x - 2, y - 2) not in disc}, '#86e3bd' if kind == 'scored' else '#ff7a66')
    if kind == 'scored':
        sign = capsule((4, 8.5), (7, 11.5), 1.2) | capsule((7, 11.5), (12.5, 5), 1.2)
    else:
        sign = capsule((5, 5), (11, 11), 1.2) | capsule((11, 5), (5, 11), 1.2)
    paint(img, edge(sign) & disc, OUTLINE)
    paint(img, sign, '#ffffff')
    return img


PAINT = {}
for _suffix, _night in (('', True), ('-day', False)):
    PAINT[f'penalty/goal{_suffix}'] = lambda n=_night: scene(n)
    for _side in IMPACT:
        PAINT[f'penalty/net-shake-{_side}{_suffix}'] = lambda s=_side, n=_night: shake(s, n)
for _i, _size in enumerate(manifest.BALLS, 1):
    PAINT[f'penalty/ball-{_i}'] = lambda s=_size: ball_strip(s)
PAINT.update({'penalty/ball-shadow': ball_shadow, 'penalty/dust': dust, 'penalty/referee-whistle': referee})
for _m in ('scored', 'missed', 'pending'):
    PAINT[f'penalty/mark-{_m}'] = lambda k=_m: mark(k)
