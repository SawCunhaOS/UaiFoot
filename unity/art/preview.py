#!/usr/bin/env python3
"""Recolours the sheet with real kits from data/sample and renders a match moment, the sheet and a run GIF."""
import json
import sys
from pathlib import Path

from PIL import Image

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
from palette import KEYS, rgb  # noqa: E402

UNITY = Path(__file__).resolve().parents[1]
SPRITES = UNITY / 'Assets/UaiFoot/Resources/Sprites'
CLUBS = UNITY.parent / 'data/sample/clubes'
OUT = UNITY / '.skills-jogo/evidence'
PITCH_NEUTRAL = (122, 132, 128, 255)

SKINS = [('#f6c9a0', '#e0a57d', '#ad705a'), ('#dfa272', '#bd7f55', '#8a5540'),
         ('#b0754c', '#8c5938', '#633b2c'), ('#85543a', '#684029', '#472a22')]
HAIRS = [('#4d4658', '#2c2635', '#17131f'), ('#8a5632', '#653b22', '#3f2218'), ('#4d4658', '#2c2635', '#17131f'),
         ('#f6d878', '#d3a844', '#99702c')]


def mix(a, b, t):
    return tuple(round(a[i] * (1 - t) + b[i] * t) for i in range(3)) + (255,)


def tones(base):
    """The recolour rule the game copies (round() is half-to-even, like Math.Round).
    1. dark colours are lifted so they do not melt into the outline;
    2. light = 22 % towards white, mid = the lifted colour, dark = 34 % towards a violet black."""
    c = rgb(base)
    brightness = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
    if brightness < 64:
        c = mix(c, (138, 132, 168), 0.5 * (64 - brightness) / 64)
    return mix(c, (255, 255, 255), 0.22), c, mix(c, (24, 10, 48), 0.34)


def lum(h):
    r, g, b, _ = rgb(h)
    return 0.299 * r + 0.587 * g + 0.114 * b


def club(slug):
    return json.loads((CLUBS / f'{slug}.json').read_text())


def recolor(img, kit, skin=0, hair=0, trim=None):
    trim = trim or kit['calcao']
    if abs(lum(trim) - lum(kit['camisa'])) < 40:
        trim = '#f5f5f5' if lum(kit['camisa']) < 128 else '#202030'
    targets = {'shirt': tones(kit['camisa']), 'trim': tones(trim), 'shorts': tones(kit['calcao']),
               'socks': tones(kit['meiao']), 'skin': [rgb(c) for c in SKINS[skin]],
               'hair': [rgb(c) for c in HAIRS[hair]]}
    table = {rgb(KEYS[r][i]): targets[r][i] for r in KEYS for i in range(3)}
    out = img.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            px[x, y] = table.get(px[x, y], px[x, y])
    return out


class Sheet:
    def __init__(self):
        self.img = Image.open(SPRITES / 'player.png').convert('RGBA')
        meta = json.loads((SPRITES / 'player.json').read_text())
        self.cell = meta['cell']
        self.clips = {(c['name'], c['dir']): c for c in meta['clips']}

    def frame(self, name, direction='side', i=0, left=False):
        c = self.clips[name, direction]
        s = self.cell
        f = self.img.crop((i % c['count'] * s, c['row'] * s, (i % c['count'] + 1) * s, (c['row'] + 1) * s))
        return f.transpose(Image.FLIP_LEFT_RIGHT) if left else f


def load(name):
    return Image.open(SPRITES / f'{name}.png').convert('RGBA')


def match_scene(home, away):
    """home and away are (club slug, kit index)."""
    sheet = Sheet()
    hk = club(home[0])['uniformes'][home[1]]
    ak = club(away[0])['uniformes'][away[1]]
    gk_home = {'camisa': '#f2a21b', 'calcao': '#2a2438', 'meiao': '#f2a21b'}
    gk_away = {'camisa': '#36c08a', 'calcao': '#123a36', 'meiao': '#36c08a'}
    ref = {'camisa': '#e8e337', 'calcao': '#1c1a24', 'meiao': '#1c1a24'}
    kits = {'H': hk, 'A': ak, 'h': gk_home, 'a': gk_away, 'R': ref}

    pitch = load('pitch')
    crowd = load('stands')
    crowd = recolor(crowd.crop((0, 0, 960, 56)), hk)
    pitch.alpha_composite(crowd, (0, 0))

    # (team, x, y, clip, dir, frame, mirrored). Home attacks to the right: a shot from the edge of the box.
    actors = [
        ('h', 82, 318, 'gk_idle', 'side', 0, False),
        ('H', 380, 132, 'run', 'side', 1, False), ('H', 330, 262, 'idle', 'side', 0, False),
        ('H', 318, 388, 'idle', 'side', 1, False), ('H', 420, 492, 'run', 'side', 2, False),
        ('H', 515, 300, 'run', 'side', 0, False), ('H', 640, 150, 'run', 'down', 1, False),
        ('H', 612, 398, 'run', 'up', 2, False), ('H', 738, 318, 'kick', 'side', 2, False),
        ('H', 806, 232, 'run', 'side', 3, False), ('H', 786, 440, 'run', 'up', 4, False),
        ('a', 884, 326, 'gk_dive', 'side', 3, True),
        ('A', 770, 178, 'run', 'side', 4, True), ('A', 798, 274, 'header', 'side', 3, True),
        ('A', 712, 332, 'slide', 'side', 2, False), ('A', 776, 372, 'run', 'side', 1, True),
        ('A', 806, 452, 'idle', 'down', 0, False), ('A', 664, 236, 'run', 'down', 4, False),
        ('A', 590, 332, 'run', 'side', 5, False), ('A', 622, 476, 'run', 'side', 2, False),
        ('A', 486, 214, 'idle', 'side', 0, True), ('A', 520, 420, 'idle', 'down', 1, False),
        ('R', 660, 302, 'run', 'side', 2, False),
    ]
    goals = [(load('goal_left'), (48 - 31 + 1, 306 - 52)), (load('goal_right'), (912 - 2, 306 - 52))]
    shadow = load('shadow')
    things = []
    for n, (team, x, y, clip, direction, i, left) in enumerate(actors):
        skin, hair = (n * 7 + 1) % 4, (n * 5 + 2) % 4
        img = recolor(sheet.frame(clip, direction, i, left), kits[team], skin, hair)
        things.append((y, [(shadow, (x - 8, y - 3)), (img, (x - 16, y - 28))]))
    # the ball on its way to the top corner
    ball = load('ball').crop((8, 0, 16, 8))
    things.append((340, [(load('ball_shadow'), (826, 317)), (ball, (826, 301))]))
    flag = load('flag').crop((0, 0, 8, 16))
    for x, y in ((49, 61), (911, 61), (49, 551), (911, 551)):
        things.append((y, [(flag, (x - 1, y - 15))]))
    for img, pos in goals:
        things.append((pos[1] + 66, [(img, pos)]))
    for _, layers in sorted(things, key=lambda t: t[0]):
        for img, pos in layers:
            pitch.alpha_composite(img, pos)
    return pitch


def sheet_preview():
    sheet = Sheet()
    kit = club('atletico-mineirao-mg')['uniformes'][0]
    other = club('bahiano-ba')['uniformes'][0]
    a = recolor(sheet.img, other, 1, 0)
    b = recolor(sheet.img, kit, 2, 0)
    w, h = sheet.img.size
    out = Image.new('RGBA', (w * 2 + 16, h), PITCH_NEUTRAL)
    out.alpha_composite(a, (0, 0))
    out.alpha_composite(b, (w + 16, 0))
    return out.resize((out.width * 4, out.height * 4), Image.NEAREST)


def run_gif(path):
    sheet = Sheet()
    kits = [club('atletico-mineirao-mg')['uniformes'][0], club('bahiano-ba')['uniformes'][0]]
    rows = [('run', 'side'), ('run', 'down'), ('run', 'up'), ('kick', 'side'), ('celebrate', 'side'),
            ('gk_dive', 'side')]
    frames = []
    for t in range(60):
        img = Image.new('RGBA', (len(rows) * 36 + 4, 2 * 38), rgb('#46963f'))
        for k, kit in enumerate(kits):
            for j, (name, direction) in enumerate(rows):
                count = sheet.clips[name, direction]['count']
                i = t % count if name in ('run', 'celebrate') else min((t % 12), count - 1)
                f = recolor(sheet.frame(name, direction, i), kit, k + 1, 0)
                img.alpha_composite(load('shadow'), (4 + j * 36 + 8, 2 + k * 38 + 25))
                img.alpha_composite(f, (4 + j * 36, 2 + k * 38))
        frames.append(img.resize((img.width * 4, img.height * 4), Image.NEAREST).convert('RGB'))
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=85, loop=0)


if __name__ == '__main__':
    OUT.mkdir(parents=True, exist_ok=True)
    scene = match_scene(('bahiano-ba', 1), ('avaiano-sc', 1))
    scene.save(OUT / 'preview-match.png')
    # the hardest case for contrast: a black kit
    match_scene(('atletico-mineirao-mg', 0), ('avaiano-sc', 1)).save(OUT / 'preview-match-dark.png')
    scene.crop((560, 160, 940, 460)).resize((1140, 900), Image.NEAREST).save(OUT / 'preview-match-zoom.png')
    sheet_preview().save(OUT / 'preview-sheet.png')
    run_gif(OUT / 'preview-run.gif')
    print(f'previews written to {OUT}')
