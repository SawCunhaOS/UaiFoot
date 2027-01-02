"""People in clothes for the presentation, the farewell, the newspaper and the paper boy."""
import math

from palette import rgb
from season.animals import tortoise

from . import heads
from .body import arm, leg, shorts, torso
from .common import HAIRS, OUTLINE, SKINS, canvas, col, paint
from .fig import (BOOT, HAIR, SHIRT, SHORTS, SKIN, SOCKS, TRIM, Pen, add, band, boot, capsule, fist, ik, lerp, mul,
                  perp, polygon, scale2x, sub, unit)

DARK_TROUSERS = ('#65626f', '#4a4855', '#34313f')
SUIT = ('#5fb0e4', '#1a5189', '#1b3644')
WHITE_SHIRT = ('#ffffff', '#eef4f6', '#b8ccd6')


def recolour(img, table):
    """table: {key ramp: ramp to paint}."""
    mapping = {rgb(k): rgb(v) for key, ramp in table.items() for k, v in zip(key, ramp)}
    px = img.load()
    for y in range(img.height):
        for x in range(img.width):
            if px[x, y] in mapping:
                px[x, y] = mapping[px[x, y]]
    return img


def hand(pen, wrist, way, kind, thumb, size=0.85):
    if kind == 'open':
        from .fig import glove
        glove(pen, wrist, way, 1.0, thumb, 0.72 * size / 0.85, SKIN, False)
    else:
        fist(pen, wrist, way, thumb, size, SKIN)


def front_person(cell, pivot, k=1.0, coat=None, trousers=DARK_TROUSERS, skin=None, hair=None, face='smile',
                 tie=None, dy=0.0, arms=None, legs=None, head_dy=0.0, hands=True, coach=None, boss=False, kit=False,
                 grey=False):
    """A standing person seen from the front, about 78*k tall.

    coat None keeps the shirt keys (a club jacket); skin and hair None keep their keys. coach: one of the
    eight of the new career, with that portrait's face, hair, skin. boss: Astolfo's pocket square and keys.
    arms: ((elbow, wrist, way, kind), (elbow, wrist, way, kind)) for the screen left and right, in
    unscaled units from the ground. kit: a player in shorts and socks (their keys stay) instead of trousers.
    grey: a coach of the new career many years later, same face with white hair."""
    pen = Pen(cell, pivot)

    def P(x, y):
        return x * k, y * k

    hip, neck, head = P(0, -29 + dy), P(0, -53 + dy), P(0, -61 + dy + head_dy)
    legs = legs or (((-8, -16), (-9, -3)), ((8, -16), (9, -3)))
    for s, (knee, ankle) in zip((-1, 1), legs):
        joint, knee, ankle = P(s * 5, -29 + dy), P(*knee), P(*ankle)
        if kit:
            leg(pen, joint, knee, ankle, k, toe=(s * 0.6, 1))
            continue
        tube = capsule(joint, knee, 5.6 * k, 4.6 * k) | capsule(knee, ankle, 4.6 * k, 3.8 * k)
        pen.part(tube, trousers)
        boot(pen, ankle, add(ankle, P(s * 2.2, 2.6)), 3.6 * k)
    if kit:
        shorts(pen, neck, hip, [(P(s * 5, -29 + dy), P(*knee)) for s, (knee, _) in zip((-1, 1), legs)], k)
    torso(pen, neck, hip, k, plain=not kit)
    if coat:                                   # lapels, shirt front and tie over a plain jacket
        vee = polygon([add(neck, P(-6, -1)), add(neck, P(6, -1)), add(neck, P(0, 14))])
        pen.part(vee, WHITE_SHIRT, lit=(1, 1), dark=(1, 1))
        knot = capsule(add(neck, P(0, 1.5)), add(neck, P(0, 11)), 1.4 * k, 2.2 * k)
        pen.part(knot, tie or ('#ffd21f', '#f7c62f', '#d57f24'), lit=(1, 1), dark=(1, 1))
        for s in (-1, 1):
            pen.line(add(neck, P(s * 7, -1)), add(neck, P(s * 1.5, 14)), coat[2], 1.4)
        pen.line(add(neck, P(0, 15)), add(hip, P(0, -3)), coat[2], 1.0)
    elif not kit:                              # the club jacket: collar and zipper
        for s in (-1, 1):
            pen.line(add(neck, P(s * 5.5, -1)), add(neck, P(s * 1, 4)), TRIM[0], 2.0)
        pen.line(add(neck, P(0, 3)), add(hip, P(0, -4)), TRIM[1], 1.2)
    pen.part(capsule(neck, head, 4.4 * k), SKIN)
    if coach:
        skin_ramp, hair_ramp = heads.coach_look(coach)
        # baked here, so that the shirt keys stay for the game and the face stays the portrait's
        if grey:
            hair_ramp = grey_ramp()
        face_img = recolour(heads.front(face, coach=coach), {SKIN: skin_ramp, HAIR: hair_ramp})
        pen.stamp(face_img, head)
    else:
        pen.stamp(heads.front(face, pencil=boss), head)
    if boss:                                    # the square in the breast pocket, as in his portrait
        a = add(neck, P(4.5, 10))
        pen.part(polygon([a, add(a, P(1.5, -2.5)), add(a, P(3, -0.5)), add(a, P(4.5, -2.5)), add(a, P(5.5, 0.5))]),
                 WHITE_SHIRT, lit=(1, 1), dark=(1, 1))
    arms = arms or (((-18, -38), (-19, -27), (0, 1), 'fist'), ((18, -38), (19, -27), (0, 1), 'fist'))
    for s, (elbow, wrist, way, kind) in zip((-1, 1), arms):
        shoulder, elbow, wrist = P(s * 11, -49 + dy), P(*elbow), P(*wrist)
        arm(pen, shoulder, elbow, wrist, k)
        if hands and kind:
            hand(pen, wrist, way, kind, -s, 0.85 * k)
        if boss and s < 0:                       # the caretaker's ring of keys hangs from his free hand
            keys(pen, add(wrist, P(-1.5, 6)), k)
    img = pen.img
    table = {}
    if coat:
        table[SHIRT] = coat
        table[TRIM] = (coat[0], coat[1], coat[2])
    if coach:
        skin, hair = None, None
        table[SKIN], table[HAIR] = heads.coach_look(coach)
        if grey:
            table[HAIR] = grey_ramp()
    if skin is not None:
        table[SKIN] = SKINS[skin]
    if hair is not None:
        table[HAIR] = HAIRS[hair]
    return recolour(img, table)


def grey_ramp():
    return ('#eef4f6', '#c9c6d2', '#9d99aa')


def keys(pen, at, k):
    """A big ring with three keys fanned under it."""
    gold, silver = ('#ffd21f', '#d57f24', '#7f4100'), ('#eef4f6', '#b8ccd6', '#556b80')
    for dx, ramp in ((-4, gold), (0, silver), (4, gold)):
        tip = (at[0] + dx * k, at[1] + 9 * k)
        pen.part(capsule((at[0] + dx * 0.4 * k, at[1] + 2 * k), tip, 1.1 * k), ramp, lit=(1, 1), dark=(1, 1))
        pen.part(capsule(tip, (tip[0] + 2 * k, tip[1] - 0.5 * k), 0.8 * k), ramp, lit=(1, 1), dark=(1, 1))
    for a in range(12):
        t, u = a / 12 * math.tau, (a + 1) / 12 * math.tau
        pen.part(capsule((at[0] + 3.3 * k * math.cos(t), at[1] + 3.3 * k * math.sin(t)),
                         (at[0] + 3.3 * k * math.cos(u), at[1] + 3.3 * k * math.sin(u)), 0.8 * k), silver,
                 outline=None, lit=(1, 1), dark=(1, 1))


def president(cell, pivot, k=1.0, face='smile', **more):
    return front_person(cell, pivot, k, coat=SUIT, trousers=('#37576a', '#1b3644', '#0c1f29'), skin=0, hair=0,
                        face=face, boss=True, **more)


# ---------------------------------------------------------------- the walk out
def carton(pen, x, y, jolt=0):
    """The box of your things: a scarf, a picture frame, a ball and a little plant sticking out."""
    top = y + jolt
    # what sticks out
    pen.part(capsule((x - 9, top - 5), (x - 9, top + 2), 3.4), ('#ffffff', '#f4f1dc', '#b4b2c2'))
    for q in ((x - 10, top - 6), (x - 8, top - 4), (x - 11, top - 4)):
        pen.dot(q, '#34313f')
    frame = polygon([(x - 3, top - 11), (x + 7, top - 9), (x + 5, top + 3), (x - 5, top + 1)])
    pen.part(frame, ('#f7c62f', '#d57f24', '#7f4100'), lit=(1, 1), dark=(1, 1))
    pen.flat(polygon([(x - 1, top - 8), (x + 4, top - 7), (x + 3, top), (x - 2, top - 1)]), '#9ad3ee')
    for a, b in (((x + 11, top), (x + 9, top - 8)), ((x + 11, top), (x + 13, top - 9)),
                 ((x + 11, top), (x + 16, top - 4))):
        pen.part(capsule(a, b, 1.4, 2.2), ('#77993a', '#58771e', '#3a5011'), lit=(1, 1), dark=(1, 1))
    body = polygon([(x - 15, top), (x + 17, top), (x + 15, top + 19), (x - 13, top + 19)])
    pen.part(body, ('#c9854c', '#a9683a', '#8a5030'), lit=(2, 2), dark=(3, 2))
    pen.line((x - 15, top + 3), (x + 17, top + 3), '#8a5030', 1.0, clip=body)
    pen.flat(polygon([(x - 2, top), (x + 5, top), (x + 5, top + 9), (x - 2, top + 9)]), '#e2cd9c')
    pen.line((x - 1, top + 12), (x + 4, top + 12), '#6f4024', 1.0, clip=body)


def walker(phase, cell=(64, 112), pivot=(28, 108), coach=None):
    """The coach from the side, walking to the screen's right with the box in both arms, head low."""
    pen = Pen(cell, pivot)
    bob = round(-2.0 * abs(math.sin(phase * math.tau)))
    hip = (-4, -39 + bob)
    neck = (0, -70 + bob)
    legs = []
    for offset in (0.5, 0.0):                   # far leg first
        t = (phase + offset) % 1.0
        if t < 0.5:                             # on the ground, moving back
            foot = (11 - 44 * t, -4)
        else:                                   # swinging forward
            u = (t - 0.5) * 2
            foot = (-11 + 22 * u, -4 - 8 * math.sin(u * math.pi))
        knee = ik(hip, foot, 18.5, 18.5, -1)
        legs.append((knee, foot, offset))
    for knee, foot, offset in legs:
        ramp = ('#4a4855', '#34313f', '#262134') if offset == 0.5 else DARK_TROUSERS
        tube = capsule(hip, knee, 6.2, 5.0) | capsule(knee, foot, 5.0, 3.8)
        pen.part(tube, ramp)
        boot(pen, foot, (foot[0] + 7, foot[1] + 0.5), 3.4)
    # far arm under the box
    body = polygon([(neck[0] - 5, neck[1] - 1), (neck[0] + 5, neck[1]), (neck[0] + 9, neck[1] + 8),
                    (hip[0] + 11, hip[1] - 8), (hip[0] + 9, hip[1] + 2), (hip[0] - 9, hip[1] + 2),
                    (neck[0] - 11, neck[1] + 12), (neck[0] - 10, neck[1] + 4)])
    pen.part(body, SHIRT, lit=(2, 2), dark=(3, 2))
    pen.line((hip[0] - 9, hip[1] - 2), (hip[0] + 10, hip[1] - 2), TRIM[1], 2.0, clip=body)
    pen.line((neck[0] - 6, neck[1] + 1), (neck[0] + 3, neck[1] + 3), TRIM[0], 2.0, clip=body)
    head = (neck[0] + 5, neck[1] - 8)
    pen.part(capsule(neck, head, 4.4), SKIN)
    if coach:
        skin_ramp, hair_ramp = heads.coach_look(coach)
        pen.stamp(recolour(heads.side('sad', coach), {SKIN: skin_ramp, HAIR: hair_ramp}), head)
    else:
        pen.stamp(heads.side('sad'), head)
    jolt = 1 if int(phase * 8) % 4 in (1, 2) else 0
    carton(pen, 13, -58 + bob, jolt)
    shoulder, elbow, wrist = (neck[0] - 1, neck[1] + 7), (neck[0] - 1, neck[1] + 23), (neck[0] + 14, neck[1] + 31)
    arm(pen, shoulder, elbow, (wrist[0], wrist[1] + jolt), 1.08)
    fist(pen, (wrist[0] - 1, wrist[1] + jolt), (1, -0.1), -1, 0.95, SKIN)
    if coach:
        return recolour(pen.img, {SKIN: heads.coach_look(coach)[0]})
    return pen.img


def tortoise_walk():
    """Ventania from the season art, twice the size, ribbon in the club colours."""
    frames = []
    for step in range(4):
        small = tortoise(step=step)
        big = scale2x(small)
        img = canvas(56, 40)
        img.alpha_composite(big, (28 - 24, 38 - 34 - 0))
        frames.append(img)
    return frames
