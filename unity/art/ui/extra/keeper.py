"""The keeper, seen from the front: 76 art px tall, nine clips. Left and right are the screen's."""
from .balls import ball_image
from .fig import GLOVE, Pen, SKIN, TRIM, add, capsule, fist, glove, mul, rot, unit
from .body import arm, leg, shorts, torso
from . import heads, manifest

CELL, PIVOT = manifest.KEEPER_CELL, tuple(manifest.KEEPER_PIVOT)


# ---------------------------------------------------------------- the pose
def stance(dy=0.0, sway=0.0, knees=0.0, face='focus'):
    """The ready position; every standing pose starts from it and overrides what moves."""
    return dict(
        hip=(sway, -28 + dy), neck=(sway * 1.3, -52 + dy), head=(sway * 1.4, -62 + dy), tilt=0, face=face,
        shl=(sway - 11, -48 + dy), shr=(sway + 11, -48 + dy),
        ell=(sway - 21, -39 + dy), elr=(sway + 21, -39 + dy),
        hal=(sway - 27, -40 + dy), har=(sway + 27, -40 + dy),
        dl=(-0.62, -0.78), dr=(0.62, -0.78), hands='open', spread=1.0,
        hpl=(sway - 6, -28 + dy), hpr=(sway + 6, -28 + dy),
        knl=(-11 - knees, -16 + dy * 0.5), knr=(11 + knees, -16 + dy * 0.5),
        ftl=(-12 - knees * 0.5, -4), ftr=(12 + knees * 0.5, -4), toel=(-0.35, 1), toer=(0.35, 1),
        behind=False, ball=None)


def pose(**changes):
    p = stance(changes.pop('dy', 0.0), changes.pop('sway', 0.0), changes.pop('knees', 0.0),
               changes.pop('face', 'focus'))
    p.update(changes)
    return p


_shape = [1]          # the hair shape of the strip being painted


def shaped(paint_clip, shape):
    """A clip with one of the other hair shapes."""
    _shape[0] = shape
    try:
        return paint_clip()
    finally:
        _shape[0] = 1


def draw(p, k=1.0):
    """k scales the girth of the body; the joints are already where the pose puts them."""
    pen = Pen(CELL, PIVOT)
    for side in ('l', 'r'):
        leg(pen, p['hp' + side], p['kn' + side], p['ft' + side], k, p['toe' + side])
    shorts(pen, p['neck'], p['hip'], [(p['hpl'], p['knl']), (p['hpr'], p['knr'])], k)
    torso(pen, p['neck'], p['hip'], k)

    def arms():
        for side, thumb in (('l', 1), ('r', -1)):
            arm(pen, p['sh' + side], p['el' + side], p['ha' + side], k)

    def hands():
        for side, thumb in (('l', 1), ('r', -1)):
            if p['hands'] == 'bare':            # an outfield player: fists of skin
                fist(pen, p['ha' + side], p['d' + side], thumb, 0.85 * k, SKIN)
            elif p['hands'] == 'palms':         # open bare hands
                d = unit(p['d' + side])
                inward = -1 if side == 'r' else 1
                glove(pen, p['ha' + side], d, p['spread'], 1 if -d[1] * inward >= 0 else -1, 0.72, SKIN, False)
            elif p['hands'] == 'open':
                # the thumbs point to each other
                d = unit(p['d' + side])
                nx = -d[1]
                inward = -1 if side == 'r' else 1
                t = 1 if nx * inward >= 0 else -1
                glove(pen, p['ha' + side], d, p['spread'], t)
            else:
                fist(pen, p['ha' + side], p['d' + side], thumb)

    def head():
        pen.part(capsule(p['neck'], p['head'], 4.2), SKIN)
        pen.stamp(heads.front(p['face'], p.get('shape', _shape[0]), p.get('coach')), p['head'], p['tilt'])

    if p['behind']:                 # arms stretched past the head: the face stays on top
        arms()
        head()
        hands()
    else:
        head()
        if p['ball']:
            arms()
            ball_in_arms(pen, p['ball'])
        else:
            arms()
            hands()
    return pen.img


def ball_in_arms(pen, centre):
    """The ball hugged to the chest: palms behind its sides, three fingers of each glove over it."""
    x, y = centre
    for s in (-1, 1):
        pen.part(capsule((x + s * 12, y - 1), (x + s * 11, y + 5), 4.6), GLOVE)
        pen.part(capsule((x + s * 12.5, y + 7), (x + s * 15, y + 8), 2.6), TRIM, lit=(1, 1), dark=(1, 1))
    pen.stamp(ball_image(19, 2), centre)
    for s in (-1, 1):
        for i, (dy, tip) in enumerate(((-5, 8.0), (-1, 7.5), (3, 8.0))):
            pen.part(capsule((x + s * 11.5, y + dy), (x + s * tip, y + dy + 1), 1.6), GLOVE, lit=(1, 1), dark=(1, 1))
        pen.part(capsule((x + s * 11, y + 6.5), (x + s * 7, y + 9), 2.0, 1.6), GLOVE, lit=(1, 1), dark=(1, 1))


# ---------------------------------------------------------------- standing clips
def idle():
    return [draw(pose(dy=dy, knees=kn, sway=sw)) for dy, kn, sw in
            ((0, 0, 0), (1.5, 1, 1), (3, 2, 2), (1, 1, 1), (0, 0, -1), (-2, -1, -2))]


def low_hands(p, y=-26, x=24):
    p.update(ell=(-19, y - 7), elr=(19, y - 7), hal=(-x, y), har=(x, y), dl=(-0.7, 0.7), dr=(0.7, 0.7))
    return p


def stay_centre():
    wait = pose()
    crouch = low_hands(pose(dy=8, knees=5, face='grit'), -22, 22)
    rise = pose(dy=-2, knees=1, face='grit', ell=(-23, -47), elr=(23, -47), hal=(-27, -57), har=(27, -57),
                dl=(-0.4, -1), dr=(0.4, -1))
    star = pose(dy=-5, knees=4, face='shout', ell=(-23, -54), elr=(23, -54), hal=(-33, -63), har=(33, -63),
                dl=(-0.65, -0.75), dr=(0.65, -0.75), spread=2.0, ftl=(-21, -7), ftr=(21, -7), knl=(-16, -19),
                knr=(16, -19), toel=(-0.7, 0.7), toer=(0.7, 0.7))
    hold = dict(star)
    hold.update(hal=(-32, -61), har=(32, -61), ftl=(-20, -5), ftr=(20, -5))
    land = pose(dy=5, knees=5, face='grit', ell=(-23, -46), elr=(23, -46), hal=(-29, -54), har=(29, -54),
                dl=(-0.5, -0.9), dr=(0.5, -0.9), spread=1.5)
    return [draw(p) for p in (wait, crouch, rise, star, hold, land)]


def save_hold():
    frames = []
    for dy, face in ((0, 'calm'), (1, 'calm'), (2, 'smile'), (1, 'smile')):
        p = pose(dy=dy + 2, knees=3, face=face, ell=(-21, -30 + dy), elr=(21, -30 + dy), hal=(-15, -30 + dy),
                 har=(15, -30 + dy), ball=(0, -40 + dy))
        p['head'] = (0, -61 + dy * 1.6)
        frames.append(draw(p))
    return frames


def kneel(dy, face, head_dy, hands, behind=False):
    """On both knees: thighs down to the knees, shins tucked behind, boots out to the sides."""
    p = pose(dy=dy, face=face)
    p.update(knl=(-10, -4), knr=(10, -4), ftl=(-15, -3), ftr=(15, -3), toel=(-1, 0.1), toer=(1, 0.1))
    p['head'] = (0, p['head'][1] + head_dy)
    p['behind'] = behind
    p.update(hands)
    return p


def beaten():
    shock = pose(face='shock', ell=(-19, -38), elr=(19, -38), hal=(-23, -28), har=(23, -28), dl=(-0.4, 0.9),
                 dr=(0.4, 0.9))
    sag = low_hands(pose(dy=7, knees=4, face='sad'), -18, 20)
    # gloves clutching the sides of the head
    up = dict(ell=(-27, -40), elr=(27, -40), hal=(-19, -50), har=(19, -50), dl=(0.28, -1), dr=(-0.28, -1))
    grab = kneel(7, 'yell', 1, up)
    down = kneel(8, 'sad', 4, dict(ell=(-18, -26), elr=(18, -26), hal=(-21, -14), har=(21, -14), dl=(-0.1, 1),
                                   dr=(0.1, 1)))
    bowed = kneel(9, 'sad', 8, dict(ell=(-19, -23), elr=(19, -23), hal=(-22, -11), har=(22, -11), dl=(-0.15, 1),
                                    dr=(0.15, 1)))
    slump = kneel(10, 'glum', 9, dict(ell=(-19, -22), elr=(19, -22), hal=(-23, -10), har=(23, -10),
                                      dl=(-0.2, 1), dr=(0.2, 1)))
    return [draw(p) for p in (shock, sag, grab, down, bowed, slump)]


def jumping(dy, lift, face, arms, tuck=0.0):
    p = pose(dy=dy, face=face, hands='fist')
    p.update(ftl=(-11, -4 - lift), ftr=(11, -4 - lift), knl=(-12 - tuck, -16 + dy * 0.7),
             knr=(12 + tuck, -16 + dy * 0.7))
    p.update(arms)
    return p


def celebrate():
    chest = dict(ell=(-19, -36), elr=(19, -36), hal=(-15, -45), har=(15, -45), dl=(0, -1), dr=(0, -1))

    def high(dy):
        return dict(ell=(-23, -53 + dy), elr=(23, -53 + dy), hal=(-25, -67 + dy), har=(25, -67 + dy),
                    dl=(-0.15, -1), dr=(0.15, -1))

    crouch = jumping(7, 0, 'grit', dict(ell=(-18, -29), elr=(18, -29), hal=(-16, -37), har=(16, -37),
                                        dl=(0.2, -1), dr=(-0.2, -1)), 5)
    take = jumping(-5, 4, 'shout', high(-4))
    peak = jumping(-11, 13, 'joy', high(-10), 3)
    peak2 = jumping(-12, 15, 'joy', high(-11), 5)
    land = jumping(5, 0, 'shout', dict(ell=(-21, -34), elr=(20, -50), hal=(-17, -42), har=(24, -63),
                                       dl=(0, -1), dr=(0, -1)), 4)
    pump = jumping(1, 0, 'yell', dict(ell=(-19, -38), elr=(21, -40), hal=(-12, -47), har=(27, -52),
                                      dl=(0, -1), dr=(0, -1)), 2)
    return [draw(p) for p in (crouch, take, peak, peak2, land, pump)]


# ---------------------------------------------------------------- dives
# The flying body, drawn upright around its hip: arms past the head, legs trailing.
FLYING = dict(
    neck=(0, -23), head=(0, -34), shl=(-11, -20), shr=(11, -20), ell=(-18, -34), elr=(15, -37),
    hal=(-12, -48), har=(9, -53), dl=(0.05, -1), dr=(-0.08, -1),
    hpl=(-6, 0), hpr=(6, 0), knl=(-7, 13), knr=(12, 11), ftl=(-9, 25), ftr=(6, 22), toel=(-0.2, 1), toer=(-0.5, 0.9))
POINTS = ('neck head shl shr ell elr hal har hpl hpr knl knr ftl ftr').split()
VECTORS = ('dl', 'dr', 'toel', 'toer')


def flying(hip, angle, face, tilt=None, **changes):
    """angle in degrees, negative leans to the screen's left."""
    base = dict(FLYING)
    base.update(changes)
    p = stance(face=face)
    p['hip'] = hip
    for k in POINTS:
        p[k] = add(rot(base[k], angle), hip)
    for k in VECTORS:
        p[k] = rot(base[k], angle)
    p['tilt'] = angle * 0.72 if tilt is None else tilt
    p['behind'] = True
    p['spread'] = 1.6
    return p


def mirrored(p):
    """The same pose to the other side, lit from the same place."""
    out = dict(p)

    def flip(q):
        return -q[0], q[1]

    out['hip'] = flip(p['hip'])
    for k in ('neck', 'head'):
        out[k] = flip(p[k])
    for k in ('sh', 'el', 'ha', 'hp', 'kn', 'ft'):
        out[k + 'l'], out[k + 'r'] = flip(p[k + 'r']), flip(p[k + 'l'])
    out['dl'], out['dr'] = flip(p['dr']), flip(p['dl'])
    out['toel'], out['toer'] = flip(p['toer']), flip(p['toel'])
    out['tilt'] = -p['tilt']
    return out


def dive_poses(high):
    """Six frames to the screen's left."""
    load = low_hands(pose(dy=6, sway=-4, knees=3, face='grit'), -24, 24)
    load.update(neck=(-9, -44), head=(-12, -53), tilt=-14, shl=(-18, -38), shr=(3, -43))
    if high:
        push = flying((-16, -31), -30, 'grit', ftr=(15, 29), knr=(11, 15))
        fly = flying((-38, -45), -47, 'grit')
        full = flying((-62, -54), -56, 'shout')
        fall = flying((-74, -40), -70, 'grit', hal=(-13, -45), har=(8, -51))
        lie = flying((-71, -12), -90, 'grit', knl=(-9, 11), ftl=(-4, 23), ell=(-19, -31), hal=(-15, -44))
    else:
        push = flying((-20, -23), -52, 'grit', ftr=(16, 27), knr=(12, 14))
        fly = flying((-42, -24), -74, 'grit')
        full = flying((-66, -18), -90, 'shout')
        fall = flying((-72, -12), -92, 'grit', knl=(-10, 10), knr=(7, 12))
        lie = flying((-72, -10), -90, 'grit', knl=(-11, 10), ftl=(-6, 23), knr=(5, 13), ftr=(12, 22))
    return [load, push, fly, full, fall, lie]


def dive(high, right):
    poses = dive_poses(high)
    if right:
        poses = [mirrored(p) for p in poses]
    return [draw(p) for p in poses]


def glove_point(p):
    """Where the ball sits when this pose catches it, in cell pixels."""
    tips = [add(p['ha' + s], mul(unit(p['d' + s]), 7)) for s in ('l', 'r')]
    return [round((tips[0][0] + tips[1][0]) / 2 + PIVOT[0]), round((tips[0][1] + tips[1][1]) / 2 + PIVOT[1])]


PAINT = {
    'penalty/keeper-idle': idle,
    'penalty/keeper-stay-centre': stay_centre,
    'penalty/keeper-save-hold': save_hold,
    'penalty/keeper-beaten': beaten,
    'penalty/keeper-celebrate': celebrate,
}
EXTRA = {
    'penalty/keeper-stay-centre': {'reach': 3, 'catch': [PIVOT[0], PIVOT[1] - 66]},
    'penalty/keeper-save-hold': {'catch': [PIVOT[0], PIVOT[1] - 40]},
}
for _high in (False, True):
    for _right in (False, True):
        _name = f'penalty/keeper-dive-{"right" if _right else "left"}-{"high" if _high else "low"}'
        PAINT[_name] = lambda h=_high, r=_right: dive(h, r)
        _full = dive_poses(_high)[3]
        EXTRA[_name] = {'reach': 3, 'catch': glove_point(mirrored(_full) if _right else _full)}
for _name in list(PAINT):
    for _hair in range(2, heads.SHAPES + 1):
        _variant = f'{_name}-h{_hair}'
        PAINT[_variant] = lambda f=PAINT[_name], n=_hair: shaped(f, n)
        if _name in EXTRA:
            EXTRA[_variant] = EXTRA[_name]
