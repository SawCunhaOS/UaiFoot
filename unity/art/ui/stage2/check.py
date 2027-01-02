#!/usr/bin/env python3
"""Checks the stage 2 art (training ground, club, cups and the later stages). Exit code 1 on failure."""
import json
import sys
from pathlib import Path

from PIL import Image

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path = [p for p in sys.path if Path(p or '.').resolve() != HERE]
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent.parent))
from stage2 import manifest  # noqa: E402
from stage2.common import OUT, keyed, season_allowed  # noqa: E402
from palette import KEYS, rgb  # noqa: E402

OPAQUE = ('training/ground', 'club/stadium-', 'club/scene', 'club/lockers-', 'cup/stage', 'cup/night-sky',
          'ceremony/stage-', 'travel/sky', 'career/farewell-field', 'career/album-page', 'career/hall', 'slots/wall',
          'loading/bg', 'credits/bg', 'video/monitor')
failures = []
checks = 0


def check(ok, message):
    global checks
    checks += 1
    if not ok:
        failures.append(message)


def main():
    meta = json.loads((OUT / 'stage2.json').read_text())
    pieces = {p['name']: p for p in meta['pieces']}
    strips = {s['name']: s for s in meta['strips']}
    check(len(pieces) == len(meta['pieces']) and len(strips) == len(meta['strips']), 'a name is repeated')
    check(not set(pieces) & set(strips), 'a name is both a piece and a strip')
    check(set(pieces) == {n for n, *_ in manifest.PIECES}, 'the piece list differs from the manifest')
    check(set(strips) == {n for n, *_ in manifest.STRIPS}, 'the strip list differs from the manifest')
    files = {p.relative_to(OUT).with_suffix('').as_posix() for p in OUT.rglob('*.png')}
    check(files == set(pieces) | set(strips), f'files and json differ: {sorted(files ^ (set(pieces) | set(strips)))}')

    allowed = season_allowed()
    keys = {rgb(c) for tones in KEYS.values() for c in tones}
    for name in sorted(files & (set(pieces) | set(strips))):
        img = Image.open(OUT / f'{name}.png').convert('RGBA')
        entry = pieces.get(name) or strips[name]
        used = {c for _, c in img.getcolors(img.width * img.height)}
        check(all(c[3] in (0, 255) for c in used), f'{name}: half transparent pixels')
        solid = {c for c in used if c[3]}
        check(bool(solid), f'{name}: empty')
        check(solid <= allowed | keys, f'{name}: colours out of the palette {sorted(solid - allowed - keys)[:6]}')
        check(max(img.size) <= 2048, f'{name}: wider than 2048')
        check(entry.get('keyed', False) == keyed(img), f'{name}: "keyed" does not match the pixels')
        skin_hair = {rgb(c) for k in ('skin', 'hair') for c in KEYS[k]}
        check(not solid & skin_hair, f'{name}: skin or hair keys left unpainted')
        if name.startswith(OPAQUE):
            check(all(c[3] for c in used), f'{name}: holes in a full picture')
        if name in pieces:
            w, h = img.size
            check((w, h) == (entry['w'], entry['h']), f'{name}: size differs from json')
            left, top, right, bottom = entry['slice']
            if any(entry['slice']):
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
        data = [img.crop((i * w, 0, (i + 1) * w, h)).tobytes() for i in range(n)]
        check(len(set(data)) > 1, f'{name}: the strip does not move')
        check(all(a != b for a, b in zip(data, data[1:])), f'{name}: two equal frames in a row')

    # the five stadiums must be five different pictures, by day and by night
    for suffix in ('', '-night'):
        shots = {(OUT / f'club/stadium-{n}{suffix}.png').read_bytes() for n in manifest.LEVELS}
        check(len(shots) == len(manifest.LEVELS), f'stadium{suffix}: two levels look the same')

    for line in failures:
        print('FAIL', line)
    print(f'{checks} checks, {len(failures)} failures; {len(pieces)} pieces, {len(strips)} strips')
    return 1 if failures else 0


if __name__ == '__main__':
    raise SystemExit(main())
