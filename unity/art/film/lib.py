"""Pixel drawing toolkit of the film: everything is drawn on a 480x270 RGB array, no anti-aliasing."""
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

sys.dont_write_bytecode = True
ART = Path(__file__).resolve().parents[1]
UNITY = ART.parent
sys.path.insert(0, str(ART))

W, H = 480, 270
FPS = 30


def rgb(h):
    h = h.lstrip('#')
    return np.array([int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16)], np.uint8)


def mix(a, b, t):
    a, b = (rgb(c) if isinstance(c, str) else c for c in (a, b))
    return np.clip(a.astype(float) * (1 - t) + b.astype(float) * t + 0.5, 0, 255).astype(np.uint8)


def C(c):
    return rgb(c) if isinstance(c, str) else c


OUT = '#17121f'
INK = '#08222f'
SLATE = '#1b3644'
IVORY = '#ebd999'
CREAM = '#fbf4d8'
OLIVE = '#58771e'
SIENNA = '#b85e00'
GOLD = '#ffd21f'
WHITE = '#fbf7ee'

# skin: light, mid, shadow, deep
SKIN = [('#f6c9a0', '#e0a57d', '#ad705a', '#7d4a42'), ('#dfa272', '#bd7f55', '#8a5540', '#5e362f'),
        ('#b0754c', '#8c5938', '#633b2c', '#432721'), ('#85543a', '#684029', '#472a22', '#2e1b19')]
HAIR = {'black': ('#4d4658', '#2c2635', '#17131f'), 'brown': ('#8a5632', '#653b22', '#3f2218'),
        'blond': ('#f6d878', '#d3a844', '#99702c'), 'gray': ('#d3d0da', '#a29dae', '#6d6a7e'),
        'red': ('#d8743a', '#a84a26', '#6e2d20')}

yy, xx = np.mgrid[0:H, 0:W]
BAYER = (np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) + 0.5) / 16.0
BAYER_FULL = np.tile(BAYER, (H // 4 + 1, W // 4 + 1))[:H, :W]


def canvas(color=INK):
    img = np.empty((H, W, 3), np.uint8)
    img[:] = C(color)
    return img


# ------------------------------------------------------------------ masks
def empty():
    return np.zeros((H, W), bool)


def poly(points):
    m = Image.new('L', (W, H), 0)
    ImageDraw.Draw(m).polygon([(int(round(x)), int(round(y))) for x, y in points], fill=255, outline=255)
    return np.array(m) > 0


def rect(x, y, w, h):
    m = empty()
    x0, y0 = max(0, int(round(x))), max(0, int(round(y)))
    x1, y1 = min(W, int(round(x + w))), min(H, int(round(y + h)))
    if x1 > x0 and y1 > y0:
        m[y0:y1, x0:x1] = True
    return m


def _box(x0, y0, x1, y1):
    return (max(0, int(x0) - 1), max(0, int(y0) - 1), min(W, int(x1) + 2), min(H, int(y1) + 2))


def ellipse(cx, cy, rx, ry=None, angle=0.0):
    ry = rx if ry is None else ry
    m = empty()
    r = max(rx, ry)
    x0, y0, x1, y1 = _box(cx - r, cy - r, cx + r, cy + r)
    if x1 <= x0 or y1 <= y0 or rx <= 0 or ry <= 0:
        return m
    dx, dy = xx[y0:y1, x0:x1] + 0.5 - cx, yy[y0:y1, x0:x1] + 0.5 - cy
    if angle:
        ca, sa = math.cos(angle), math.sin(angle)
        dx, dy = dx * ca + dy * sa, -dx * sa + dy * ca
    m[y0:y1, x0:x1] = (dx / rx) ** 2 + (dy / ry) ** 2 <= 1.0
    return m


def capsule(p0, p1, r0, r1=None):
    """Thick tapered segment with round ends."""
    r1 = r0 if r1 is None else r1
    m = empty()
    r = max(r0, r1)
    x0, y0, x1, y1 = _box(min(p0[0], p1[0]) - r, min(p0[1], p1[1]) - r, max(p0[0], p1[0]) + r, max(p0[1], p1[1]) + r)
    if x1 <= x0 or y1 <= y0:
        return m
    px, py = xx[y0:y1, x0:x1] + 0.5, yy[y0:y1, x0:x1] + 0.5
    ax, ay = p0
    bx, by = p1[0] - ax, p1[1] - ay
    L = bx * bx + by * by
    t = np.clip(((px - ax) * bx + (py - ay) * by) / L, 0, 1) if L > 0 else np.zeros_like(px)
    d = np.hypot(px - (ax + t * bx), py - (ay + t * by))
    m[y0:y1, x0:x1] = d <= r0 + (r1 - r0) * t
    return m


def chain(points, radii):
    m = empty()
    for i in range(len(points) - 1):
        m |= capsule(points[i], points[i + 1], radii[i], radii[i + 1])
    return m


def union(*ms):
    m = empty()
    for a in ms:
        m |= a
    return m


def shift(m, dx, dy):
    out = np.zeros_like(m)
    dx, dy = int(dx), int(dy)
    sx0, sx1 = max(0, -dx), min(W, W - dx)
    sy0, sy1 = max(0, -dy), min(H, H - dy)
    if sx1 > sx0 and sy1 > sy0:
        out[sy0 + dy:sy1 + dy, sx0 + dx:sx1 + dx] = m[sy0:sy1, sx0:sx1]
    return out


def dilate(m, n=1):
    for _ in range(n):
        m = m | shift(m, 1, 0) | shift(m, -1, 0) | shift(m, 0, 1) | shift(m, 0, -1)
    return m


def erode(m, n=1):
    return ~dilate(~m, n)


# ------------------------------------------------------------------ painting
def fill(img, m, color):
    img[m] = C(color)


def dither(img, m, color, level):
    """Ordered dithering: level 0..1 of the pixels of the mask get the colour."""
    if level <= 0:
        return
    img[m & (BAYER_FULL < level)] = C(color)


def blend(img, m, color, a):
    """Flat translucent tint (light, darkness); keeps the pixel grid."""
    if a <= 0:
        return
    c = C(color).astype(float)
    img[m] = (img[m] * (1 - a) + c * a).astype(np.uint8)


def add(img, m, color, a):
    c = C(color).astype(float)
    img[m] = np.clip(img[m] + c * a, 0, 255).astype(np.uint8)


def cel(img, m, base, shade=None, light=None, outline=OUT, sd=2, ld=1, ldir=(-1, -1), ow=1):
    """Cel-shaded shape: light from ldir, shadow band on the opposite side, 1 px outline."""
    if not m.any():
        return m
    if outline is not None:
        img[dilate(m, ow) & ~m] = C(outline)
    img[m] = C(base)
    if shade is not None:
        img[m & ~shift(m, ldir[0] * sd, ldir[1] * sd)] = C(shade)
    if light is not None:
        img[m & ~shift(m, -ldir[0] * ld, -ldir[1] * ld)] = C(light)
    return m


def gradient(img, y0, y1, colors, x0=0, x1=W):
    """Vertical banded gradient with dithered transitions."""
    y0i, y1i = max(0, int(y0)), min(H, int(y1))
    if y1i <= y0i:
        return
    n = len(colors) - 1
    t = np.clip((yy[y0i:y1i, x0:x1] - y0) / max(1, (y1 - y0 - 1)), 0, 1) * n
    i = np.minimum(t.astype(int), n - 1)
    f = t - i
    # hold flat bands, dither only near the change
    f = np.clip((f - 0.25) * 2, 0, 1)
    pick = i + (BAYER_FULL[y0i:y1i, x0:x1] < f)
    pal = np.stack([C(c) for c in colors])
    img[y0i:y1i, x0:x1] = pal[pick]


def radial(img, cx, cy, radius, color, strength=0.5, steps=4, ry=None):
    """Stepped glow."""
    ry = radius if ry is None else ry
    for k in range(steps, 0, -1):
        r = radius * k / steps
        add(img, ellipse(cx, cy, r, ry * k / steps), color, strength / steps)


def lines(img, pts, color, width=1):
    m = Image.new('L', (W, H), 0)
    ImageDraw.Draw(m).line([(int(round(x)), int(round(y))) for x, y in pts], fill=255, width=width)
    img[np.array(m) > 0] = C(color)


def dot(img, x, y, color, s=1):
    x, y = int(x), int(y)
    if -s < x < W and -s < y < H:
        img[max(0, y):max(0, y + s), max(0, x):max(0, x + s)] = C(color)


def blit(img, spr, x, y, scale=1, flip=False, tint=None, alpha=1.0):
    """spr: RGBA PIL image or array. (x, y) top left."""
    a = np.asarray(spr)
    if flip:
        a = a[:, ::-1]
    if scale != 1:
        a = np.repeat(np.repeat(a, scale, 0), scale, 1)
    x, y = int(round(x)), int(round(y))
    h, w = a.shape[:2]
    x0, y0, x1, y1 = max(0, x), max(0, y), min(W, x + w), min(H, y + h)
    if x1 <= x0 or y1 <= y0:
        return
    part = a[y0 - y:y1 - y, x0 - x:x1 - x]
    op = part[..., 3] > 127
    dst = img[y0:y1, x0:x1]
    col = part[..., :3]
    if tint is not None:
        col = (col * (1 - tint[1]) + C(tint[0]).astype(float) * tint[1]).astype(np.uint8)
    if alpha < 1:
        op = op & (BAYER_FULL[y0:y1, x0:x1] < alpha)
    dst[op] = col[op]


def offset(img, dx, dy, fillc=INK):
    """Screen shake."""
    if not dx and not dy:
        return img
    out = np.empty_like(img)
    out[:] = C(fillc)
    dx, dy = int(dx), int(dy)
    out[max(0, dy):min(H, H + dy), max(0, dx):min(W, W + dx)] = \
        img[max(0, -dy):min(H, H - dy), max(0, -dx):min(W, W - dx)]
    # repeat the edge instead of showing a hole
    if dx > 0:
        out[:, :dx] = out[:, dx:dx + 1]
    elif dx < 0:
        out[:, dx:] = out[:, dx - 1:dx]
    if dy > 0:
        out[:dy] = out[dy:dy + 1]
    elif dy < 0:
        out[dy:] = out[dy - 1:dy]
    return out


# ------------------------------------------------------------------ easing
def clamp(v, a=0.0, b=1.0):
    return max(a, min(b, v))


def prog(t, a, b):
    return clamp((t - a) / (b - a)) if b != a else float(t >= a)


def smooth(k):
    return k * k * (3 - 2 * k)


def ease_out(k):
    return 1 - (1 - k) ** 3


def ease_in(k):
    return k ** 3


def back_out(k, s=1.9):
    k -= 1
    return k * k * ((s + 1) * k + s) + 1


def lerp(a, b, k):
    return a + (b - a) * k


def lerp2(p, q, k):
    return (p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k)


def keys(t, table):
    """table: [(time, value)] with numbers or tuples; smooth interpolation."""
    if t <= table[0][0]:
        return table[0][1]
    for (t0, v0), (t1, v1) in zip(table, table[1:]):
        if t <= t1:
            k = smooth((t - t0) / (t1 - t0))
            if isinstance(v0, tuple):
                return tuple(lerp(a, b, k) for a, b in zip(v0, v1))
            return lerp(v0, v1, k)
    return table[-1][1]


def on(frame, n=2):
    """Animation time held on n frames."""
    return (frame // n) * n


# ------------------------------------------------------------------ text
FONT_DIRS = [UNITY / 'Assets/UaiFoot/Resources/UI16/Fonts', UNITY / 'Assets/UaiFoot/Resources/UI/Fonts',
             ART / 'film/fonts', Path('/opt/frame-emulator/run')]


def font_path(stem):
    for d in FONT_DIRS:
        if d.exists():
            hit = sorted(p for p in d.rglob('*') if p.name.lower().replace('-', '').startswith(stem)
                         and p.suffix in ('.ttf', '.otf', '.woff2'))
            if hit:
                return str(hit[0])
    raise FileNotFoundError(stem)


def text_mask(s, size, stem='jersey10', spacing=0):
    ft = ImageFont.truetype(font_path(stem), size)
    box = ft.getbbox(s)
    w, h = box[2] + spacing * len(s) + 4, box[3] + 4
    m = Image.new('L', (w, h), 0)
    d = ImageDraw.Draw(m)
    d.fontmode = '1'
    if spacing:
        x = 0
        for ch in s:
            d.text((x, 0), ch, font=ft, fill=255)
            x += ft.getlength(ch) + spacing
    else:
        d.text((0, 0), s, font=ft, fill=255)
    a = np.array(m) > 127
    ys, xs = np.nonzero(a)
    return a[ys.min():ys.max() + 1, xs.min():xs.max() + 1]


def place(mask, x, y):
    """Put a small boolean mask on a full-screen one."""
    m = empty()
    h, w = mask.shape
    x, y = int(round(x)), int(round(y))
    x0, y0, x1, y1 = max(0, x), max(0, y), min(W, x + w), min(H, y + h)
    if x1 > x0 and y1 > y0:
        m[y0:y1, x0:x1] = mask[y0 - y:y1 - y, x0 - x:x1 - x]
    return m


def grow(mask, n):
    return np.repeat(np.repeat(mask, n, 0), n, 1)
