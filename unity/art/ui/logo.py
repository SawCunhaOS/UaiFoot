"""The UaiFoot lettering: chunky ivory letters, sienna depth, slate outline; the second o is the ball."""
import math

from draw import dither
from pal import DEEP, FIELD, INK, IVORY, SIENNA, SIENNA_LIGHT, SIENNA_SHADE, SLATE, SLATE_LIGHT, TAN, WHITE, rgb
from pix import canvas, put

W, H = 200, 56
CAP = 40            # height of the capitals; x-height letters start at row 10
TOP = 6             # row of the capitals' top inside the canvas
DEPTH = 4           # how far the sienna side goes down and right


def block(x, y, w, h, tl=0, tr=0, br=0, bl=0):
    """Rectangle with stepped round corners of the given radii."""
    out = set()
    for j in range(h):
        for i in range(w):
            cut = False
            for r, dx, dy in ((tl, i, j), (tr, w - 1 - i, j), (br, w - 1 - i, h - 1 - j), (bl, i, h - 1 - j)):
                if r and dx < r and dy < r and (r - dx - 0.5) ** 2 + (r - dy - 0.5) ** 2 > r * r:
                    cut = True
            if not cut:
                out.add((x + i, y + j))
    return out


def letters():
    """[(mask, width)] in a box CAP high."""
    big_u = block(0, 0, 30, 40, 2, 2, 11, 11) - block(10, -2, 10, 32, 0, 0, 4, 4)
    a = (block(1, 10, 22, 10, 6, 0, 0, 2) | block(15, 10, 11, 30, 0, 7, 2, 0)
         | block(0, 21, 26, 19, 7, 0, 2, 7)) - block(10, 28, 5, 5, 2, 0, 0, 2)
    i = block(0, 12, 10, 28, 1, 1, 2, 2) | block(0, 0, 10, 9, 3, 3, 3, 3)
    f = block(0, 0, 10, 40, 2, 0, 2, 2) | block(0, 0, 24, 10, 2, 2, 2, 0) | block(0, 16, 21, 9, 0, 2, 2, 0)
    o = block(0, 10, 27, 30, 10, 10, 10, 10) - block(9, 19, 9, 12, 3, 3, 3, 3)
    t = (block(5, 2, 10, 38, 2, 2, 0, 9) | block(0, 10, 22, 9, 2, 2, 2, 2) | block(10, 30, 13, 10, 0, 2, 3, 0))
    return [(big_u, 30), (a, 26), (i, 10), (f, 24), (o, 27), (None, 31), (t, 23)]


BALL_D = 31


def ball_face():
    """The ball that stands for the last o: white sphere with dark patches, lit from the top left."""
    px = {}
    r = BALL_D / 2
    centre = (r, r)
    # a centre pentagon and five partial ones around it
    pent = [(r + 5.6 * math.cos(math.radians(a)), r + 5.6 * math.sin(math.radians(a))) for a in range(-90, 270, 72)]
    patches = [pent]
    for a in range(-90, 270, 72):
        cx, cy = r + 14 * math.cos(math.radians(a)), r + 14 * math.sin(math.radians(a))
        patches.append([(cx + 4.6 * math.cos(math.radians(b)), cy + 4.6 * math.sin(math.radians(b)))
                        for b in range(a + 180, a + 540, 72)])

    def inside(p, x, y):
        hit = False
        for (x0, y0), (x1, y1) in zip(p, p[1:] + p[:1]):
            if (y0 <= y < y1) or (y1 <= y < y0):
                if x < x0 + (y - y0) * (x1 - x0) / (y1 - y0):
                    hit = not hit
        return hit

    def seam(x, y):
        for k, a in enumerate(range(-90, 270, 72)):
            p0 = pent[k]
            p1 = (r + 11 * math.cos(math.radians(a)), r + 11 * math.sin(math.radians(a)))
            vx, vy = p1[0] - p0[0], p1[1] - p0[1]
            t = max(0, min(1, ((x - p0[0]) * vx + (y - p0[1]) * vy) / (vx * vx + vy * vy)))
            if math.hypot(x - p0[0] - t * vx, y - p0[1] - t * vy) < 0.55:
                return True
        return False

    for j in range(BALL_D):
        for i in range(BALL_D):
            x, y = i + 0.5, j + 0.5
            if math.hypot(x - centre[0], y - centre[1]) > r:
                continue
            shade = math.hypot(x - r * 0.7, y - r * 0.7) / r
            dark = any(inside(p, x, y) for p in patches)
            if dark:
                c = SLATE if shade < 0.75 else DEEP
                if math.hypot(x - r * 0.9, y - r * 0.75) < 2.2:
                    c = SLATE_LIGHT
            elif seam(x, y):
                c = TAN
            elif shade < 0.45:
                c = WHITE
            elif shade < 0.95 or (shade < 1.08 and dither(i, j, 0.5)):
                c = FIELD
            else:
                c = IVORY if shade < 1.2 else TAN
            px[i, j] = c
    return px


def face_pixels():
    """{(x, y): colour} of the letter faces, already placed in the canvas."""
    px = {}
    x = 4
    for mask, width in letters():
        if mask is None:
            ball = ball_face()
            for (i, j), c in ball.items():
                px[x + i, TOP + CAP - BALL_D + j] = c
        else:
            for i, j in mask:
                def has(dx, dy):
                    return (i + dx, j + dy) in mask
                if not has(0, -1) or not has(0, -2):
                    c = FIELD                       # lit top edge
                elif not has(0, 1) or not has(0, 2):
                    c = SIENNA_LIGHT                # warm bottom lip
                elif not has(-1, 0):
                    c = FIELD
                elif j > 29 or (j > 25 and dither(i, j, (j - 25) / 5)):
                    c = TAN
                else:
                    c = IVORY
                px[x + i, TOP + j] = c
        x += width + 3
    return px


def grow(mask, diagonal=True):
    steps = [(-1, 0), (1, 0), (0, -1), (0, 1)]
    if diagonal:
        steps += [(-1, -1), (1, -1), (-1, 1), (1, 1)]
    return mask | {(x + dx, y + dy) for x, y in mask for dx, dy in steps}


def render(shine=None):
    face = face_pixels()
    mask = set(face)
    rim = grow(mask, False)
    side = {(x + d, y + d) for x, y in rim for d in range(1, DEPTH + 1)} - rim
    body = rim | side
    slate = grow(body, False) - body
    slate |= grow(body | slate, False) - body - slate
    edge = grow(body | slate, False) - body - slate
    img = canvas(W, H)
    for p in edge:
        put(img, *p, INK)
    for p in slate:
        put(img, *p, SLATE)
    for x, y in side:
        below = (x + 1, y + 1) in body
        put(img, x, y, SIENNA if below else SIENNA_SHADE)
    for p in rim - mask:
        put(img, *p, INK)
    for (x, y), c in face.items():
        if shine is not None:
            d = x + (y - TOP) * 0.7 - shine
            if 0 <= d < 7 or ((-3 <= d < 0 or 7 <= d < 10) and dither(x, y, 0.5)) or 13 <= d < 15:
                c = WHITE
        put(img, x, y, c)
    return img


def shine_frames():
    return [render(shine=8 + k * 27) for k in range(8)]
