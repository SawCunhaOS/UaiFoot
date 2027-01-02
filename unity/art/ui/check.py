#!/usr/bin/env python3
"""Checks the interface pieces against docs/design/art.md. Exit code 1 on any failure."""
import json
import sys
from pathlib import Path

from PIL import Image

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent))
from pal import KEYS, WHITE, GREY_1, GREY_2, INK, allowed, rgb  # noqa: E402

ROOT = HERE.parents[1]
OUT = ROOT / 'Assets/UaiFoot/Resources/UI16'
PEOPLE = ROOT / 'Assets/UaiFoot/Resources/Sprites/people.json'
PLAYER = ROOT / 'Assets/UaiFoot/Resources/Sprites'

BUTTONS = [f'btn-{k}{s}' for k in ('primary', 'secondary', 'light', 'dark')
           for s in ('', '-hover', '-pressed', '-disabled')]
NINE = ('panel panel-title panel-dark panel-club plate field field-focus row-selected badge tooltip bubble '
        'focus-ring tab-on tab-off scroll-track scroll-thumb cell-on cell-off cell-good cell-warn '
        'score-tile').split() + BUTTONS
FIXED = {  # name: size (None: any)
    'bubble-tail': None, 'check-on': (10, 10), 'check-off': (10, 10), 'arrow-down': (8, 8),
    'crest-field': (24, 28), 'crest-border': (24, 28), 'crest-shine': (24, 28),
    'sky': (480, 120), 'cloud-1': None, 'cloud-2': None, 'lights': None, 'dither-h': None, 'dither-v': None,
    'grass-band': None, 'tunnel': (480, 270), 'lockers': (480, 120), 'office': (480, 120), 'sign': None,
    'medbag': None, 'logo': (200, 56)}
ICONS = ('home inbox calendar squad tactics training transfers money club trophy clubs career settings save '
         'exit search warning injury check cross star eye play pause fast skip camera swap back sound info '
         'clock whistle dice').split()
STRIPS = {'score-flip': (None, 4), 'confetti': ((4, 4), 6), 'spark': (None, None), 'star-spin': (None, None),
          'curtain': ((16, 16), 8), 'ball-roll': ((16, 16), 8), 'card-yellow': ((16, 24), 6),
          'card-red': ((16, 24), 6), 'dust': (None, None), 'logo-shine': ((200, 56), None)}
TINTABLE = ['panel-club', 'crest-field', 'crest-border', 'crest-shine', 'arrow-down', 'dither-h', 'dither-v',
            'confetti'] + [f'icons/{i}' for i in ICONS]
KEYED = ['tunnel', 'lockers', 'office']          # carry the club key colours

failures = []
checks = 0


def check(ok, message):
    global checks
    checks += 1
    if not ok:
        failures.append(message)


def load(name):
    return Image.open(OUT / f'{name}.png').convert('RGBA')


def colors(img):
    return {c for _, c in img.getcolors(img.width * img.height)}


def stretches(img, s, name):
    """The part a nine-slice stretches must be one repeated column (row), or it smears."""
    left, top, right, bottom = s
    w, h = img.size
    check(left + right < w and top + bottom < h, f'{name}: slices leave no middle')
    if left + right >= w or top + bottom >= h:
        return
    columns = {img.crop((x, 0, x + 1, h)).tobytes() for x in range(left, w - right)}
    rows = {img.crop((0, y, w, y + 1)).tobytes() for y in range(top, h - bottom)}
    check(len(columns) == 1, f'{name}: {len(columns)} different columns in the stretched middle')
    check(len(rows) == 1, f'{name}: {len(rows)} different rows in the stretched middle')


def main():
    meta = json.loads((OUT / 'ui16.json').read_text())
    pieces = {p['name']: p for p in meta['pieces']}
    strips = {s['name']: s for s in meta['strips']}
    wanted = set(NINE) | set(FIXED) | {f'icons/{i}' for i in ICONS}
    check(set(pieces) == wanted and len(pieces) == len(meta['pieces']),
          f'piece list differs: {sorted(set(pieces) ^ wanted)}')
    check(set(strips) == set(STRIPS), f'strip list differs: {sorted(set(strips) ^ set(STRIPS))}')
    on_disk = {p.relative_to(OUT).as_posix()[:-4] for p in OUT.rglob('*.png') if p.relative_to(OUT).parts[0] not in ('season', 'extra', 'stage2', 'icon')}
    check(on_disk == set(pieces) | set(strips), f'files and json differ: {sorted(on_disk ^ (set(pieces) | set(strips)))}')

    palette = allowed()
    keys = {rgb(c) for tones in KEYS.values() for c in tones}
    tint = {rgb(c) for c in (WHITE, GREY_1, GREY_2, INK, '#6e6e6e')}
    for name in sorted(on_disk):
        img = load(name)
        found = {c for c in colors(img) if c[3]}
        check({c[3] for c in colors(img)} <= {0, 255}, f'{name}: half transparent pixels')
        check(bool(found), f'{name}: empty')
        check(found <= palette, f'{name}: colours outside the palette {sorted(found - palette)[:4]}')
        if name in KEYED:
            check(bool(found & keys), f'{name}: no club key colour')
        else:
            check(not found & keys, f'{name}: uses key colours')
        if name in TINTABLE:
            check(found <= tint, f'{name}: must be white/grey to tint')

    for name, p in pieces.items():
        if name not in on_disk:
            continue
        img = load(name)
        check(img.size == (p['w'], p['h']), f'{name}: size {img.size} differs from the json')
        if name in NINE:
            check(any(p['slice']), f'{name}: no slices')
            stretches(img, p['slice'], name)
        else:
            check(not any(p['slice']), f'{name}: unexpected slices')
        if name in FIXED and FIXED[name]:
            check(img.size == FIXED[name], f'{name}: {img.size}, expected {FIXED[name]}')
        if name.startswith('icons/'):
            check(img.size == (16, 16), f'{name}: {img.size}')
    check(len({load(f'icons/{i}').tobytes() for i in ICONS}) == len(ICONS), 'two icons are equal')
    for base in ('primary', 'secondary', 'light', 'dark'):
        states = {load(f'btn-{base}{s}').tobytes() for s in ('', '-hover', '-pressed', '-disabled')}
        check(len(states) == 4, f'btn-{base}: states look the same')

    for name, (cell, count) in STRIPS.items():
        s = strips.get(name)
        if not s:
            continue
        img = load(name)
        w, h = s['cell']
        check(img.size == (w * s['count'], h), f'{name}: sheet {img.size} for {s["count"]} cells of {w}x{h}')
        check(s['fps'] > 0 and isinstance(s['loop'], bool), f'{name}: fps/loop')
        if cell:
            check((w, h) == cell, f'{name}: cell {(w, h)}, expected {cell}')
        if count:
            check(s['count'] == count, f'{name}: {s["count"]} frames, expected {count}')
        if name == 'score-flip':
            check((w, h) == (pieces['score-tile']['w'], pieces['score-tile']['h']), 'score-flip: not the tile size')
        frames = [img.crop((i * w, 0, (i + 1) * w, h)).tobytes() for i in range(s['count'])]
        check(all(a != b for a, b in zip(frames, frames[1:])), f'{name}: two equal frames in a row')
    if 'curtain' in strips:
        last = load('curtain').crop((112, 0, 128, 16))
        check(last.getchannel('A').getextrema() == (255, 255), 'curtain: last frame must cover everything')

    people = json.loads(PEOPLE.read_text())
    check(len(people['skins']) == 6 and len(people['hairs']) == 8, 'people.json: 6 skins and 8 hairs')
    check(people['skins'][0] == ['#f6c9a0', '#e0a57d', '#ad705a'] and people['hairs'][3][0] == '#f6d878',
          'people.json: the current ramps must stay first')
    check(all(len(r) == 3 for r in people['skins'] + people['hairs']), 'people.json: three tones each')

    player = json.loads((PLAYER / 'player.json').read_text())
    clips = {(c['name'], c['dir']): c for c in player['clips']}
    for name, direction, count in (('breathe', 'down', 4), ('talk', 'down', 4), ('walk', 'side', 6),
                                   ('juggle', 'down', 8), ('sit', 'down', 2), ('jump', 'down', 6),
                                   ('clap', 'down', 4)):
        c = clips.get((name, direction))
        check(bool(c) and c['count'] == count and c['row'] >= 16, f'player.json: {name}/{direction} x{count}')

    for message in failures:
        print('FAIL', message)
    print(f'{checks} checks, {len(failures)} failures; {len(pieces)} pieces, {len(ICONS)} of them icons, '
          f'{len(strips)} strips')
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
