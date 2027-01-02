#!/usr/bin/env python3
"""Contact sheets of the next stages' art: .skills-jogo/evidence/stage2-*. Tactics and market pieces live in
the extra set, as tasks T016 and T020 ask; they are shown here too."""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

sys.dont_write_bytecode = True
UNITY = Path(__file__).resolve().parents[3]
ART = UNITY / 'Assets/UaiFoot/Resources/UI16'
EVIDENCE = UNITY / '.skills-jogo/evidence'
BACK, INK = (156, 128, 90, 255), (23, 18, 31, 255)

PIECES, STRIPS = {}, {}
for folder, manifest in (('extra', 'extra16'), ('stage2', 'stage2')):
    data = json.loads((ART / folder / f'{manifest}.json').read_text())
    for p in data['pieces']:
        PIECES[p['name']] = dict(p, folder=folder)
    for s in data['strips']:
        STRIPS[s['name']] = dict(s, folder=folder)


def get(name, i=None):
    info = PIECES.get(name) or STRIPS[name]
    img = Image.open(ART / info['folder'] / f'{name}.png').convert('RGBA')
    if i is not None and name in STRIPS:
        w, h = info['cell']
        i %= info['count']
        img = img.crop((i * w, 0, i * w + w, h))
    return img


def sheet(names, width, k, out):
    """Every named piece or whole strip, shelf by shelf, with its name."""
    font = ImageFont.truetype(str(UNITY / 'Assets/UaiFoot/Resources/UI/Fonts/IBMPlexSans-SemiBold.ttf'), 11)
    x = y = 4
    row = 0
    places = []
    for n in names:
        img = get(n)
        label = n.split('/')[1]
        w = max(img.width, (int(font.getlength(label)) + k) // k)
        if x + w > width:
            x, y, row = 4, y + row + 4, 0
        places.append((img, x, y, label))
        x += w + 5
        row = max(row, img.height + 14 // k + 2)
    canvas = Image.new('RGBA', (width, y + row + 4), BACK)
    for img, x, y, _ in places:
        canvas.alpha_composite(img, (x, y))
    canvas = canvas.resize((canvas.width * k, canvas.height * k), Image.NEAREST)
    draw = ImageDraw.Draw(canvas)
    for img, x, y, label in places:
        draw.text((x * k, (y + img.height) * k), label, fill=INK, font=font)
    canvas.save(EVIDENCE / out)


def grid(pictures, columns, k, out):
    w, h = pictures[0].size
    rows = (len(pictures) + columns - 1) // columns
    canvas = Image.new('RGBA', (columns * (w + 4), rows * (h + 4)), (8, 34, 47, 255))
    for i, p in enumerate(pictures):
        canvas.alpha_composite(p, ((i % columns) * (w + 4), (i // columns) * (h + 4)))
    canvas.resize((canvas.width * k, canvas.height * k), Image.NEAREST).save(EVIDENCE / out)


def gif(name, frames, ms):
    frames = [f.convert('RGB').quantize(colors=255, dither=Image.Dither.NONE) for f in frames]
    frames[0].save(EVIDENCE / name, save_all=True, append_images=frames[1:], duration=ms, loop=0, disposal=2)


def training(i, order):
    img = get('training/ground')
    for n, (x, y) in zip(order, PIECES['training/ground']['layout']['slots']):
        img.alpha_composite(get(f'training/{n}', i), (x, y))
    return img


def office(mood, i):
    img = get('market/office')
    x, y = PIECES['market/office']['layout']['agent']
    px, py = STRIPS[f'market/agent-{mood}']['pivot']
    img.alpha_composite(get(f'market/agent-{mood}', i), (x - px, y - py))
    return img


def club(level):
    img = get('club/scene')
    for part, (x, y, _, _) in PIECES['club/scene']['layout'].items():
        img.alpha_composite(get(f'club/{part}-{level}'), (x, y))
    return img


def draw_scene(i):
    img = get('cup/stage')
    x, y = PIECES['cup/stage']['layout']['bowl']
    px, py = STRIPS['cup/bowl-mix']['pivot']
    img.alpha_composite(get('cup/bowl-mix', i), (x - px, y - py))
    if i < 8:
        img.alpha_composite(get('cup/curtain', i).resize((480, 270), Image.NEAREST))
    return img


def named(prefix):
    return [n for n in list(PIECES) + list(STRIPS) if n.startswith(prefix)]


def trip(i):
    """The bus on the road: every layer moved by its own speed over four seconds."""
    img = get('travel/sky')
    layout = PIECES['travel/sky']['layout']
    for name in ('clouds', 'hills', 'road'):
        layer = get(f'travel/{name}')
        dx = -int(PIECES[f'travel/{name}']['scroll'] * i / 10) % layer.width
        x, y = layout[name]
        for at in (x + dx - layer.width, x + dx):
            img.paste(layer, (at, y), layer)
    img.alpha_composite(get('travel/bus', i), tuple(layout['bus']))
    return img


def later_stages():
    """E05 to E09: one sheet per folder, whole pictures at 1x, the rest at 2x."""
    for folder in ('ceremony', 'travel', 'career', 'slots', 'loading', 'tips', 'credits', 'empty', 'video'):
        names = named(f'{folder}/') + (named('continent/') if folder == 'ceremony' else [])
        big = [n for n in names if n in PIECES and get(n).size == (480, 270)]
        if big:
            grid([get(n) for n in big], 2, 2, f'stage2-{folder}-scenes.png')
        rest = [n for n in names if n not in big]
        if rest:
            sheet(rest, max(960, max(get(n).width for n in rest) + 8), 2, f'stage2-{folder}.png')
    gif('stage2-travel.gif', [trip(i) for i in range(40)], 100)


def main():
    EVIDENCE.mkdir(parents=True, exist_ok=True)
    first, second = ('finishing', 'passing', 'physical', 'setpiece'), ('rest', 'setpiece', 'finishing', 'passing')
    grid([training(3, first), training(6, second)], 2, 3, 'stage2-training.png')
    gif('stage2-training.gif', [training(i, ('finishing', 'passing', 'physical', 'rest')) for i in range(8)], 125)
    sheet([n for n in named('locker/') if n != 'locker/board'], 480, 3, 'stage2-tactics.png')
    grid([get('locker/board')], 1, 3, 'stage2-tactics-board.png')
    grid([office('idle', 1), office('think', 3), office('refuse', 2), office('agree', 3)], 2, 2,
         'stage2-market-office.png')
    gif('stage2-market.gif', [office(m, i) for m in ('idle', 'think', 'refuse', 'agree') for i in range(6)], 125)
    skip = ('market/office', 'market/stands', 'market/binocular-view', 'market/entrance', 'market/gate',
            'market/signing', 'market/medical')
    sheet([n for n in named('market/') if n not in skip], 760, 2, 'stage2-market.png')
    grid([get(n).resize((480, 270), Image.NEAREST) if get(n).size != (480, 270) else get(n) for n in
          ('market/stands', 'market/binocular-view', 'market/entrance', 'market/gate')], 2, 2,
         'stage2-market-scenes.png')
    grid([get('market/signing', i) for i in (1, 3, 5, 7)] + [get('market/medical', i) for i in (0, 1, 2, 3)], 4, 2,
         'stage2-market-signing.png')
    grid([get(f'club/stadium-{n}{s}') for n in range(1, 6) for s in ('', '-night')], 2, 2, 'stage2-stadium.png')
    grid([club(level) for level in (1, 2, 3, 'work')], 2, 4, 'stage2-club.png')
    sheet([n for n in named('club/') if not n.startswith(('club/stadium-', 'club/scene', 'club/stands-',
                                                          'club/pitch-', 'club/training-', 'club/house-',
                                                          'club/door-'))], 600, 3, 'stage2-club-pieces.png')
    grid([draw_scene(i) for i in (0, 3, 5, 9)], 2, 2, 'stage2-cup.png')
    gif('stage2-cup.gif', [draw_scene(i) for i in range(16)], 110)
    sheet([n for n in named('cup/') if n not in ('cup/stage', 'cup/curtain', 'cup/night-sky', 'cup/confetti')], 520, 3,
          'stage2-cup-pieces.png')

    later_stages()


if __name__ == '__main__':
    main()
