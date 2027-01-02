"""The jointed body seen from the front (keeper) or the back (kicker)."""
from .common import OUTLINE
from .fig import (BOOT, SHIRT, SHORTS, SKIN, SOCKS, TRIM, add, band, boot, capsule, lerp, mul, perp, polygon, sole,
                  sub, unit)


def leg(pen, hip, knee, ankle, k, toe=None, shown='boot'):
    """k: size factor. shown: 'boot' or 'sole' (kicked up behind, studs to the camera)."""
    skin = capsule(hip, knee, 4.6 * k, 3.8 * k) | capsule(knee, ankle, 3.9 * k, 2.9 * k)
    pen.part(skin, SKIN)
    top = lerp(knee, ankle, 0.22)
    sock = capsule(top, ankle, 4.1 * k, 3.2 * k)
    pen.part(sock, SOCKS, lit=(1, 1), dark=(2, 1))
    d = unit(sub(ankle, knee))
    pen.part(band(add(top, mul(d, 0.5)), d, 2.6) & sock, TRIM, outline=None, lit=(1, 1), dark=(2, 1))
    way = unit(toe) if toe else unit((d[0] * 0.4, d[1] + 0.8))
    if shown == 'sole':
        sole(pen, add(ankle, mul(d, 1.0)), add(ankle, mul(way, 6.0 * k)), 4.0 * k)
    else:
        boot(pen, add(ankle, mul(d, 0.5)), add(ankle, mul(way, 3.6 * k)), 3.7 * k)


def shorts(pen, neck, hip, legs, k):
    """legs: (hip joint, knee) pairs, far one first."""
    u = unit(sub(hip, neck))
    n = perp(u)
    waist = polygon([add(hip, add(mul(u, -7 * k), mul(n, -9.5 * k))), add(hip, add(mul(u, -7 * k), mul(n, 9.5 * k))),
                     add(hip, add(mul(u, 2 * k), mul(n, 10 * k))), add(hip, add(mul(u, 2 * k), mul(n, -10 * k)))])
    for joint, knee in legs:
        tube = capsule(joint, lerp(joint, knee, 0.58), 6.0 * k, 5.4 * k)
        pen.part(waist | tube, SHORTS)
        waist = set()
        way = unit(sub(knee, joint))
        side = perp(way)
        if side[0] * (joint[0] - hip[0]) + side[1] * (joint[1] - hip[1]) < 0:
            side = (-side[0], -side[1])          # the stripe runs down the outer side of the leg
        a = add(joint, mul(side, 3.6 * k))
        pen.line(a, add(a, mul(way, 7 * k)), TRIM[1], 1.2, clip=tube)
    pen.line(add(hip, mul(u, -6 * k)), add(hip, mul(u, 3 * k)), SHORTS[2], 1.2)


def torso(pen, neck, hip, k, back=False, wide=1.0, plain=False):
    u = unit(sub(hip, neck))
    n = (u[1], -u[0])          # screen right when upright
    full = ((hip[0] - neck[0]) ** 2 + (hip[1] - neck[1]) ** 2) ** 0.5

    def q(d, w):
        return add(neck, add(mul(u, d), mul(n, w * wide)))

    mid = full * 0.62
    shape = polygon([q(-2 * k, -5 * k), q(0.5 * k, -10 * k), q(3 * k, -13.5 * k), q(9 * k, -13 * k), q(mid, -9.5 * k),
                     q(full - 4 * k, -10 * k), q(full - 4 * k, 10 * k), q(mid, 9.5 * k), q(9 * k, 13 * k),
                     q(3 * k, 13.5 * k), q(0.5 * k, 10 * k), q(-2 * k, 5 * k)])
    pen.part(shape, SHIRT, lit=(2, 2), dark=(3, 2))
    # waistband
    pen.line(q(full - 5 * k, -9 * k), q(full - 5 * k, 9 * k), SHIRT[2], 1.4, clip=shape)
    # side stripes
    for s in (-1, 1):
        pen.line(q(9 * k, s * 9.5 * k), q(full - 5 * k, s * 8 * k), TRIM[0] if s < 0 else TRIM[1], 1.6, clip=shape)
    if back:
        pen.line(q(0.6 * k, -5.5 * k), q(2.6 * k, 0), TRIM[1], 2.2, clip=shape)
        pen.line(q(2.6 * k, 0), q(0.6 * k, 5.5 * k), TRIM[1], 2.2, clip=shape)
    elif not plain:
        pen.line(q(-1 * k, -4.5 * k), q(5 * k, 0), TRIM[0], 2.0, clip=shape)
        pen.line(q(5 * k, 0), q(-1 * k, 4.5 * k), TRIM[1], 2.0, clip=shape)
        pen.line(q(full * 0.48, -10 * k), q(full * 0.48, 10 * k), TRIM[1], 2.2, clip=shape)
        pen.line(q(full * 0.48 + 2.4 * k, -10 * k), q(full * 0.48 + 2.4 * k, 10 * k), SHIRT[2], 1.0, clip=shape)
        badge = capsule(q(8 * k, 6 * k), q(10 * k, 6 * k), 1.8 * k)
        pen.part(badge & shape, TRIM, lit=(1, 1), dark=(1, 1))
    return shape


def arm(pen, shoulder, elbow, wrist, k, sleeve='long'):
    """Long sleeves for the keeper, short ones (skin below the elbow) for the kicker."""
    if sleeve == 'long':
        shape = capsule(shoulder, elbow, 4.6 * k, 3.6 * k) | capsule(elbow, wrist, 3.6 * k, 2.9 * k)
        pen.part(shape, SHIRT, lit=(1, 2), dark=(2, 2))
        d = unit(sub(wrist, elbow))
        cuff = band(add(wrist, mul(d, -3.4)), d, 2.4, 4.5) & shape
        pen.part(cuff, TRIM, outline=None, lit=(1, 1), dark=(1, 1))
        seam = lerp(shoulder, elbow, 0.5)
        n = perp(unit(sub(elbow, shoulder)))
        pen.line(add(seam, mul(n, -4 * k)), add(seam, mul(n, 4 * k)), TRIM[1], 1.4, clip=shape)
    else:
        skin = capsule(shoulder, elbow, 4.2 * k, 3.6 * k) | capsule(elbow, wrist, 3.5 * k, 2.6 * k)
        pen.part(skin, SKIN)
        end = lerp(shoulder, elbow, 0.68)
        short = capsule(shoulder, end, 5.4 * k, 4.4 * k)
        pen.part(short, SHIRT, lit=(1, 2), dark=(2, 2))
        d = unit(sub(elbow, shoulder))
        pen.part(band(add(end, mul(d, 1.2)), d, 2.6) & short, TRIM, outline=None, lit=(1, 1), dark=(1, 1))
