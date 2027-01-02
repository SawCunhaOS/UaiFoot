"""A jointed figure in hard edged pixel art, for the penalty and the other large actors.

Every shape is a set of pixels sampled at pixel centres, so any pose stays crisp. Light comes from the
upper left; each part carries its own one pixel outline, which is what separates arm from shirt.
Joints are given in art pixels relative to the pivot (the ground between the feet), y negative is up."""
import math

from PIL import Image

from palette import KEYS

from .common import OUTLINE, canvas, col, edge, paint, rect_set, shade

SHIRT, TRIM, SHORTS, SOCKS, SKIN, HAIR = (KEYS[k] for k in ('shirt', 'trim', 'shorts', 'socks', 'skin', 'hair'))
GLOVE = ('#ffffff', '#f4f1dc', '#b4b2c2')
BOOT = ('#65626f', '#34313f', '#262134')
SOLE = '#c9c5bd'


# ---------------------------------------------------------------- vectors
def add(a, b):
    return a[0] + b[0], a[1] + b[1]


def sub(a, b):
    return a[0] - b[0], a[1] - b[1]


def mul(a, k):
    return a[0] * k, a[1] * k


def lerp(a, b, k):
    return a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k


def length(a):
    return math.hypot(a[0], a[1])


def unit(a):
    n = length(a) or 1.0
    return a[0] / n, a[1] / n


def perp(a):
    """Quarter turn clockwise on screen: perp of "up" is "right"."""
    return -a[1], a[0]


def rot(p, angle, around=(0, 0)):
    """Clockwise on screen (y down), angle in degrees."""
    a = math.radians(angle)
    x, y = p[0] - around[0], p[1] - around[1]
    return around[0] + x * math.cos(a) - y * math.sin(a), around[1] + x * math.sin(a) + y * math.cos(a)


def ik(root, target, l1, l2, side):
    """Middle joint of a two bone chain; side (+1 or -1) picks which way it bends."""
    d = sub(target, root)
    dist = max(0.001, min(length(d), l1 + l2 - 0.001))
    u = unit(d)
    a = (l1 * l1 - l2 * l2 + dist * dist) / (2 * dist)
    h = math.sqrt(max(0.0, l1 * l1 - a * a))
    return add(add(root, mul(u, a)), mul(perp(u), h * side))


# ---------------------------------------------------------------- masks
def band(at, direction, thickness, half=9.0):
    """A straight strip across a limb, for cuffs and sock tops (a rounded segment reads as a joint)."""
    d = unit(direction)
    n = perp(d)
    a, b = add(at, mul(n, half)), add(at, mul(n, -half))
    return polygon([a, b, add(b, mul(d, thickness)), add(a, mul(d, thickness))])


def capsule(p0, p1, r0, r1=None):
    r1 = r0 if r1 is None else r1
    r = max(r0, r1)
    out = set()
    ax, ay = p0
    bx, by = p1[0] - ax, p1[1] - ay
    ll = bx * bx + by * by
    for y in range(int(math.floor(min(p0[1], p1[1]) - r)) - 1, int(math.ceil(max(p0[1], p1[1]) + r)) + 2):
        for x in range(int(math.floor(min(p0[0], p1[0]) - r)) - 1, int(math.ceil(max(p0[0], p1[0]) + r)) + 2):
            px, py = x + 0.5 - ax, y + 0.5 - ay
            t = max(0.0, min(1.0, (px * bx + py * by) / ll)) if ll else 0.0
            if math.hypot(px - t * bx, py - t * by) <= r0 + (r1 - r0) * t:
                out.add((x, y))
    return out


def polygon(points):
    """Even-odd fill sampled at pixel centres."""
    out = set()
    ys = [p[1] for p in points]
    for y in range(int(math.floor(min(ys))) - 1, int(math.ceil(max(ys))) + 2):
        cy = y + 0.5
        xs = sorted(x0 + (cy - y0) * (x1 - x0) / (y1 - y0)
                    for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1])
                    if (y0 <= cy < y1) or (y1 <= cy < y0))
        for a, b in zip(xs[::2], xs[1::2]):
            out |= {(x, y) for x in range(int(math.ceil(a - 0.5)), int(math.floor(b - 0.5)) + 1)}
    return out


class Pen:
    """A canvas whose origin is the pivot."""

    def __init__(self, cell, pivot):
        self.img = canvas(*cell)
        self.o = pivot

    def moved(self, mask):
        return {(x + self.o[0], y + self.o[1]) for x, y in mask}

    def at(self, p):
        return p[0] + self.o[0], p[1] + self.o[1]

    def part(self, mask, ramp, outline=OUTLINE, lit=(1, 2), dark=(2, 2)):
        m = self.moved(mask)
        w, h = self.img.size
        if outline:
            paint(self.img, edge(m), outline)
        shade(self.img, {(x, y) for x, y in m}, ramp, lit, dark)

    def flat(self, mask, colour, outline=None):
        m = self.moved(mask)
        if outline:
            paint(self.img, edge(m), outline)
        paint(self.img, m, colour)

    def dot(self, p, colour):
        paint(self.img, self.moved({(int(math.floor(p[0])), int(math.floor(p[1])))}), colour)

    def line(self, p0, p1, colour, width=1.0, clip=None):
        m = capsule(p0, p1, width / 2.0 + 0.01)
        if clip is not None:
            m &= clip
        self.flat(m, colour)

    def stamp(self, stamp, centre, angle=0.0, flip=False):
        """Pastes a small hand drawn sprite, turned around its centre."""
        s = stamp.transpose(Image.FLIP_LEFT_RIGHT) if flip else stamp
        s = rotsprite(s, angle)
        x, y = self.at(centre)
        self.img.alpha_composite(s, (int(round(x - s.width / 2)), int(round(y - s.height / 2))))


# ---------------------------------------------------------------- turning hand drawn pieces
def scale2x(img):
    w, h = img.size
    src = img.load()
    out = Image.new('RGBA', (w * 2, h * 2))
    dst = out.load()
    for y in range(h):
        for x in range(w):
            p = src[x, y]
            a = src[x, y - 1] if y else p
            b = src[x + 1, y] if x < w - 1 else p
            c = src[x - 1, y] if x else p
            d = src[x, y + 1] if y < h - 1 else p
            dst[2 * x, 2 * y] = a if c == a and c != d and a != b else p
            dst[2 * x + 1, 2 * y] = b if a == b and a != c and b != d else p
            dst[2 * x, 2 * y + 1] = c if d == c and d != b and c != a else p
            dst[2 * x + 1, 2 * y + 1] = d if b == d and b != a and d != c else p
    return out


_turned = {}


def rotsprite(img, angle):
    """Rotation clockwise in degrees that keeps hard pixels and only the colours of the source."""
    angle = round(angle) % 360
    if angle == 0:
        return img
    if angle in (90, 180, 270):
        return img.transpose({90: Image.ROTATE_270, 180: Image.ROTATE_180, 270: Image.ROTATE_90}[angle])
    key = (img.tobytes(), img.size, angle)
    if key not in _turned:
        pad = int(math.ceil(max(img.size) * 0.25)) + 1
        base = Image.new('RGBA', (img.width + 2 * pad, img.height + 2 * pad), (0, 0, 0, 0))
        base.paste(img, (pad, pad))
        big = scale2x(scale2x(scale2x(base))).rotate(-angle, resample=Image.NEAREST)
        out = Image.new('RGBA', base.size, (0, 0, 0, 0))
        src, dst = big.load(), out.load()
        for y in range(base.height):
            for x in range(base.width):
                seen = {}
                for j in range(1, 8, 2):
                    for i in range(1, 8, 2):
                        p = src[x * 8 + i, y * 8 + j]
                        p = p if p[3] else (0, 0, 0, 0)
                        seen[p] = seen.get(p, 0) + 1
                dst[x, y] = max(seen, key=lambda k: (seen[k], k == col(OUTLINE)))
        _turned[key] = out
    return _turned[key]


# ---------------------------------------------------------------- hands and boots
def glove(pen, wrist, direction, spread=1.0, thumb=1, size=1.0, ramp=GLOVE, strapped=True):
    """An open keeper glove: wide palm, four separate fingers and a thumb. thumb: +1 or -1 side."""
    d = unit(direction)
    n = perp(d)
    palm = add(wrist, mul(d, 4.0 * size))
    tips = []
    for i, off in enumerate((-4.3, -1.45, 1.45, 4.3)):
        base = add(palm, add(mul(n, off * size), mul(d, 2.0)))
        reach = (5.0, 6.2, 6.4, 5.4)[i if thumb < 0 else 3 - i] * size
        tip = add(base, add(mul(d, reach), mul(n, off * 0.28 * spread * size)))
        tips.append((base, tip))
    t0 = add(palm, mul(n, 4.0 * thumb * size))
    t1 = add(palm, add(mul(n, 9.0 * thumb * size), mul(d, 2.5 * size)))
    pen.part(capsule(t0, t1, 2.3 * size, 1.6 * size), ramp)
    for base, tip in tips:
        pen.part(capsule(base, tip, 1.55 * size, 1.4 * size), ramp, lit=(1, 1), dark=(1, 1))
    body = capsule(add(palm, mul(n, -3.2 * size)), add(palm, mul(n, 3.2 * size)), 3.6 * size)
    pen.flat(body, ramp[1])
    pen.flat({q for q in body if (q[0] + 2, q[1] + 2) not in body}, ramp[2])
    for off in (-2.9, 0.0, 2.9):                # the seams between the fingers run into the palm
        a = add(palm, add(mul(n, off * size), mul(d, 1.5)))
        pen.line(a, add(a, mul(d, 2.5)), OUTLINE)
    if not strapped:
        return
    # strap on the wrist, in the trim colour of the kit
    strap = capsule(add(wrist, mul(n, -2.6 * size)), add(wrist, mul(n, 2.6 * size)), 1.9 * size)
    pen.part(strap, TRIM, lit=(1, 1), dark=(1, 1))


def fist(pen, wrist, direction, thumb=1, size=1.0, ramp=GLOVE):
    d = unit(direction)
    n = perp(d)
    c = add(wrist, mul(d, 4.2 * size))
    block = capsule(add(c, mul(n, -2.0 * size)), add(c, mul(n, 2.0 * size)), 4.3 * size)
    pen.part(block, ramp)
    for off in (-2.4, 0.2, 2.8):                # knuckles
        a = add(c, add(mul(n, off * size), mul(d, 1.2)))
        pen.line(a, add(a, mul(d, 3.2 * size)), OUTLINE if ramp is not GLOVE else ramp[2])
    t0 = add(c, add(mul(n, 3.6 * thumb * size), mul(d, -1.5)))
    t1 = add(c, add(mul(n, 0.5 * thumb * size), mul(d, 1.0)))
    pen.part(capsule(t0, t1, 1.9 * size, 1.6 * size), ramp, lit=(1, 1), dark=(1, 1))


def boot(pen, ankle, toe, width=3.6):
    """Seen from the front or the side: a rounded boot from the ankle towards the toe."""
    shape = capsule(ankle, toe, width * 0.85, width)
    pen.part(shape, BOOT)
    d = unit(sub(toe, ankle))
    n = perp(d)
    for k in (-1.4, 1.4):                       # laces
        a = add(ankle, add(mul(d, 2.0 + k * 0.7), mul(n, -1.6)))
        pen.line(a, add(a, mul(n, 3.2)), SOLE, clip=shape)
    back = add(toe, mul(d, width - 0.9))
    pen.line(add(back, mul(n, -2.2)), add(back, mul(n, 2.2)), SOLE, clip=shape)


def sole(pen, ankle, toe, width=3.8):
    """A boot kicked up behind, seen from underneath: pale sole and six studs."""
    shape = capsule(ankle, toe, width * 0.85, width)
    pen.part(shape, ('#c9c5bd', '#a6a3a8', '#65626f'))
    d = unit(sub(toe, ankle))
    n = perp(d)
    for along in (0.0, 0.5, 1.0):
        for side in (-1.7, 1.7):
            p = add(lerp(ankle, toe, along), mul(n, side))
            pen.flat({(int(math.floor(p[0])) + i, int(math.floor(p[1])) + j) for i in (0, 1) for j in (0, 1)}
                     & shape, BOOT[2])
