#!/usr/bin/env python3
"""Checks the extra art (penalty, newspaper, presentation, farewell, gallery). Exit code 1 on failure."""
import json
import sys
from pathlib import Path

from PIL import Image

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path = [p for p in sys.path if Path(p or '.').resolve() != HERE]
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent.parent))
from extra import manifest  # noqa: E402
from extra.common import OUT, keyed, season_allowed  # noqa: E402
from palette import KEYS, rgb  # noqa: E402

# the halftone inks of the newspaper, darkest first
SEPIA = ('#17121f', '#4a3a34', '#6f5842', '#9c805a', '#c4a874', '#e2cd9c', '#f3e6c4', '#f4f1dc')
# characters: nothing may touch the sides or the top of its cell, or the pose is cut
ACTORS = ('penalty/keeper-', 'penalty/kicker-', 'penalty/referee', 'farewell/coach', 'farewell/tortoise',
          'paper/boy', 'presentation/handshake')
OPAQUE = ('penalty/goal', 'penalty/goal-day', 'penalty/net-shake', 'presentation/press-room', 'farewell/office',
          'farewell/gate', 'gallery/room', 'paper/photo-')

failures = []
checks = 0


def check(ok, message):
    global checks
    checks += 1
    if not ok:
        failures.append(message)


def colours(img):
    return {c for _, c in img.getcolors(img.width * img.height)}


def main():
    meta = json.loads((OUT / 'extra16.json').read_text())
    pieces = {p['name']: p for p in meta['pieces']}
    strips = {s['name']: s for s in meta['strips']}
    check(len(pieces) == len(meta['pieces']) and len(strips) == len(meta['strips']), 'a name is repeated')
    check(not set(pieces) & set(strips), 'a name is both a piece and a strip')
    want_p = {n for n, *_ in manifest.PIECES}
    want_s = {n for n, *_ in manifest.STRIPS}
    check(set(pieces) == want_p, f'piece list differs: {sorted(set(pieces) ^ want_p)}')
    check(set(strips) == want_s, f'strip list differs: {sorted(set(strips) ^ want_s)}')
    files = {p.relative_to(OUT).with_suffix('').as_posix() for p in OUT.rglob('*.png')}
    check(files == set(pieces) | set(strips), f'files and json differ: {sorted(files ^ (set(pieces) | set(strips)))}')

    allowed = season_allowed()
    keys = {rgb(c) for tones in KEYS.values() for c in tones}
    sepia = {rgb(c) for c in SEPIA}
    for name in sorted(files & (set(pieces) | set(strips))):
        img = Image.open(OUT / f'{name}.png').convert('RGBA')
        entry = pieces.get(name) or strips[name]
        used = colours(img)
        check(all(c[3] in (0, 255) for c in used), f'{name}: half transparent pixels')
        solid = {c for c in used if c[3]}
        check(bool(solid), f'{name}: empty')
        check(solid <= allowed | keys, f'{name}: colours out of the palette {sorted(solid - allowed - keys)[:6]}')
        check(max(img.size) <= 2048, f'{name}: wider than 2048')
        check(entry.get('keyed', False) == keyed(img), f'{name}: "keyed" does not match the pixels')
        if not entry.get('keyed'):
            skin_hair = {rgb(c) for k in ('skin', 'hair') for c in KEYS[k]}
            check(not solid & skin_hair, f'{name}: skin or hair keys on a piece that is not repainted')
        if name.startswith(OPAQUE) and name != 'paper/photo-frame':
            check(all(c[3] for c in used), f'{name}: holes in a full picture')
        if name.startswith('paper/photo-') and name != 'paper/photo-frame':
            shirt = {rgb(c) for k in ('shirt', 'trim') for c in KEYS[k]} if name == 'paper/photo-continent' else set()
            check(solid <= sepia | shirt, f'{name}: a photograph prints only in sepia')
        if name in pieces:
            check(img.size == (entry['w'], entry['h']), f'{name}: size differs from json')
            left, top, right, bottom = entry['slice']
            if any(entry['slice']):
                w, h = img.size
                check(left + right < w and top + bottom < h, f'{name}: slices leave no middle')
                if left or right:
                    cols = {img.crop((x, 0, x + 1, h)).tobytes() for x in range(left, w - right)}
                    check(len(cols) == 1, f'{name}: the stretched columns differ')
                if top or bottom:
                    rows = {img.crop((0, y, w, y + 1)).tobytes() for y in range(top, h - bottom)}
                    check(len(rows) == 1, f'{name}: the stretched rows differ')
            continue
        w, h = entry['cell']
        n = entry['count']
        check(img.size == (w * n, h), f'{name}: strip size differs from cell x count')
        cells = [img.crop((i * w, 0, (i + 1) * w, h)) for i in range(n)]
        data = [c.tobytes() for c in cells]
        check(len(set(data)) > 1, f'{name}: the strip does not move')
        # a held pose may repeat a frame, but never two in a row
        check(all(a != b for a, b in zip(data, data[1:])), f'{name}: two equal frames in a row')
        if name.startswith(ACTORS):
            for i, cell in enumerate(cells):
                box = cell.getbbox()
                check(box is not None and box[0] > 0 and box[1] > 0 and box[2] < w,
                      f'{name}: frame {i} is cut by its cell ({box})')
        if 'pivot' in entry:
            px, py = entry['pivot']
            check(0 <= px <= w and 0 <= py <= h, f'{name}: pivot outside the cell')
        for at in entry.get('on', []):
            scene = pieces.get(at['scene'])
            check(bool(scene) and 0 <= at['x'] and at['x'] + w <= scene['w'] and 0 <= at['y'] < scene['h'],
                  f'{name}: {at} outside its scene')

    # the game draws the net strips over the goal: the last frame must be the goal itself again
    for suffix in ('', '-day'):
        goal = Image.open(OUT / f'penalty/goal{suffix}.png').convert('RGBA')
        for side in (f'{a}{b}' for a in ('left', 'centre', 'right') for b in ('', '-high', '-low')):
            s = strips[f'penalty/net-shake-{side}{suffix}']
            w, h = s['cell']
            x, y = s['on'][0]['x'], s['on'][0]['y']
            last = Image.open(OUT / f'{s["name"]}.png').convert('RGBA').crop((w * (s['count'] - 1), 0,
                                                                            w * s['count'], h))
            check(last.tobytes() == goal.crop((x, y, x + w, y + h)).tobytes(),
                  f'{s["name"]}: does not end where the goal is')
    sheet = Image.open(OUT / 'paper/sheet.png').convert('RGBA')
    spin = strips['paper/spin']
    w, h = spin['cell']
    last = Image.open(OUT / 'paper/spin.png').convert('RGBA').crop((w * (spin['count'] - 1), 0, w * spin['count'], h))
    check((w, h) == sheet.size and last.tobytes() == sheet.tobytes(), 'paper/spin: does not land on paper/sheet')
    # the shirt number must land on the shirt: two digits are 19 x 12 around the anchor
    shirt = {rgb(c) for k in ('shirt', 'trim') for c in KEYS[k]}
    for name, entry in strips.items():
        if not name.startswith('penalty/kicker-'):
            continue
        img = Image.open(OUT / f'{name}.png').convert('RGBA')
        w = entry['cell'][0]
        check(len(entry.get('number', [])) == entry['count'], f'{name}: no number anchor for every frame')
        for i, (x, y) in enumerate(entry.get('number', [])):
            box = img.crop((i * w + x - 9, y - 6, i * w + x + 10, y + 6))
            on = sum(n for n, c in box.getcolors(box.width * box.height) if c in shirt) / (box.width * box.height)
            check(on >= 0.9, f'{name}: frame {i}, the number would sit on {on:.0%} shirt')
    for t in manifest.TROPHIES:
        a = Image.open(OUT / f'gallery/trophy-{t}.png').getchannel('A').tobytes()
        b = Image.open(OUT / f'gallery/trophy-{t}-locked.png').getchannel('A').tobytes()
        check(a == b, f'trophy-{t}: the silhouette is not the same shape')
    for group in ('medal', 'trophy'):
        names = [n for n in pieces if n.startswith(f'gallery/{group}-') and 'locked' not in n]
        check(len({(OUT / f'{n}.png').read_bytes() for n in names}) == len(names), f'two {group} pictures are equal')

    for line in failures:
        print('FAIL', line)
    print(f'{checks} checks, {len(failures)} failures; {len(pieces)} pieces, {len(strips)} strips')
    return 1 if failures else 0


if __name__ == '__main__':
    raise SystemExit(main())
