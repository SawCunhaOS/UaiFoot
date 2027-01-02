#!/usr/bin/env python3
"""Pictures of the extra art as the game would put it together: .skills-jogo/evidence/extra-*.
Reads only what is in Resources/UI16/extra, the same files and positions the game uses."""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path = [p for p in sys.path if Path(p or '.').resolve() != HERE]
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent.parent))
from extra import manifest  # noqa: E402
from extra.common import OUT  # noqa: E402
from palette import KEYS, rgb  # noqa: E402

ROOT = HERE.parents[2]
EVIDENCE = ROOT / '.skills-jogo/evidence'
META = json.loads((OUT / 'extra16.json').read_text())
PIECES = {p['name']: p for p in META['pieces']}
STRIPS = {s['name']: s for s in META['strips']}

HOME = dict(shirt=('#3a6fe0', '#1f4fc4', '#16338a'), trim=('#ffffff', '#eef4f6', '#b8ccd6'),
            shorts=('#eef4f6', '#c9c5bd', '#85828e'), socks=('#3a6fe0', '#1f4fc4', '#16338a'))
KEEPER = dict(shirt=('#f2c21b', '#d99a10', '#9a6a08'), trim=('#34313f', '#262134', '#17121f'),
              shorts=('#4a4855', '#34313f', '#17121f'), socks=('#f2c21b', '#d99a10', '#9a6a08'))
SKINS = (('#f6c9a0', '#e0a57d', '#ad705a'), ('#dfa272', '#bd7f55', '#8a5540'), ('#b0754c', '#8c5938', '#633b2c'))
HAIRS = (('#4d4658', '#2c2635', '#17131f'), ('#8a5632', '#653b22', '#3f2218'), ('#4d4658', '#2c2635', '#17131f'))


def load(name):
    return Image.open(OUT / f'{name}.png').convert('RGBA')


def recolour(img, kit=HOME, skin=1, hair=0):
    table = dict(kit, skin=SKINS[skin], hair=HAIRS[hair])
    mapping = {rgb(KEYS[k][i]): rgb(table[k][i]) for k in table for i in range(3)}
    img = img.copy()
    px = img.load()
    for y in range(img.height):
        for x in range(img.width):
            if px[x, y] in mapping:
                px[x, y] = mapping[px[x, y]]
    return img


_cache = {}


def get(name, i=0, **look):
    """A piece, or frame i of a strip (held on the last), repainted."""
    key = (name, i, tuple(sorted((k, str(v)) for k, v in look.items())))
    if key not in _cache:
        img = load(name)
        if name in STRIPS:
            w, h = STRIPS[name]['cell']
            i = min(i, STRIPS[name]['count'] - 1)
            img = img.crop((i * w, 0, (i + 1) * w, h))
        _cache[key] = recolour(img, **look)
    return _cache[key]


def put(img, s, x, y):
    x, y = int(x), int(y)
    left, top = max(0, -x), max(0, -y)
    right, bottom = min(s.width, img.width - x), min(s.height, img.height - y)
    if right > left and bottom > top:
        img.alpha_composite(s.crop((left, top, right, bottom)), (x + left, y + top))


def actor(img, name, i, x, y, **look):
    px, py = STRIPS[name]['pivot']
    put(img, get(name, i, **look), x - px, y - py)


def big(img, k):
    return img.resize((img.width * k, img.height * k), Image.NEAREST)


def save(img, name):
    img.save(EVIDENCE / name)


def gif(name, frames, ms=90):
    frames = [f.convert('RGB').quantize(colors=255, dither=Image.Dither.NONE) for f in frames]
    frames[0].save(EVIDENCE / name, save_all=True, append_images=frames[1:], duration=ms, loop=0, disposal=2)


def font(size):
    """The game's own face: it has the Portuguese accents."""
    return ImageFont.truetype(str(ROOT / 'Assets/UaiFoot/Resources/UI/Fonts/IBMPlexSans-SemiBold.ttf'), size)


def label(img, x, y, text, colour=(255, 255, 255, 255), size=12):
    ImageDraw.Draw(img).text((x, y), text, fill=colour, font=font(size))


def column(pictures, gap=6, back=(8, 34, 47, 255)):
    out = Image.new('RGBA', (max(p.width for p in pictures),
                             sum(p.height for p in pictures) + gap * (len(pictures) - 1)), back)
    y = 0
    for p in pictures:
        out.alpha_composite(p, (0, y))
        y += p.height + gap
    return out


# ---------------------------------------------------------------- penalty
LAYOUT = PIECES['penalty/goal']['layout']


def stage(suffix='', keeper=('idle', 0), kicker=('wait', 0), at=None, ball=None, net=None, ref=None, dust=None):
    img = get(f'penalty/goal{suffix}').copy()
    if net:
        where = STRIPS[f'penalty/net-shake-{net[0]}{suffix}']['on'][0]
        put(img, get(f'penalty/net-shake-{net[0]}{suffix}', net[1]), where['x'], where['y'])
    kx, ky = LAYOUT['keeper']
    spot = LAYOUT['spot']
    ball = ball or (spot[0], spot[1] - 6, 1, 0)
    bx, by, size, spin = ball
    flying = (bx, by) != (spot[0], spot[1] - 6)
    keeper_first = not (keeper[0] == 'save-hold')
    if keeper_first:
        actor(img, f'penalty/keeper-{keeper[0]}', keeper[1], kx, ky, kit=KEEPER, skin=2, hair=0)
    if ref is not None:
        actor(img, 'penalty/referee-whistle', ref, *LAYOUT['referee'])
    if not flying:
        put(img, get('penalty/ball-shadow'), bx - 9, by + 5)
    if keeper[0] != 'save-hold':
        b = get(f'penalty/ball-{size}', spin)
        put(img, b, bx - b.width // 2, by - b.height // 2)
    if not keeper_first:
        actor(img, f'penalty/keeper-{keeper[0]}', keeper[1], kx, ky, kit=KEEPER, skin=2, hair=0)
    x, y = at or LAYOUT['kickerWait']
    actor(img, f'penalty/kicker-{kicker[0]}', kicker[1], x, y, skin=1, hair=0)
    if dust is not None:
        actor(img, 'penalty/dust', dust, spot[0] - 4, spot[1] + 4)
    return img


def sequence(dive, target, result, suffix=''):
    """One kick as the screen would play it. result: 'goal' or 'save'."""
    wait, strike_at = LAYOUT['kickerWait'], LAYOUT['kickerStrike']
    spot = (LAYOUT['spot'][0], LAYOUT['spot'][1] - 6)
    frames = [stage(suffix, ('idle', i % 6), ('wait', i % 4), ref=min(5, i)) for i in range(8)]
    for i in range(8):                                   # the run-up
        k = (i + 1) / 8
        at = (wait[0] + (strike_at[0] - wait[0]) * k, wait[1] + (strike_at[1] - wait[1]) * k)
        frames.append(stage(suffix, ('idle', i % 6), ('run-up', i), at=at, ref=5))
    for i in range(2):
        frames.append(stage(suffix, ('idle', i), ('strike', i), at=strike_at))
    frames.append(stage(suffix, ('idle', 2), ('strike', 2), at=strike_at, dust=0))
    end = LAYOUT['targets'][target]
    for i in range(6):                                   # the ball flies while the keeper goes
        k = (i + 1) / 6
        pos = [spot[0] + (end[0] - spot[0]) * k, spot[1] + (end[1] - spot[1]) * k - 18 * k * (1 - k) * 2]
        size = 1 + min(4, int(k * 5))
        if result == 'save' and i >= 3:
            catch = STRIPS[f'penalty/keeper-{dive}']['catch']
            px, py = STRIPS[f'penalty/keeper-{dive}']['pivot']
            full = (LAYOUT['keeper'][0] - px + catch[0], LAYOUT['keeper'][1] - py + catch[1])
            if i >= 3:
                pos = full
                size = 4
        frames.append(stage(suffix, (dive, min(i, 3)), ('follow', min(i // 2, 3)) if i else ('strike', 3),
                            at=strike_at, ball=(pos[0], pos[1], size, i), dust=i + 1 if i < 5 else None))
    side = 'left' if 'left' in target else 'right' if 'right' in target else 'centre'
    react = LAYOUT['kickerReact']
    for i in range(14):
        k = min(1.0, (i + 1) / 3)                        # the kicker steps aside, clear of the keeper
        step = (strike_at[0] + (react[0] - strike_at[0]) * k, strike_at[1] + (react[1] - strike_at[1]) * k)
        tail = (dive, min(3 + i, 5))
        if result == 'goal':
            kicker = ('celebrate-back', i % 6)
            drop = min(i * 5, 152 - end[1])
            ball = (end[0], end[1] + max(0, drop - 5), 4, i % 8)
            frames.append(stage(suffix, tail if i < 7 else ('beaten', i - 7), kicker, at=step, ball=ball,
                                net=(side, i) if i < 6 else None))
        else:
            kicker = ('hands-on-head', min(i // 2, 5))
            if i < 7:
                catch = STRIPS[f'penalty/keeper-{dive}']['catch']
                px, py = STRIPS[f'penalty/keeper-{dive}']['pivot']
                full = (LAYOUT['keeper'][0] - px + catch[0], LAYOUT['keeper'][1] - py + catch[1])
                ball = (full[0] - i * 5, full[1] + i * i * 2, 4, i % 8)
                frames.append(stage(suffix, tail, kicker, at=step, ball=ball))
            else:
                frames.append(stage(suffix, ('celebrate', (i - 7) % 6), kicker, at=step,
                                    ball=(30, 250, 2, 0)))
    return frames


def penalty():
    stills = [
        stage(ref=4),
        stage(kicker=('strike', 2), at=LAYOUT['kickerStrike'], keeper=('idle', 2)),
        stage(keeper=('dive-left-high', 3), kicker=('strike', 3), at=LAYOUT['kickerStrike'], ball=(122, 90, 4, 2)),
        stage('-day', keeper=('dive-right-low', 3), kicker=('follow', 1), at=LAYOUT['kickerStrike'],
              ball=(132, 122, 4, 1), net=('left', 0)),
        stage('-day', keeper=('save-hold', 2), kicker=('hands-on-head', 3), at=LAYOUT['kickerReact']),
    ]
    save(column([big(s, 3) for s in stills]), 'extra-penalty.png')
    frames = sequence('dive-right-low', 'leftLow', 'goal') + sequence('dive-left-high', 'leftHigh', 'save')
    gif('extra-penalty.gif', [big(f, 2) for f in frames], 90)


def contact(names, path, k=3, crop=None, back=(70, 150, 63, 255), **look):
    rows = []
    for name in names:
        s = STRIPS[name]
        cells = [get(name, i, **look) for i in range(s['count'])]
        if crop:
            cells = [c.crop(crop) for c in cells]
        row = Image.new('RGBA', (8 * (cells[0].width + 2), cells[0].height + 12), back)
        for i, c in enumerate(cells):
            row.alpha_composite(c, (i * (c.width + 2), 12))
        label(row, 2, 0, name.split('/')[1], size=10)
        rows.append(big(row, k))
    save(column(rows, 2), path)


def actors():
    keeper = [f'penalty/keeper-{c}' for c, *_ in manifest.KEEPER]
    standing = [n for n in keeper if 'dive' not in n]
    contact(standing, 'extra-keeper.png', 3, (80, 24, 208, 124), kit=KEEPER, skin=2)
    contact([n for n in keeper if 'dive' in n], 'extra-keeper-dives.png', 2, kit=KEEPER, skin=2)
    contact([f'penalty/kicker-{c}' for c, *_ in manifest.KICKER], 'extra-kicker.png', 2, (6, 4, 122, 126))
    contact(['penalty/referee-whistle', 'presentation/handshake', 'farewell/coach-walk', 'paper/boy'],
            'extra-people.png', 2)


def small():
    img = Image.new('RGBA', (330, 130), (27, 54, 68, 255))
    x = 4
    for i in range(1, 6):
        b = get(f'penalty/ball-{i}')
        put(img, b, x, 4)
        x += b.width + 4
    for i, m in enumerate(('scored', 'missed', 'pending')):
        put(img, get(f'penalty/mark-{m}'), 120 + i * 20, 6)
    put(img, get('penalty/ball-shadow'), 190, 12)
    for i in range(6):
        put(img, get('penalty/dust', i), 4 + i * 44, 32)
        put(img, get('presentation/flash', i), 4 + i * 50, 60)
    put(img, get('paper/slice'), 280, 4)
    put(img, get('paper/photo-frame'), 316, 4)
    put(img, get('paper/column-rule'), 316, 30)
    put(img, get('paper/headline-rule'), 296, 40)
    put(img, get('paper/coffee-stain'), 262, 60)
    save(big(img, 4), 'extra-small.png')


# ---------------------------------------------------------------- paper
def newspaper(photo, stain=False):
    page = get('paper/sheet').copy()
    lay = PIECES['paper/sheet']['layout']
    put(page, get(f'paper/photo-{photo}'), *lay['photo'][:2])
    draw = ImageDraw.Draw(page)
    ink, soft = (23, 18, 31, 255), (74, 58, 52, 255)

    def lines(x, y, w, h):
        for j in range(y, y + h - 2, 5):
            draw.rectangle([x, j, x + w - 1 - (17 if (j - y) % 25 == 20 else 0), j + 1], fill=soft)

    x, y, w, h = lay['masthead']
    draw.text((x + w / 2, y + h / 2), 'A VOZ DA ARQUIBANCADA', fill=ink, font=font(16), anchor='mm')
    x, y, w, h = lay['headline']
    draw.text((x + w / 2, y + h / 2), 'É GOL E É FESTA!', fill=ink, font=font(22), anchor='mm')
    for key in ('column1', 'column2', 'below'):
        lines(*lay[key])
    lines(*lay['caption'])
    if stain:
        put(page, get('paper/coffee-stain'), 232, 160)
    return page


def paper():
    back = Image.new('RGBA', (620, 240), (27, 54, 68, 255))
    back.alpha_composite(newspaper('goal'), (6, 6))
    back.alpha_composite(newspaper('farewell', True), (314, 6))
    save(big(back, 3), 'extra-paper.png')
    names = [n for n in PIECES if n.startswith('paper/photo-') and n != 'paper/photo-frame']
    sheet = Image.new('RGBA', (5 * 124 + 4, 3 * 94 + 4), (244, 241, 220, 255))
    for i, n in enumerate(names):
        x, y = 4 + (i % 5) * 124, 4 + (i // 5) * 94
        put(sheet, get(n), x, y)
        label(sheet, x, y + 81, n.split('photo-')[1], (23, 18, 31, 255), 10)
    save(big(sheet, 3), 'extra-photos.png')
    frames = []
    for k in list(range(8)):
        f = Image.new('RGBA', (320, 240), (27, 54, 68, 255))
        put(f, get('paper/spin', k), 40, 20)
        frames.append(big(f, 2))
    final = Image.new('RGBA', (320, 240), (27, 54, 68, 255))
    put(final, newspaper('goal'), 10, 8)
    frames += [big(final, 2)] * 14
    for k in range(6):
        f = final.copy()
        put(f, get('paper/boy', k), 236, 172)
        frames.append(big(f, 2))
    gif('extra-paper.gif', frames, 90)


# ---------------------------------------------------------------- presentation
def presentation_frame(t):
    img = get('presentation/press-room').copy()
    on = PIECES['presentation/table']['on'][0]
    actor(img, 'presentation/handshake', (t // 2) % 6, *PIECES['presentation/press-room']['layout']['handshake'])
    put(img, get('presentation/table'), on['x'], on['y'])
    spot = STRIPS['presentation/photographers']['on'][0]
    put(img, get('presentation/photographers', (t // 3) % 4), spot['x'], spot['y'])
    for x, y, start in ((70, 150, 0), (410, 140, 5), (150, 60, 9)):
        k = (t - start) % 14
        if k < 6:
            put(img, get('presentation/flash', k), x - 32, y - 32)
    return img


def presentation():
    shirt = get('presentation/press-room').copy()
    put(shirt, get('presentation/shirt-up'), 176, 40)
    lay = PIECES['presentation/shirt-up']['layout']
    draw = ImageDraw.Draw(shirt)
    for key, text, size in (('name', 'LARA', 11), ('number', '27', 30)):
        x, y, w, h = lay[key]
        draw.text((176 + x + w / 2, 40 + y + h / 2), text, fill=(255, 255, 255, 255),
                  font=font(size), anchor='mm')
    spot = STRIPS['presentation/photographers']['on'][0]
    put(shirt, get('presentation/photographers', 1), spot['x'], spot['y'])
    save(column([big(presentation_frame(2), 3), big(shirt, 3)]), 'extra-presentation.png')
    gif('extra-presentation.gif', [big(presentation_frame(t), 2) for t in range(24)], 100)


# ---------------------------------------------------------------- farewell
def gate_frame(t, total=40):
    img = get('farewell/gate').copy()
    lay = PIECES['farewell/gate']['layout']
    actor(img, 'farewell/lamp-glow', (t // 3) % 4, *lay['lamp'])
    (x0, y0), (x1, y1) = lay['walkFrom'], lay['walkTo']
    k = t / total
    actor(img, 'farewell/tortoise-walk', (t // 3) % 4, lay['tortoise'][0] + 90 * k, lay['tortoise'][1])
    actor(img, 'farewell/coach-walk', t % 8, x0 + (x1 - x0) * k, y0 + (y1 - y0) * k)
    return img


def farewell():
    office = get('farewell/office').copy()
    actor(office, 'farewell/coach-walk', 0, *PIECES['farewell/office']['layout']['coach'])
    letter = Image.new('RGBA', (480, 240), (79, 44, 30, 255))
    put(letter, get('farewell/letter'), 30, 12)
    put(letter, get('farewell/letter-folded'), 340, 96)
    draw = ImageDraw.Draw(letter)
    x, y, w, h = PIECES['farewell/letter']['layout']['text']
    for i, text in enumerate(('Oi, professor!', 'A Ventania e eu fizemos', 'este desenho pra você.',
                              'Não fica triste não, tá?', 'O próximo time tem sorte.')):
        draw.text((30 + x + 4, 12 + y + 13 + i * 14), text, fill=(27, 54, 68, 255), font=font(12),
                  anchor='ls')
    x, y, w, h = PIECES['farewell/letter']['layout']['signature']
    draw.text((30 + x + w / 2, 12 + y + h / 2), 'Bia', fill=(156, 31, 44, 255), font=font(14), anchor='mm')
    save(column([big(office, 3), big(gate_frame(28), 3), big(letter, 3)]), 'extra-farewell.png')
    gif('extra-farewell.gif', [big(gate_frame(t), 2) for t in range(40)], 110)


# ---------------------------------------------------------------- gallery
def gallery_frame(t):
    img = get('gallery/room').copy()
    lay = PIECES['gallery/room']['layout']
    names = manifest.TROPHIES
    for i, (x, y) in enumerate(lay['shelves'] + lay['cabinet']):
        suffix = '-locked' if i in (4, 8) else ''
        put(img, get(f'gallery/trophy-{names[i]}{suffix}'), x - 24, y - 63)
        if not suffix and (t // 8) % 10 == i:
            actor(img, 'gallery/shine', t % 8, x, y)
    px, py = lay['pedestal']
    put(img, get('gallery/pedestal'), px - 32, py - 6)
    x, y = lay['spotlight']
    put(img, get(f'gallery/trophy-{names[10]}'), x - 24, y - 63)
    actor(img, 'gallery/shine', t % 8, x, y)
    for i, (x, y, w, h) in enumerate(lay['frames'][:3]):
        thumb = newspaper(('goal', 'trophy', 'signing')[i]).resize((w - 10, h - 10), Image.NEAREST)
        put(img, thumb, x + 5, y + 5)
        frame = get('gallery/frame')
        nine(img, frame, PIECES['gallery/frame']['slice'], x, y, w, h)
    for i, (x, y) in enumerate(lay['medals']):
        put(img, get(f'gallery/medal-{manifest.MEDALS[i]}' if i < 13 else 'gallery/medal-locked'), x, y)
    return img


def nine(img, src, slices, x, y, w, h):
    left, top, right, bottom = slices
    sw, sh = src.size
    xs = ((0, left, x, left), (left, sw - right, x + left, w - left - right), (sw - right, sw, x + w - right, right))
    ys = ((0, top, y, top), (top, sh - bottom, y + top, h - top - bottom), (sh - bottom, sh, y + h - bottom, bottom))
    for sx0, sx1, dx, dw in xs:
        for sy0, sy1, dy, dh in ys:
            if dw > 0 and dh > 0 and sx1 > sx0 and sy1 > sy0:
                put(img, src.crop((sx0, sy0, sx1, sy1)).resize((dw, dh), Image.NEAREST), dx, dy)


def gallery():
    still = gallery_frame(4)
    parts = Image.new('RGBA', (480, 70), (27, 54, 68, 255))
    nine(parts, get('gallery/plate'), PIECES['gallery/plate']['slice'], 8, 8, 150, 20)
    nine(parts, get('gallery/ribbon'), PIECES['gallery/ribbon']['slice'], 180, 6, 180, 18)
    label(parts, 40, 11, 'Série C 2027', (23, 18, 31, 255), 12)
    label(parts, 240, 8, 'CAMPEÃO', size=11)
    nine(parts, get('paper/slice'), PIECES['paper/slice']['slice'], 370, 6, 100, 56)
    for i, n in enumerate(('first-win', 'survivor', 'parking', 'champion')):
        put(parts, get(f'gallery/medal-{n}'), 10 + i * 30, 38)
    save(column([big(still, 3), big(parts, 3)]), 'extra-gallery.png')
    cups = Image.new('RGBA', (6 * 52 + 4, 4 * 68 + 4), (74, 72, 85, 255))
    for i, t in enumerate(manifest.TROPHIES):
        put(cups, get(f'gallery/trophy-{t}'), 4 + (i % 6) * 52, 4 + (i // 6) * 136)
        put(cups, get(f'gallery/trophy-{t}-locked'), 4 + (i % 6) * 52, 72 + (i // 6) * 136)
    names = manifest.MEDALS + ['locked']
    medals = Image.new('RGBA', (7 * 52, 3 * 34), (235, 217, 153, 255))
    large = Image.new('RGBA', (7 * 58, 3 * 60), (74, 72, 85, 255))
    for i, m in enumerate(names):
        x, y = (i % 7) * 52, 2 + (i // 7) * 34
        put(medals, get(f'gallery/medal-{m}'), x + 14, y)
        label(medals, x + 2, y + 23, m[:12], (23, 18, 31, 255), 8)
        x, y = (i % 7) * 58, 2 + (i // 7) * 60
        put(large, get(f'gallery/medal-{m}-big'), x + 5, y)
        label(large, x + 2, y + 49, m[:13], (255, 255, 255, 255), 8)
    save(column([big(medals, 4), big(large, 3)]), 'extra-medals.png')
    save(big(cups, 4), 'extra-trophies.png')
    gif('extra-gallery.gif', [big(gallery_frame(t), 2) for t in range(32)], 100)


# ---------------------------------------------------------------- variants
def numbered(name, i, number, **look):
    """A kicker frame with the shirt number laid on its anchor, as the game does."""
    img = get(name, i, **look).copy()
    x, y = STRIPS[name]['number'][i]
    digits = str(number)
    step = STRIPS['penalty/digits']['advance']
    left = x - (step * (len(digits) - 1) + 10) // 2
    for k, d in enumerate(digits):
        put(img, get('penalty/digits', int(d), **look), left + k * step, y - 7)
    return img


def coaches():
    out = Image.new('RGBA', (8 * 180, 144 + 112 + 82 + 82), (8, 34, 47, 255))
    for n in range(1, 9):
        x = (n - 1) * 180
        put(out, get(f'presentation/handshake-coach-{n}', 2), x, 0)
        put(out, get(f'farewell/coach-walk-coach-{n}', 2), x + 20, 144)
        put(out, get(f'presentation/shirt-up-coach-{n}').crop((30, 14, 98, 60)), x + 100, 180)
        put(out, get(f'paper/photo-farewell-coach-{n}'), x + 30, 258)
        put(out, get(f'paper/photo-signing-coach-{n}'), x + 30, 340)
        label(out, x + 4, 144, f'coach-{n}')
    half = column([out.crop((0, 0, 720, out.height)), out.crop((720, 0, 1440, out.height))])
    save(big(half, 2), 'extra-coaches.png')


def players():
    rows = []
    picks = (('wait', 0), ('run-up', 2), ('strike', 2), ('follow', 1), ('celebrate-back', 2), ('hands-on-head', 3))
    for shape, number in zip(('', '-h2', '-h3', '-h4'), (9, 10, 27, 88)):
        row = Image.new('RGBA', (len(picks) * 112, 112), (70, 150, 63, 255))
        for k, (clip, i) in enumerate(picks):
            put(row, numbered(f'penalty/kicker-{clip}{shape}', i, number), k * 112 - 8, -10)
        rows.append(row)
    for shape in ('', '-h2', '-h3', '-h4'):
        row = Image.new('RGBA', (len(picks) * 112, 92), (70, 150, 63, 255))
        for k, (clip, i) in enumerate((('idle', 0), ('dive-left-high', 2), ('dive-right-low', 3), ('save-hold', 2),
                                       ('beaten', 2), ('celebrate', 2))):
            frame = get(f'penalty/keeper-{clip}{shape}', i, kit=KEEPER, skin=2)
            put(row, frame, k * 112 - 88, -30)
        rows.append(row)
    save(big(column(rows, 2), 2), 'extra-players.png')


def nets():
    rows = []
    for side in ('left', 'centre', 'right'):
        cells = []
        for height in ('-high', '', '-low'):
            name = f'penalty/net-shake-{side}{height}-day'
            img = get('penalty/goal-day').copy()
            where = STRIPS[name]['on'][0]
            put(img, get(name, 0), where['x'], where['y'])
            cells.append(img.crop((80, 52, 400, 172)))
        row = Image.new('RGBA', (3 * 324, 120), (8, 34, 47, 255))
        for k, c in enumerate(cells):
            row.alpha_composite(c, (k * 324, 0))
        rows.append(row)
    save(big(column(rows), 2), 'extra-nets.png')
    spin = [get('paper/spin', i) for i in range(STRIPS['paper/spin']['count'])] + [get('paper/sheet')]
    out = Image.new('RGBA', (4 * 304, 2 * 229), (27, 54, 68, 255))
    for i, f in enumerate(spin):
        put(out, f, (i % 4) * 304, (i // 4) * 229)
    save(big(out, 1), 'extra-spin.png')


def main():
    EVIDENCE.mkdir(parents=True, exist_ok=True)
    for part in (penalty, actors, small, paper, presentation, farewell, gallery, coaches, players, nets):
        if len(sys.argv) < 2 or part.__name__ in sys.argv[1:]:
            part()
            print(part.__name__, 'ok', flush=True)


if __name__ == '__main__':
    main()
