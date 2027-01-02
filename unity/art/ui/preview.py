#!/usr/bin/env python3
"""Renders the evidence: every piece at 4x, a mock home screen and the rooms at 1920x1080, GIFs of the
strips and of the new player clips. Writes to .skills-jogo/evidence/ui16-*."""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent))
import pal  # noqa: E402
import preview as match  # noqa: E402  (art/preview.py: sheet reader and the recolour rule)
from pal import KEYS, rgb  # noqa: E402

if not hasattr(match, 'recolor'):
    raise SystemExit('art/preview.py not found')

ROOT = HERE.parents[1]
UI = ROOT / 'Assets/UaiFoot/Resources/UI16'
SPRITES = ROOT / 'Assets/UaiFoot/Resources/Sprites'
FONTS = ROOT / 'Assets/UaiFoot/Resources/UI/Fonts'
OUT = ROOT / '.skills-jogo/evidence'

META = json.loads((UI / 'ui16.json').read_text())
PIECES = {p['name']: p for p in META['pieces']}
PEOPLE = json.loads((SPRITES / 'people.json').read_text())

BLUE = {'camisa': '#1d4ed8', 'calcao': '#ffffff', 'meiao': '#1d4ed8'}
GREEN = {'camisa': '#0b7a3e', 'calcao': '#ffffff', 'meiao': '#0b7a3e'}
RED = {'camisa': '#c8102e', 'calcao': '#17171a', 'meiao': '#c8102e'}


def load(name):
    return Image.open(UI / f'{name}.png').convert('RGBA')


def tinted(img, colour):
    c = rgb(colour)
    bands = img.split()
    return Image.merge('RGBA', [bands[i].point(lambda v, k=c[i]: v * k // 255) for i in range(3)] + [bands[3]])


def recolor(img, kit, skin=0, hair=0):
    """The game's rule with the ramps of people.json."""
    match.SKINS, match.HAIRS = PEOPLE['skins'], PEOPLE['hairs']
    return match.recolor(img, kit, skin, hair)


def nine(name, w, h):
    src = load(name)
    left, top, right, bottom = PIECES[name]['slice']
    out = Image.new('RGBA', (w, h))
    xs = [(0, left, 0, left), (left, src.width - right, left, w - right),
          (src.width - right, src.width, w - right, w)]
    ys = [(0, top, 0, top), (top, src.height - bottom, top, h - bottom),
          (src.height - bottom, src.height, h - bottom, h)]
    for sx0, sx1, dx0, dx1 in xs:
        for sy0, sy1, dy0, dy1 in ys:
            if dx1 > dx0 and dy1 > dy0 and sx1 > sx0 and sy1 > sy0:
                out.paste(src.crop((sx0, sy0, sx1, sy1)).resize((dx1 - dx0, dy1 - dy0), Image.NEAREST), (dx0, dy0))
    return out


def font(name, size):
    return ImageFont.truetype(str(FONTS / name), size)


def jersey(size, big=False):
    return font('Jersey10-Regular.ttf' if big else 'Jersey15-Regular.ttf', size)


def plex(size, bold=False):
    return font('IBMPlexSans-SemiBold.ttf' if bold else 'IBMPlexSans-Regular.ttf', size)


class Screen:
    """Pieces are laid on a 480x270 art pixel canvas; the words go on after the 4x enlargement."""

    def __init__(self, fill=pal.OLIVE):
        self.img = Image.new('RGBA', (480, 270), rgb(fill))
        self.words = []
        self.small = []

    def half(self, img, x, y):
        """A piece shown at 2 screen pixels per art pixel (icons and small crests), placed in art pixels."""
        self.small.append((img.resize((img.width * 2, img.height * 2), Image.NEAREST), (int(x * 4), int(y * 4))))

    def put(self, img, x, y):
        layer = Image.new('RGBA', self.img.size)
        layer.paste(img, (x, y))
        self.img.alpha_composite(layer)

    def box(self, name, x, y, w, h, tint=None):
        img = nine(name, w, h)
        self.put(tinted(img, tint) if tint else img, x, y)

    def icon(self, name, x, y, colour):
        self.half(tinted(load(f'icons/{name}'), colour), x, y)

    def text(self, x, y, s, f, colour=pal.INK, anchor='la'):
        self.words.append((x * 4, y * 4, s, f, colour, anchor))

    def render(self):
        out = self.img.resize((1920, 1080), Image.NEAREST)
        for img, pos in self.small:
            out.alpha_composite(img, pos)
        d = ImageDraw.Draw(out)
        for x, y, s, f, colour, anchor in self.words:
            d.fontmode = '1' if 'Jersey' in f.path else 'L'
            d.text((x, y), s, font=f, fill=rgb(colour), anchor=anchor)
        return out.convert('RGB')


class Squad:
    def __init__(self):
        self.sheet = match.Sheet()

    def actor(self, screen, x, y, clip, direction='down', frame=0, kit=BLUE, skin=0, hair=1, scale=1, left=False):
        """x, y: where the feet stand."""
        img = recolor(self.sheet.frame(clip, direction, frame, left), kit, skin, hair)
        shadow = Image.open(SPRITES / 'shadow.png').convert('RGBA')
        screen.put(shadow.resize((16 * scale, 6 * scale), Image.NEAREST), x - 8 * scale, y - 3 * scale)
        screen.put(img.resize((32 * scale, 32 * scale), Image.NEAREST), x - 16 * scale, y - 28 * scale)


def crest(screen, x, y, colour, letters='', small=False):
    place = screen.half if small else screen.put
    for layer in (load('crest-border'), tinted(load('crest-field'), colour), load('crest-shine')):
        place(layer, x, y)
    if letters:
        k = 2 if small else 4
        screen.text(x + 12 * k / 4, y + 13 * k / 4, letters, jersey(28 if small else 40, True), pal.WHITE, 'mm')


def button(screen, x, y, w, h, kind, label, colour=pal.INK):
    screen.box(kind, x, y, w, h)
    screen.text(x + w / 2, y + h / 2 - 0.5, label, jersey(28), colour, 'mm')


def heading(screen, x, y, w, h, title, note=''):
    screen.box('panel', x, y, w, h)
    screen.box('panel-title', x, y, w, 15)
    screen.text(x + 5, y + 7, title, jersey(36), pal.IVORY, 'lm')
    if note:
        screen.text(x + w - 5, y + 7.5, note, plex(20, True), pal.IVORY, 'rm')


def home():
    s = Screen()
    squad = Squad()
    for x in range(0, 480, 64):
        s.put(Image.new('RGBA', (32, 270), rgb(pal.OLIVE_BAND)), x + 32, 0)
    # menu
    s.put(Image.new('RGBA', (68, 270), rgb(pal.SLATE)), 0, 0)
    s.put(Image.new('RGBA', (1, 270), rgb(pal.INK)), 68, 0)
    s.put(load('ball-roll').crop((0, 0, 16, 16)), 4, 4)
    s.text(24, 5, 'UaiFoot', jersey(48, True), pal.IVORY)
    s.text(24, 16, 'Temporada 2027', plex(20), pal.IVORY)
    for x in range(0, 68, 16):
        s.put(tinted(load('dither-h'), pal.OLIVE), x, 24)
    items = [('home', 'Início'), ('inbox', 'Caixa de entrada'), ('calendar', 'Calendário'), ('squad', 'Elenco'),
             ('tactics', 'Tática'), ('training', 'Treinos e base'), ('transfers', 'Contratações'),
             ('money', 'Finanças'), ('club', 'Meu clube'), ('trophy', 'Competições'), ('clubs', 'Clubes'),
             ('career', 'Carreira'), ('settings', 'Configurações')]
    for i, (icon, label) in enumerate(items):
        y = 31 + i * 16
        if i == 0:
            s.box('btn-primary', 2, y - 1, 64, 16)
        s.icon(icon, 5, y + 3, pal.WHITE if i == 0 else pal.IVORY)
        s.text(16, y + 6.5, label, plex(20, i == 0), pal.WHITE if i == 0 else pal.IVORY, 'lm')
    s.box('badge', 58, 47, 9, 11)
    s.text(62.5, 52, '3', plex(20, True), pal.INK, 'mm')
    for x, icon, label in ((3, 'save', 'Salvar'), (36, 'exit', 'Sair')):
        s.box('btn-light', x, 248, 29, 18)
        s.icon(icon, x + 2, 253, pal.INK)
        s.text(x + 19, 256, label, plex(20, True), pal.INK, 'mm')
    # top bar
    s.put(Image.new('RGBA', (411, 22), rgb(pal.SLATE)), 69, 0)
    s.put(Image.new('RGBA', (411, 1), rgb(pal.INK)), 69, 22)
    crest(s, 78, 4, '#1d4ed8', 'ÁM', small=True)
    s.box('panel-club', 101, 4, 86, 15, '#1d4ed8')
    s.text(144, 11, 'Águia Marabaense', jersey(36), pal.WHITE, 'mm')
    s.text(193, 4, 'Qui, 08/07/2027', plex(20, True), pal.IVORY)
    s.text(193, 12, 'Téc. Lara Tarora', plex(20), pal.IVORY)
    s.box('panel-dark', 300, 3, 52, 17)
    s.text(326, 11.5, 'Saldo  R$ 727 mil', jersey(28), pal.IVORY, 'mm')
    button(s, 356, 3, 28, 17, 'btn-light', '+1 dia')
    button(s, 391, 3, 66, 17, 'btn-primary', 'Avançar até o jogo', pal.WHITE)
    s.box('focus-ring', 388, 0, 72, 23)
    button(s, 462, 3, 15, 17, 'btn-light', '?')

    # hero: sky, hills, floodlights, stand, grass, the squad
    s.box('panel', 73, 27, 403, 112)
    scene = Image.new('RGBA', (399, 108))
    sky = load('sky')
    scene.paste(sky.crop((0, 38, 399, 108)), (0, 0))
    for name, x, y in (('cloud-1', 150, 7), ('cloud-2', 236, 4), ('cloud-1', 330, 18)):
        scene.alpha_composite(load(name), (x, y))
    for x in (132, 366):
        scene.alpha_composite(load('lights'), (x, 4))
    stands = Image.open(SPRITES / 'stands.png').convert('RGBA').crop((0, 0, 399, 56))
    stands = recolor(stands, BLUE)
    scene.alpha_composite(stands.crop((0, 12, 399, 56)), (0, 40))
    scene.alpha_composite(load('grass-band').crop((0, 0, 399, 32)), (0, 76))
    s.put(scene, 75, 29)
    actors = [('jump', 3, 0, 2, 'Fiz gol ontem!', 'Ver ficha', '23 Velmores', 0),
              ('talk', 1, 2, 3, 'Quero renovar.', '1 Ver proposta', '15 Bara', 1),
              ('breathe', 0, 3, 0, 'O Rio Alvo me quer…', '2 Responder', '20 Nexi', 0),
              ('juggle', 2, 1, 1, 'Estou pendurado.', '2 amarelos', '6 Mara', 1),
              ('clap', 2, 4, 4, '', '', '1 Velra', 0),
              ('sit', 1, 5, 5, 'Volto dia 20/07.', 'Lesionado', '25 Ruvan', 0)]
    for i, (clip, frame, skin, hair, say, act, who, low) in enumerate(actors):
        x = 248 + i * 40
        kit = {'camisa': '#f2a21b', 'calcao': '#2a2438', 'meiao': '#f2a21b'} if i == 4 else BLUE
        squad.actor(s, x, 124, clip, 'down', frame, kit, skin, hair, scale=2 if False else 1)
        if say:
            by = 40 + low * 24
            s.box('bubble', x - 22, by, 45, 21)
            s.put(load('bubble-tail'), x - 3, by + 19)
            s.text(x + 0.5, by + 6, say, plex(18, True), pal.INK, 'mm')
            s.text(x + 0.5, by + 13.5, act, plex(18, True), pal.SIENNA_TEXT, 'mm')
        s.box('panel-dark', x - 19, 127, 38, 10)
        s.text(x, 131.5, who, plex(18, True), pal.IVORY, 'mm')
    s.put(load('medbag'), 416, 107)
    # next match over the hero
    heading(s, 78, 31, 140, 104, 'Próximo jogo', 'Dom, 11/07 · 16h')
    crest(s, 95, 50, '#1d4ed8', 'ÁM')
    crest(s, 177, 50, '#0b7a3e', 'ALT')
    s.icon('cross', 140, 57, pal.INK)
    s.text(107, 83, 'Águia Marabaense', jersey(30), pal.INK, 'mm')
    s.text(189, 83, 'Altíssimos', jersey(30), pal.INK, 'mm')
    s.text(107, 91, 'Em casa · você', plex(20, True), pal.INK, 'mm')
    s.text(189, 91, 'Visitante', plex(20, True), pal.INK, 'mm')
    s.icon('check', 97, 98, pal.SUCCESS)
    s.text(108, 102, '14ª rodada · Escalação válida', plex(20), pal.SUCCESS, 'lm')
    button(s, 82, 111, 65, 20, 'btn-secondary', 'Ajustar tática', pal.IVORY)
    button(s, 149, 111, 65, 20, 'btn-light', 'Ver adversário')

    # decisions
    heading(s, 73, 143, 137, 124, 'Decisões pendentes')
    s.box('badge', 194, 145, 12, 11)
    s.text(200, 150.5, '3', jersey(28), pal.INK, 'mm')
    rows = [('inbox', 'Bara Radal quer renovar', 'R$ 9 mil/mês · até 15/07', 'Renovar', 'Negociar'),
            ('transfers', 'Rio Alvo quer Nexi', 'R$ 180 mil · até 09/07', 'Responder', 'Recusar'),
            ('money', '3 patrocínios', 'Melhor: R$ 40 mil/mês', 'Aceitar', 'Comparar')]
    for i, (icon, title, note, a, b) in enumerate(rows):
        y = 160 + i * 35
        s.box('btn-light', 77, y, 16, 17)
        s.icon(icon, 81, y + 4, pal.INK)
        s.text(97, y - 0.5, title, plex(22, True))
        s.text(97, y + 7, note, plex(20), pal.SUPPORT)
        button(s, 97, y + 15, 42, 16, 'btn-primary' if i == 0 else 'btn-light', a, pal.WHITE if i == 0 else pal.INK)
        button(s, 143, y + 15, 42, 16, 'btn-light', b)
    # table
    heading(s, 214, 143, 150, 124, 'Série C', 'após 13 rodadas')
    table = [('CRBola', 27), ('CSAzulão', 25), ('ASA Branca', 24), ('Águia Marabaense', 22), ('Altíssimos', 18),
             ('Rio Alvo', 17), ('Santa Cruzinha', 15), ('Humaitense', 13), ('Coruripano', 11), ('Galvezino', 9)]
    for i, (club, pts) in enumerate(table):
        y = 160 + i * 10
        mine = i == 3
        if mine:
            s.box('panel-club', 216, y - 1, 146, 11, '#1d4ed8')
        elif i % 2 == 0:
            s.put(Image.new('RGBA', (146, 10), rgb(pal.ZEBRA)), 216, y - 1)
        colour = pal.WHITE if mine else pal.INK
        s.text(224, y + 4, str(i + 1), plex(20), colour, 'rm')
        s.text(229, y + 4, club, plex(20, mine), colour, 'lm')
        s.text(358, y + 4, str(pts), plex(20, True), colour, 'rm')
    # results and trust
    heading(s, 368, 143, 108, 60, 'Ontem', '07/07')
    for i, (a, score, b) in enumerate((('Santa Cruzinha', '1×2', 'Águia'), ('Altíssimos', '3×0', 'Galvezino'),
                                       ('CRBola', '1×1', 'ASA Branca'), ('Rio Alvo', '1×0', 'Humaitense'))):
        y = 160 + i * 10
        s.box('panel-dark', 411, y - 1, 21, 10)
        s.text(421.5, y + 3.8, score, jersey(28), pal.IVORY, 'mm')
        s.text(408, y + 3.8, a, plex(18), pal.INK, 'rm')
        s.text(435, y + 3.8, b, plex(18), pal.INK, 'lm')
    heading(s, 368, 207, 108, 60, 'Confiança')
    for i, (who, n, on) in enumerate((('Diretoria', 68, 'cell-good'), ('Torcida', 54, 'cell-warn'))):
        y = 225 + i * 19
        s.text(373, y, who, plex(20, True))
        s.text(471, y - 2, str(n), jersey(40, True), pal.INK, 'ra')
        for k in range(10):
            s.box(on if k < round(n / 10) else 'cell-off', 373 + k * 10, y + 8, 9, 7)
    return s.render()


def kit_recolour(img, kit):
    return recolor(img, kit)


def room(name, kit, actors, title=None):
    s = Screen(pal.DEEP)
    s.put(kit_recolour(load(name), kit), 0, 0 if name == 'tunnel' else 75)
    if name != 'tunnel':
        s.put(Image.new('RGBA', (480, 1), rgb(pal.INK)), 0, 74)
    squad = Squad()
    for a in actors:
        squad.actor(s, *a[:2], *a[2:5], kit, *a[5:])
    if title:
        title(s)
    return s.render()


def rooms():
    walk = [(166, 262, 'walk', 'side', 0, 0, 1, 2), (214, 250, 'walk', 'side', 2, 2, 3, 2),
            (268, 256, 'walk', 'side', 4, 3, 0, 2), (316, 266, 'walk', 'side', 1, 1, 6, 2, True)]
    tunnel = room('tunnel', BLUE, [(190, 248, 'breathe', 'down', 0, 0, 1, 2), (240, 240, 'clap', 'down', 2, 3, 0, 2),
                                   (290, 248, 'jump', 'down', 0, 1, 3, 2)],
                  lambda s: s.text(240, 53, 'Águia x Altíssimos', jersey(40), pal.INK, 'mm'))
    del walk

    def words(s):
        s.text(240, 30, 'Vestiário', jersey(72, True), pal.IVORY, 'mm')

    lockers = room('lockers', GREEN, [(74, 187, 'sit', 'down', 0, 0, 1, 2), (170, 190, 'talk', 'down', 2, 2, 4, 2),
                                      (266, 188, 'juggle', 'down', 2, 3, 0, 2), (410, 190, 'breathe', 'down', 2, 4, 3, 2)],
                   words)

    def office_words(s):
        s.put(load('logo'), 140, 10)
        s.put(load('sign'), 20, 20)

    office = room('office', RED, [(150, 190, 'talk', 'down', 1, 1, 6, 2), (330, 190, 'breathe', 'down', 0, 0, 5, 2)],
                  office_words)
    return {'tunnel': tunnel, 'lockers': lockers, 'office': office}


def board():
    """Every piece at 4x with its name; the keyed ones also show the raw keys nowhere: they are recoloured."""
    small = [p['name'] for p in META['pieces'] if p['w'] <= 48 and p['h'] <= 32]
    big = [p['name'] for p in META['pieces'] if p['name'] not in small]
    cols, cw, ch = 12, 200, 160
    rows = (len(small) + cols - 1) // cols
    big_h = sum(PIECES[n]['h'] * 4 + 40 for n in big if PIECES[n]['w'] == 480)
    out = Image.new('RGBA', (cols * cw, rows * ch + 360 + big_h), (74, 98, 110, 255))
    d = ImageDraw.Draw(out)
    f = plex(16)
    for i, name in enumerate(small):
        x, y = i % cols * cw, i // cols * ch
        img = load(name)
        img = img.resize((img.width * 4, img.height * 4), Image.NEAREST)
        out.alpha_composite(img, (x + (cw - img.width) // 2, y + 8))
        d.text((x + cw // 2, y + ch - 14), name, font=f, fill=(255, 255, 255), anchor='mm')
    y = rows * ch
    x = 10
    for name in (n for n in big if PIECES[n]['w'] < 480):
        img = load(name).resize((PIECES[name]['w'] * 4, PIECES[name]['h'] * 4), Image.NEAREST)
        out.alpha_composite(img, (x, y))
        d.text((x, y + img.height + 14), name, font=f, fill=(255, 255, 255), anchor='lm')
        x += img.width + 30
    y += 360
    for name in (n for n in big if PIECES[n]['w'] == 480):
        img = kit_recolour(load(name), BLUE)
        img = img.resize((img.width * 4, img.height * 4), Image.NEAREST)
        out.alpha_composite(img, (0, y))
        d.text((8, y + img.height + 18), name, font=f, fill=(255, 255, 255), anchor='lm')
        y += img.height + 40
    return out.convert('RGB')


def stretched():
    """The frames at 3, 4 and 6 screen pixels per art pixel."""
    names = ['panel', 'panel-title', 'panel-dark', 'field-focus', 'row-selected', 'bubble', 'btn-primary',
             'btn-light', 'focus-ring', 'score-tile', 'scroll-thumb', 'cell-warn']
    out = Image.new('RGBA', (1500, len(names) * 140), rgb(pal.OLIVE))
    d = ImageDraw.Draw(out)
    for row, name in enumerate(names):
        x = 160
        d.text((10, row * 140 + 60), name, font=plex(16), fill=(255, 255, 255))
        for scale, w, h in ((3, 90, 40), (4, 70, 30), (6, 50, 20)):
            img = nine(name, w, h)
            out.alpha_composite(img.resize((w * scale, h * scale), Image.NEAREST), (x, row * 140 + 10))
            x += w * scale + 40
    return out.convert('RGB')


def strips_gif(path):
    frames = []
    names = [s['name'] for s in META['strips']]
    for t in range(48):
        img = Image.new('RGBA', (240, 150), rgb(pal.OLIVE_BAND))
        x, y = 4, 4
        for s in META['strips']:
            if s['name'] == 'logo-shine':
                continue
            w, h = s['cell']
            i = int(t / 12 * min(s['fps'], 12)) % s['count']
            if not s['loop']:       # hold the last frame a while, then replay
                i = min(s['count'] - 1, int(t / 12 * min(s['fps'], 12)) % (s['count'] + 6))
            cell = load(s['name']).crop((i * w, 0, (i + 1) * w, h))
            if s['name'] == 'confetti':
                for k, c in enumerate((pal.WARN, '#1d4ed8', pal.SIENNA_LIGHT)):
                    img.alpha_composite(tinted(cell, c), (x + k * 6, y + 4 + (t + k * 3) % 12))
            else:
                img.alpha_composite(cell, (x, y))
            x += max(w, 20) + 8
            if x > 200:
                x, y = 4, y + 32
        w = 200
        i = (t // 2) % 14
        shine = load('logo-shine').crop((min(i, 7) * w, 0, min(i, 7) * w + w, 56)) if i < 8 else load('logo')
        img.alpha_composite(shine, (20, 88))
        frames.append(img.resize((960, 600), Image.NEAREST).convert('RGB'))
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=83, loop=0)
    return names


def clips_gif(path):
    sheet = match.Sheet()
    meta = json.loads((SPRITES / 'player.json').read_text())
    new = [c for c in meta['clips'] if c['row'] >= 16]
    kits = [(BLUE, 0, 1), (RED, 3, 4), (GREEN, 4, 7)]
    frames = []
    for t in range(72):
        img = Image.new('RGBA', (len(new) * 36 + 4, len(kits) * 38 + 4), rgb('#46963f'))
        for row, (kit, skin, hair) in enumerate(kits):
            for j, c in enumerate(new):
                i = int(t / 24 * c['fps']) % c['count']
                f = recolor(sheet.frame(c['name'], c['dir'], i), kit, skin, hair)
                img.alpha_composite(Image.open(SPRITES / 'shadow.png').convert('RGBA'), (4 + j * 36 + 8, 2 + row * 38 + 25))
                img.alpha_composite(f, (4 + j * 36, 2 + row * 38))
        frames.append(img.resize((img.width * 4, img.height * 4), Image.NEAREST).convert('RGB'))
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=42, loop=0)


def people_sheet():
    sheet = match.Sheet()
    out = Image.new('RGBA', (8 * 30, 6 * 30), rgb('#46963f'))
    for skin in range(len(PEOPLE['skins'])):
        for hair in range(len(PEOPLE['hairs'])):
            out.alpha_composite(recolor(sheet.frame('idle', 'down', 0), BLUE, skin, hair).crop((2, 0, 30, 30)),
                                (hair * 30, skin * 30))
    return out.resize((out.width * 4, out.height * 4), Image.NEAREST)


if __name__ == '__main__':
    OUT.mkdir(parents=True, exist_ok=True)
    board().save(OUT / 'ui16-board.png')
    stretched().save(OUT / 'ui16-stretch.png')
    home().save(OUT / 'ui16-home.png')
    for name, img in rooms().items():
        img.save(OUT / f'ui16-{name}.png')
    strips_gif(OUT / 'ui16-strips.gif')
    clips_gif(OUT / 'ui16-clips.gif')
    people_sheet().save(OUT / 'ui16-people.png')
    print(f'previews written to {OUT}')
