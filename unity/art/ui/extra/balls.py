"""The ball, turning: the film's 3D patched ball, brought to the interface palette."""
import math

from PIL import Image

from .common import OUTLINE, canvas, col

PATCH = ('#34313f', '#262134', '#17121f', '#17121f')
LEATHER = ('#ffffff', '#f4f1dc', '#c9c5bd', '#85828e')


def _vertices():
    p = (1 + 5 ** .5) / 2
    v = [q for a in (-1, 1) for b in (-p, p) for q in ((0, a, b), (a, b, 0), (b, 0, a))]
    n = math.sqrt(1 + p * p)
    return [(x / n, y / n, z / n) for x, y, z in v]


ICO = _vertices()


def ball_image(size, frame, frames=8):
    """A ball of about size-2 px with its outline, in a size x size cell."""
    img = canvas(size, size)
    r = (size - 2) / 2.0
    c = size / 2.0
    turn = frame / frames * math.tau / 2.5
    a, b = -frame / frames * math.tau * 2 / 5, turn * 0.5
    ca, sa, cb, sb = math.cos(a), math.sin(a), math.cos(b), math.sin(b)
    light = (-.5, -.65, .57)
    inside = set()
    for y in range(size):
        for x in range(size):
            nx, ny = (x + .5 - c) / r, (y + .5 - c) / r
            if nx * nx + ny * ny > 1.0:
                continue
            inside.add((x, y))
            nz = math.sqrt(max(0.0, 1 - nx * nx - ny * ny))
            lum = (nx * light[0] + ny * light[1] + nz * light[2]) / 1.0
            tone = 0 if lum > .72 else 1 if lum > .18 else 2 if lum > -.2 else 3
            # turn the surface point: around x (rolling away) then y
            py, pz = ny * ca - nz * sa, ny * sa + nz * ca
            px, pz = nx * cb + pz * sb, -nx * sb + pz * cb
            d = sorted((px * i + py * j + pz * k for i, j, k in ICO), reverse=True)
            patch = d[0] > (.915 if size >= 16 else .90)
            seam = size >= 16 and d[0] - d[1] < .05
            colour = PATCH[tone] if patch else '#a6a3a8' if seam and tone < 3 else LEATHER[tone]
            img.putpixel((x, y), col(colour))
    for x, y in inside:
        for q in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if q not in inside and 0 <= q[0] < size and 0 <= q[1] < size:
                img.putpixel(q, col(OUTLINE))
    return img
