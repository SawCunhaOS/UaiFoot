"""Looped details of the scenes. Each strip says where it goes in the "on" field of season16.json: the
top left corner, in art pixels of the scene, in the order the strips are listed (later ones on top)."""
import math
import random

from .common import HAIRS, SKINS, canvas, col, edge, ellipse_set, line_set, paint, poly_set, rect_set
from draw import SHIRT, TRIM, blob, dither
from palette import KEYS
from pix import box, hline, line, outline, poly, put, rect, stamp, vline
from rig import stamp as layer
import player

OFFICES = ('president-congrats', 'president-ultimatum', 'president-sacking')


def at(x, y, *scenes):
    return [{'scene': s, 'x': x, 'y': y} for s in scenes]


# ---------------------------------------------------------------- office
def fan():
    """A desk fan, 24x26, three blades turning behind the cage."""
    frames = []
    for k in range(4):
        img = canvas(24, 26)
        rect(img, 10, 20, 4, 4, 'z')
        rect(img, 5, 23, 14, 3, 'x')
        box(img, 5, 23, 14, 3, outline='z')
        blob(img, 12, 11, 11, 11, 'z')
        blob(img, 12, 11, 10, 10, 'a')
        blob(img, 12, 11, 8.5, 8.5, 'w')
        for b in range(3):
            ang = math.radians(b * 120 + k * 30)
            for r, s in ((3, 2.2), (5, 2.8), (6.5, 2.2)):
                a2 = ang + r * 0.07
                blob(img, 12 + r * math.cos(a2), 11 + r * math.sin(a2), s, s, '0')
        for a in range(0, 360, 45):
            line(img, (12, 11), (int(12 + 9 * math.cos(math.radians(a))), int(11 + 9 * math.sin(math.radians(a)))),
                 'b') if a % 90 == 0 else None
        blob(img, 12, 11, 2.5, 2.5, '9')
        put(img, 5, 5, '9')
        put(img, 6, 4, '9')
        frames.append(img)
    return frames


def steam():
    """Two wisps rising and thinning, 14x20."""
    frames = []
    for k in range(6):
        img = canvas(14, 20)
        for wisp, phase in ((4, 0.0), (9, 2.4)):
            for j in range(18):
                y = 19 - j
                age = j / 18
                x = wisp + round(2.2 * math.sin(j * 0.55 - k * math.tau / 6 + phase))
                on = ((j - k * 3) % 18) / 18 < 0.72
                if on and (age < 0.5 or dither(x, y, 1.2 - age)):
                    put(img, x, y, '#ffffff' if age < 0.55 else '#b8ccd6')
                    if age < 0.4:
                        put(img, x + 1, y, '#b8ccd6')
        frames.append(img)
    return frames


def hourglass():
    frames = []
    for k in range(6):
        img = canvas(14, 20)
        rect(img, 1, 0, 12, 2, '3')
        rect(img, 1, 18, 12, 2, '3')
        box(img, 1, 0, 12, 3, outline='z')
        box(img, 1, 17, 12, 3, outline='z')
        glass = poly_set([(3, 3), (11, 3), (11, 5), (8, 10), (11, 15), (11, 17), (3, 17), (3, 15), (6, 10),
                          (3, 5)])
        paint(img, edge(glass) - rect_set(0, 0, 14, 3) - rect_set(0, 17, 14, 3), '#17121f')
        paint(img, glass, '#dcf1f4')
        top = 4 + k
        paint(img, {(x, y) for x, y in glass if top <= y < 10}, '#f7c62f')
        paint(img, {(x, y) for x, y in glass if y >= 16 - k and y >= 11 + abs(x - 6.5) * 0.4}, '#d57f24')
        paint(img, {(x, y) for x, y in glass if y >= 16 and k > 0}, '#d57f24')
        for y in range(10, 16):
            if (y + k) % 2 == 0:
                put(img, 7, y, '#f7c62f')
        frames.append(img)
    return frames


def rain():
    """Drops on the office window, 94x52; the wooden bars stay in front."""
    rng = random.Random(9)
    drops = [(rng.randrange(94), rng.randrange(52), rng.choice([3, 4, 5])) for _ in range(75)]
    frames = []
    for k in range(4):
        img = canvas(94, 52)
        for x, y, n in drops:
            yy = (y + k * 13) % 52
            for i in range(n):
                px, py = x - i // 2, (yy - i) % 52
                if px not in (47, 48) and py != 25:
                    put(img, px, py, '#dcf1f4' if i < 2 else '#b8ccd6')
        frames.append(img)
    return frames


# ---------------------------------------------------------------- press room
def flash():
    """A camera flash: nothing, burst, ring, gone. 24x24."""
    frames = []
    for k in range(6):
        img = canvas(24, 24)
        c = 12
        if k == 1:
            for i in range(-11, 12):
                put(img, c + i, c, '#ffffff')
                put(img, c, c + i, '#ffffff')
            for i in range(-5, 6):
                for s in (1, -1):
                    put(img, c + i, c + i * s, '#fbf4d8')
            blob(img, c + .5, c + .5, 4, 4, '#ffffff')
        elif k == 2:
            blob(img, c + .5, c + .5, 3, 3, '#ffffff')
            for a in range(0, 360, 30):
                put(img, int(c + 7 * math.cos(math.radians(a))), int(c + 7 * math.sin(math.radians(a))), '#fbf4d8')
        elif k == 3:
            for i in (-2, -1, 0, 1, 2):
                put(img, c + i, c, '#fbf4d8')
                put(img, c, c + i, '#fbf4d8')
        frames.append(img)
    return frames


def lamp_light(on, off):
    """A 4x4 indicator lamp that blinks."""
    frames = []
    for k in range(4):
        img = canvas(6, 6)
        rect(img, 1, 1, 4, 4, on if k < 2 else off)
        if k < 2:
            put(img, 2, 2, '#ffffff')
        if k == 0:
            for q in ((2, 0), (0, 2), (5, 3), (3, 5)):
                put(img, *q, on)
        if k == 3:
            put(img, 2, 2, on)
        frames.append(img)
    return frames


# ---------------------------------------------------------------- outdoors
def flag():
    """A club flag waving from the left edge, 30x22."""
    frames = []
    for k in range(6):
        img = canvas(30, 22)
        for x in range(27):
            wave = round(2.2 * math.sin(x * 0.34 - k * math.tau / 6) * min(1, x / 8))
            slope = math.cos(x * 0.34 - k * math.tau / 6)
            for j in range(15):
                part = SHIRT if not 5 <= j < 10 else TRIM
                tone = part[0] if slope > 0.45 else part[2] if slope < -0.45 else part[1]
                put(img, x, 3 + j + wave, tone)
        outline(img, '#17121f')
        frames.append(img)
    return frames


def sprinkler():
    """Water thrown to both sides by a head at the bottom middle, 72x36."""
    frames = []
    for k in range(6):
        img = canvas(72, 36)
        for side in (-1, 1):
            for reach, height in ((32, 26), (24, 30), (15, 22)):
                for i in range(28):
                    t = ((i + k * 28 / 6 / 3) % 28) / 28
                    x = int(36 + side * reach * t)
                    y = int(34 - 4 * height * t * (1 - t * 0.9))
                    if (i + k + reach) % 3:
                        put(img, x, y, '#ffffff' if t < 0.45 else '#b9e3f3')
                        if t > 0.55 and (i + k) % 2:
                            put(img, x, y + 2, '#7cc6ea')
        frames.append(img)
    return frames


def smoke():
    """Puffs drifting up and to the left: a chimney or the bus exhaust. 24x24."""
    frames = []
    for k in range(6):
        img = canvas(24, 24)
        for n in range(3):
            t = (n + k / 6) / 3             # six frames take each puff to where the next one was
            x, y, r = 19 - t * 14, 20 - t * 15, 1.6 + t * 3.2
            puff = ellipse_set(x, y, r, r * 0.85)
            for q in puff:
                if 0 <= q[0] < 24 and 0 <= q[1] < 24 and (t < 0.5 or dither(q[0], q[1], 1.3 - t)):
                    img.putpixel(q, col('#eef4f6' if q[1] < y else '#c9c5bd'))
        frames.append(img)
    return frames


def spotlights():
    """Four frames of stage beams sweeping, 480x84, dotted so the stands show through."""
    frames = []
    for k in range(4):
        img = canvas(480, 84)
        swing = (-18, -6, 10, 2)[k]
        for i, x in enumerate((144, 180, 210, 272, 302, 338)):
            lean = swing * (1 if i < 3 else -1) + (i - 2.5) * 12
            cone = poly_set([(x - 2, 9), (x + 3, 9), (x + lean + 15, 84), (x + lean - 13, 84)])
            warm = '#fbf4d8' if (i + k) % 3 else '#ffd21f'
            for qx, qy in cone:
                if 0 <= qx < 480 and 40 < qy < 84 or 0 <= qx < 480 and 9 <= qy <= 15:
                    if (qx + qy * 2) % 6 == 0 and (qy < 60 or (qx + qy) % 12 < 6):
                        img.putpixel((qx, qy), col(warm))
        frames.append(img)
    return frames


def fireworks():
    """One rocket: rise, burst, fade. 48x48, 8 frames, club colours and gold."""
    frames = []
    for k in range(8):
        img = canvas(48, 48)
        c = (24, 22)
        if k < 2:
            y = 44 - k * 13
            vline(img, 24, y, 7, '#f7c62f')
            put(img, 24, y - 1, '#ffffff')
        else:
            r = (6, 11, 15, 18, 20, 21)[k - 2]
            for i in range(16):
                a = i * math.tau / 16
                colour = (SHIRT[0], '#ffd21f', TRIM[0], '#ffd21f')[i % 4]
                for d in range(0, 5 if k < 6 else 2):
                    rr = r - d * 2
                    if rr <= 2:
                        continue
                    x = int(c[0] + rr * math.cos(a))
                    y = int(c[1] + rr * math.sin(a) + (k - 2) ** 2 * 0.25)
                    if k < 6 or dither(x, y, 0.55 if k == 6 else 0.3):
                        put(img, x, y, '#ffffff' if d == 0 and k < 4 else colour)
            if k == 2:
                blob(img, c[0], c[1], 3, 3, '#ffffff')
        frames.append(img)
    return frames


def confetti_rain():
    """A 120x120 tile of falling paper that repeats side by side and loops in 8 frames."""
    rng = random.Random(17)
    bits = [(rng.randrange(120), rng.randrange(120), rng.choice([SHIRT[0], SHIRT[1], TRIM[0], '#ffd21f',
             '#fbf4d8', '#ff7a66']), rng.randrange(4)) for _ in range(46)]
    frames = []
    for k in range(8):
        img = canvas(120, 120)
        for x, y, colour, phase in bits:
            yy = (y + k * 15) % 120
            xx = (x + (0, 1, 2, 1)[(k + phase) % 4]) % 120
            shape = (((0, 0), (1, 0), (0, 1), (1, 1)), ((0, 1), (1, 1), (2, 0)), ((0, 0), (1, 1), (1, 2)),
                     ((0, 0), (1, 0)))[(k + phase) % 4]
            for dx, dy in shape:
                put(img, (xx + dx) % 120, (yy + dy) % 120, colour)
        frames.append(img)
    return frames


# ---------------------------------------------------------------- champions lifting the cup
CUP = [
    '...zzzzzzzzz...',
    '.zzzWffccccYzz.',
    '.z.zWfccccYz.z.',
    '.z.zWfccccYz.z.',
    '..zzzWfccYzzz..',
    '.....zWcYz.....',
    '......zcz......',
    '......zYz......',
    '....zzWccYz....',
    '....z33333z....',
    '....zzzzzzz....',
]


def baked(img, skin, hair):
    """Skin and hair keys replaced by a ramp; shirt, trim, shorts and socks stay keyed."""
    table = {col(KEYS['skin'][i]): col(SKINS[skin][i]) for i in range(3)}
    table.update({col(KEYS['hair'][i]): col(HAIRS[hair][i]) for i in range(3)})
    out = img.copy()
    for y in range(out.height):
        for x in range(out.width):
            q = out.getpixel((x, y))
            if q in table:
                out.putpixel((x, y), table[q])
    return out


def party_lift():
    """Five players on the stage, the captain holding the cup up in the middle. 160x48, 4 frames,
    feet on row 45."""
    jumps = player.jump()
    joy = player.face_front('wide')
    # the captain, both hands under the cup
    captain = []
    for bob, y in ((0, 0), (0, -1), (-1, -2), (0, -1)):
        captain.append((player.upright('down', bob, **player.STAND, al=((8, 13), (11, 7 + bob)),
                                       ar=((23, 13), (20, 7 + bob)), face=joy), y))
    frames = []
    for k in range(4):
        img = canvas(160, 48)
        for slot, (x, skin, hair, pose) in enumerate(((0, 0, 3, 3), (28, 3, 0, 2), (100, 1, 4, 4),
                                                       (128, 2, 2, 1))):
            f = jumps[(pose, 5, 2, 3)[(k + slot) % 4] if slot % 2 else (2, 3, 4, 5)[(k + slot) % 4]].image()
            f = baked(f, skin, hair)
            img.paste(f, (x, 18), f)
        c, lift = captain[k]
        f = baked(c.image(), 2, 2)
        img.paste(f, (64, 18), f)
        stamp(img, CUP, 73, 14 + lift, colors={'W': '#fbf4d8', 'f': '#ffd21f', 'Y': '#d57f24'})
        for hx in (73, 84):                               # the fingers over the base
            stamp(img, ['.zz.', 'zssz', '.zz.'], hx, 23 + lift, colors={'s': SKINS[2][0]})
        if k in (1, 2):
            sx, sy = (71, 13) if k == 1 else (90, 17)
            for i in range(-2, 3):
                put(img, sx + i, sy + lift, '#ffffff')
                put(img, sx, sy + lift + i, '#ffffff')
        frames.append(img)
    return frames


# ---------------------------------------------------------------- the empty room
def drip():
    """A drop swelling on the tap and falling into the sink, 8x16."""
    frames = []
    for k, (y, shape) in enumerate(((0, 1), (0, 2), (1, 3), (4, 3), (8, 3), (11, 0))):
        img = canvas(8, 16)
        if shape == 1:
            put(img, 3, 0, '#7cc6ea')
        elif shape:
            for q in ((3, y), (3, y + 1), (2, y + 1), (4, y + 1), (3, y + 2))[:5 if shape == 3 else 3]:
                put(img, q[0], q[1], '#7cc6ea')
            put(img, 3, y + 1, '#ffffff')
        else:
            for q in ((0, 10), (6, 10), (1, 12), (5, 12), (3, 9)):
                put(img, q[0], q[1], '#b9e3f3')
        frames.append(img)
    return frames


def lamp():
    """The old lamp flickering over the bench: a dotted cone, 56x44."""
    frames = []
    cone = poly_set([(24, 0), (32, 0), (54, 44), (2, 44)])
    for level in (1.0, 1.0, 0.35, 1.0, 0.7, 1.0):
        img = canvas(56, 44)
        for x, y in cone:
            if 0 <= x < 56 and 0 <= y < 44 and (x + y * 2) % 4 == 0 and dither(x // 2, y // 2, level * (1 - y / 70)):
                img.putpixel((x, y), col('#fbf4d8'))
        if level == 1.0:
            rect(img, 25, 0, 6, 2, '#ffd21f')
        frames.append(img)
    return frames


def build(out):
    from .scenes import president_sprite
    out.strip('anim/fan', fan(), 12, True, on=at(86, 47, *OFFICES))
    out.strip('anim/steam', steam(), 8, True, on=at(258, 49, *OFFICES) + at(436, 44, 'dressing-room-empty'))
    out.strip('anim/president', president_sprite(), 4, True, on=at(220, 30, *OFFICES))
    out.strip('anim/rain', rain(), 12, True, on=at(21, 15, 'president-sacking'))
    out.strip('anim/hourglass', hourglass(), 2, True, on=at(178, 54, 'president-ultimatum'))
    out.strip('anim/flash', flash(), 10, True,
              on=at(126, 89, 'press-room') + at(318, 85, 'press-room') + at(444, 88, 'press-room'))
    out.strip('anim/radio-light', lamp_light('#ff7a66', '#8e0f24'), 3, True, on=at(150, 59, 'press-room'))
    out.strip('anim/camera-light', lamp_light('#ff7a66', '#8e0f24'), 2, True, on=at(63, 44, 'press-room'))
    out.strip('anim/spotlights', spotlights(), 4, True, on=at(0, 0, 'champions'))
    out.strip('anim/fireworks', fireworks(), 10, True,
              on=at(62, 0, 'champions') + at(370, 2, 'champions'))
    out.strip('anim/flag', flag(), 10, True,
              on=at(102, 45, 'champions') + at(374, 45, 'champions') + at(114, 31, 'training'))
    out.strip('anim/party-lift', party_lift(), 8, True, on=at(160, 43, 'champions'))
    out.strip('anim/confetti-rain', confetti_rain(), 12, True,
              on=[{'scene': 'champions', 'x': x, 'y': 0} for x in (0, 120, 240, 360)])
    out.strip('anim/sprinkler', sprinkler(), 12, True, on=at(364, 54, 'training'))
    out.strip('anim/smoke', smoke(), 7, True, on=at(344, 82, 'town') + at(76, 17, 'town') + at(402, 8, 'town'))
    out.strip('anim/drip', drip(), 7, True, on=at(365, 67, 'dressing-room-empty'))
    out.strip('anim/lamp', lamp(), 8, True, on=at(290, 28, 'dressing-room-empty'))
