"""The kicker from behind, about 100 art px tall, six clips. The camera is behind: a foot swung back
comes towards us and shows its studs; a leg sent forward goes up the screen."""
import math

from .body import arm, leg, shorts, torso
from .common import OUTLINE, canvas, paint
from .fig import Pen, SHIRT, SKIN, SOCKS, TRIM, add, band, capsule, fist, lerp, sole, sub, unit
from . import heads, manifest

CELL, PIVOT = manifest.KICKER_CELL, tuple(manifest.KICKER_PIVOT)
K = 1.28          # how much bigger than the keeper: he is nearer to the camera


def pose(dy=0.0, sway=0.0, **changes):
    p = dict(
        hip=(sway, -40 + dy), neck=(sway * 1.2, -72 + dy), head=(sway * 1.25, -86 + dy),
        shl=(sway - 15, -67 + dy), shr=(sway + 15, -67 + dy),
        ell=(sway - 23, -54 + dy), elr=(sway + 23, -54 + dy),
        hal=(sway - 25, -38 + dy), har=(sway + 25, -38 + dy), dl=(-0.1, 1), dr=(0.1, 1),
        hpl=(sway - 8, -40 + dy), hpr=(sway + 8, -40 + dy),
        knl=(-11, -23 + dy * 0.4), knr=(11, -23 + dy * 0.4), ftl=(-13, -7), ftr=(13, -7),
        toel=(-0.5, 0.9), toer=(0.5, 0.9), shoel='boot', shoer='boot', behind_head=False)
    p.update(changes)
    return p


def raised_shin(pen, knee, ankle, way):
    """The shin of a leg swung back, drawn over the shorts: it is the nearest thing to the camera."""
    pen.part(capsule(knee, ankle, 4.9, 3.8), SKIN)
    top = lerp(knee, ankle, 0.22)
    sock = capsule(top, ankle, 5.2, 4.1)
    pen.part(sock, SOCKS, lit=(1, 1), dark=(2, 1))
    d = unit(sub(ankle, knee))
    pen.part(band(add(top, (d[0] * .6, d[1] * .6)), d, 3.0) & sock, TRIM, outline=None, lit=(1, 1), dark=(2, 1))
    way = unit(way)
    sole(pen, add(ankle, (way[0] * 1.5, way[1] * 1.5)), add(ankle, (way[0] * 9.5, way[1] * 9.5)), 5.6)


def draw(p, shape=1):
    pen = Pen(CELL, PIVOT)
    legs = [('l', p['shoel']), ('r', p['shoer'])]
    for side, shoe in legs:
        if shoe == 'boot':
            leg(pen, p['hp' + side], p['kn' + side], p['ft' + side], K, p['toe' + side])
        else:
            pen.part(capsule(p['hp' + side], p['kn' + side], 5.9, 4.9), SKIN)
    shorts(pen, p['neck'], p['hip'], [(p['hpl'], p['knl']), (p['hpr'], p['knr'])], K)
    for side, shoe in legs:
        if shoe == 'sole':
            raised_shin(pen, p['kn' + side], p['ft' + side], p['toe' + side])
    torso(pen, p['neck'], p['hip'], K, back=True)

    def arms():
        for side, thumb in (('l', 1), ('r', -1)):
            arm(pen, p['sh' + side], p['el' + side], p['ha' + side], 1.22, sleeve='short')
            d = unit(p['d' + side])
            fist(pen, add(p['ha' + side], (-d[0] * 1.5, -d[1] * 1.5)), d, thumb, 0.95, SKIN)

    def head():
        pen.stamp(heads.back(shape), p['head'])

    head()
    arms()
    return pen.img


def wait():
    return [pose(dy=dy, ell=(-23 - w, -54 + dy), elr=(23 + w, -54 + dy), hal=(-25 - w, -38 + dy),
                 har=(25 + w, -38 + dy))
            for dy, w in ((0, 0), (1, 0), (2, 1), (1, 1))]


def run_up():
    frames = []
    for i in range(8):
        t = i / 8 + 0.04
        bob = -3.5 * abs(math.cos(t * math.tau)) + 1
        sway = 2.0 * math.sin(t * math.tau)
        p = pose(dy=bob, sway=sway)
        for side, sign, phase in (('l', -1, t), ('r', 1, t + 0.5)):
            s = math.sin(phase * math.tau)
            if s > 0:           # swinging through behind: heel up towards the camera
                kn = (sign * (10 + 1 * s), -24 + bob * 0.4 - 1 * s)
                ft = (sign * (11 + 2 * s), -8 - 21 * s)
                p['kn' + side], p['ft' + side] = kn, ft
                if s > 0.5:
                    p['shoe' + side], p['toe' + side] = 'sole', (sign * 0.25, 1)
            else:               # reaching away: higher on the screen
                p['kn' + side] = (sign * 9, -23 + bob * 0.4 + 2 * s)
                p['ft' + side] = (sign * 8, -7 + 6 * s)
        a = math.sin(t * math.tau)
        for side, sign, back in (('l', -1, -a), ('r', 1, a)):
            # back > 0: the elbow drives back and out, the fist low; else the fist pumps up ahead
            p['el' + side] = (sway + sign * (24 + 5 * back), -55 + bob - 2 * back)
            p['ha' + side] = (sway + sign * (27 + 3 * back), -48 + bob + 10 * back)
            p['d' + side] = (sign * 0.2, 0.6 + back)
        frames.append(p)
    return frames


def strike():
    plant = dict(knl=(-14, -23), ftl=(-18, -7), toel=(-0.5, 0.9))
    back = pose(dy=2, sway=-3, **plant, knr=(13, -25), ftr=(21, -36), shoer='sole', toer=(0.55, 0.85),
                ell=(-31, -63), hal=(-43, -66), dl=(-1, -0.1), elr=(27, -57), har=(34, -46), dr=(0.7, 0.7))
    down = pose(dy=2, sway=-4, **plant, knr=(14, -23), ftr=(20, -20), shoer='sole', toer=(0.35, 0.95),
                ell=(-32, -62), hal=(-45, -62), dl=(-1, 0.1), elr=(26, -57), har=(33, -45), dr=(0.7, 0.7))
    # the ball is up and to the right of the planted foot: the instep reaches for it
    contact = pose(dy=1, sway=-5, **plant, knr=(10, -26), ftr=(14, -14), toer=(0.75, -0.65),
                   ell=(-31, -61), hal=(-43, -57), dl=(-1, 0.4), elr=(23, -57), har=(30, -45), dr=(0.7, 0.7))
    through = pose(dy=-2, sway=-5, **plant, knr=(-4, -30), ftr=(-23, -28), toer=(-1, -0.25),
                   ell=(-30, -64), hal=(-42, -65), dl=(-1, 0), elr=(23, -57), har=(31, -45), dr=(0.6, 0.8))
    return [back, down, contact, through]


def follow():
    high = pose(dy=-5, sway=-6, knl=(-14, -25), ftl=(-18, -11), toel=(-0.3, 1), knr=(-8, -34), ftr=(-31, -36),
                toer=(-1, -0.5), ell=(-29, -68), hal=(-42, -71), dl=(-1, -0.2), elr=(25, -57), har=(33, -45),
                dr=(0.6, 0.8))
    peak = pose(dy=-7, sway=-6, knl=(-14, -27), ftl=(-18, -13), toel=(-0.3, 1), knr=(-9, -38), ftr=(-32, -44),
                toer=(-1, -0.6), ell=(-28, -71), hal=(-40, -77), dl=(-0.8, -0.6), elr=(26, -58), har=(34, -46),
                dr=(0.6, 0.8))
    land = pose(dy=1, sway=-3, knl=(-14, -23), ftl=(-17, -7), knr=(4, -24), ftr=(6, -10), toer=(0.2, 1),
                ell=(-27, -58), hal=(-34, -47), dl=(-0.6, 0.8), elr=(27, -58), har=(34, -47), dr=(0.6, 0.8))
    watch = pose(dy=0, ftl=(-15, -7), ftr=(15, -7))
    return [high, peak, land, watch]


def raised(dy, spread=0.0):
    """Both arms up in a V."""
    return dict(ell=(-27 - spread, -76 + dy), elr=(27 + spread, -76 + dy), hal=(-30 - spread, -94 + dy),
                har=(30 + spread, -94 + dy), dl=(-0.12, -1), dr=(0.12, -1))


def celebrate_back():
    crouch = pose(dy=7, ell=(-27, -48), elr=(27, -48), hal=(-27, -61), har=(27, -61), dl=(0, -1), dr=(0, -1),
                  knl=(-15, -20), knr=(15, -20))
    take = pose(dy=-5, **raised(-2), knl=(-11, -27), knr=(11, -27), ftl=(-12, -12), ftr=(12, -12))
    peak = pose(dy=-13, **raised(-7, 2), knl=(-14, -33), ftl=(-17, -24), shoel='sole', toel=(-0.3, 1),
                knr=(13, -34), ftr=(15, -26), shoer='sole', toer=(0.3, 1))
    peak2 = pose(dy=-14, **raised(-8, 4), knl=(-15, -33), ftl=(-20, -25), shoel='sole', toel=(-0.4, 1),
                 knr=(15, -33), ftr=(20, -25), shoer='sole', toer=(0.4, 1))
    land = pose(dy=5, ell=(-30, -62), elr=(28, -74), hal=(-26, -76), har=(29, -91), dl=(0, -1), dr=(0.1, -1),
                knl=(-15, -21), knr=(15, -21))
    pump = pose(dy=1, ell=(-27, -52), elr=(27, -73), hal=(-23, -66), har=(31, -90), dl=(0.2, -1), dr=(0.15, -1))
    return [crouch, take, peak, peak2, land, pump]


def hands_on_head():
    stand = pose()
    rising = pose(ell=(-30, -62), elr=(30, -62), hal=(-23, -77), har=(23, -77), dl=(0.4, -1), dr=(-0.4, -1))

    def held(dy, nod, elbow):
        return pose(dy=dy, head=(0, -85 + dy + nod), ell=(-31, elbow), elr=(31, elbow), hal=(-16, -91 + dy + nod),
                    har=(16, -91 + dy + nod), dl=(0.9, -0.45), dr=(-0.9, -0.45), knl=(-12, -22 + dy * 0.4),
                    knr=(12, -22 + dy * 0.4))

    return [stand, rising, held(0, 0, -81), held(1, 4, -76), held(4, 6, -70), held(5, 7, -68)]


CLIPS = {'wait': wait, 'run-up': run_up, 'strike': strike, 'follow': follow, 'celebrate-back': celebrate_back,
         'hands-on-head': hands_on_head}


def number_at(p):
    """The middle of the back, where the shirt number goes, in cell art pixels."""
    at = lerp(p['neck'], p['hip'], 0.5)
    return [round(PIVOT[0] + at[0]), round(PIVOT[1] + at[1])]


# the numbers on the back: 6x10 strokes, painted with an outline in the trim keys
DIGITS = (
    '.####. ##..## ##..## ##..## ##..## ##..## ##..## ##..## ##..## .####.',
    '..##.. .###.. ####.. ..##.. ..##.. ..##.. ..##.. ..##.. ..##.. ######',
    '.####. ##..## ....## ....## ...##. ..##.. .##... ##.... ##.... ######',
    '.####. ##..## ....## ....## ..###. ....## ....## ....## ##..## .####.',
    '...##. ..###. .####. ##.##. ##.##. ##.##. ###### ...##. ...##. ...##.',
    '###### ##.... ##.... ##.... #####. ....## ....## ....## ##..## .####.',
    '.####. ##..## ##.... ##.... #####. ##..## ##..## ##..## ##..## .####.',
    '###### ....## ....## ...##. ...##. ..##.. ..##.. .##... .##... .##...',
    '.####. ##..## ##..## ##..## .####. ##..## ##..## ##..## ##..## .####.',
    '.####. ##..## ##..## ##..## ##..## .##### ....## ....## ##..## .####.',
)


def digits():
    frames = []
    for glyph in DIGITS:
        img = canvas(10, 14)
        ink = {(2 + i, 2 + j) for j, row in enumerate(glyph.split()) for i, c in enumerate(row) if c == '#'}
        around = {(x + i, y + j) for x, y in ink for i in (-1, 0, 1) for j in (-1, 0, 1)} - ink
        paint(img, around, OUTLINE)
        paint(img, ink, TRIM[0])
        paint(img, {(x, y) for x, y in ink if y >= 10}, TRIM[1])
        frames.append(img)
    return frames


PAINT = {'penalty/digits': digits}
EXTRA = {'penalty/digits': {'advance': 9}}          # art pixels from one digit's cell to the next
for _clip, _poses in CLIPS.items():
    for _shape in range(1, heads.SHAPES + 1):
        _name = f'penalty/kicker-{_clip}' + (f'-h{_shape}' if _shape > 1 else '')
        PAINT[_name] = lambda f=_poses, n=_shape: [draw(p, n) for p in f()]
        EXTRA[_name] = {'number': [number_at(p) for p in _poses()]}
        if _clip == 'strike':                       # on which frame the boot meets the ball
            EXTRA[_name]['contact'] = 2
