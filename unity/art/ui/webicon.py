"""The icons of the browser page installed on a phone: the ball of the logo on slate. Writes tools/web-page/.
The maskable one keeps the ball inside the middle 80%; it and the Apple one have no alpha."""
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from logo import BALL_D, ball_face, grow  # noqa: E402
from pal import DEEP, INK, SLATE  # noqa: E402
from pix import canvas, put  # noqa: E402

from PIL import Image  # noqa: E402

OUT = Path(__file__).resolve().parents[2] / 'tools/web-page'
# name: (side, whole-number zoom of the ball, opaque)
ICONS = {'icon-192.png': (192, 5, False), 'icon-512.png': (512, 14, False),
         'icon-maskable-512.png': (512, 11, True), 'apple-touch-icon.png': (180, 4, True)}


def ball():
    px = {(x + 1, y + 1): c for (x, y), c in ball_face().items()}
    img = canvas(BALL_D + 2, BALL_D + 2)
    for p in grow(set(px), False) - set(px):
        put(img, *p, INK)
    for p, c in px.items():
        put(img, *p, c)
    return img


def draw(side, zoom, opaque):
    art = ball()
    art = art.resize((art.width * zoom, art.height * zoom), Image.NEAREST)
    at = (side - art.width) // 2
    if not opaque:
        img = canvas(side, side)
        img.alpha_composite(art, (at, at))
        return img
    img = canvas(side, side)
    for y in range(side):
        for x in range(side):
            put(img, x, y, SLATE)
    shadow = canvas(side, side)                      # a hard pixel shadow, down and right
    flat = canvas(art.width, art.height)
    for y in range(art.height):
        for x in range(art.width):
            if art.getpixel((x, y))[3]:
                put(flat, x, y, DEEP)
    shadow.alpha_composite(flat, (at + zoom, at + zoom))
    img.alpha_composite(shadow)
    img.alpha_composite(art, (at, at))
    return img.convert('RGB')


def build():
    for name, spec in ICONS.items():
        draw(*spec).save(OUT / name)
    return len(ICONS)


if __name__ == '__main__':
    print(build(), 'web icons written to', OUT)
