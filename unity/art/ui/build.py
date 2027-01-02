#!/usr/bin/env python3
"""Writes every interface piece to Assets/UaiFoot/Resources/UI16 and people.json. Needs Pillow."""
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent))

import appicon  # noqa: E402
import webicon  # noqa: E402
import frames  # noqa: E402
import icons  # noqa: E402
import people  # noqa: E402
import scenery  # noqa: E402
import strips  # noqa: E402
from season import build as season  # noqa: E402
from extra import build as screens  # noqa: E402
from stage2 import build as stages  # noqa: E402
from pix import strip  # noqa: E402

ROOT = HERE.parents[1]
OUT = ROOT / 'Assets/UaiFoot/Resources/UI16'


def build():
    (OUT / 'icons').mkdir(parents=True, exist_ok=True)
    pieces, strip_list = [], []

    def save(name, img, slices=(0, 0, 0, 0), extra=None):
        img.save(OUT / f'{name}.png')
        entry = {'name': name, 'w': img.width, 'h': img.height, 'slice': list(slices)}
        entry.update(extra or {})
        pieces.append(entry)

    for name, (img, slices) in frames.all_pieces().items():
        save(name, img, slices)
    for name, img in icons.ICONS.items():
        save(f'icons/{name}', img)
    for name, (img, slices, extra) in scenery.all_pieces().items():
        save(name, img, slices, extra)
    for name, (frame_list, fps, loop) in strips.all_strips().items():
        strip(frame_list).save(OUT / f'{name}.png')
        strip_list.append({'name': name, 'cell': list(frame_list[0].size), 'count': len(frame_list),
                           'fps': fps, 'loop': loop})

    def rows(items):
        return ',\n'.join('  ' + json.dumps(i, separators=(',', ':')) for i in items)

    (OUT / 'ui16.json').write_text(f'{{"pieces":[\n{rows(pieces)}\n],\n"strips":[\n{rows(strip_list)}\n]}}\n')
    people.write()
    season.build()          # the first season, with its own season16.json
    screens.build()         # penalty, newspaper, presentation, farewell, gallery: extra16.json
    stages.build()          # training, tactics, market, stadium, cup draw: stage2.json
    appicon.build()         # the app icon, 16 to 1024 px
    webicon.build()         # the installable web page's icons, in tools/web-page
    return len(pieces), len(strip_list)


if __name__ == '__main__':
    n, s = build()
    print(f'{n} pieces and {s} strips written to {OUT}')
