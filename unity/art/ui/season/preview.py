#!/usr/bin/env python3
"""Evidence of the first season art: portrait sheets, faces, coach clips, mascots, the scenes with their
animated details, the recolour, the days, a mock inbox and the coach choice. Writes
.skills-jogo/evidence/season-*."""
import importlib.util
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
# this file is also called preview.py: the folder leaves the path so that "preview" stays art/preview.py
sys.path = [p for p in sys.path if Path(p or '.').resolve() != HERE]
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent.parent))
_spec = importlib.util.spec_from_file_location('ui_preview', HERE.parent / 'preview.py')
ui = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ui)

from season.common import OUT, ROOT  # noqa: E402
from season.people48 import CAST, COACHES  # noqa: E402
from pal import rgb  # noqa: E402

pal = ui.pal
META = json.loads((OUT / 'season16.json').read_text())
PIECES = {p['name']: p for p in META['pieces']}
STRIPS = {s['name']: s for s in META['strips']}
EVIDENCE = ROOT / '.skills-jogo/evidence'
GOLD = {'camisa': '#f2a21b', 'calcao': '#2a2438', 'meiao': '#f2a21b'}
KITS = (ui.BLUE, ui.RED, ui.GREEN, GOLD)
COACH = {c['id']: c for c in COACHES}


def load(name):
    return Image.open(OUT / f'{name}.png').convert('RGBA')


def frame(name, i):
    s = STRIPS[name]
    w, h = s['cell']
    i %= s['count']
    return load(name).crop((i * w, 0, (i + 1) * w, h))


def playing(name, t, rate=12):
    """The frame of a strip at tick t of a preview that runs at `rate` frames a second."""
    s = STRIPS[name]
    i = int(t * s['fps'] / rate)
    return frame(name, i if s['loop'] else min(i, s['count'] - 1))


def recol(img, kit=ui.BLUE, skin=0, hair=0):
    return ui.recolor(img, kit, skin, hair)


def big(img, k):
    return img.resize((img.width * k, img.height * k), Image.NEAREST)


def label(img, x, y, text, colour=(255, 255, 255), size=16, anchor='mm'):
    ImageDraw.Draw(img).text((x, y), text, font=ui.plex(size), fill=colour, anchor=anchor)


def gif(path, frames, ms=83):
    frames = [f.convert('RGB') for f in frames]
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=ms, loop=0)


def portraits(people, path, back, kit=ui.BLUE):
    """Two people a row, each with neutral, happy, angry, worried and the open mouth of the talk."""
    rows = (len(people) + 1) // 2
    sheet = Image.new('RGBA', (2 * 5 * 50 + 12, rows * 58 + 4), rgb(back))
    for i, p in enumerate(people):
        x, y = i % 2 * (5 * 50 + 8) + 4, i // 2 * 58 + 4
        for k, expr in enumerate(('neutral', 'happy', 'angry', 'worried')):
            sheet.alpha_composite(recol(load(f'portrait/{p}-{expr}'), kit), (x + k * 50, y))
        sheet.alpha_composite(recol(frame(f'portrait/{p}-talk', 1), kit), (x + 200, y))
    out = big(sheet, 4)
    for i, p in enumerate(people):
        label(out, (i % 2 * (5 * 50 + 8) + 129) * 4, (i // 2 * 58 + 56) * 4, p, size=20)
    out.convert('RGB').save(path)


def faces():
    sheet = Image.new('RGBA', (5 * 20 + 40, 2 * 20 + 4), rgb(pal.IVORY))
    for j, who in enumerate(('board', 'crowd')):
        for m in range(1, 6):
            sheet.alpha_composite(recol(load(f'face/{who}-{m}'), ui.BLUE), (40 + (m - 1) * 20, 4 + j * 20))
    out = big(sheet, 8)
    for j, who in enumerate(('board', 'crowd')):
        label(out, 160, (12 + j * 20) * 8, who, (20, 20, 30), 28)
    out.convert('RGB').save(EVIDENCE / 'season-faces.png')
    out.convert('L').save(EVIDENCE / 'season-faces-grey.png')


def coach_actor(img, who, clip, t, x, y, k=2, kit=ui.BLUE, flip=False):
    """x, y: where the feet stand."""
    c = COACH[who]
    f = recol(playing(f'coach/{who}-{clip}', t), kit, c['skin'], c['hair'])
    if flip:
        f = f.transpose(Image.FLIP_LEFT_RIGHT)
    shadow = Image.open(ui.SPRITES / 'shadow.png').convert('RGBA')
    img.alpha_composite(big(shadow, k), (x - 8 * k, y - 3 * k))
    img.alpha_composite(big(f, k), (x - 16 * k, y - 28 * k))


def coaches():
    clips = ('idle', 'point', 'clap', 'arms-up', 'head-in-hands')

    def page(t):
        img = Image.new('RGBA', (len(clips) * 44 + 56, len(COACHES) * 34 + 14), rgb('#46963f'))
        for j, c in enumerate(COACHES):
            img.alpha_composite(recol(load(f'portrait/{c["id"]}-neutral')).crop((8, 4, 40, 36)), (2, 14 + j * 34))
            for i, clip in enumerate(clips):
                coach_actor(img, c['id'], clip, t, 72 + i * 44, 14 + j * 34 + 28, 1)
        out = big(img, 5)
        for i, clip in enumerate(clips):
            label(out, (72 + i * 44) * 5, 34, clip, size=24)
        return out

    def still():
        """Every frame of every clip, for one coach of each build."""
        width = sum(STRIPS[f'coach/coach-1-{k}']['count'] for k in clips)
        img = Image.new('RGBA', (width * 30 + 16, 3 * 36), rgb('#46963f'))
        for j, c in enumerate((COACHES[0], COACHES[2], COACHES[5])):
            x = 2
            for clip in clips:
                for i in range(STRIPS[f'coach/{c["id"]}-{clip}']['count']):
                    img.alpha_composite(recol(frame(f'coach/{c["id"]}-{clip}', i), ui.BLUE, c['skin'], c['hair']),
                                        (x, 2 + j * 36))
                    x += 30
                x += 3
        return big(img, 5)

    still().convert('RGB').save(EVIDENCE / 'season-coach-frames.png')
    page(0).convert('RGB').save(EVIDENCE / 'season-coach.png')
    gif(EVIDENCE / 'season-coach.gif', [page(t) for t in range(36)])


def mascots():
    names = [n for n in STRIPS if n.startswith('mascot/')]
    width = max(STRIPS[n]['count'] * (STRIPS[n]['cell'][0] + 2) for n in names)
    sheet = Image.new('RGBA', (74 + width, len(names) * 36 + 4), rgb('#46963f'))
    for j, n in enumerate(names):
        w, h = STRIPS[n]['cell']
        for i in range(STRIPS[n]['count']):
            sheet.alpha_composite(recol(frame(n, i)), (72 + i * (w + 2), j * 36 + 34 - h))
    out = big(sheet, 6)
    for j, n in enumerate(names):
        label(out, 12, (j * 36 + 22) * 6, n.split('/')[1], size=28, anchor='lm')
    out.convert('RGB').save(EVIDENCE / 'season-mascots.png')
    frames = []
    for t in range(72):
        img = Image.new('RGBA', (200, 80), rgb('#46963f'))
        clip, start = ('walk', 0) if t < 36 else ('blink', 36) if t < 52 else ('hide', 52)
        img.alpha_composite(recol(playing(f'mascot/ventania-{clip}', t - start)), (8 + min(t, 36), 56))
        for x, c in ((70, 'stand'), (114, 'chew'), (156, 'lie')):
            img.alpha_composite(playing(f'mascot/mimosa-{c}', t), (x, 10))
        frames.append(big(img, 5))
    gif(EVIDENCE / 'season-mascots.gif', frames)


def scene(name, t, kit=ui.BLUE, who='coach-1'):
    """A scene with its looped details and the people the game would stand on it."""
    base = recol(load(f'scene/{name}'), kit)
    img = base.copy()
    for s in META['strips']:
        for at in s.get('on', []):
            if at['scene'] == name:
                img.alpha_composite(recol(playing(s['name'], t), kit), (at['x'], at['y']))
    if name == 'president-congrats':
        coach_actor(img, who, 'arms-up', t, 158, 116, 2, kit)
    elif name == 'president-ultimatum':
        coach_actor(img, who, 'idle', t, 158, 116, 2, kit)
    elif name == 'president-sacking':
        coach_actor(img, who, 'head-in-hands', t, 158, 116, 2, kit)
    elif name == 'press-room':
        coach_actor(img, who, 'point', t, 240, 90, 2, kit)
        img.alpha_composite(base.crop((119, 65, 361, 120)), (119, 65))
        for s in META['strips']:            # what stands on the table goes over it again
            for at in s.get('on', []):
                if at['scene'] == name and at['y'] >= 55:
                    img.alpha_composite(recol(playing(s['name'], t), kit), (at['x'], at['y']))
    elif name == 'training':
        img.alpha_composite(big(playing('mascot/mimosa-chew', t), 1), (134, 72))
        img.alpha_composite(recol(playing('mascot/ventania-walk', t), kit), (60 + t, 100))
        coach_actor(img, who, 'point', t, 232, 114, 2, kit)
    elif name == 'town':
        img.alpha_composite(recol(playing('mascot/ventania-walk', t), kit), (150 + t, 102))
    return img


def scenes():
    groups = {'president': ('president-congrats', 'president-ultimatum', 'president-sacking'),
              'week': ('press-room', 'training', 'town'), 'ends': ('champions', 'dressing-room-empty')}
    for group, names in groups.items():
        def page(t, k):
            img = Image.new('RGBA', (480, len(names) * 122 - 2), rgb(pal.INK))
            for j, n in enumerate(names):
                img.alpha_composite(scene(n, t), (0, j * 122))
            return big(img, k)

        page(5, 4).convert('RGB').save(EVIDENCE / f'season-scenes-{group}.png')
        gif(EVIDENCE / f'season-scenes-{group}.gif', [page(t, 2) for t in range(36)])


def recolour():
    names = ('champions', 'president-congrats', 'dressing-room-empty')
    img = Image.new('RGBA', (len(KITS) * 242 - 2, len(names) * 122 - 2), rgb(pal.INK))
    for i, kit in enumerate(KITS):
        for j, n in enumerate(names):
            img.alpha_composite(scene(n, 7, kit).crop((120, 0, 360, 120)), (i * 242, j * 122))
    big(img, 2).convert('RGB').save(EVIDENCE / 'season-recolour.png')


def signs():
    img = Image.new('RGBA', (480, 240), rgb(pal.IVORY))
    for i, cup in enumerate(('serie-a', 'serie-b', 'serie-c')):
        img.alpha_composite(load(f'trophy/{cup}'), (6 + i * 54, 6))
        for k in range(STRIPS[f'trophy/{cup}-shine']['count']):
            img.alpha_composite(frame(f'trophy/{cup}-shine', k), (6 + k * 54, 62 + i * 50))
    img.alpha_composite(load('sign/promotion'), (180, 10))
    img.alpha_composite(load('sign/relegation'), (218, 10))
    names = [n for n in PIECES if n.startswith('status/') or n.startswith('sign/arrow')]
    for i, n in enumerate(names):
        img.alpha_composite(recol(load(n)), (262 + i % 9 * 24, 6 + i // 9 * 22))
    out = big(img, 4)
    for i, n in enumerate(names):
        label(out, (270 + i % 9 * 24) * 4, (25 + i // 9 * 22) * 4, n.split('/')[1], (20, 20, 30), 13)
    out.convert('RGB').save(EVIDENCE / 'season-signs.png')


def days():
    week = Image.new('RGBA', (5 * 164 + 4, 4 * 60 + 4), rgb(pal.IVORY))
    for i in range(7):
        week.alpha_composite(recol(frame('days/week', i)), (4 + i % 5 * 164, 4 + i // 5 * 60))
    for i in range(STRIPS['days/day-pass']['count']):
        week.alpha_composite(recol(frame('days/day-pass', i)), (4 + i % 5 * 164, 124 + i // 5 * 60))
    big(week, 3).convert('RGB').save(EVIDENCE / 'season-days.png')
    frames = [big(recol(frame('days/week', i // 4)), 5) for i in range(28)]
    frames += [big(recol(playing('days/day-pass', t)), 5) for t in range(16)]
    gif(EVIDENCE / 'season-days.gif', frames, 100)


MAIL = [('tiao', 'Tião', 'O jabuti sumiu de novo'), ('cida', 'Dona Cida', 'Quem não almoçou?'),
        ('pacheco', 'Pacheco', 'Nexi: 9 dias fora'), ('presi', 'Astolfo', 'Sobre a minha vaga'),
        ('ze', 'Zé', 'A chuteira 9 está triste'), ('juca', 'Juca da Corneta', 'Faixa nova (quase)'),
        ('katia', 'Kátia Prado', 'Uma perguntinha'), ('lourdes', 'Dona Lourdes', 'Já está decidido'),
        ('bia', 'Bia', 'Por que a bola é redonda?'), ('prefeito', 'Hermínio', 'Vamos inaugurar')]


def inbox():
    s = ui.Screen()
    ui.heading(s, 8, 8, 196, 254, 'Caixa de entrada', '10 recados')
    for i, (who, name, subject) in enumerate(MAIL):
        y = 26 + i * 23
        s.box('row-selected' if i == 5 else 'btn-light', 12, y, 188, 23)
        head = Image.new('RGBA', (48, 44))
        head.alpha_composite(recol(load(f'portrait/{who}-neutral')), (0, -1))
        s.half(head, 15, y + 1)
        s.text(44, y + 4, name, ui.plex(22, True))
        s.text(44, y + 13, subject, ui.plex(20), pal.SUPPORT)
    ui.heading(s, 212, 8, 260, 132, 'Juca da Corneta', 'Torcida')
    s.put(recol(frame('portrait/juca-talk', 1)), 220, 30)
    for i, line in enumerate(('Chefe, a faixa ficou linda.', 'Faltou só o final do nome do',
                              'clube, porque o pano acabou.', 'Prometi que você vai entender.')):
        s.text(276, 32 + i * 11, line, ui.plex(24))
    ui.button(s, 276, 84, 74, 20, 'btn-primary', 'Agradecer', pal.WHITE)
    ui.button(s, 356, 84, 100, 20, 'btn-light', 'Comprar outro pano')
    for i, (who, mood) in enumerate((('board', 4), ('crowd', 2))):
        s.put(recol(load(f'face/{who}-{mood}')), 222 + i * 100, 116)
        s.text(242 + i * 100, 124, 'Diretoria' if who == 'board' else 'Torcida', ui.plex(22, True), pal.INK, 'lm')
    ui.heading(s, 212, 144, 260, 60, 'Elenco')
    rows = (('6 Mara', ('yellow-2', 'captain', 'morale-high'), ('win', 'win', 'draw', 'win', 'loss')),
            ('25 Ruvan', ('injured', 'morale-low'), ('loss', 'loss', 'draw', 'none', 'none')),
            ('15 Bara', ('suspended', 'tired', 'morale-mid'), ('draw', 'win', 'win', 'loss', 'win')))
    for j, (name, icons, form) in enumerate(rows):
        y = 161 + j * 14
        s.text(218, y + 6, name, ui.plex(22), pal.INK, 'lm')
        for i, icon in enumerate(icons):
            s.put(recol(load(f'status/{icon}')), 268 + i * 15, y)
        for i, result in enumerate(form):
            s.put(load(f'status/form-{result}'), 330 + i * 10, y + 2)
        s.put(load('status/home' if j % 2 == 0 else 'status/away'), 392, y)
    s.put(load('status/calendar'), 418, 161)
    s.put(load('status/whistle'), 442, 161)
    ui.heading(s, 212, 208, 260, 54, 'A semana')
    grass = Image.new('RGBA', (252, 32), rgb('#46963f'))
    grass.alpha_composite(recol(frame('mascot/ventania-walk', 1)), (40, 12))
    grass.alpha_composite(frame('mascot/mimosa-chew', 0), (180, 0))
    s.put(grass, 216, 226)
    s.render().save(EVIDENCE / 'season-inbox.png')


def choice():
    s = ui.Screen(pal.SLATE)
    ui.heading(s, 8, 8, 276, 156, 'Quem é você?', '8 opções')
    picked = 4
    for i, c in enumerate(COACHES):
        x, y = 20 + i % 4 * 66, 32 + i // 4 * 62
        s.box('btn-light', x - 4, y - 4, 56, 56)
        s.put(recol(load(f'portrait/{c["id"]}-neutral')), x, y)
        if i == picked:
            s.box('focus-ring', x - 7, y - 7, 62, 62)
    c = COACHES[picked]
    ui.heading(s, 292, 8, 180, 156, 'Seu técnico')
    grass = Image.new('RGBA', (172, 132), rgb('#46963f'))
    coach_actor(grass, c['id'], 'idle', 0, 50, 104, 3)
    coach_actor(grass, c['id'], 'arms-up', 4, 128, 104, 3)
    s.put(grass, 296, 27)
    ui.heading(s, 8, 172, 464, 90, 'Humor')
    for i, (expr, text) in enumerate((('neutral', 'Normal'), ('happy', 'Ganhou'), ('angry', 'Reclamando'),
                                      ('worried', 'Perdendo'))):
        x = 40 + i * 112
        s.put(recol(load(f'portrait/{c["id"]}-{expr}')), x, 192)
        s.text(x + 24, 251, text, ui.plex(22, True), pal.INK, 'mm')
    s.render().save(EVIDENCE / 'season-coach-choice.png')


def main():
    EVIDENCE.mkdir(parents=True, exist_ok=True)
    ids = [c['id'] for c in COACHES]
    portraits(ids, EVIDENCE / 'season-portraits-coach.png', ui.pal.SLATE)
    portraits([p['id'] for p in CAST], EVIDENCE / 'season-portraits-cast.png', ui.pal.OLIVE)
    faces()
    coaches()
    mascots()
    scenes()
    recolour()
    signs()
    days()
    inbox()
    choice()
    print(f'previews written to {EVIDENCE}')


if __name__ == '__main__':
    main()
