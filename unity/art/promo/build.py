#!/usr/bin/env python3
"""Key art (1920x1080) and page cover (630x500), composed from the game's own pieces: art/promo/*.png.
Run art/ui/build.py first: the logo and the large actors are read from Resources/UI16."""
import sys
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ART = HERE.parent
sys.path = [p for p in sys.path if Path(p or '.').resolve() != HERE]
sys.path[:0] = [str(ART / 'ui'), str(ART)]

from PIL import Image  # noqa: E402

from extra.actors import front_person, president, recolour, tortoise_walk  # noqa: E402
from extra.fig import HAIR, SHIRT, SHORTS, SKIN, SOCKS, TRIM  # noqa: E402
from extra.kit import ell, put  # noqa: E402
from stage2 import ceremony  # noqa: E402
from stage2.club import floodlight  # noqa: E402
from stage2.common import HAIRS, SKINS, canvas  # noqa: E402

UI16 = ART.parent / 'Assets/UaiFoot/Resources/UI16'
RED = ('#dd3333', '#9c1f2c', '#8e0f24')
WHITE = ('#ffffff', '#eef4f6', '#b8ccd6')
YELLOW = ('#ffd21f', '#f7c62f', '#d57f24')
KIT = {SHIRT: RED, TRIM: WHITE, SHORTS: WHITE, SOCKS: RED}


def dress(img, shirt=RED, skin=2, hair=1):
    return recolour(img.copy(), {**KIT, SHIRT: shirt, SKIN: SKINS[skin], HAIR: HAIRS[hair]})


def frame(name, i, w, h):
    sheet = Image.open(UI16 / f'{name}.png').convert('RGBA')
    return sheet.crop((i * w, 0, (i + 1) * w, h))


def scene(w, h):
    """The night of a final, w x h art pixels: stands, lights, pitch and the people of the game."""
    back = canvas(480, 270, '#17121f')
    ceremony.stars(back, 90, 60, 4)
    for x in (34, 446):
        floodlight(back, x, 44, 120, 3)
    for cx, cy, r, c, k in ((92, 26, 18, '#ff7a66', 1), (392, 30, 20, '#ffd21f', 2), (440, 66, 11, '#7cc6ea', 3)):
        ceremony.burst(back, cx, cy, r, c, k)
    ceremony.crowd_wall(back, 72, 13, 44)
    ceremony.pitch(back, 178, '#2d6a38', '#3e8a3c')
    ceremony.litter(back, 5, 186, 260)
    img = back.crop(((480 - w) // 2, 270 - h, (480 - w) // 2 + w, 270))
    dress_back = recolour(img, KIT)
    floor = h - 6
    wide = w >= 480

    def stand(sprite, cx, pivot_y, shadow):
        ell(dress_back, cx, floor - 1, shadow, 4, '#0c1f29')
        put(dress_back, sprite, cx - sprite.width // 2, floor - pivot_y)

    boss = president((112, 144), (56, 138), 1.25, face='smile')
    coach = front_person((112, 144), (56, 138), 1.25, coach=1, face='joy',
                         arms=(((-19, -50), (-23, -68), (0, -1), 'fist'), ((18, -38), (19, -27), (0, 1), 'fist')))
    coach = recolour(coach, KIT)
    if wide:
        keeper = dress(frame('extra/penalty/keeper-dive-left-high', 3, 288, 128), YELLOW, 4, 5)
        put(dress_back, keeper, -14, 74)
        striker = dress(frame('extra/penalty/kicker-strike', 1, 128, 128), RED, 1, 0)
        put(dress_back, striker, 372, 112)
        stand(coach, 150, 138, 24)
        stand(recolour(boss, KIT), 336, 138, 24)
    else:
        stand(coach, w // 2 - 86, 138, 24)
        stand(recolour(boss, KIT), w // 2 + 88, 138, 24)
    stand(dress(frame('stage2/ceremony/lift-cup', 3, 160, 176)), w // 2, 170, 30)
    turtle = dress(tortoise_walk()[1])
    put(dress_back, turtle, w // 2 + (24 if wide else 19), h - 40)
    return dress_back


def logo(img, y):
    mark = Image.open(UI16 / 'logo.png').convert('RGBA')
    put(img, mark, (img.width - mark.width) // 2, y)


def build():
    key = scene(480, 270)
    logo(key, 8)
    key.resize((1920, 1080), Image.NEAREST).convert('RGB').save(HERE / 'key-art-1920x1080.png')
    cover = scene(315, 250)
    logo(cover, 6)
    cover.resize((630, 500), Image.NEAREST).convert('RGB').save(HERE / 'cover-630x500.png')


if __name__ == '__main__':
    build()
