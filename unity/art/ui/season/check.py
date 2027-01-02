#!/usr/bin/env python3
"""Checks the first season art against docs/design/art.md and inbox-events.md. Exit code 1 on failure."""
import json
import re
import sys
from pathlib import Path

from PIL import Image

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path = [p for p in sys.path if Path(p or '.').resolve() != HERE]
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent.parent))
from season.common import OUT, ROOT, keyed, season_allowed  # noqa: E402
from season.people48 import CAST, COACHES  # noqa: E402
import palette  # noqa: E402

EXPRESSIONS = ('neutral', 'happy', 'angry', 'worried')
CUPS = ('serie-a', 'serie-b', 'serie-c')
CLIPS = ('idle', 'point', 'clap', 'arms-up', 'head-in-hands')
SCENES = ('president-congrats', 'president-ultimatum', 'president-sacking', 'press-room', 'champions',
          'training', 'town', 'dressing-room-empty')
ANIMS = ('fan steam president rain hourglass flash radio-light camera-light spotlights fireworks flag '
         'party-lift confetti-rain sprinkler smoke drip lamp').split()
MASCOTS = ('ventania-walk', 'ventania-blink', 'ventania-hide', 'mimosa-stand', 'mimosa-chew', 'mimosa-lie')
SIZES = {f'status/form-{n}': (8, 8) for n in ('win', 'draw', 'loss', 'none')}
SIZES.update({f'status/{n}': (12, 12) for n in ('injured suspended yellow-1 yellow-2 yellow-3 tired morale-low '
                                                'morale-mid morale-high captain home away').split()})
SIZES.update({f'status/{n}': (16, 16) for n in ('calendar', 'whistle')})
SIZES.update({f'sign/arrow-{n}': (12, 12) for n in ('up', 'down', 'same')})
SIZES.update({f'sign/{n}': (32, 32) for n in ('promotion', 'relegation')})
SIZES.update({f'face/{w}-{m}': (16, 16) for w in ('board', 'crowd') for m in range(1, 6)})
SIZES.update({f'trophy/{n}': (48, 48) for n in CUPS})
SIZES.update({f'scene/{n}': (480, 120) for n in SCENES})

failures = []
checks = 0


def check(ok, message):
    global checks
    checks += 1
    if not ok:
        failures.append(message)


def colours(img):
    return {c for _, c in img.getcolors(img.width * img.height)}


def sender_codes():
    text = (ROOT / 'docs/design/inbox-events.md').read_text()
    part = text.split('## Quem escreve', 1)[1].split('\n## ', 1)[0]
    return set(re.findall(r'^\| ([A-Z]{2,}) \|', part, re.M))


def main():
    meta = json.loads((OUT / 'season16.json').read_text())
    pieces = {p['name']: p for p in meta['pieces']}
    strips = {s['name']: s for s in meta['strips']}
    check(len(pieces) == len(meta['pieces']) and len(strips) == len(meta['strips']), 'a name is repeated')
    check(not set(pieces) & set(strips), 'a name is both a piece and a strip')

    people = [p['id'] for p in COACHES + CAST]
    want_p = {f'portrait/{p}-{e}' for p in people for e in EXPRESSIONS} | set(SIZES)
    want_s = {f'portrait/{p}-talk' for p in people}
    want_s |= {f'coach/{c["id"]}-{k}' for c in COACHES for k in CLIPS}
    want_s |= {f'trophy/{n}-shine' for n in CUPS}
    want_s |= {f'anim/{n}' for n in ANIMS} | {'days/week', 'days/day-pass'}
    want_s |= {f'mascot/{n}' for n in MASCOTS}
    check(set(pieces) == want_p, f'piece list differs: {sorted(set(pieces) ^ want_p)}')
    check(set(strips) == want_s, f'strip list differs: {sorted(set(strips) ^ want_s)}')
    files = {p.relative_to(OUT).with_suffix('').as_posix() for p in OUT.rglob('*.png')}
    check(files == set(pieces) | set(strips), f'files and json differ: {sorted(files ^ (set(pieces) | set(strips)))}')

    codes = sender_codes()
    drawn = {p['code'] for p in CAST}
    check(codes == drawn and len(CAST) == len(codes), f'cast differs from inbox-events.md: {sorted(codes ^ drawn)}')
    check(all(p['id'] == p['code'].lower() for p in CAST), 'a cast file is not named by its code')
    check(len(COACHES) == 8, 'eight coaches to choose from')

    allowed = season_allowed()
    player = palette.allowed_player_colors()
    for name in sorted(set(pieces) | set(strips)):
        if name not in files:
            continue
        img = Image.open(OUT / f'{name}.png').convert('RGBA')
        entry = pieces.get(name) or strips[name]
        used = colours(img)
        check(all(c[3] in (0, 255) for c in used), f'{name}: half transparent pixels')
        solid = {c for c in used if c[3]}
        check(solid <= allowed, f'{name}: colours out of the palette {sorted(solid - allowed)[:6]}')
        check(max(img.size) <= 2048, f'{name}: wider than 2048')
        check(entry.get('keyed', False) == keyed(img), f'{name}: "keyed" does not match the pixels')
        if name in pieces:
            check(img.size == (entry['w'], entry['h']), f'{name}: size differs from json')
            if name in SIZES:
                check(img.size == SIZES[name], f'{name}: {img.size}, expected {SIZES[name]}')
            if name.startswith('portrait/'):
                check(img.size == (48, 48), f'{name}: a portrait is 48x48')
            if name.startswith('scene/'):
                check(all(c[3] for c in used), f'{name}: holes in the scene')
            continue
        w, h = entry['cell']
        n = entry['count']
        check(img.size == (w * n, h), f'{name}: strip size differs from cell x count')
        cells = [img.crop((i * w, 0, (i + 1) * w, h)) for i in range(n)]
        data = [c.tobytes() for c in cells]
        check(n > 1 and len(set(data)) > 1, f'{name}: the strip does not move')
        if not name.startswith(('anim/', 'trophy/')):
            turn = range(n) if entry['loop'] else range(n - 1)
            same = [i for i in turn if data[i] == data[(i + 1) % n]]
            check(not same, f'{name}: equal consecutive frames at {same}')
        if name.startswith('coach/'):
            check((w, h) == (32, 32) and entry.get('pivot') == [16, 28], f'{name}: 32x32 with pivot 16,28')
            check(solid <= player, f'{name}: colours out of the player palette {sorted(solid - player)[:6]}')
            check(all(c.getbbox()[3] == 29 for c in cells), f'{name}: feet not on row 28')
        if name.startswith('mascot/ventania'):
            check(all(16 <= d <= 24 for d in (w, h)), f'{name}: the tortoise is 16 to 24 pixels')
            check(entry.get('keyed', False), f'{name}: the ribbon must carry the club key colours')
        if name.startswith('mascot/'):
            check('pivot' in entry, f'{name}: no pivot')
        if name.startswith('anim/'):
            check(bool(entry.get('on')), f'{name}: no position on a scene')
            for at in entry.get('on', []):
                check(f'scene/{at["scene"]}' in pieces and 0 <= at['x'] and at['x'] + w <= 480
                      and 0 <= at['y'] and at['y'] + h <= 120, f'{name}: {at} outside the scene')

    for p in people:
        faces = {(OUT / f'portrait/{p}-{e}.png').read_bytes() for e in EXPRESSIONS
                 if (OUT / f'portrait/{p}-{e}.png').exists()}
        check(len(faces) == len(EXPRESSIONS), f'{p}: two expressions are the same picture')

    for line in failures:
        print('FAIL', line)
    print(f'{checks} checks, {len(failures)} failures; {len(pieces)} pieces, {len(strips)} strips')
    return 1 if failures else 0


if __name__ == '__main__':
    raise SystemExit(main())
